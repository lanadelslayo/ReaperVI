//! Crash-proof direct GTA VI 1.0.2.1 `OBJECT::CREATE_OBJECT_NO_OFFSET` async task spawner.
//!
//! Bypasses upstream `vise_core.dll+0x16F36` (`program_via_tls_slot`), which faults
//! reading `0x00000000FFFFFFFF` during TLS scanning, AND reads the exact created
//! 128-bit `Entity` handle directly from the completed async script task object
//! (`q[5], q[6]` when `((q[2] >> 16) & 0xFF) == 5 && q[4] == 0`, matching VISE's
//! `scarlett_runtime.cpp::poll_async_entity_task`).
//!
//! No `GET_CLOSEST_OBJECT_OF_TYPE` world lookup is needed, eliminating missed handles
//! and duplicate spawns.

use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::sync::Mutex;

use crate::log;
use crate::maptypes::{self, SCARLETT_IMAGE_SIZE};
use crate::natives::{self, Entity, handle_valid};
use crate::vise_abi::{HostPtr, ViseNativeCtxV1};

const NATIVE_CREATE_OBJECT_NO_OFFSET: u64 = 0xB5D9_3148_0F97_5EE7;
const K_OBJECT_TASK_TYPE_HASH: u64 = 0x5A67_CA80_1EB4_3EC7;

const RVA_TLS_INDEX: usize = 0x06E0_8B2C;
const RVA_PIN_TASK: usize = 0x0381_A110;
const RVA_UNPIN_TASK: usize = 0x0205_D410;

const MEM_COMMIT: u32 = 0x1000;
const PAGE_NOACCESS: u32 = 0x01;
const PAGE_GUARD: u32 = 0x100;
const PAGE_EXECUTE_ANY: u32 = 0x10 | 0x20 | 0x40 | 0x80;

const SPAWN_COORD_LIMIT_XY: f32 = 32768.0;
const SPAWN_COORD_LIMIT_Z: f32 = 2700.0;
const HOLDER_COUNT: usize = 64;

#[repr(C)]
struct MemoryBasicInformation {
    base_address: *mut c_void,
    allocation_base: *mut c_void,
    allocation_protect: u32,
    partition_id: u16,
    _pad0: u16,
    region_size: usize,
    state: u32,
    protect: u32,
    mem_type: u32,
    _pad1: u32,
}

unsafe extern "system" {
    fn GetCurrentProcess() -> isize;
    fn ReadProcessMemory(
        h_process: isize,
        lp_base_address: *const c_void,
        lp_buffer: *mut c_void,
        n_size: usize,
        lp_number_of_bytes_read: *mut usize,
    ) -> i32;
    fn VirtualQuery(
        lp_address: *const c_void,
        lp_buffer: *mut MemoryBasicInformation,
        dw_length: usize,
    ) -> usize;
}

type GetProgramFn = unsafe extern "C" fn(ctx: usize) -> usize;
type PinTaskFn = unsafe extern "C" fn(holder: *mut u32, task: *mut c_void);

#[derive(Clone, Copy, Debug)]
pub enum PollResult {
    Pending,
    Ready(Entity),
    Failed { status: u32, err: u64 },
}

#[repr(C, align(16))]
#[derive(Clone, Copy, Default)]
struct TaskHolder {
    words: [u32; 4],
    tls_slot: usize,
    active: bool,
    abandoned: bool,
    frames_polled: u32,
}

struct SpawnerState {
    holders: Box<[TaskHolder; HOLDER_COUNT]>,
    /// The token found in each script program's type table. Plugins are ticked from several game
    /// scripts in turn, and each has the type at a different token (three seen, 2026-12-23).
    tokens: Vec<(usize, u32)>,
    cached_tls_slot: Option<usize>,
    /// Full searches of a type table so far.
    searches: u32,
    logged_no_token: bool,
}

impl SpawnerState {
    fn new() -> Self {
        Self {
            holders: Box::new([TaskHolder::default(); HOLDER_COUNT]),
            tokens: Vec::new(),
            cached_tls_slot: None,
            searches: 0,
            logged_no_token: false,
        }
    }
}

static STATE: Mutex<Option<SpawnerState>> = Mutex::new(None);

#[inline]
pub(crate) fn safe_read<T: Copy>(addr: usize) -> Option<T> {
    let sz = size_of::<T>();
    if addr < 0x10000 || addr.checked_add(sz).is_none() {
        return None;
    }
    let mut out: T = unsafe { zeroed() };
    let mut copied: usize = 0;
    let ok = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            addr as *const c_void,
            (&mut out as *mut T).cast::<c_void>(),
            sz,
            &mut copied,
        )
    };
    if ok != 0 && copied == sz { Some(out) } else { None }
}

/// Fills `out` from `addr`; false if any of it can't be read.
fn safe_read_into(addr: usize, out: &mut [u8]) -> bool {
    if addr < 0x10000 || addr.checked_add(out.len()).is_none() {
        return false;
    }
    let mut copied: usize = 0;
    let ok = unsafe {
        ReadProcessMemory(GetCurrentProcess(), addr as *const c_void, out.as_mut_ptr().cast::<c_void>(), out.len(), &mut copied)
    };
    ok != 0 && copied == out.len()
}

/// Whether every page of a range can be read: a one-byte test read in each, which fails safely.
/// (This used to ask `VirtualQuery`, which walks the whole region an address is in to report its
/// size: 15 ms in a 512 MB one, such as the script heap. It was most of what building a Reaper
/// cost, 2026-12-23.)
fn is_readable_range(addr: usize, len: usize) -> bool {
    if addr < 0x10000 || len == 0 {
        return false;
    }
    let Some(last) = addr.checked_add(len - 1) else {
        return false;
    };
    let next_page = (addr & !0xFFF) + 0x1000;
    std::iter::once(addr).chain((next_page..=last).step_by(0x1000)).all(|a| safe_read::<u8>(a).is_some())
}

/// Addresses in the game's image already found to be executable. The image's protection doesn't
/// change, so each is only asked about once (`VirtualQuery` is slow, see above).
static EXEC_OK: Mutex<Vec<usize>> = Mutex::new(Vec::new());

fn is_exec_in_image(addr: usize, base: usize, img_size: usize) -> bool {
    if addr < base || addr >= base.saturating_add(img_size) {
        return false;
    }
    let mut known = EXEC_OK.lock().unwrap_or_else(|e| e.into_inner());
    if known.contains(&addr) {
        return true;
    }
    let mut mbi: MemoryBasicInformation = unsafe { zeroed() };
    let ret = unsafe { VirtualQuery(addr as *const c_void, &mut mbi, size_of::<MemoryBasicInformation>()) };
    let ok = ret != 0
        && mbi.state == MEM_COMMIT
        && (mbi.protect & (PAGE_NOACCESS | PAGE_GUARD)) == 0
        && (mbi.protect & PAGE_EXECUTE_ANY) != 0;
    if ok && known.len() < 64 {
        known.push(addr);
    }
    ok
}

#[inline]
fn read_tls_array() -> usize {
    let ptr: usize;
    unsafe {
        std::arch::asm!(
            "mov {}, gs:[0x58]",
            out(reg) ptr,
            options(nostack, readonly, preserves_flags)
        );
    }
    ptr
}

fn read_tls_block(slot: usize) -> usize {
    if slot >= 128 {
        return 0;
    }
    let tls_array = read_tls_array();
    if tls_array < 0x10000 {
        return 0;
    }
    let Some(block) = safe_read::<usize>(tls_array + slot * size_of::<usize>()) else {
        return 0;
    };
    if block >= 0x10000 { block } else { 0 }
}

fn has_readable_script_frame_stack(ctx: usize) -> bool {
    const FRAME_STRIDE: usize = 0x38;
    const MAX_SPAN: usize = 64 * 0x1000;
    let Some(frame_base) = safe_read::<usize>(ctx.wrapping_add(0x40)) else {
        return false;
    };
    let Some(cur_frame) = safe_read::<usize>(ctx.wrapping_add(0x48)) else {
        return false;
    };
    if frame_base < 0x10000 || cur_frame < frame_base {
        return false;
    }
    let span = cur_frame - frame_base;
    (frame_base % size_of::<usize>()) == 0
        && span <= MAX_SPAN
        && (span % FRAME_STRIDE) == 0
        && is_readable_range(frame_base, span + FRAME_STRIDE)
}

fn program_via_tls_slot(slot: usize, base: usize, img_size: usize) -> usize {
    let block = read_tls_block(slot);
    if block == 0 {
        return 0;
    }
    let Some(ctx) = safe_read::<usize>(block.wrapping_add(0x1478)) else {
        return 0;
    };
    if ctx < 0x10000 || !is_readable_range(ctx, 0x50) {
        return 0;
    }
    let Some(vtbl) = safe_read::<usize>(ctx) else {
        return 0;
    };
    if vtbl < base || vtbl >= base.saturating_add(img_size) {
        return 0;
    }
    let Some(get_program) = safe_read::<usize>(vtbl.wrapping_add(0x20)) else {
        return 0;
    };
    if !is_exec_in_image(get_program, base, img_size) {
        return 0;
    }
    if !has_readable_script_frame_stack(ctx) {
        return 0;
    }
    let fn_get: GetProgramFn = unsafe { std::mem::transmute(get_program) };
    let prog = unsafe { fn_get(ctx) };
    if prog >= 0x10000 { prog } else { 0 }
}

fn current_script_program(base: usize, img_size: usize) -> (usize, usize) {
    let hint = safe_read::<u32>(base + RVA_TLS_INDEX)
        .filter(|&i| (i as usize) < 128)
        .map(|i| i as usize);
    if let Some(slot) = hint {
        let p = program_via_tls_slot(slot, base, img_size);
        if p != 0 {
            return (p, slot);
        }
    }
    for slot in 0..128usize {
        if Some(slot) == hint {
            continue;
        }
        let p = program_via_tls_slot(slot, base, img_size);
        if p != 0 {
            return (p, slot);
        }
    }
    (0, 0)
}

#[repr(C)]
#[derive(Clone, Copy)]
struct TypeRangeEntry {
    mod_ptr: usize,
    reserved: u64,
    base_token: u32,
    end_token: u32,
}

const RECORD_STRIDE: usize = 136;
const RECORD_HASH_OFF: usize = 0x10;

/// The type hash a program's table has at `token`, if the token falls in one of its ranges.
fn token_type_hash(table: usize, range_count: u32, token: u32) -> Option<u64> {
    (0..range_count as usize)
        .filter_map(|i| safe_read::<TypeRangeEntry>(table + i * size_of::<TypeRangeEntry>()))
        .find(|e| e.mod_ptr >= 0x10000 && (e.base_token..e.end_token).contains(&token))
        .and_then(|e| {
            let records = safe_read::<usize>(e.mod_ptr.wrapping_add(0x30)).filter(|&r| r >= 0x10000)?;
            safe_read::<u64>(records + (token - e.base_token) as usize * RECORD_STRIDE + RECORD_HASH_OFF)
        })
}

fn find_object_task_token(st: &mut SpawnerState, base: usize, img_size: usize) -> (u32, usize) {
    let (program, slot) = current_script_program(base, img_size);
    if program == 0 {
        return (0, 0);
    }
    st.cached_tls_slot = Some(slot);
    let Some(range_count) = safe_read::<u32>(program.wrapping_add(0x144)) else {
        return (0, slot);
    };
    let Some(table) = safe_read::<usize>(program.wrapping_add(0x148)) else {
        return (0, slot);
    };
    if range_count == 0 || range_count > 64 || !is_readable_range(table, range_count as usize * 24) {
        return (0, slot);
    }

    // A token found before in this program, if its table still has the type there. Only the last
    // program's token used to be kept, so a Reaper took about 90 searches (2026-12-23).
    if let Some(i) = st.tokens.iter().position(|t| t.0 == program) {
        let token = st.tokens[i].1;
        if token_type_hash(table, range_count, token) == Some(K_OBJECT_TASK_TYPE_HASH) {
            return (token, slot);
        }
        st.tokens.swap_remove(i);
    }

    const BATCH: u32 = 64;
    const MAX_BLOCKS: u32 = 8192;
    st.searches += 1;
    let mut blocks = 0u32;

    for i in 0..range_count {
        if blocks >= MAX_BLOCKS {
            break;
        }
        let Some(entry) = safe_read::<TypeRangeEntry>(table + (i as usize) * size_of::<TypeRangeEntry>()) else {
            continue;
        };
        if entry.mod_ptr < 0x10000
            || entry.end_token <= entry.base_token
            || (entry.end_token - entry.base_token) > 200_000
        {
            continue;
        }
        let Some(records) = safe_read::<usize>(entry.mod_ptr.wrapping_add(0x30)) else {
            continue;
        };
        if records < 0x10000 {
            continue;
        }
        let mut first = entry.base_token;
        while first < entry.end_token && blocks < MAX_BLOCKS {
            blocks += 1;
            let n = BATCH.min(entry.end_token - first);
            let block = records + ((first - entry.base_token) as usize) * RECORD_STRIDE;
            // The whole block in one read, which fails safely if it isn't all there.
            let mut bytes = [0u8; BATCH as usize * RECORD_STRIDE];
            if !safe_read_into(block, &mut bytes[..n as usize * RECORD_STRIDE]) {
                break;
            }
            for t in 0..n {
                let at = t as usize * RECORD_STRIDE + RECORD_HASH_OFF;
                let h = u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap_or_default());
                if h == K_OBJECT_TASK_TYPE_HASH {
                    let tok = first + t;
                    st.tokens.push((program, tok));
                    log::info(&format!(
                        "object_spawn: resolved kObjectTaskTypeHash token={tok:#x} via tls_slot={slot} program={program:#x} (search {})",
                        st.searches
                    ));
                    return (tok, slot);
                }
            }
            first += BATCH;
        }
    }
    (0, slot)
}

fn resolve_strong_handle(tls_slot: usize, handle: u32) -> usize {
    if handle == 0 {
        return 0;
    }
    let block = read_tls_block(tls_slot);
    if block == 0 {
        return 0;
    }
    let Some(heap) = safe_read::<usize>(block.wrapping_add(0x1470)) else {
        return 0;
    };
    if heap < 0x10000 {
        return 0;
    }
    let Some(slots) = safe_read::<usize>(heap.wrapping_add(0x1610)) else {
        return 0;
    };
    let Some(count) = safe_read::<u32>(heap.wrapping_add(0x1618)) else {
        return 0;
    };
    let Some(stride) = safe_read::<u32>(heap.wrapping_add(0x161C)) else {
        return 0;
    };
    let idx = ((handle >> 4) & 0x00FF_FFFF) as usize;
    if slots < 0x10000 || idx >= count as usize || count > 65536 || stride < 8 || stride > 4096 {
        return 0;
    }
    let Some(tagged) = safe_read::<u64>(slots.wrapping_add(idx * stride as usize)) else {
        return 0;
    };
    if (tagged >> 56) == 0 {
        return 0;
    }
    (tagged & 0x00FF_FFFF_FFFF_FFFF) as usize
}

fn poll_holder(holder: &mut TaskHolder, base: usize, img_size: usize) -> PollResult {
    if !holder.active || holder.words[0] == 0 {
        return PollResult::Failed { status: 0, err: 0 };
    }
    let unpin_addr = base + RVA_UNPIN_TASK;
    if !is_exec_in_image(unpin_addr, base, img_size) {
        return PollResult::Failed { status: 0, err: 0 };
    }
    let at = resolve_strong_handle(holder.tls_slot, holder.words[0]);
    if let Some(q) = safe_read::<[u64; 8]>(at) {
        let status = ((q[2] >> 16) & 0xFF) as u32;
        if status >= 5 {
            let err = q[4];
            let spawned: Entity = [q[5], q[6]];
            let unpin: PinTaskFn = unsafe { std::mem::transmute(unpin_addr) };
            unsafe { unpin(holder.words.as_mut_ptr(), std::ptr::null_mut()) };
            *holder = TaskHolder::default();
            if status == 5 && err == 0 && handle_valid(spawned) {
                return PollResult::Ready(spawned);
            }
            return PollResult::Failed { status, err };
        }
    }
    holder.frames_polled = holder.frames_polled.saturating_add(1);
    if holder.frames_polled >= 450 {
        // Never unpin a still-running task (releasing in-flight corrupts the script heap);
        // mark abandoned so collect_abandoned frees it whenever it eventually completes.
        holder.abandoned = true;
        return PollResult::Failed { status: 0xFF, err: 0 };
    }
    PollResult::Pending
}

/// Submits `OBJECT::CREATE_OBJECT_NO_OFFSET` and returns the pinned task index to poll for the
/// exact created 128-bit `Entity` handle.
pub fn submit_create_object(host: HostPtr, model: u64, pos: [f32; 3], dynamic: bool) -> Option<usize> {
    if model == 0
        || !pos[0].is_finite()
        || !pos[1].is_finite()
        || !pos[2].is_finite()
        || pos[0].abs() >= SPAWN_COORD_LIMIT_XY
        || pos[1].abs() >= SPAWN_COORD_LIMIT_XY
        || pos[2].abs() >= SPAWN_COORD_LIMIT_Z
    {
        return None;
    }

    let base = maptypes::game_base();
    if base == 0 {
        return None;
    }
    let img_size = SCARLETT_IMAGE_SIZE as usize;
    let pin_addr = base + RVA_PIN_TASK;
    if !is_exec_in_image(pin_addr, base, img_size) {
        log::warn("object_spawn: pin_task RVA not executable");
        return None;
    }

    let Ok(mut guard) = STATE.lock() else { return None };
    let st = guard.get_or_insert_with(SpawnerState::new);

    let free_idx = st.holders.iter().position(|h| !h.active && h.words[0] == 0)?;
    let (token, slot) = find_object_task_token(st, base, img_size);
    if token == 0 {
        if !st.logged_no_token {
            st.logged_no_token = true;
            log::warn("object_spawn: kObjectTaskTypeHash token not found on current script thread yet");
        }
        return None;
    }

    natives::request_model(host, model);

    let mut c = ViseNativeCtxV1::new();
    c.push_u64(model);
    c.push_vec3(pos);
    c.push_u64(0); // bRegisterAsNetworkObject = false
    c.push_u64(1); // bScriptHostObject = true
    c.push_u64(0); // mandatory unread padding cell
    c.push_u64(if dynamic { 1 } else { 0 }); // bDynamic
    c.push_u64(0); // bForceToBeObject = false
    c.push_u64(0); // flags = 0
    c.push_u64(0); // owner/callback = 0
    c.push_u64(token as u64); // kObjectTaskTypeHash token

    if !host.call_native(NATIVE_CREATE_OBJECT_NO_OFFSET, &mut c) {
        return None;
    }
    let task = if c.return_count > 0 { c.returns[0] as usize } else { 0 };
    if task < 0x10000 || !is_readable_range(task, 0x40) {
        return None;
    }

    let pin: PinTaskFn = unsafe { std::mem::transmute(pin_addr) };
    let holder = &mut st.holders[free_idx];
    *holder = TaskHolder::default();
    unsafe { pin(holder.words.as_mut_ptr(), task as *mut c_void) };
    if holder.words[0] == 0 {
        *holder = TaskHolder::default();
        return None;
    }
    holder.tls_slot = slot;
    holder.active = true;
    holder.abandoned = false;
    holder.frames_polled = 0;
    Some(free_idx)
}

/// Polls a previously submitted async object-spawn task; returns `PollResult::Ready(entity)`
/// once the game completes the task and unpins its holder cleanly.
pub fn poll_create_object(task_idx: usize) -> PollResult {
    let base = maptypes::game_base();
    if base == 0 || task_idx >= HOLDER_COUNT {
        return PollResult::Failed { status: 0, err: 0 };
    }
    let Ok(mut guard) = STATE.lock() else {
        return PollResult::Pending;
    };
    let Some(st) = guard.as_mut() else {
        return PollResult::Failed { status: 0, err: 0 };
    };
    poll_holder(&mut st.holders[task_idx], base, SCARLETT_IMAGE_SIZE as usize)
}

/// Marks an in-flight task abandoned (e.g. on despawn) so its late entity is deleted cleanly
/// as soon as it finishes, without unpinning while still running.
pub fn abandon_task(task_idx: usize) {
    if task_idx >= HOLDER_COUNT {
        return;
    }
    if let Ok(mut guard) = STATE.lock() {
        if let Some(st) = guard.as_mut() {
            if st.holders[task_idx].active {
                st.holders[task_idx].abandoned = true;
            }
        }
    }
}

/// Polls all abandoned tasks, unpinning completed ones and deleting any stray spawned objects.
pub fn collect_abandoned(host: HostPtr) {
    let base = maptypes::game_base();
    if base == 0 {
        return;
    }
    let img_size = SCARLETT_IMAGE_SIZE as usize;
    let mut to_delete: Vec<Entity> = Vec::new();
    if let Ok(mut guard) = STATE.lock() {
        if let Some(st) = guard.as_mut() {
            for h in st.holders.iter_mut() {
                if h.active && h.abandoned {
                    if let PollResult::Ready(ent) = poll_holder(h, base, img_size) {
                        to_delete.push(ent);
                    }
                }
            }
        }
    }
    for ent in to_delete {
        if natives::does_entity_exist(host, ent) {
            natives::delete_object(host, ent);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readable_range_checks_every_page() {
        unsafe extern "system" {
            fn VirtualAlloc(addr: *mut c_void, size: usize, kind: u32, protect: u32) -> *mut c_void;
        }
        // Four pages reserved, the first two committed
        let p = unsafe { VirtualAlloc(std::ptr::null_mut(), 0x4000, 0x2000, 0x04) } as usize;
        assert!(p != 0 && unsafe { VirtualAlloc(p as *mut c_void, 0x2000, 0x1000, 0x04) } as usize == p);
        assert!(is_readable_range(p, 1));
        assert!(is_readable_range(p + 0xFF0, 0x20));
        assert!(is_readable_range(p, 0x2000));
        assert!(!is_readable_range(p, 0x2001));
        assert!(!is_readable_range(p + 0x1FFF, 2));
        assert!(!is_readable_range(p + 0x2000, 1));
        assert!(!is_readable_range(p, 0) && !is_readable_range(0x10, 4) && !is_readable_range(usize::MAX - 1, 8));
    }
}

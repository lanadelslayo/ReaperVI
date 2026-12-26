//! Self-contained RAGE9 add-on streamer & MapTypesStore loader for GTA VI 1.0.2.1.
//!
//! Why ReaperVI registers its own `.zdr`/`.ztyp` add-ons from `plugins/ReaperVI_assets/`:
//! 1. On Xbox Series X (`game_scarlett_master.exe`), `rage::fiDevice::GetDevice` (`0x00968490`)
//!    hardcodes `_strnicmp(path, "g:", 2)` to route `g:` paths to `fiDeviceDirectStorage`
//!    (the Xbox game root) instead of `fiDeviceLocal`. When GTA VI is installed on Windows drive
//!    `G:\`, loose paths like `G:\Games\GTA VI\...\mods\stream\addon\*.ztyp` fail
//!    `GetResourceInfo` (`is_res = 0`). Using an extended Win32 path (`\\?\G:\...`) or a
//!    CWD-relative path (`plugins\ReaperVI_assets\...`) bypasses `_strnicmp("g:", 2)` and routes
//!    cleanly through `fiDeviceLocal` -> Win32 `CreateFileW`.
//! 2. VISE 0.7.1's `vise-vfs.asi` (and its `0x061D0ED0` vtable check vs live derived `0x061CEEA0`)
//!    does not submit the permanent `MapTypesStore` request for standalone add-on `.ztyp` files.
//!
//! Zero base-game files are overridden.

use std::ffi::{CString, c_void};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use crate::log;

pub const SCARLETT_IMAGE_SIZE: u32 = 0x0B06_D000;
const SCARLETT_TIMESTAMP: u32 = 0x6AF7_83D4;

const MEM_COMMIT: u32 = 0x1000;
const PAGE_NOACCESS: u32 = 0x01;
const PAGE_GUARD: u32 = 0x100;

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
    fn VirtualQuery(
        lp_address: *const c_void,
        lp_buffer: *mut MemoryBasicInformation,
        dw_length: usize,
    ) -> usize;
}

const RVA_RAW_STREAMER_INSTANCE_PTR: usize = 0x07BC_7FC0;
const RVA_RAW_STREAMER_VTABLE: usize = 0x0631_CDD0;
const RVA_REGISTER_STREAMING_FILE: usize = 0x0258_E220;
const RVA_GET_STREAMING_MODULE: usize = 0x055A_EC90;
const RVA_IS_LOADED: usize = 0x04E5_1F40;
const RVA_MAP_TYPES_STORE: usize = 0x07C2_1AC8;
const RVA_MAP_TYPES_VTABLE_BASE: usize = 0x061D_0ED0;
const RVA_MAP_TYPES_VTABLE_DERIVED: usize = 0x061C_EEA0;
const RVA_STREAMING_MANAGER_PTR: usize = 0x0764_B240;
const RVA_GET_MODULE_SLOT: usize = 0x04DA_24A0;
const RVA_REQUEST_PERMANENT_MAP_TYPES: usize = 0x01A2_4810;
const RVA_REQUEST_OBJECT: usize = 0x0013_6980;
const RVA_HAS_PENDING_ARCHETYPES: usize = 0x077A_CCD0;

const RAW_VT_OFF_GET_ENTRY_INDEX: usize = 0x2A8;
const RAW_VT_OFF_GET_FILE_TYPE_ID: usize = 0x2C0;
const RAW_VT_OFF_IS_RESOURCE: usize = 0x308;
const RAW_VT_OFF_GET_RESOURCE_INFO: usize = 0x318;

const MAP_TYPES_FILE_TYPE_ID: u32 = 74;
const MOD_OFF_BASE_INDEX: usize = 0x08;
const MOD_OFF_POOL_ID: usize = 0x0C;

const INVALID_RAW_ENTRY_INDEX: u16 = 0xFFFF;
const INVALID_LOCAL_SLOT: u32 = 0x003F_FFFF;
const GAME_INVALID_STR_INDEX: u32 = 0x0FFF_FFFF;

#[repr(C)]
struct MapTypesRequestLookup {
    table: usize,
    capacity: u32,
    slot: u32,
    inserted: u8,
    _pad: [u8; 7],
}

type RawGetEntryIndexFn = unsafe extern "C" fn(self_ptr: *mut u8, filename: *const i8) -> u16;
type RawGetFileTypeIdFn = unsafe extern "C" fn(self_ptr: *mut u8, handle: u32) -> u32;
type RawIsResourceFn = unsafe extern "C" fn(self_ptr: *mut u8, handle: u32) -> u8;
type RawGetResourceInfoFn = unsafe extern "C" fn(self_ptr: *mut u8, out_info: *mut u32, handle: u32) -> *mut u8;
type RegisterStreamingFileFn = unsafe extern "C" fn(out_str_index: *mut u32, handle: u32) -> *mut u32;
type GetStreamingModuleFn = unsafe extern "C" fn(type_id: u32) -> *mut u8;
type IsLoadedFn = unsafe extern "C" fn(str_index: u32) -> u8;
type GetModuleSlotFn = unsafe extern "C" fn(mod_ptr: *mut u8, store_index: u32) -> *mut u8;
type RequestPermanentMapTypesFn = unsafe extern "C" fn(
    lookup: *mut MapTypesRequestLookup,
    store_index: *const u32,
    stream_index: *const u32,
    request_flags: *const u16,
);
type RequestObjectFn = unsafe extern "C" fn(mgr: *mut u8, str_index: u32, flags: u32, zero: u32, arg5: u16);

struct TrackedState {
    base: usize,
    mod_ptr: usize,
    base_index: u32,
    pool_id: u32,
    requested_str_indices: Vec<(&'static str, u32)>,
    elapsed: f32,
    stage: u32,
}

/// The registration under way: every `.zdr` first, then every `.ztyp`, a few a frame.
struct Pending {
    base: usize,
    raw_ptr: usize,
    mod_ptr: usize,
    base_index: u32,
    pool_id: u32,
    prefix: String,
    models: Vec<&'static str>,
    /// Next file: `0..n` are the drawables, `n..2n` the archetypes.
    next: usize,
    zdr_ok: u32,
    tracked: Vec<(&'static str, u32)>,
    frames: u32,
    worst: Duration,
}

/// Game-thread time a frame may spend registering files. All 426 at once froze the game for
/// 290-390 ms on the first spawn of a session (2026-12-23).
const PUMP_BUDGET: Duration = Duration::from_millis(3);

static PENDING: Mutex<Option<Pending>> = Mutex::new(None);
static REQUESTED_ONCE: AtomicBool = AtomicBool::new(false);
static CACHED_GAME_BASE: AtomicUsize = AtomicUsize::new(0);
static PLUGIN_DIR: Mutex<Option<PathBuf>> = Mutex::new(None);
static TRACKED: Mutex<Option<TrackedState>> = Mutex::new(None);

pub fn set_plugin_dir(dir: &Path) {
    if let Ok(mut g) = PLUGIN_DIR.lock() {
        *g = Some(dir.to_path_buf());
    }
}

unsafe fn match_scarlett_image_at(base: usize, region_size: usize) -> bool {
    if region_size < 0x1000 {
        return false;
    }
    let dos_magic = unsafe { *(base as *const u16) };
    if dos_magic != 0x5A4D {
        return false;
    }
    let lfanew = unsafe { *((base + 0x3C) as *const i32) };
    if lfanew <= 0 || lfanew > 0x4000 || (lfanew as usize) + 0x60 > region_size {
        return false;
    }
    let nt = base + lfanew as usize;
    let sig = unsafe { *(nt as *const u32) };
    let ts = unsafe { *((nt + 0x08) as *const u32) };
    let opt_magic = unsafe { *((nt + 0x18) as *const u16) };
    let img_size = unsafe { *((nt + 0x50) as *const u32) };
    sig == 0x0000_4550 && opt_magic == 0x020B && img_size == SCARLETT_IMAGE_SIZE && ts == SCARLETT_TIMESTAMP
}

pub fn game_base() -> usize {
    let cached = CACHED_GAME_BASE.load(Ordering::Acquire);
    if cached != 0 {
        return cached;
    }
    let mut cursor: usize = 0x10000;
    const MAX_USER_ADDR: usize = 0x0000_7FFF_FFFF_0000;
    let mbi_sz = std::mem::size_of::<MemoryBasicInformation>();
    while cursor < MAX_USER_ADDR {
        let mut mbi: MemoryBasicInformation = unsafe { std::mem::zeroed() };
        let ret = unsafe { VirtualQuery(cursor as *const c_void, &mut mbi, mbi_sz) };
        if ret == 0 {
            break;
        }
        let region_base = mbi.base_address as usize;
        let next = region_base.saturating_add(mbi.region_size);
        if next <= cursor {
            break;
        }
        if mbi.state == MEM_COMMIT
            && (mbi.allocation_base as usize) == region_base
            && (mbi.protect & (PAGE_GUARD | PAGE_NOACCESS)) == 0
        {
            if unsafe { match_scarlett_image_at(region_base, mbi.region_size) } {
                CACHED_GAME_BASE.store(region_base, Ordering::Release);
                log::info(&format!("maptypes: matched GTA VI 1.0.2.1 image at {region_base:#x}"));
                return region_base;
            }
        }
        cursor = next;
    }
    0
}

/// What is left of `path` below the folder `root`. Either may have any letters in it, so nothing is cut inside one.
fn below<'a>(path: &'a str, root: &str) -> Option<&'a str> {
    let start = path.get(..root.len())?;
    if start.eq_ignore_ascii_case(root) { path[root.len()..].strip_prefix('\\') } else { None }
}

/// Builds candidate directory prefixes that bypass `rage::fiDevice::GetDevice`'s hardcoded
/// `_strnicmp(path, "g:", 2)` Xbox DirectStorage check so `fiDeviceLocal` opens files on `G:\`.
fn build_dir_candidates(assets_dir: &Path) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let abs_str = assets_dir.to_string_lossy().replace('/', "\\");
    let trimmed = abs_str.trim_end_matches('\\');

    // 1. CWD-relative path (no drive letter -> guaranteed fiDeviceLocal, clean for VODKA CreateFileW)
    if let Ok(cwd) = std::env::current_dir() {
        let cwd_s = cwd.to_string_lossy().replace('/', "\\");
        let cwd_t = cwd_s.trim_end_matches('\\');
        if let Some(rel) = below(trimmed, cwd_t) {
            out.push(("cwd-rel", rel.to_string()));
        }
        log::info(&format!("maptypes: process cwd='{}', assets='{}'", cwd_t, trimmed));
    }

    // 2. Win32 extended-length path \\?\G:\... (starts with \\?\, bypasses "g:", native CreateFileW)
    if !trimmed.starts_with(r"\\?\") {
        out.push(("win32-ext", format!(r"\\?\{trimmed}")));
    }

    // 3. Win32 device path \\.\G:\...
    if !trimmed.starts_with(r"\\.\") {
        out.push(("win32-dev", format!(r"\\.\{trimmed}")));
    }

    // 4. Plain path (works directly on non-G/T/R drives like C:\, D:\, E:\, F:\)
    if !(trimmed.len() >= 2
        && trimmed.as_bytes()[1] == b':'
        && matches!(trimmed.as_bytes()[0].to_ascii_lowercase(), b'g' | b't' | b'r'))
    {
        out.insert(0, ("direct", trimmed.to_string()));
    }

    out
}

unsafe fn log_slot_state(
    tag: &str,
    base: usize,
    mod_ptr: *mut u8,
    base_index: u32,
    pool_id: u32,
    str_index: u32,
) {
    let is_loaded_fn: IsLoadedFn = unsafe { std::mem::transmute(base + RVA_IS_LOADED) };
    let get_slot: GetModuleSlotFn = unsafe { std::mem::transmute(base + RVA_GET_MODULE_SLOT) };
    let loaded = unsafe { is_loaded_fn(str_index) } != 0;
    let local_idx = str_index.saturating_sub(base_index);
    let store_index = ((pool_id & 0x3F) << 22) | (local_idx & INVALID_LOCAL_SLOT);
    let slot = unsafe { get_slot(mod_ptr, store_index) };
    let pending = unsafe { *((base + RVA_HAS_PENDING_ARCHETYPES) as *const u8) };
    if slot.is_null() {
        log::info(&format!(
            "maptypes: [{tag}] strIdx={str_index} local={local_idx} loaded={loaded} slot=NULL pending_arch={pending}"
        ));
    } else {
        let obj_ptr = unsafe { *(slot as *const usize) };
        let ref_cnt = unsafe { *((slot.add(0x08)) as *const u32) };
        let flags = unsafe { *((slot.add(0x0C)) as *const u32) };
        let w10 = unsafe { *((slot.add(0x10)) as *const u64) };
        log::info(&format!(
            "maptypes: [{tag}] strIdx={str_index} local={local_idx} loaded={loaded} obj={obj_ptr:#x} ref={ref_cnt} flags={flags:#x} w10={w10:#x} pending_arch={pending}"
        ));
    }
}

/// Starts registering every add-on `.zdr` drawable and `.ztyp` archetype in
/// `plugins/ReaperVI_assets/` (through a path form that isn't `g:`). `pump` does the work.
pub fn request_reaper_addons_once() {
    if REQUESTED_ONCE.swap(true, Ordering::AcqRel) {
        return;
    }

    let base = game_base();
    if base == 0 {
        log::warn("maptypes: game_scarlett_master.exe not found");
        return;
    }

    let Some(plugin_dir) = PLUGIN_DIR.lock().ok().and_then(|g| g.clone()) else {
        log::warn("maptypes: plugin_dir not set");
        return;
    };
    let assets_dir = plugin_dir.join("ReaperVI_assets");
    if !assets_dir.is_dir() {
        log::warn(&format!("maptypes: assets dir missing: {}", assets_dir.display()));
        return;
    }

    unsafe {
        let mgr = *(base.wrapping_add(RVA_STREAMING_MANAGER_PTR) as *const usize);
        if mgr == 0 {
            log::warn("maptypes: StreamingManager not initialized yet");
            REQUESTED_ONCE.store(false, Ordering::Release);
            return;
        }

        let raw_ptr = *(base.wrapping_add(RVA_RAW_STREAMER_INSTANCE_PTR) as *const *mut u8);
        if raw_ptr.is_null() {
            log::warn("maptypes: RawStreamer::sm_Instance null");
            REQUESTED_ONCE.store(false, Ordering::Release);
            return;
        }
        let rvt = *(raw_ptr as *const usize);
        if rvt != base + RVA_RAW_STREAMER_VTABLE {
            log::warn(&format!("maptypes: RawStreamer vtable mismatch ({:#x})", rvt.wrapping_sub(base)));
            return;
        }

        let fn_get_idx: RawGetEntryIndexFn = std::mem::transmute(*((rvt + RAW_VT_OFF_GET_ENTRY_INDEX) as *const usize));
        let fn_get_tid: RawGetFileTypeIdFn = std::mem::transmute(*((rvt + RAW_VT_OFF_GET_FILE_TYPE_ID) as *const usize));
        let fn_is_res: RawIsResourceFn = std::mem::transmute(*((rvt + RAW_VT_OFF_IS_RESOURCE) as *const usize));
        let fn_res_info: RawGetResourceInfoFn = std::mem::transmute(*((rvt + RAW_VT_OFF_GET_RESOURCE_INFO) as *const usize));
        let get_module: GetStreamingModuleFn = std::mem::transmute(base + RVA_GET_STREAMING_MODULE);

        let mod_ptr = get_module(MAP_TYPES_FILE_TYPE_ID);
        if mod_ptr.is_null() {
            log::warn("maptypes: MapTypesStore module null");
            REQUESTED_ONCE.store(false, Ordering::Release);
            return;
        }
        let mod_addr = mod_ptr as usize;
        let vtable = *(mod_addr as *const usize);
        let vt_rva = vtable.wrapping_sub(base);
        if mod_addr != base + RVA_MAP_TYPES_STORE
            || (vt_rva != RVA_MAP_TYPES_VTABLE_DERIVED && vt_rva != RVA_MAP_TYPES_VTABLE_BASE)
        {
            log::warn(&format!("maptypes: MapTypesStore mismatch (mod={mod_addr:#x} vt_rva={vt_rva:#x})"));
            return;
        }
        let base_index = *((mod_addr + MOD_OFF_BASE_INDEX) as *const u32);
        let pool_id = *((mod_addr + MOD_OFF_POOL_ID) as *const u32);

        // Probe candidate path forms on reaper_sov_hull.ztyp until RawStreamer reads RSC8 (is_res=1)
        let candidates = build_dir_candidates(&assets_dir);
        let mut winning_prefix: Option<(&'static str, String)> = None;
        for (label, prefix) in &candidates {
            let probe = format!("{prefix}\\reaper_sov_hull.ztyp");
            let Ok(cpath) = CString::new(probe.as_bytes()) else { continue };
            let raw_idx = fn_get_idx(raw_ptr, cpath.as_ptr());
            if raw_idx == INVALID_RAW_ENTRY_INDEX {
                log::warn(&format!("maptypes: probe [{label}] '{probe}' -> rawIdx=0xFFFF"));
                continue;
            }
            let is_res = fn_is_res(raw_ptr, raw_idx as u32);
            let tid = fn_get_tid(raw_ptr, raw_idx as u32);
            let mut info = [0u32; 2];
            let _ = fn_res_info(raw_ptr, info.as_mut_ptr(), raw_idx as u32);
            log::info(&format!(
                "maptypes: probe [{label}] '{probe}' -> rawIdx={raw_idx} tid={tid} is_res={is_res} info=[{:#x},{:#x}]",
                info[0], info[1]
            ));
            if is_res != 0 && (info[0] & 0x7FFF_FFF0) != 0 {
                winning_prefix = Some((*label, prefix.clone()));
                break;
            }
        }

        let Some((win_label, win_prefix)) = winning_prefix else {
            log::warn("maptypes: no path candidate yielded a valid RSC8 resource in RawStreamer!");
            return;
        };
        log::info(&format!("maptypes: selected path scheme [{win_label}] prefix='{win_prefix}'"));

        if let Ok(mut g) = PENDING.lock() {
            *g = Some(Pending {
                base,
                raw_ptr: raw_ptr as usize,
                mod_ptr: mod_addr,
                base_index,
                pool_id,
                prefix: win_prefix,
                models: crate::model::all_models(),
                next: 0,
                zdr_ok: 0,
                tracked: Vec::new(),
                frames: 0,
                worst: Duration::ZERO,
            });
        }
    }
}

/// Whether files are still waiting to be registered.
pub fn registering() -> bool {
    PENDING.lock().map_or(false, |g| g.is_some())
}

/// Registers files for up to `PUMP_BUDGET`. Called every tick; does nothing unless a registration
/// is under way.
pub fn pump() {
    let Ok(mut guard) = PENDING.lock() else { return };
    let Some(p) = guard.as_mut() else { return };
    let _span = crate::perf::span("register");
    let t0 = Instant::now();
    let n = p.models.len();
    while p.next < 2 * n && t0.elapsed() < PUMP_BUDGET {
        let (name, archetype) = (p.models[p.next % n], p.next >= n);
        unsafe { p.register(name, archetype) };
        p.next += 1;
    }
    p.frames += 1;
    p.worst = p.worst.max(t0.elapsed());
    if p.next < 2 * n {
        return;
    }
    log::info(&format!(
        "maptypes: registered {}/{n} .zdr and {}/{n} .ztyp over {} frames (longest {:.1} ms)",
        p.zdr_ok, p.tracked.len(), p.frames, p.worst.as_secs_f64() * 1000.0
    ));
    if let Ok(mut g) = TRACKED.lock() {
        *g = Some(TrackedState {
            base: p.base,
            mod_ptr: p.mod_ptr,
            base_index: p.base_index,
            pool_id: p.pool_id,
            requested_str_indices: std::mem::take(&mut p.tracked),
            elapsed: 0.0,
            stage: 0,
        });
    }
    *guard = None;
}

impl Pending {
    /// Registers one file with the streamer; an archetype is also requested for good.
    unsafe fn register(&mut self, name: &'static str, archetype: bool) {
        unsafe {
            let raw_ptr = self.raw_ptr as *mut u8;
            let rvt = *(raw_ptr as *const usize);
            let fn_get_idx: RawGetEntryIndexFn = std::mem::transmute(*((rvt + RAW_VT_OFF_GET_ENTRY_INDEX) as *const usize));
            let fn_reg_file: RegisterStreamingFileFn = std::mem::transmute(self.base + RVA_REGISTER_STREAMING_FILE);
            let ext = if archetype { "ztyp" } else { "zdr" };
            let Ok(cpath) = CString::new(format!("{}\\{name}.{ext}", self.prefix)) else { return };
            let raw_idx = fn_get_idx(raw_ptr, cpath.as_ptr());
            if raw_idx == INVALID_RAW_ENTRY_INDEX {
                log::warn(&format!("maptypes: GetEntryIndex failed for {name}.{ext}"));
                return;
            }
            let mut str_idx = u32::MAX;
            let _ = fn_reg_file(&mut str_idx, raw_idx as u32);
            if str_idx >= GAME_INVALID_STR_INDEX || (archetype && str_idx < self.base_index) {
                log::warn(&format!("maptypes: RegisterStreamingFile failed for {name}.{ext} (rawIdx={raw_idx} strIdx={str_idx:#x})"));
                return;
            }
            if !archetype {
                self.zdr_ok += 1;
                return;
            }

            let get_slot: GetModuleSlotFn = std::mem::transmute(self.base + RVA_GET_MODULE_SLOT);
            let request_perm: RequestPermanentMapTypesFn = std::mem::transmute(self.base + RVA_REQUEST_PERMANENT_MAP_TYPES);
            let store_index = ((self.pool_id & 0x3F) << 22) | (str_idx - self.base_index);
            let slot = get_slot(self.mod_ptr as *mut u8, store_index);
            if slot.is_null() {
                log::warn(&format!("maptypes: null MapTypesStore slot for {name} (storeIdx={store_index:#x})"));
                return;
            }
            *slot.add(0x0C) |= 1;
            let request_flags: u16 = 2;
            let mut lookup = MapTypesRequestLookup { table: 0, capacity: 0, slot: 0, inserted: 0xFF, _pad: [0; 7] };
            request_perm(&mut lookup, &store_index, &str_idx, &request_flags);
            if lookup.inserted <= 1 {
                self.tracked.push((name, str_idx));
            } else {
                log::warn(&format!("maptypes: request_perm failed for {name}.ztyp (strIdx={str_idx} inserted={})", lookup.inserted));
            }
        }
    }
}

/// Polled while waiting for `IS_MODEL_VALID` to become true: logs live streaming state of
/// `reaper_sov_hull.ztyp` and retries with priority `RequestObject` flags (`0x07`) if still unloaded.
pub fn poll_pending_addons(dt: f32) {
    let Ok(mut guard) = TRACKED.lock() else { return };
    let Some(st) = guard.as_mut() else { return };
    st.elapsed += dt;

    let Some(&(_, hull_str)) = st.requested_str_indices.iter().find(|&&(n, _)| n == "reaper_sov_hull") else {
        return;
    };

    unsafe {
        if st.stage == 0 && st.elapsed >= 1.5 {
            st.stage = 1;
            log_slot_state("hull +1.5s", st.base, st.mod_ptr as *mut u8, st.base_index, st.pool_id, hull_str);
            let is_loaded_fn: IsLoadedFn = std::mem::transmute(st.base + RVA_IS_LOADED);
            if is_loaded_fn(hull_str) == 0 {
                let mgr = *(st.base.wrapping_add(RVA_STREAMING_MANAGER_PTR) as *const *mut u8);
                if !mgr.is_null() {
                    let req_obj: RequestObjectFn = std::mem::transmute(st.base + RVA_REQUEST_OBJECT);
                    for &(_, si) in &st.requested_str_indices {
                        req_obj(mgr, si, 0x07, 0, 1);
                    }
                    log::info("maptypes: hull still unloaded at +1.5s; submitted priority RequestObject(flags=0x07)");
                }
            }
        } else if st.stage == 1 && st.elapsed >= 4.0 {
            st.stage = 2;
            log_slot_state("hull +4.0s", st.base, st.mod_ptr as *mut u8, st.base_index, st.pool_id, hull_str);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::below;

    #[test]
    fn folders_with_other_letters() {
        assert_eq!(below(r"D:\Spiele\Müller\plugins\ReaperVI_assets", r"d:\spiele\Müller"), Some(r"plugins\ReaperVI_assets"));
        assert_eq!(below(r"C:\Launcher\plugins", r"C:\Launch"), None);
        assert_eq!(below(r"C:\Launcher", r"C:\Launcher"), None);
        // the other folder's length ends inside the ü (this stopped the game)
        assert_eq!(r"C:\Mü".len(), 6);
        assert_eq!(below(r"C:\Müller\plugins", r"C:\ab"), None);
    }
}

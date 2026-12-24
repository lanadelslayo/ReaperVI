//! Room for the Reapers in the game's fixed lists ("pools").
//!
//! GTA VI 1.0.2.1 keeps its objects' bookkeeping in pools whose sizes come from its configuration,
//! and stops itself (`int3`) when most of them run out. Every part of a Reaper takes a slot in
//! four that do:
//!
//! - `CScriptEntityExtension`, 400 slots: which script owns an entity. Three Reapers need 393, so
//!   with the game's own 17 or so it ran out (+0xCB5A5B, both crashes on 2026-12-23).
//! - The pool named 0x3EEA2DA9, 500 slots, filled in step with it (+0xCB62C0). It would be next.
//! - The pool named 0x89F23F04, 2,000 slots, of which the game uses 500 to 1,250 depending on the
//!   place (+0x35C9EB0). Five or six Reapers would fill it.
//! - `fwScriptGuid`, 1,850 slots, with room for about eleven. Other code reads its size, so it stays
//!   as it is, but a Reaper doesn't come when it's short.
//!
//! A fifth list, 0x8CB13B20 with 2,478 slots, holds everything scripts have asked for: models, blips,
//! script fires. When it's full the game's own script loader writes through a null pointer
//! (+0x4481732, the crash on 2026-12-24). The beams used to light script fires and never gave one back;
//! now they light none. The list is only watched: the log says when it fills up.
//!
//! The other pools the parts go into are far bigger, or the game asks how much is left first and
//! goes without (0x80D4DB9A, 256 slots, is full with three Reapers out and nothing comes of it).
//!
//! `raise_limits` makes the first three bigger while the game is still starting. Each one's builder asks the
//! configuration for its size in one place; there the five-byte call becomes `mov eax, slots`, also
//! five bytes, written in one go so no thread can meet half an instruction. The game's bytes go
//! back as soon as the pools exist. `free_slots` then says whether another Reaper fits, whatever
//! the sizes turned out to be.

use std::arch::x86_64::cmpxchg16b;
use std::ffi::c_void;
use std::sync::atomic::{AtomicU8, Ordering};

use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
use windows_sys::Win32::System::Memory::{PAGE_EXECUTE_READWRITE, VirtualProtect};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

use crate::log;
use crate::maptypes;

/// Slots left alone for the game's own scripts when deciding whether a Reaper fits.
const KEEP_FREE: usize = 60;
/// The configuration lookup: `(entries, count, name hash, default) -> size`.
const RVA_LOOKUP: usize = 0x050C_EF40;

struct Pool {
    name: &'static str,
    /// Hash of the pool's name in the configuration.
    hash: u32,
    item_size: u32,
    /// Slots to ask for, 0 to leave it alone: ten Reapers' worth on top of the game's own, 944 KB in
    /// all. Slot numbers have at least 17 bits, so a pool could hold 131,071.
    slots: u32,
    /// Pointer to the pool: `{ items: *T, item_size: u32, capacity: u32, used: i32, .. }`.
    ptr_rva: usize,
    /// The builder's `call RVA_LOOKUP`, straight after its arguments are loaded.
    call_rva: usize,
}

const POOLS: [Pool; 5] = [
    Pool { name: "CScriptEntityExtension", hash: 0xEF71_29CB, item_size: 120, slots: 4000, ptr_rva: 0x07BC_4FD8, call_rva: 0x05B4_9F90 },
    Pool { name: "0x3EEA2DA9", hash: 0x3EEA_2DA9, item_size: 32, slots: 4000, ptr_rva: 0x0744_5E88, call_rva: 0x05B4_9D37 },
    Pool { name: "0x89F23F04", hash: 0x89F2_3F04, item_size: 56, slots: 6000, ptr_rva: 0x08FE_1080, call_rva: 0x05AB_B4C0 },
    Pool { name: "fwScriptGuid", hash: 0x7311_A8D7, item_size: 32, slots: 0, ptr_rva: 0x098F_84A0, call_rva: 0x05C8_FE67 },
    Pool { name: "0x8CB13B20", hash: 0x8CB1_3B20, item_size: 80, slots: 0, ptr_rva: 0x09E2_4D78, call_rva: 0x05B4_9F37 },
];

const IDLE: u8 = 0;
const PATCHED: u8 = 1;
const DONE: u8 = 2;
static STATE: [AtomicU8; POOLS.len()] = [const { AtomicU8::new(IDLE) }; POOLS.len()];
/// Eighths of each pool in use at the fullest so far.
static FULLEST: [AtomicU8; POOLS.len()] = [const { AtomicU8::new(0) }; POOLS.len()];

impl Pool {
    /// The builder's code from loading the name's hash up to and including the call.
    fn signature(&self) -> [u8; 24] {
        let mut s = [0u8; 24];
        s[..2].copy_from_slice(&[0x41, 0xB8]); // mov r8d, hash
        s[2..6].copy_from_slice(&self.hash.to_le_bytes());
        s[6..12].copy_from_slice(&[0x41, 0xB9, 1, 0, 0, 0]); // mov r9d, 1
        s[12..19].copy_from_slice(&[0x48, 0x8B, 0x48, 0x08, 0x8B, 0x50, 0x10]); // mov rcx, [rax+8]; mov edx, [rax+10h]
        s[19..].copy_from_slice(&self.call());
        s
    }

    fn call(&self) -> [u8; 5] {
        let rel = (RVA_LOOKUP as i64 - (self.call_rva as i64 + 5)) as i32;
        let r = rel.to_le_bytes();
        [0xE8, r[0], r[1], r[2], r[3]]
    }

    /// `(used, capacity)`, once the game has built the pool.
    fn state(&self, base: usize) -> Option<(usize, usize)> {
        let p = unsafe { std::ptr::read_volatile((base + self.ptr_rva) as *const usize) };
        if p < 0x10000 || p % 8 != 0 {
            return None;
        }
        let word = |off: usize| unsafe { std::ptr::read_volatile((p + off) as *const u32) };
        let (item, cap, used) = (word(8), word(12), word(16));
        (item == self.item_size && cap > 0 && used <= cap).then_some((used as usize, cap as usize))
    }
}

/// `mov eax, slots`
fn mov_eax(slots: u32) -> [u8; 5] {
    let s = slots.to_le_bytes();
    [0xB8, s[0], s[1], s[2], s[3]]
}

#[target_feature(enable = "cmpxchg16b")]
unsafe fn swap16(at: *mut u128, from: u128, to: u128) -> bool {
    unsafe { cmpxchg16b(at, from, to, Ordering::SeqCst, Ordering::SeqCst) == from }
}

/// Swaps five bytes of code in one write. False if they weren't `from` or straddle two 16-byte lines.
unsafe fn swap_code(at: usize, from: [u8; 5], to: [u8; 5]) -> bool {
    let (line, off) = (at & !15, at & 15);
    let mut old = 0u32;
    if off + 5 > 16
        || !std::arch::is_x86_feature_detected!("cmpxchg16b")
        || unsafe { VirtualProtect(line as *const c_void, 16, PAGE_EXECUTE_READWRITE, &mut old) } == 0
    {
        return false;
    }
    let mut now = unsafe { std::ptr::read_volatile(line as *const [u8; 16]) };
    let was = u128::from_le_bytes(now);
    let ok = now[off..off + 5] == from && {
        now[off..off + 5].copy_from_slice(&to);
        unsafe { swap16(line as *mut u128, was, u128::from_le_bytes(now)) }
    };
    let mut back = 0u32;
    unsafe {
        VirtualProtect(line as *const c_void, 16, old, &mut back);
        FlushInstructionCache(GetCurrentProcess(), line as *const c_void, 16);
    }
    ok
}

/// Called as the plugin loads, before the game builds its pools.
pub fn raise_limits() {
    let base = maptypes::game_base();
    if base == 0 {
        log::warn("pools: GTA VI 1.0.2.1 not found, so the game's limits stay as they are");
        return;
    }
    let mut asked = Vec::new();
    for (p, state) in POOLS.iter().zip(&STATE).filter(|(p, _)| p.slots > 0) {
        if let Some((_, cap)) = p.state(base) {
            state.store(DONE, Ordering::Release);
            log::info(&format!("pools: {} already exists, with {cap} slots", p.name));
            continue;
        }
        let sig = p.signature();
        let found = unsafe { std::slice::from_raw_parts((base + p.call_rva - 19) as *const u8, sig.len()) };
        if found == sig && unsafe { swap_code(base + p.call_rva, p.call(), mov_eax(p.slots)) } {
            state.store(PATCHED, Ordering::Release);
            asked.push(format!("{} {}", p.name, p.slots));
        } else {
            log::warn(&format!("pools: the builder of {} isn't as expected; its size stays as it is", p.name));
        }
    }
    if !asked.is_empty() {
        log::info(&format!("pools: asked for more room: {}", asked.join(", ")));
    }
}

/// Puts the game's bytes back.
fn restore(p: &Pool, state: &AtomicU8, base: usize) {
    if state.compare_exchange(PATCHED, DONE, Ordering::AcqRel, Ordering::Acquire).is_ok()
        && !unsafe { swap_code(base + p.call_rva, mov_eax(p.slots), p.call()) }
    {
        log::warn(&format!("pools: couldn't put the builder of {} back", p.name));
    }
}

/// Says in the log when a pool is half full or more, once for every further eighth.
fn watch() {
    let base = maptypes::game_base();
    if base == 0 {
        return;
    }
    for (p, fullest) in POOLS.iter().zip(&FULLEST) {
        let Some((used, cap)) = p.state(base) else { continue };
        let eighths = (used * 8 / cap) as u8;
        if eighths >= 4 && eighths > fullest.fetch_max(eighths, Ordering::Relaxed) {
            let line = format!("pools: {} has {used} of its {cap} slots in use", p.name);
            if eighths >= 6 { log::warn(&line) } else { log::info(&line) }
        }
    }
}

/// Every tick: watches how full the pools are, and puts the game's code back on the first one after
/// they were built.
pub fn tick() {
    watch();
    for (p, state) in POOLS.iter().zip(&STATE) {
        if state.load(Ordering::Acquire) != PATCHED {
            continue;
        }
        let base = maptypes::game_base();
        if let Some((used, cap)) = p.state(base) {
            restore(p, state, base);
            log::info(&format!("pools: {} built with {cap} slots, {used} in use; the game's code is back as it was", p.name));
        }
    }
}

pub fn shutdown() {
    for (p, state) in POOLS.iter().zip(&STATE) {
        restore(p, state, maptypes::game_base());
    }
}

/// Parts a Reaper may still take, the game's own share left out: the pool with the least room
/// decides. `None` if none of them can be read.
pub fn free_slots() -> Option<usize> {
    let base = maptypes::game_base();
    if base == 0 {
        return None;
    }
    POOLS.iter().filter_map(|p| p.state(base)).map(|(used, cap)| cap.saturating_sub(used + KEEP_FREE)).min()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bytes read from the game's image on disk (1.0.2.1).
    #[test]
    fn signatures_match_the_game() {
        let sites: [&[u8; 24]; 5] = [
            b"\x41\xb8\xcb\x29\x71\xef\x41\xb9\x01\x00\x00\x00\x48\x8b\x48\x08\x8b\x50\x10\xe8\xab\x4f\x58\xff",
            b"\x41\xb8\xa9\x2d\xea\x3e\x41\xb9\x01\x00\x00\x00\x48\x8b\x48\x08\x8b\x50\x10\xe8\x04\x52\x58\xff",
            b"\x41\xb8\x04\x3f\xf2\x89\x41\xb9\x01\x00\x00\x00\x48\x8b\x48\x08\x8b\x50\x10\xe8\x7b\x3a\x61\xff",
            b"\x41\xb8\xd7\xa8\x11\x73\x41\xb9\x01\x00\x00\x00\x48\x8b\x48\x08\x8b\x50\x10\xe8\xd4\xf0\x43\xff",
            b"\x41\xb8\x20\x3b\xb1\x8c\x41\xb9\x01\x00\x00\x00\x48\x8b\x48\x08\x8b\x50\x10\xe8\x04\x50\x58\xff",
        ];
        for (p, s) in POOLS.iter().zip(sites) {
            assert_eq!(&p.signature(), s, "{}", p.name);
            assert!(p.call_rva % 16 + 5 <= 16, "{}", p.name);
        }
    }

    #[test]
    fn swap_and_back() {
        let mut code = [u128::MAX; 2];
        let base = code.as_mut_ptr() as usize;
        let read = |at: usize| unsafe { std::ptr::read_volatile(at as *const [u8; 5]) };
        for (p, off) in POOLS.iter().zip([0usize, 7, 11]) {
            let at = base + off;
            assert!(unsafe { swap_code(at, [0xFF; 5], p.call()) });
            assert!(unsafe { swap_code(at, p.call(), mov_eax(4000)) });
            assert_eq!(read(at), [0xB8, 0xA0, 0x0F, 0, 0]);
            assert!(!unsafe { swap_code(at, p.call(), mov_eax(4000)) });
            assert!(unsafe { swap_code(at, mov_eax(4000), p.call()) });
            assert_eq!(read(at), p.call());
            assert!(unsafe { swap_code(at, p.call(), [0xFF; 5]) });
        }
        // Across two lines there's no single write, so it's refused
        assert!(!unsafe { swap_code(base + 13, [0xFF; 5], mov_eax(4000)) });
        assert_eq!(unsafe { std::ptr::read_volatile(base as *const [u128; 2]) }, [u128::MAX; 2]);
    }
}

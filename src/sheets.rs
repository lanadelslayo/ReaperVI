//! Keeps the small sizes of the Reapers' texture sheets loaded.
//!
//! The game reads a sheet's three largest sizes when it is near enough to need them, and takes the smaller ones
//! as loaded with the model. For added sheets nothing loads those. `vise-textures` means to, but it compares the
//! game's code first, and the launchers put an instruction of their own in one of the four places (instead of
//! a `mov rax, gs:[58h]`), so it says "texture-set entry points differ; cannot request added base mips" and
//! leaves it. A Reaper further off than about 1.5 km was then flat black, and one that came down near the player
//! was until it had stood there for some seconds (user, 2026-12-25). This is the same request, for our own
//! sheets. It is about 1 MB. If `vise-textures` makes it as well, nothing is loaded twice.

use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering};

use crate::{log, maptypes};

/// Finds a sheet in the game's list by its key; null if it isn't there (yet).
const RVA_FIND: usize = 0x04F6_6960;
const FIND_START: [u8; 5] = [0x56, 0x48, 0x83, 0xEC, 0x20];
/// `mov rax, gs:[58h]`, or what the launchers put there: a call, of which only the distance differs, and a nop.
const FIND_TLS: [u8; 9] = [0x65, 0x48, 0x8B, 0x04, 0x25, 0x58, 0, 0, 0];
const FIND_TLS_CALL: (u8, [u8; 4]) = (0xE8, [0x0F, 0x1F, 0x40, 0]);
const FIND_REST: [u8; 13] = [0x48, 0x89, 0xCE, 0x48, 0x8B, 0, 0x83, 0xB8, 0x20, 0x0B, 0, 0, 0];
/// Asks for a set of sheets.
const REQUEST: (usize, [u8; 24]) = (
    0x002E_AEB0,
    [0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x40, 0x8A, 0xAC, 0x24, 0x80, 0, 0, 0, 0x44, 0x89, 0xCB, 0x44, 0x89, 0xC7],
);
/// Whether a set is loaded.
const LOADED: (usize, [u8; 24]) = (
    0x04E3_EE00,
    [0x48, 0x8B, 0x05, 0xC1, 0xD4, 0xA8, 0x04, 0x48, 0x85, 0xC0, 0x0F, 0x94, 0xC2, 0x81, 0xE1, 0xFF, 0xFF, 0xFF, 0x1F, 0x74, 0x18, 0x84, 0xD2, 0x75],
);
/// Set up by the game before the first set is asked for.
const RVA_READY: [usize; 4] = [0x098C_C2C8, 0x098C_C2D8, 0x098C_C260, 0x098C_C278];
/// The next free set (the low half of the upper 32 bits; 0xFFFF: none).
const RVA_NEXT_SET: usize = 0x098C_C258;
/// The game's lists of sets, of sheets in sets, and of sheets: room at +0xC, used at +0x10.
const RVA_SETS: usize = 0x098C_C208;
const RVA_IN_SETS: usize = 0x098C_C210;
const RVA_SHEETS: usize = 0x098D_26A0;

const NONE: u32 = 0x8000_0000;
const HANDLE: u32 = 0x1FFF_FFFF;
/// Seconds between looks, and how many before it says that it isn't getting there.
const LOOK_S: f32 = 1.0;
const PATIENCE: u32 = 60;

#[repr(C)]
struct Keys {
    first: *const u64,
    count: u32,
}

type Find = unsafe extern "system" fn(u64) -> *const u8;
type Request = unsafe extern "system" fn(*mut u32, *const Keys, u32, u32, u8) -> *mut u32;
type Loaded = unsafe extern "system" fn(u32) -> bool;

struct State {
    keys: &'static [u64],
    /// The set asked for, and the game's list of sets at that time (it makes a new one with a new session).
    set: u32,
    sets: usize,
    loaded: bool,
    looks: u32,
    wait: f32,
}

static STATE: Mutex<State> = Mutex::new(State { keys: &[], set: NONE, sets: 0, loaded: false, looks: 0, wait: 0.0 });

const UNKNOWN: u8 = 0;
const FITS: u8 = 1;
const DIFFERS: u8 = 2;
static CODE: AtomicU8 = AtomicU8::new(UNKNOWN);

/// The key of a sheet to be added, from the start of its `.dgtex`.
fn key_of(head: &[u8]) -> Option<u64> {
    let word = |at: usize| head.get(at..at + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
    let key = head.get(16..24).map(|b| u64::from_le_bytes(b.try_into().unwrap()))?;
    (head.starts_with(b"DGTX") && word(4)? == 2 && word(8)? == 2 && key != 0).then_some(key)
}

/// Reads the keys of the installed sheets. Once, as the plugin loads.
pub fn load(plugin_dir: &Path) {
    use std::io::Read;
    let Some(root) = plugin_dir.parent() else { return };
    let Ok(files) = std::fs::read_dir(root.join("mods").join("textures").join("reaper_vi")) else { return };
    let mut keys: Vec<u64> = files
        .flatten()
        .filter(|f| f.path().extension().is_some_and(|e| e.eq_ignore_ascii_case("dgtex")))
        .filter_map(|f| {
            let mut head = [0u8; 24];
            std::fs::File::open(f.path()).ok()?.read_exact(&mut head).ok()?;
            key_of(&head)
        })
        .collect();
    keys.sort_unstable();
    keys.dedup();
    if let Ok(mut s) = STATE.lock() {
        // The game may keep the address
        s.keys = keys.leak();
    }
}

/// Whether `code`, from `RVA_FIND` on, is the function this was read in, launchers' change or not.
fn is_find(code: &[u8]) -> bool {
    let (start, rest) = code.split_at(FIND_START.len());
    let (tls, rest) = rest.split_at(FIND_TLS.len());
    let changed = tls[0] == FIND_TLS_CALL.0 && tls[5..] == FIND_TLS_CALL.1;
    start == FIND_START && (tls == FIND_TLS || changed) && rest.starts_with(&FIND_REST)
}

fn code_fits(base: usize) -> bool {
    match CODE.load(Ordering::Acquire) {
        FITS => return true,
        DIFFERS => return false,
        _ => {}
    }
    let code = |rva: usize, n: usize| unsafe { std::slice::from_raw_parts((base + rva) as *const u8, n) };
    let find = code(RVA_FIND, FIND_START.len() + FIND_TLS.len() + FIND_REST.len());
    let fits = is_find(find) && code(REQUEST.0, 24) == REQUEST.1 && code(LOADED.0, 24) == LOADED.1;
    CODE.store(if fits { FITS } else { DIFFERS }, Ordering::Release);
    if !fits {
        log::warn("sheets: the game's code isn't as expected, so far-off Reapers may be black");
    }
    fits
}

/// Every frame in play, on the game's thread.
pub fn tick(dt: f32) {
    let Ok(mut s) = STATE.try_lock() else { return };
    s.wait -= dt;
    if s.wait > 0.0 || s.keys.is_empty() {
        return;
    }
    s.wait = LOOK_S;
    let base = maptypes::game_base();
    if base == 0 || !code_fits(base) {
        return;
    }
    let addr = |at: usize| unsafe { std::ptr::read_volatile(at as *const usize) };
    let word = |at: usize| unsafe { std::ptr::read_volatile(at as *const u32) };
    let sets = addr(base + RVA_SETS);
    if s.set & HANDLE != 0 && sets != s.sets {
        (s.set, s.loaded, s.looks) = (NONE, false, 0);
    }
    if s.loaded || s.looks > PATIENCE {
        return;
    }
    s.looks += 1;
    if s.looks > PATIENCE {
        log::warn(&format!("sheets: {} after {PATIENCE} s, so far-off Reapers may be black", if s.set & HANDLE != 0 { "still loading" } else { "not in the game's list" }));
        return;
    }
    if s.set & HANDLE != 0 {
        let loaded: Loaded = unsafe { std::mem::transmute(base + LOADED.0) };
        s.loaded = unsafe { loaded(s.set) };
        if s.loaded {
            log::info(&format!("sheets: the small sizes of {} are loaded", s.keys.len()));
        }
        return;
    }
    let n = s.keys.len() as u32;
    let room = |rva: usize, more: u32| {
        let list = addr(base + rva);
        list >= 0x10000 && list % 8 == 0 && word(list + 0xC) >= word(list + 0x10).saturating_add(more)
    };
    let ready = RVA_READY.iter().all(|&r| addr(base + r) != 0) && (addr(base + RVA_NEXT_SET) >> 32) as u16 != 0xFFFF;
    if !ready || !room(RVA_SETS, 1) || !room(RVA_IN_SETS, n) || !room(RVA_SHEETS, n) {
        return;
    }
    let find: Find = unsafe { std::mem::transmute(base + RVA_FIND) };
    if s.keys.iter().any(|&k| unsafe { find(k) }.is_null()) {
        return;
    }
    let request: Request = unsafe { std::mem::transmute(base + REQUEST.0) };
    let keys = Keys { first: s.keys.as_ptr(), count: n };
    let mut set = NONE;
    unsafe { request(&mut set, &keys, 0, 0, 0) };
    (s.set, s.sets) = (set, sets);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_function_with_and_without_the_launchers_change() {
        let whole = |tls: [u8; 9]| [&FIND_START[..], &tls, &FIND_REST].concat();
        assert!(is_find(&whole(FIND_TLS)));
        // As read in the running game
        assert!(is_find(&whole([0xE8, 0x96, 0x96, 0x08, 0xFB, 0x0F, 0x1F, 0x40, 0])));
        assert!(!is_find(&whole([0xE9, 0x96, 0x96, 0x08, 0xFB, 0x0F, 0x1F, 0x40, 0])));
        assert!(!is_find(&whole([0xE8, 0x96, 0x96, 0x08, 0xFB, 0x90, 0x90, 0x90, 0x90])));
        let mut other = whole(FIND_TLS);
        other[0] = 0x57;
        assert!(!is_find(&other));
        other = whole(FIND_TLS);
        *other.last_mut().unwrap() = 1;
        assert!(!is_find(&other));
    }

    #[test]
    fn reads_a_sheets_key() {
        let mut head = Vec::new();
        head.extend_from_slice(b"DGTX");
        for w in [2u32, 2, 65536] {
            head.extend_from_slice(&w.to_le_bytes());
        }
        head.extend_from_slice(&0xFFFC_1ADE_0E50_5095u64.to_le_bytes());
        assert_eq!(key_of(&head), Some(0xFFFC_1ADE_0E50_5095));
        // One that replaces a sheet of the game's, an older kind, and a cut-off file
        let changed = |at: usize| {
            let mut h = head.clone();
            h[at] = 1;
            h
        };
        assert_eq!(key_of(&changed(8)), None);
        assert_eq!(key_of(&changed(4)), None);
        assert_eq!(key_of(&head[..20]), None);
    }
}

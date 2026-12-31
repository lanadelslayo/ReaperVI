//! Takes a vehicle this plugin had made out of the world again.
//!
//! `DELETE_VEHICLE` only deletes what belongs to the script that is running, and otherwise clears the handle as if it
//! had. VISE has vehicles made by the game's own queue, with no script behind them: they get population type 8,
//! which `SET_ENTITY_AS_MISSION_ENTITY` won't claim either (`+0x1852C9A`), so they stayed in the sky for good
//! (2026-12-25; `DELETE_ENTITY`, `_DELETE_ENTITY_DEFERRED`, the "no longer needed" natives and `CLEAR_AREA` left
//! them as well). So this does what `DELETE_VEHICLE` does once it has seen to whose it is (`+0x1D2921F`): it gets the
//! vehicle ready and puts it in the game's queue of vehicles to delete. Never on one of the game's own.

use std::sync::atomic::{AtomicU8, Ordering};

use crate::natives::{AlignedHandle, Entity, handle_valid};
use crate::{log, maptypes};

/// Every native holds this lock while it works.
const RVA_LOCK: usize = 0x0AAD_44E0;
const RVA_ENTER: usize = 0x0000_4B40;
const RVA_LEAVE: usize = 0x04D9_DAB0;
/// The vehicle a handle stands for, or null: `(&handle) -> vehicle`.
const RVA_FIND: usize = 0x00D3_5050;
const RVA_READY: usize = 0x00B8_2DB0;
/// `(vehicle, 0) -> it wasn't in there yet`
const RVA_QUEUE: usize = 0x009E_A7E0;

/// The code this was read in. The second is the whole of the function that leads to the last two, so it also says
/// where they are. (`RVA_ENTER` starts with a jump that whoever launches the game puts there.)
const CODE: [(usize, &[u8]); 6] = [
    // DELETE_VEHICLE: the lock, then the function that does the work
    (0x04A8_0530, &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x83, 0x79, 0x10, 0, 0x48, 0x89, 0xCE, 0x78, 0x28, 0x48, 0x8D, 0x3D, 0x9A, 0x3F, 0x05, 0x06]),
    (
        0x01D2_91E0,
        &[
            0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x89, 0xD3, 0x48, 0x89, 0xCE, 0xE8, 0xAF, 0x2D, 0x11, 0x03, 0x8B, 0x15, 0x45, 0xA6, 0xDB, 0x08, 0x48,
            0x89, 0xC1, 0xE8, 0x31, 0x62, 0x16, 0x03, 0x48, 0x85, 0xC0, 0x74, 0x35, 0x48, 0x89, 0xC1, 0x48, 0x8B, 0x40, 0x08, 0x48, 0x83, 0xC1, 0x08, 0xFF,
            0x50, 0x38, 0x48, 0x89, 0xC7, 0xE8, 0x76, 0xBB, 0xD2, 0xFE, 0x48, 0x39, 0xC7, 0x75, 0x1A, 0x48, 0x89, 0xF1, 0xE8, 0x89, 0x9B, 0xE5, 0xFE, 0x0F,
            0xB6, 0xD3, 0x48, 0x89, 0xF1, 0x48, 0x83, 0xC4, 0x20, 0x5B, 0x5F, 0x5E, 0xE9, 0xA7, 0x15, 0xCC, 0xFE,
        ],
    ),
    (RVA_FIND, &[0x56, 0x48, 0x83, 0xEC, 0x20, 0xE8, 0x76, 0x22, 0x70, 0xFF, 0x48, 0x85, 0xC0, 0x74, 0x1E, 0x48, 0x89, 0xC6, 0x48, 0x8B, 0, 0xBA, 0xA9, 0xAA, 0x20, 0xF8]),
    (RVA_READY, &[0x56, 0x57, 0x48, 0x81, 0xEC, 0xD8, 0, 0, 0, 0x48, 0x8B, 0x01, 0x48, 0x89, 0xCE, 0xFF, 0x90, 0x90, 0x03, 0, 0, 0x84, 0xC0, 0x75]),
    (
        RVA_QUEUE,
        &[
            0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCE, 0x8B, 0x89, 0x9C, 0, 0, 0, 0xE8, 0x4D, 0xBB, 0x3C, 0x04, 0x48, 0x85, 0xC0, 0x74, 0x12, 0xF0, 0x0F,
            0xBA, 0xA8, 0xA4, 0x06, 0, 0, 0,
        ],
    ),
    (RVA_LEAVE, &[0x48, 0x8B, 0x01, 0xFF, 0x49, 0x10, 0x75, 0x2A, 0x49, 0xB8, 0, 0, 0, 0, 0xFF, 0xFF]),
];

/// How much of a function has to be as expected behind a jump that another mod put at its start.
const LEFT: usize = 8;
/// The jump ends in the fifth byte, and an instruction has 15 at most, so what it cut into ends here at the latest.
const CUT: usize = 19;

const UNKNOWN: u8 = 0;
const FITS: u8 = 1;
const DIFFERS: u8 = 2;
static SEEN: AtomicU8 = AtomicU8::new(UNKNOWN);

/// Whether what is there is what is wanted, or was until another mod hooked it: a jump (`E9`, 5 bytes) at the start,
/// what is left of the instructions it cut into (filled up or as it was), and then the rest. Such a hook gets the
/// game's own calls as well and passes them on, so the function can still be called.
fn fits(found: &[u8], want: &[u8]) -> bool {
    if found.len() != want.len() {
        return false;
    }
    let filled = |n: usize| found[5..n].iter().zip(&want[5..n]).all(|(f, w)| matches!(f, 0xCC | 0x90) || f == w);
    found == want || found.first() == Some(&0xE9) && (5..=CUT.min(want.len().saturating_sub(LEFT))).any(|n| filled(n) && found[n..] == want[n..])
}

/// Whether vehicles can be taken away again. If not, none should be made.
pub fn works() -> bool {
    match SEEN.load(Ordering::Acquire) {
        FITS => return true,
        DIFFERS => return false,
        _ => {}
    }
    let base = maptypes::game_base();
    if base == 0 {
        return false;
    }
    let there = |rva: usize, n: usize| unsafe { std::slice::from_raw_parts((base + rva) as *const u8, n) };
    let odd: Vec<usize> = CODE.iter().filter(|(rva, want)| there(*rva, want.len()) != *want).map(|c| c.0).collect();
    let works = CODE.iter().all(|(rva, want)| fits(there(*rva, want.len()), want));
    SEEN.store(if works { FITS } else { DIFFERS }, Ordering::Release);
    if !odd.is_empty() {
        let list: Vec<String> = odd.iter().map(|&rva| format!("+{rva:#x}: {:02x?}", there(rva, 16))).collect();
        log::info(&format!("clear: other mods have changed {}", list.join(", ")));
    }
    if !works {
        log::warn("clear: the game's code isn't as expected, so there will be no news helicopters and no military aircraft: they couldn't be taken away again");
    }
    works
}

/// One that was asked for wasn't taken away: no more are to be made.
pub fn failed() {
    if SEEN.swap(DIFFERS, Ordering::AcqRel) != DIFFERS {
        log::warn("clear: the game didn't take an aircraft away, so there will be no more news helicopters and military aircraft in this session");
    }
}

/// Whether it has turned out that they can't.
pub fn grounded() -> bool {
    SEEN.load(Ordering::Acquire) == DIFFERS
}

/// Deletes `e`, a vehicle this plugin had made, with nobody in it any more. Only on the script thread, and its handle
/// isn't to be used again.
pub fn vehicle(e: Entity) -> bool {
    if !handle_valid(e) || !works() {
        return false;
    }
    let base = maptypes::game_base();
    let mut handle = AlignedHandle { lo: e[0], hi: e[1] };
    // SAFETY: the code there is what `CODE` says, and the lock is held as the natives hold it
    unsafe {
        let guard = |rva: usize| std::mem::transmute::<usize, unsafe extern "C" fn(usize)>(base + rva)(base + RVA_LOCK);
        let find: unsafe extern "C" fn(*mut AlignedHandle) -> usize = std::mem::transmute(base + RVA_FIND);
        let ready: unsafe extern "C" fn(usize) = std::mem::transmute(base + RVA_READY);
        let queue: unsafe extern "C" fn(usize, u32) -> u8 = std::mem::transmute(base + RVA_QUEUE);
        guard(RVA_ENTER);
        let v = find(&mut handle);
        if v != 0 {
            ready(v);
            queue(v, 0);
        }
        guard(RVA_LEAVE);
        v != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(rva: usize) -> &'static [u8] {
        CODE.iter().find(|(r, _)| *r == rva).unwrap().1
    }

    /// `want` with `start` over its first bytes.
    fn with(want: &[u8], start: &[u8]) -> Vec<u8> {
        [start, &want[start.len()..]].concat()
    }

    #[test]
    fn untouched_code_fits() {
        for (_, want) in CODE {
            assert!(fits(want, want));
        }
    }

    /// As the mod VISF leaves them (read from the running game, 2026-12-31).
    #[test]
    fn a_function_another_mod_has_hooked_still_fits() {
        let (queue, leave) = (code(RVA_QUEUE), code(RVA_LEAVE));
        assert!(fits(&with(queue, &[0xE9, 0x8B, 0x5D, 0xF4, 0xFE, 0xCC, 0xCC, 0xCC]), queue));
        assert!(fits(&with(leave, &[0xE9, 0xAB, 0x2B, 0xB9, 0xFA, 0xCC]), leave));
        // Others fill up with nops, or leave the rest of an instruction as it was
        assert!(fits(&with(queue, &[0xE9, 0x8B, 0x5D, 0xF4, 0xFE, 0x90, 0x90, 0x90]), queue));
        assert!(fits(&with(queue, &[0xE9, 0x8B, 0x5D, 0xF4, 0xFE]), queue));
    }

    #[test]
    fn other_code_does_not() {
        let queue = code(RVA_QUEUE);
        let hooked = with(queue, &[0xE9, 0x8B, 0x5D, 0xF4, 0xFE, 0xCC, 0xCC, 0xCC]);
        // One byte further on is another one, hooked or not
        for at in 8..queue.len() {
            for from in [&hooked[..], queue] {
                let mut b = from.to_vec();
                b[at] ^= 1;
                assert!(!fits(&b, queue), "byte {at}");
            }
        }
        // No jump at the start, something else behind the jump, hardly anything left to know it by, or too little read
        assert!(!fits(&with(queue, &[0x57]), queue));
        assert!(!fits(&with(queue, &[0xE9, 0x8B, 0x5D, 0xF4, 0xFE, 0x12, 0x34, 0x56]), queue));
        assert!(!fits(&with(queue, &[&[0xE9, 0x8B, 0x5D, 0xF4, 0xFE][..], &[0xCC; 20]].concat()), queue));
        assert!(!fits(&hooked[..12], queue));
        assert!(!fits(&[], queue));
    }

    /// What the calls in there lead to is read from it, so a hook mustn't hide them.
    #[test]
    fn every_function_is_known_by_more_than_a_jump_hides() {
        for (rva, want) in CODE {
            assert!(want.len() >= 5 + LEFT, "{rva:#x}");
        }
    }
}

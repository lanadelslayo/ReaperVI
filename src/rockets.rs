//! Rockets that reach a Reaper.
//!
//! GTA VI 1.0.2.1 gives a rocket five seconds: every frame the game takes the frame's time off a countdown in the
//! rocket and blows it up at zero (+0x3B01976), about 645 m from the launcher. A Reaper's ports are further away
//! than that, and 400 m up. While one is about, a rocket from the player's launcher gets more time. Nothing else is
//! touched, so what is fired afterwards is as the game has it.
//!
//! The game keeps all that is thrown or fired in one list of 256. The layout was read in the running game on
//! 2026-12-25: the countdown and the time in flight add up to 5.000 in every reading of four rockets.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use crate::vise_abi::HostPtr;
use crate::{log, maptypes, natives};

type V3 = [f32; 3];

/// How long a rocket may fly (s). It keeps getting faster, so this is some 2 km, more than the zone in which the
/// big two stay to fight.
const FLY_S: f32 = 14.0;
/// By this long after the shot (s) it is plain what it is: a rocket has done 85 m a second on average, and a
/// grenade is on its way down.
const LOOK_S: f32 = 1.2;
const FAST_MPS: f32 = 70.0;
/// Fired by the player: it started this near to where they are now (they may be driving) (m).
const OWN_M: f32 = 100.0;

/// The pointer to the list, and `mov rcx, [list]` in code that goes through it.
const RVA_LIST: usize = 0x099A_AF70;
const RVA_LIST_USE: (usize, [u8; 7]) = (0x0256_88A3, [0x48, 0x8B, 0x0D, 0xC6, 0x26, 0x44, 0x07]);
/// `vmovss xmm0, [rdi+2B4h]; vsubss xmm6, xmm0, [frame time]`
const RVA_COUNTDOWN: (usize, [u8; 16]) =
    (0x03B0_1976, [0xC5, 0xFA, 0x10, 0x87, 0xB4, 0x02, 0, 0, 0xC5, 0xFA, 0x5C, 0x35, 0xC6, 0xD5, 0x0B, 0x07]);
const ITEM_SIZE: u32 = 784;
const MOST_ITEMS: u32 = 4096;

const AT_WEAPON: usize = 0x16C;
const AT_POS: usize = 0x250;
const AT_LEFT: usize = 0x2B4;
const AT_FLOWN: usize = 0x2BC;
const AT_START: usize = 0x2E0;

const UNKNOWN: u8 = 0;
const FITS: u8 = 1;
const DIFFERS: u8 = 2;
/// Whether the game's code is the one this was read in.
static CODE: AtomicU8 = AtomicU8::new(UNKNOWN);
/// The log has said so since a Reaper came.
static SAID: AtomicBool = AtomicBool::new(false);

fn dist(a: V3, b: V3) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}

/// What the countdown should say instead, if this is a rocket of the player's that hasn't had its extra time yet.
/// Once it has gone off its time in flight reads 0.
fn more_time(left: f32, flown: f32, start: V3, now: V3, player: V3) -> Option<f32> {
    let sane = left > 0.0 && left < 60.0 && flown >= LOOK_S && flown < 60.0;
    let rocket = dist(start, now) > FAST_MPS * flown;
    (sane && rocket && dist(start, player) < OWN_M && left + flown < FLY_S - 0.5).then_some(FLY_S - flown)
}

fn code_fits(base: usize) -> bool {
    match CODE.load(Ordering::Acquire) {
        FITS => return true,
        DIFFERS => return false,
        _ => {}
    }
    let same = |rva: usize, want: &[u8]| unsafe { std::slice::from_raw_parts((base + rva) as *const u8, want.len()) } == want;
    let fits = same(RVA_LIST_USE.0, &RVA_LIST_USE.1) && same(RVA_COUNTDOWN.0, &RVA_COUNTDOWN.1);
    CODE.store(if fits { FITS } else { DIFFERS }, Ordering::Release);
    if !fits {
        log::warn("fight: the game's rockets aren't as expected, so they fly no further than usual");
    }
    fits
}

/// Every frame. `wanted`: there is something out there to shoot at.
pub fn tick(host: HostPtr, wanted: bool, player: V3) {
    if !wanted {
        SAID.store(false, Ordering::Relaxed);
        return;
    }
    let base = maptypes::game_base();
    if base == 0 || !code_fits(base) {
        return;
    }
    let list = unsafe { std::ptr::read_volatile((base + RVA_LIST) as *const usize) };
    if list < 0x10000 || list % 8 != 0 {
        return;
    }
    let word = |at: usize| unsafe { std::ptr::read_volatile(at as *const u32) };
    let addr = |at: usize| unsafe { std::ptr::read_volatile(at as *const usize) };
    let num = |at: usize| f32::from_bits(word(at));
    let (items, size, count, slots, mask) = (addr(list), word(list + 8), word(list + 12), addr(list + 0x28), word(list + 0x30));
    if size != ITEM_SIZE || count == 0 || count > MOST_ITEMS || items < 0x10000 || slots < 0x10000 || items % 8 != 0 || slots % 4 != 0 {
        return;
    }
    for i in (0..count as usize).filter(|i| !word(slots + 4 * i) & mask == 0) {
        let it = items + i * ITEM_SIZE as usize;
        let place = |at: usize| -> V3 { std::array::from_fn(|k| num(it + at + 4 * k)) };
        let Some(left) = more_time(num(it + AT_LEFT), num(it + AT_FLOWN), place(AT_START), place(AT_POS), player) else { continue };
        let weapon = word(it + AT_WEAPON);
        if !natives::is_launcher(host, weapon) {
            continue;
        }
        unsafe { std::ptr::write_volatile((it + AT_LEFT) as *mut f32, left) };
        if !SAID.swap(true, Ordering::Relaxed) {
            log::info(&format!("fight: rockets from launcher {weapon:#010x} fly for up to {FLY_S:.0} s while a Reaper is out"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_players_rockets_get_more_time_and_only_once() {
        let (me, start) = ([0.0, 0.0, 5.0], [1.0, 1.0, 6.5]);
        let at = |d: f32| [1.0, 1.0 + d, 6.5];
        let left = more_time(3.7, 1.3, start, at(115.0), me).unwrap();
        assert!((left + 1.3 - FLY_S).abs() < 1e-3);
        // It has had it, and later on too
        assert_eq!(more_time(left, 1.3, start, at(115.0), me), None);
        assert_eq!(more_time(left - 8.0, 9.3, start, at(1200.0), me), None);
        // Too early to tell, gone off, a grenade, somebody else's
        assert_eq!(more_time(4.6, 0.4, start, at(30.0), me), None);
        assert_eq!(more_time(1.7, 0.0, start, at(400.0), me), None);
        assert_eq!(more_time(3.7, 1.3, start, at(60.0), me), None);
        assert_eq!(more_time(3.7, 1.3, start, at(115.0), [0.0, 500.0, 5.0]), None);
        // Not numbers
        assert_eq!(more_time(f32::NAN, 1.3, start, at(115.0), me), None);
        assert_eq!(more_time(3.7, f32::NAN, start, at(115.0), me), None);
        assert_eq!(more_time(3.7, 1.3, start, [f32::NAN; 3], me), None);
    }
}

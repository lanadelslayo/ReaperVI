//! The storm a Reaper brings down with it, and handing the weather back to the game afterwards.
//!
//! Spawning freezes the weather at ReaperVI's storm (`am_thunder_storm`), after noting the weather
//! the game had. Once every Reaper that came with the storm has landed (or left), the storm clears
//! over `storm_clear_s`: it is blended into the weather the game had before, then into the blend the
//! game was part-way through (if it was between two weathers), and only then is the weather unfrozen,
//! so the game's own weather carries on from where it was. Unfreezing straight away made the game
//! jump back to its own weather in one frame (user, 2026-12-22: "it just snaps back to clear
//! weather. The game should change from the storm at a natural pace").

use std::sync::Mutex;

use crate::log;
use crate::natives;
use crate::vise_abi::HostPtr;

const STORM: u32 = natives::joaat32("am_thunder_storm");
/// The last step, into the game's own blend between two weathers, takes this long per whole blend.
const SETTLE_S_PER_BLEND: f32 = 30.0;

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Off,
    /// Frozen at the storm while a Reaper is still coming down.
    Held,
    /// Blending the storm into `main`, `t` of `dur` s.
    Clearing { t: f32, dur: f32, main: u32 },
    /// From all of `main` into the game's own blend (`from` to `pre.interp`), `t` of `dur` s.
    Settling { t: f32, dur: f32, from: f32 },
    /// Handed back; checks (and logs) what the game shows 1 and 8 s later.
    Watch { t: f32, step: u8 },
}

struct Storm {
    phase: Phase,
    /// The weather before the storm: `(prev, next, interp)`. None if it couldn't be read.
    pre: Option<(u32, u32, f32)>,
    pre_frozen: bool,
}

static STATE: Mutex<Storm> = Mutex::new(Storm { phase: Phase::Off, pre: None, pre_frozen: false });

fn smoothstep(x: f32) -> f32 {
    let t = x.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn describe(w: (u32, u32, f32)) -> String {
    if w.0 == w.1 {
        format!("{:08X}", w.0)
    } else {
        format!("{:08X} -> {:08X} at {:.2}", w.0, w.1, w.2)
    }
}

/// Brings the storm in (at once, frozen). The weather the game had is noted the first time; a Reaper
/// spawned while the storm is clearing brings it straight back.
pub fn begin(host: HostPtr) {
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    match st.phase {
        Phase::Off | Phase::Watch { .. } => {
            st.pre = natives::get_weather_state(host);
            st.pre_frozen = natives::is_weather_frozen(host).unwrap_or(false);
            let forced = natives::get_forced_weather(host).unwrap_or((0, 0));
            log::info(&format!(
                "weather: storm in; the game had {} (frozen {}, persisted {:08X}, changing to {:08X})",
                st.pre.map(describe).unwrap_or_else(|| "?".into()),
                st.pre_frozen,
                forced.0,
                forced.1
            ));
        }
        Phase::Clearing { .. } | Phase::Settling { .. } => {
            log::info("weather: a Reaper is coming down again, the storm is back");
        }
        Phase::Held => {}
    }
    natives::set_weather_state(host, STORM, STORM, 1.0, true);
    st.phase = Phase::Held;
}

/// Every Reaper that came with the storm is down: clear it over `clear_s` s (at once if 0).
pub fn release(host: HostPtr, clear_s: f32) {
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if st.phase != Phase::Held {
        return;
    }
    match st.pre {
        Some(pre) if clear_s > 0.0 => {
            let main = if pre.2 >= 0.5 { pre.1 } else { pre.0 };
            log::info(&format!("weather: the storm clears over {clear_s:.0} s, back to {}", describe(pre)));
            st.phase = Phase::Clearing { t: 0.0, dur: clear_s, main };
        }
        pre => {
            hand_back(host, &mut st, pre);
        }
    }
}

/// Restores the noted weather and the game's freeze flag, so its weather cycle runs on from there.
fn hand_back(host: HostPtr, st: &mut Storm, pre: Option<(u32, u32, f32)>) {
    if let Some((prev, next, interp)) = pre {
        natives::set_weather_state(host, prev, next, interp, true);
    }
    natives::set_weather_frozen(host, st.pre_frozen);
    log::info(&format!(
        "weather: storm gone, weather handed back to the game ({}{})",
        pre.map(describe).unwrap_or_else(|| "the weather before wasn't known".into()),
        if st.pre_frozen { ", left frozen as it was" } else { "" }
    ));
    st.phase = Phase::Watch { t: 0.0, step: 0 };
}

/// Once a frame (any game thread tick).
pub fn tick(host: HostPtr, dt: f32) {
    let dt = dt.clamp(0.0, 0.25);
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    match st.phase {
        Phase::Off | Phase::Held => {}
        Phase::Clearing { t, dur, main } => {
            let t = t + dt;
            natives::set_weather_state(host, STORM, main, smoothstep(t / dur), true);
            if t < dur {
                st.phase = Phase::Clearing { t, dur, main };
                return;
            }
            let pre = st.pre;
            match pre {
                Some((prev, next, interp)) if prev != next => {
                    let from = if main == next { 1.0 } else { 0.0 };
                    let gap = (interp - from).abs();
                    if gap > 0.02 {
                        st.phase = Phase::Settling { t: 0.0, dur: SETTLE_S_PER_BLEND * gap, from };
                        return;
                    }
                    hand_back(host, &mut st, pre);
                }
                _ => hand_back(host, &mut st, pre),
            }
        }
        Phase::Settling { t, dur, from } => {
            let t = t + dt;
            let pre = st.pre;
            if let Some((prev, next, interp)) = pre {
                natives::set_weather_state(host, prev, next, from + (interp - from) * smoothstep(t / dur), true);
            }
            if t < dur {
                st.phase = Phase::Settling { t, dur, from };
            } else {
                hand_back(host, &mut st, pre);
            }
        }
        Phase::Watch { t, step } => {
            let t = t + dt;
            let due = if step == 0 { 1.0 } else { 8.0 };
            if t < due {
                st.phase = Phase::Watch { t, step };
                return;
            }
            let now = natives::get_weather_state(host);
            let moved = match (now, st.pre) {
                (Some(n), Some(p)) => n.0 != p.0 || n.1 != p.1 || (n.2 - p.2).abs() > 0.05,
                _ => false,
            };
            log::info(&format!(
                "weather: {due:.0} s after the hand-back the game shows {}{}",
                now.map(describe).unwrap_or_else(|| "?".into()),
                if moved { " (it changed it)" } else { "" }
            ));
            st.phase = if step == 0 { Phase::Watch { t, step: 1 } } else { Phase::Off };
        }
    }
}

/// The plugin is going away: give the weather back now.
pub fn shutdown(host: HostPtr) {
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    match st.phase {
        Phase::Held | Phase::Clearing { .. } | Phase::Settling { .. } => {
            let pre = st.pre;
            hand_back(host, &mut st, pre);
        }
        _ => {}
    }
    st.phase = Phase::Off;
}

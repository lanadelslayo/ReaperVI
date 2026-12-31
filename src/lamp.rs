//! The searchlight of a helicopter: from dusk to dawn it is turned to the Reaper the helicopter is there for, and
//! wanders over it as if somebody led it by hand.
//!
//! None of the game's helicopters has one. The lamp is a prop of the mod's own; what makes it shine is in its archetype
//! file, which `lamp_typ` in tools/build_military.py makes from one of the game's lamps. The game then does the rest:
//! the light on what it meets and the beam in the air (no shadows: see LAMP_FLAGS there). Five of them took 1 to 2 of 32 frames
//! a second (2026-12-31). It shines along the prop's +Y.

use crate::flight::{Lies, Subject};
use crate::natives;
use crate::trail::{self, Prop};
use crate::vise_abi::HostPtr;
use crate::pools;

type V3 = [f32; 3];

/// For a Destroyer, and for the big two: those are filmed from four times as far. Their names' hashes are what the game
/// knows them by.
pub const NAMES: [&str; 2] = ["reaper_mil_lamp_near", "reaper_mil_lamp_far"];
const MODELS: [u64; 2] = [0x1C89_817B_D18D_915E, 0x3419_3267_26EB_EFAD];
/// No use from further off (m).
const REACH_M: [f32; 2] = [480.0, 1350.0];
/// On from this hour to that one: when the street lights are (seen in the game 2026-12-31).
const DUSK_H: f32 = 20.0;
const DAWN_H: f32 = 6.5;
const LOOK_S: f32 = 1.0;
/// It is turned no faster than this (rad/s).
const TURN: f32 = 0.35;

/// Whether it is dark at this hour (6.5: half past six).
fn dark(hour: f32) -> bool {
    !(DAWN_H..DUSK_H).contains(&hour)
}

fn unit(v: V3) -> V3 {
    let n = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
    v.map(|x| x / n)
}

/// Where on the Reaper the light is led to, `t` s into it: over its body, to and fro and up and down.
fn over(sub: &Subject, from: V3, t: f32) -> V3 {
    let face = sub.face();
    let [x, y, _] = unit([face[0] - from[0], face[1] - from[1], 0.0]);
    let (side, up) = ([18.0, 14.0][sub.big() as usize] * sub.s, [22.0, 22.0][sub.big() as usize] * sub.s);
    let (a, b) = (side * (0.23 * t).sin(), up * (0.17 * t + 1.0).sin());
    [face[0] + y * a, face[1] - x * a, face[2] + b]
}

/// The way it points, turned towards `to` as far as it gets in `dt` s.
fn turned(way: V3, to: V3, dt: f32) -> V3 {
    let off = (0..3).map(|k| way[k] * to[k]).sum::<f32>().clamp(-1.0, 1.0).acos();
    let most = TURN * dt;
    if off <= most || off > 3.0 {
        return to;
    }
    // Along the arc between the two
    let (a, b) = ((off - most).sin() / off.sin(), most.sin() / off.sin());
    unit(std::array::from_fn(|k| way[k] * a + to[k] * b))
}

#[derive(Default)]
pub struct Lamp {
    prop: Prop,
    /// Which of the two it is.
    far: usize,
    way: Option<V3>,
    t: f32,
    dark: bool,
    look_t: f32,
}

impl Lamp {
    /// `nth`: so that no two are led the same way.
    pub fn new(nth: usize) -> Lamp {
        Lamp { t: 11.0 * nth as f32, ..Lamp::default() }
    }

    /// One frame of a helicopter that flies like this, with the lamp at `on` (m to its right, ahead and up). `sub`: the
    /// Reaper it is there for, `None` once it isn't.
    pub fn tick(&mut self, host: HostPtr, dt: f32, lies: &Lies, on: V3, sub: Option<&Subject>, player: V3) {
        self.look_t -= dt;
        if self.look_t <= 0.0 {
            self.look_t = LOOK_S;
            self.dark = natives::hour(host).is_some_and(dark);
        }
        let from = lies.spot(on);
        let to = sub.filter(|_| self.dark).map(|s| (s.big() as usize, over(s, from, self.t))).filter(|(far, to)| {
            (0..3).map(|k| (to[k] - from[k]).powi(2)).sum::<f32>().sqrt() < REACH_M[*far]
        });
        let Some((far, to)) = to else { return self.away(host) };
        if far != self.far {
            self.away(host);
            self.far = far;
        }
        // (A setup of an older version didn't build it)
        if !natives::is_model_valid(host, MODELS[far]) {
            return;
        }
        if !natives::handle_valid(self.prop.e) {
            natives::request_model(host, MODELS[far]);
            let may = natives::has_model_loaded(host, MODELS[far]) && pools::free_slots().is_none_or(|n| n > trail::LEAVE_FREE);
            self.prop.make(host, MODELS[far], player, may);
            return;
        }
        self.t += dt;
        let to = unit(std::array::from_fn(|k| to[k] - from[k]));
        let way = self.way.map_or(to, |way| turned(way, to, dt));
        self.way = Some(way);
        self.prop.show(host, from, way);
    }

    /// Out, and gone.
    pub fn away(&mut self, host: HostPtr) {
        self.prop.away(host);
        self.way = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOV: Subject = Subject { at: [0.0, 0.0, 0.0], s: 6.25 };
    const DES: Subject = Subject { at: [0.0, 0.0, 0.0], s: 0.5 };

    fn far(a: V3, b: V3) -> f32 {
        (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt()
    }

    #[test]
    fn on_when_the_street_lights_are() {
        for h in [20.0, 21.5, 23.99, 0.0, 3.0, 6.4] {
            assert!(dark(h), "{h}");
        }
        for h in [6.5, 7.0, 12.0, 18.0, 19.9] {
            assert!(!dark(h), "{h}");
        }
    }

    #[test]
    fn it_stays_on_the_body_and_moves_over_it() {
        for (sub, from) in [(SOV, [0.0, -900.0, 250.0]), (DES, [150.0, 0.0, 125.0])] {
            let all: Vec<V3> = (0..600).map(|n| over(&sub, from, n as f32 * 0.5)).collect();
            assert!(all.iter().all(|p| far(*p, sub.face()) < 30.0 * sub.s));
            let wide = all.iter().map(|p| far(*p, sub.face())).fold(0.0, f32::max);
            assert!(wide > 15.0 * sub.s);
            // Led by hand, not flicked: from there it turns no faster than it can
            for w in all.windows(2) {
                assert!(far(w[0], w[1]) / far(from, w[0]) < TURN * 0.5);
            }
        }
    }

    #[test]
    fn it_turns_no_faster_than_it_can() {
        let (mut way, to) = ([0.0, 1.0, 0.0], unit([1.0, 0.2, -0.3]));
        let off = |a: V3, b: V3| (0..3).map(|k| a[k] * b[k]).sum::<f32>().clamp(-1.0, 1.0).acos();
        let (start, mut n) = (off(way, to), 0);
        while off(way, to) > 0.001 {
            let next = turned(way, to, 0.05);
            assert!(off(way, next) <= TURN * 0.05 + 0.001 && (far(next, [0.0; 3]) - 1.0).abs() < 1e-3);
            (way, n) = (next, n + 1);
            assert!(n < 1000);
        }
        assert!((n as f32 * 0.05 * TURN - start).abs() < 0.05);
        // Right behind it there is no arc to follow
        assert_eq!(turned([0.0, 1.0, 0.0], [0.0, -1.0, 0.0], 0.05), [0.0, -1.0, 0.0]);
    }

    #[test]
    fn it_reaches_from_where_they_film() {
        // (Up to 1100 m from the big two and 230 m from a Destroyer; the military's helicopters hang back further)
        use crate::flight::{attack_from, film_from};
        for (far_one, sub) in [(1, SOV), (0, DES)] {
            for t in 0..200 {
                for nth in 0..3 {
                    let side = [0.4, 5000.0];
                    for from in [film_from(&sub, side, nth, t as f32), attack_from(&sub, side, nth % 2, t as f32)] {
                        assert!(far(from, over(&sub, from, t as f32)) < REACH_M[far_one]);
                    }
                }
            }
        }
    }
}

//! What a Reaper's feet come down on, or run into, is crushed: vehicles blow up, people die.
//!
//! The legs are solid, but the game only pushes things out of the way of a solid that is moved about: a car
//! under a foot was shoved aside or stuck in it, whole (asked about 2026-12-24). So while a foot moves, what the
//! game has near it is tested against the Reaper's real shape (`shape.rs`), not a circle round its foot
//! point: the big two's claws spread over 70 m, with room to stand between them. A foot at rest crushes
//! nothing, so a car that drives into one only crashes.

use std::collections::VecDeque;

use crate::natives::{self, Entity};
use crate::vise_abi::HostPtr;

type V3 = [f32; 3];

/// A foot moving slower than this (m/s) is at rest.
const MOVING: f32 = 1.0;
/// How often the game is asked what is near a moving foot (s).
const LOOK_S: f32 = 0.12;
/// The most vehicles blown up and people killed in one frame. The rest follow in the next ones.
const BLASTS: usize = 2;
const DEATHS: usize = 6;
/// What was crushed lately, so it isn't done twice.
const REMEMBER: usize = 160;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Person,
    Vehicle,
}

/// Something near a foot: a box standing at `at` (its middle), `half` its half length, width and height.
#[derive(Clone, Copy, Debug)]
struct Thing {
    kind: Kind,
    e: Entity,
    at: V3,
    forward: [f32; 2],
    half: V3,
    leg: usize,
}

#[derive(Default)]
pub struct Crusher {
    last: [Option<V3>; 5],
    look_t: f32,
    near: Vec<Thing>,
    due: VecDeque<(Kind, Entity)>,
    done: VecDeque<Entity>,
}

/// What was crushed this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Crushed {
    pub vehicles: u32,
    pub people: u32,
    pub at: V3,
}

impl Thing {
    /// Lines through its box that anything pressing on it or cutting into it meets. `fell`: how far the foot came
    /// down since the last frame, in case its underside went right through.
    fn lines(&self, fell: f32) -> [[V3; 2]; 8] {
        let [l, w, h] = self.half;
        let f = self.forward;
        let on = |a: f32, b: f32, z: f32| [self.at[0] + f[0] * a * l + f[1] * b * w, self.at[1] + f[1] * a * l - f[0] * b * w, self.at[2] + z];
        let up = |a: f32, b: f32| [on(a, b, -h - fell - 0.3), on(a, b, h)];
        let across = |a: [f32; 2], b: [f32; 2]| [on(a[0], a[1], 0.0), on(b[0], b[1], 0.0)];
        [
            up(0.0, 0.0),
            up(0.8, 0.8),
            up(0.8, -0.8),
            up(-0.8, 0.8),
            up(-0.8, -0.8),
            across([1.0, 1.0], [-1.0, -1.0]),
            across([1.0, -1.0], [-1.0, 1.0]),
            across([1.0, 0.0], [-1.0, 0.0]),
        ]
    }
}

impl Crusher {
    /// `tips`: its foot points in the world, `None` for a leg that isn't used. `reach`: how far a foot
    /// spreads round its point (m). `shape`: its number in `shape.rs`, already placed for this frame.
    pub fn update(&mut self, host: HostPtr, dt: f32, tips: [Option<V3>; 5], reach: f32, shape: usize) -> Crushed {
        let mut moving = [None; 5];
        for (k, tip) in tips.iter().enumerate() {
            if let (Some(now), Some(was)) = (tip, self.last[k]) {
                let d = [now[0] - was[0], now[1] - was[1], now[2] - was[2]];
                let speed = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() / dt;
                // (Faster than anything it does: it was put somewhere else)
                if speed > MOVING && speed < 2000.0 {
                    moving[k] = Some((-d[2]).max(0.0));
                }
            }
        }
        self.last = tips;
        self.look_t -= dt;
        if self.look_t <= 0.0 {
            self.look_t = LOOK_S;
            self.look(host, &tips, &moving, reach);
        }
        self.near.retain(|t| moving[t.leg].is_some() && !self.done.contains(&t.e));
        for t in &mut self.near {
            // They drive and walk on between two looks
            if let Some(p) = natives::get_entity_coords(host, t.e) {
                t.at = p;
            }
        }
        for i in 0..self.near.len() {
            let t = self.near[i];
            if !self.done.contains(&t.e) && crate::shape::touches(shape, &t.lines(moving[t.leg].unwrap_or(0.0))) {
                self.done.push_back(t.e);
                self.due.push_back((t.kind, t.e));
            }
        }
        while self.done.len() > REMEMBER {
            self.done.pop_front();
        }
        self.act(host)
    }

    fn look(&mut self, host: HostPtr, tips: &[Option<V3>; 5], moving: &[Option<f32>; 5], reach: f32) {
        self.near.clear();
        for k in 0..tips.len() {
            let (Some(at), Some(_)) = (tips[k], moving[k]) else { continue };
            for kind in [Kind::Vehicle, Kind::Person] {
                for e in natives::entities_near(host, at, reach, if kind == Kind::Person { natives::NEAR_PEDS } else { natives::NEAR_VEHICLES }) {
                    if self.done.contains(&e) || self.near.iter().any(|t| t.e == e && t.leg == k) {
                        continue;
                    }
                    let Some(at) = natives::get_entity_coords(host, e) else { continue };
                    let half = match kind {
                        Kind::Person => [0.25, 0.25, 0.9],
                        Kind::Vehicle => natives::model_size(host, natives::get_entity_model(host, e)).map_or([2.3, 0.95, 0.75], |s| s.map(|v| (v / 2.0).clamp(0.3, 12.0))),
                    };
                    let (sin, cos) = natives::get_entity_heading(host, e).sin_cos();
                    self.near.push(Thing { kind, e, at, forward: [-sin, cos], half, leg: k });
                }
            }
        }
    }

    fn act(&mut self, host: HostPtr) -> Crushed {
        let mut out = Crushed::default();
        let mut later = VecDeque::new();
        while let Some((kind, e)) = self.due.pop_front() {
            let room = match kind {
                Kind::Vehicle => out.vehicles < BLASTS as u32,
                Kind::Person => out.people < DEATHS as u32,
            };
            if !room {
                later.push_back((kind, e));
                continue;
            }
            if !natives::does_entity_exist(host, e) {
                continue;
            }
            out.at = natives::get_entity_coords(host, e).unwrap_or(out.at);
            match kind {
                Kind::Vehicle => {
                    natives::explode_vehicle(host, e);
                    out.vehicles += 1;
                }
                Kind::Person => {
                    crate::harm::crushed(e);
                    natives::kill_ped(host, e);
                    out.people += 1;
                }
            }
        }
        self.due = later;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn car(at: V3, yaw: f32) -> Thing {
        let (s, c) = yaw.sin_cos();
        Thing { kind: Kind::Vehicle, e: [1, 0], at, forward: [-s, c], half: [2.3, 0.95, 0.75], leg: 0 }
    }

    #[test]
    fn lines_span_the_box() {
        for yaw in [0.0f32, 0.7, 2.0, -1.2] {
            let t = car([100.0, 50.0, 10.0], yaw);
            for [a, b] in t.lines(1.5) {
                for p in [a, b] {
                    let d = [p[0] - 100.0, p[1] - 50.0];
                    let (along, side) = (d[0] * t.forward[0] + d[1] * t.forward[1], d[0] * t.forward[1] - d[1] * t.forward[0]);
                    assert!(along.abs() <= 2.31 && side.abs() <= 0.96, "{along} {side}");
                    assert!(p[2] <= 10.76 && p[2] >= 10.0 - 0.75 - 1.5 - 0.31);
                }
            }
            // One runs from nose to tail
            let [a, b] = t.lines(0.0)[7];
            assert!(((a[0] - b[0]).hypot(a[1] - b[1]) - 4.6).abs() < 0.01);
        }
    }
}

//! How a missile of the military flies. Only the sums; `military.rs` fires them.
//!
//! A jet's are the game's own: its pilot lets them go at the Reaper, and they bring their looks, their smoke and their
//! blast with them. By themselves they get no further than some 700 m in the 5 s they last, too little for the big two,
//! so the mod pushes them along (`natives::set_entity_velocity`, checked in game 2026-12-29: 1,170 m in 4.1 s, the nose
//! within a degree of the way it flies). A helicopter carries none, so its rockets are props that the mod flies all the
//! way, and `trail.rs` shows them. So are a jet's when its pilot won't fire.

use crate::flight::{Kind, Lies};

type V3 = [f32; 3];

/// Its speed once its motor has burnt for a second (m/s).
pub const FAST: f32 = 340.0;
/// How fast it can turn at first, and by how much more each second (rad/s).
const TURN: f32 = 0.8;
const TURN_MORE: f32 = 1.0;
/// It gives up after this long (s).
const SPENT_S: f32 = 12.0;
/// The furthest off one of the game's own is aimed at (m): it goes off by itself after 5 s, wherever it is then.
pub const REACH_M: f32 = 1400.0;
/// One that still flies this long after it got to its spot has met nothing solid there (s): some 25 m.
const SLIP_S: f32 = 0.07;
/// Two at a time, this far apart (s).
pub const PAIR_S: f32 = 0.35;
/// How long a pilot gets to let the next one go (s).
const PATIENCE_S: f32 = 1.0;
/// Where the right one of a pair hangs, the left one being its mirror image: so far to the aircraft's right, ahead and
/// up (m). Under a jet's wing it is the big missile that can be seen there (measured in the game, 2026-12-29); a
/// helicopter's leaves the mouth of the pod on that side (`pods_mesh` in tools/build_military.py), half of it out.
const UNDER_WING: V3 = [3.05, -0.1, -0.43];
const IN_POD: V3 = [1.8, 1.6, -0.55];

/// Two of the game's own, being let go by a pilot. Told once, a pilot fires once, if they are ready to.
#[derive(Clone, Copy, Debug)]
pub struct Salvo {
    left: u32,
    wait: f32,
    /// How long they have been told to for nothing (s).
    told: f32,
}

impl Salvo {
    pub fn new() -> Salvo {
        Salvo { left: 2, wait: 0.0, told: 0.0 }
    }

    /// The pilot is to be told to fire in this frame.
    pub fn pulls(&self) -> bool {
        self.left > 0 && self.wait <= 0.0
    }

    /// One has left.
    pub fn off(&mut self) {
        self.left = self.left.saturating_sub(1);
        (self.wait, self.told) = (PAIR_S, 0.0);
    }

    pub fn step(&mut self, dt: f32) {
        self.wait -= dt;
        if self.wait <= 0.0 {
            self.told += dt;
        }
    }

    /// Both have left, or the pilot doesn't do it.
    pub fn over(&self) -> bool {
        self.left == 0 || self.told > PATIENCE_S
    }

    /// How many haven't left.
    pub fn left(&self) -> u32 {
        self.left
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Flown {
    pub at: V3,
    pub vel: V3,
    t: f32,
    /// How fast it was let go (m/s).
    first: f32,
    /// How far its last step was to take it (m).
    went: f32,
    /// How long ago it got to its spot (s).
    there: Option<f32>,
}

fn len(v: V3) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

impl Flown {
    /// From an aircraft that lies like this: `side` is -1 for its left, 1 for its right.
    pub fn from(l: &Lies, kind: Kind, side: f32) -> Flown {
        let hangs = if kind == Kind::Jet { UNDER_WING } else { IN_POD };
        let at = l.spot([side * hangs[0], hangs[1], hangs[2]]);
        // (One that hovers lets it go the way its nose points)
        let own = len(l.vel);
        let vel = if own > 60.0 { l.vel } else { l.axes()[1].map(|c| c * 60.0) };
        Flown { at, vel, t: 0.0, first: len(vel), went: 0.0, there: None }
    }

    /// One of the game's own that has just left an aircraft that lies like this, and is at `at`. (The game lets it go
    /// at 75 m/s, less than half of what a jet flies: it would fall behind.)
    pub fn off(at: V3, l: &Lies) -> Flown {
        Flown { at, ..Flown::from(l, Kind::Jet, 1.0) }
    }

    /// On for `dt` s towards `to`, and straight on from there. `true`: it is there, or was.
    pub fn step(&mut self, dt: f32, to: V3) -> bool {
        self.t += dt;
        let speed = self.first + (FAST - self.first).max(0.0) * self.t.min(1.0);
        self.went = speed * dt;
        if let Some(t) = &mut self.there {
            *t += dt;
            return true;
        }
        let gap: V3 = std::array::from_fn(|k| to[k] - self.at[k]);
        let far = len(gap);
        if far <= speed * dt {
            (self.at, self.there) = (to, Some(0.0));
            return true;
        }
        // Its way turned towards the spot, no further than it can turn in this time
        let way = self.vel.map(|v| v / len(self.vel).max(0.1));
        let want = gap.map(|v| v / far);
        let cos = (way[0] * want[0] + way[1] * want[1] + way[2] * want[2]).clamp(-1.0, 1.0);
        let off = cos.acos();
        let share = ((TURN + TURN_MORE * self.t) * dt / off.max(1e-4)).min(1.0);
        let mut new: V3 = if off > 3.1 {
            [way[1], -way[0], way[2]] // Right behind it: round to one side
        } else {
            let (a, b) = (((1.0 - share) * off).sin(), (share * off).sin());
            std::array::from_fn(|k| if off < 1e-3 { want[k] } else { way[k] * a + want[k] * b })
        };
        new = new.map(|v| v / len(new).max(1e-6));
        self.vel = new.map(|v| v * speed);
        for k in 0..3 {
            self.at[k] += self.vel[k] * dt;
        }
        false
    }

    /// One of the game's own that is at `at` now has hardly moved since: it has struck something. It hangs there for some
    /// frames while its blast goes off.
    pub fn stopped(&self, at: V3) -> bool {
        len(std::array::from_fn(|k| at[k] - self.at[k])) < 0.3 * self.went
    }

    /// One of the game's own that is at `at` now went through its spot, and on. (Not all of a Reaper's skin is solid.)
    pub fn slipped(&self, at: V3) -> bool {
        self.there.is_some_and(|t| t > SLIP_S) && !self.stopped(at)
    }

    /// How long it has flown (s).
    pub fn age(&self) -> f32 {
        self.t
    }

    /// It has flown for as long as it can.
    pub fn spent(&self) -> bool {
        self.t > SPENT_S
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 30.0;

    fn jet() -> Lies {
        Lies { at: [0.0, 0.0, 500.0], vel: [0.0, 170.0, 0.0], ..Default::default() }
    }

    #[test]
    fn it_gets_there_and_never_jumps() {
        for (x, z, l) in [(0.0, 700.0, jet()), (500.0, 100.0, jet()), (-900.0, 1500.0, jet()), (300.0, 60.0, Lies { at: [0.0, 700.0, 300.0], ..Default::default() })] {
            for side in [-1.0, 1.0] {
                let mut m = Flown::from(&l, Kind::Jet, side);
                let mut to = [x, 1400.0, z];
                let mut t = 0.0;
                loop {
                    to[0] += 6.0 * DT;
                    let was = m.at;
                    let there = m.step(DT, to);
                    t += DT;
                    assert!(len(std::array::from_fn(|k| m.at[k] - was[k])) < 12.0);
                    if there {
                        break;
                    }
                    assert!(t < 8.0, "{x} {z}: {m:?}");
                }
                assert_eq!(m.at, to);
            }
        }
    }

    #[test]
    fn one_that_meets_nothing_solid_goes_straight_on_and_is_known() {
        let to = [40.0, 900.0, 450.0];
        let mut m = Flown::from(&jet(), Kind::Jet, 1.0);
        let mut at = m.at;
        while !m.step(DT, to) {
            at = m.at;
            assert!(!m.slipped(at));
        }
        // The game moves it: through the skin, and on
        let way = m.vel;
        let (mut t, mut went) = (0.0, false);
        while !went {
            m.at = at;
            at = std::array::from_fn(|k| at[k] + way[k] * DT);
            went = m.slipped(at);
            m.at = at;
            m.step(DT, to);
            assert_eq!(m.vel, way);
            t += DT;
        }
        assert!((0.05..0.15).contains(&t), "{t}");
        // One that struck something hangs there: its own blast is about to come
        assert!(!m.slipped(m.at));
    }

    #[test]
    fn it_gives_up() {
        let mut m = Flown::from(&jet(), Kind::Jet, 1.0);
        let mut to = [0.0, 1000.0, 500.0];
        let mut t = 0.0;
        while !m.spent() {
            to[1] += 400.0 * DT;
            assert!(!m.step(DT, to));
            t += DT;
        }
        assert!((11.9..12.2).contains(&t), "{t}");
    }

    #[test]
    fn a_pilot_lets_two_go_one_after_the_other() {
        // The game lets one go in the frame it is told to, or a few frames later
        for late in [0, 1, 4] {
            let (mut s, mut t, mut pulls, mut off) = (Salvo::new(), 0.0, 0, Vec::new());
            while !s.over() {
                if s.pulls() {
                    pulls += 1;
                    if pulls > late {
                        (pulls, _) = (0, off.push(t));
                        s.off();
                    }
                }
                s.step(DT);
                t += DT;
                assert!(t < 3.0);
            }
            assert!(off.len() == 2 && s.left() == 0, "{late} frames late: {off:?}");
            assert!((off[1] - off[0] - PAIR_S - late as f32 * DT).abs() < 1.5 * DT, "{late} frames late: {off:?}");
        }
    }

    #[test]
    fn a_pilot_who_does_not_fire_is_given_up_on() {
        let (mut s, mut t) = (Salvo::new(), 0.0);
        while !s.over() {
            assert!(s.pulls());
            s.step(DT);
            t += DT;
        }
        assert!(s.left() == 2 && (0.5..1.5).contains(&t), "{t}");
        // One came, the other didn't
        let mut s = Salvo::new();
        s.off();
        while !s.over() {
            s.step(DT);
        }
        assert_eq!(s.left(), 1);
    }

    #[test]
    fn the_games_own_gets_as_far_as_it_is_aimed() {
        // Pushed along by the mod it is there before it goes off by itself, also when it has to turn for it
        for (deg, z) in [(0.0f32, 500.0), (40.0, 900.0), (-60.0, 200.0)] {
            let (sin, cos) = deg.to_radians().sin_cos();
            let far = (REACH_M * REACH_M - (z - 500.0f32).powi(2)).sqrt();
            let (mut m, to) = (Flown::off([3.0, 0.0, 499.0], &jet()), [far * sin, far * cos, z]);
            assert!((len(m.vel) - 170.0).abs() < 1.0, "it leaves as fast as its jet flies");
            let mut t = 0.0;
            while !m.step(DT, to) {
                t += DT;
                assert!(t < 5.0 - 0.15, "{deg} deg: {:.0} m short", len(std::array::from_fn(|k| to[k] - m.at[k])));
            }
        }
    }

    #[test]
    fn it_is_known_when_the_game_has_stopped_one() {
        let mut m = Flown::off([3.0, 0.0, 499.0], &jet());
        let to = [3.0, 1200.0, 480.0];
        for _ in 0..40 {
            assert!(!m.stopped(m.at.map(|c| c + 3.0)), "it moves");
            m.step(DT, to);
        }
        assert!(m.stopped(m.at) && m.stopped([m.at[0], m.at[1] + 0.2, m.at[2]]));
        // Just let go it may not have moved yet
        let m = Flown::off([3.0, 0.0, 499.0], &jet());
        assert!(!m.stopped(m.at));
    }

    /// How far `p` is to the right of an aircraft, ahead of it and over it, by its own axes.
    fn seen_from(l: &Lies, p: V3) -> V3 {
        let to: V3 = std::array::from_fn(|k| p[k] - l.at[k]);
        l.axes().map(|a| a[0] * to[0] + a[1] * to[1] + a[2] * to[2])
    }

    #[test]
    fn they_leave_from_where_they_hang() {
        // Level, and however it turns, climbs or dives
        for (pitch, roll, yaw) in [(0.0, 0.0, 0.0), (0.0, 1.2, 0.0), (-0.4, 0.0, 2.0), (0.5, -1.3, -2.5), (0.1, 0.9, 3.0)] {
            let l = Lies { pitch, roll, yaw, ..jet() };
            for (kind, hangs) in [(Kind::Jet, UNDER_WING), (Kind::Heli, IN_POD)] {
                for side in [-1.0, 1.0] {
                    let on = seen_from(&l, Flown::from(&l, kind, side).at);
                    let want = [side * hangs[0], hangs[1], hangs[2]];
                    assert!((0..3).all(|k| (on[k] - want[k]).abs() < 1e-3), "{kind:?} {side} {l:?}: {on:?}");
                }
            }
        }
    }

    #[test]
    fn right_is_right_and_up_is_up() {
        // Flying north: the right one to the east. Rolled to the right: that one lower. Heading 90 degrees to the left:
        // the right one to the north. Nose up: what is ahead is higher
        let (l, r) = (Flown::from(&jet(), Kind::Jet, -1.0).at, Flown::from(&jet(), Kind::Jet, 1.0).at);
        assert!(l[0] < -3.0 && r[0] > 3.0 && l[2] < 500.0 && (l[2] - r[2]).abs() < 0.01);
        let banked = Lies { roll: 0.8, ..jet() };
        assert!(Flown::from(&banked, Kind::Jet, 1.0).at[2] < Flown::from(&banked, Kind::Jet, -1.0).at[2] - 4.0);
        let west = Lies { yaw: std::f32::consts::FRAC_PI_2, ..jet() };
        assert!(Flown::from(&west, Kind::Jet, 1.0).at[1] > 3.0);
        assert!(Lies { pitch: 0.5, ..jet() }.spot([0.0, 10.0, 0.0])[2] > 504.0);
    }

    #[test]
    fn one_that_hovers_lets_it_go_ahead() {
        let l = Lies { at: [0.0, 0.0, 300.0], pitch: -0.1, yaw: 1.0, ..Default::default() };
        let m = Flown::from(&l, Kind::Heli, 1.0);
        let nose = l.axes()[1];
        assert!((0..3).all(|k| (m.vel[k] - 60.0 * nose[k]).abs() < 1e-3));
    }
}

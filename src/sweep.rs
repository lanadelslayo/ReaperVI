//! Where a beam runs over the ground, after Mass Effect 3.
//!
//! Measured in ME3's race to the Conduit in London (`BioD_End001_910RaceToConduit.pcc`), where Harbinger is as
//! tall as ours: a beam comes down 8 to 11 m short of Shepard or a Mako and runs over the ground at 7.4 to
//! 10.7 m/s to where they were. It doesn't home in on anybody.
//!
//! Until v0.11.2 the path was centred on the target in every frame, so half way through each burst the beam
//! met it wherever it went, at 57 m/s from the big two.

/// How fast a beam runs over the ground (m/s): the least and the most.
pub const SPEED: [f32; 2] = [7.4, 10.7];
/// How far short of its target it comes down (m).
pub const SHORT_M: [f32; 2] = [9.0, 14.0];
/// It runs away from the Reaper, this far off the line of fire at most (rad). So it comes at its target from
/// the front, and a miss goes by to one side. Across the line of fire, half the misses would land behind
/// somebody and still go through them on the way down, as the beams come in at a slant. It passes on the side
/// it turns to, or it would swing through them after it has gone by.
pub const TURN_RAD: f32 = 0.6;
/// How far to one side of the player it may pass (m), and of anybody else.
pub const MISS_M: f32 = 5.0;
pub const MISS_OTHERS_M: f32 = 2.0;
/// How far it strays from a straight line (m).
const STRAY_M: f32 = 0.9;
/// How quickly it follows a target that changes its speed or turns (m/s in a second). Somebody running or
/// driving on as they were is met, somebody who turns away or brakes isn't.
const FOLLOW: f32 = 2.5;
/// Nobody is taken to move faster than this (m/s): they were put somewhere else.
const FASTEST: f32 = 120.0;

type V2 = [f32; 2];

/// How far to the left of its target a beam passes that turns this way. `share`: 0 to 1, of the most.
pub fn miss(turn: f32, most: f32, share: f32) -> f32 {
    (most * share).copysign(turn)
}

/// Which way a beam from `from` runs over the ground at `at`.
pub fn axis(from: [f32; 3], at: [f32; 3], turn: f32) -> V2 {
    let (dx, dy) = (at[0] - from[0], at[1] - from[1]);
    let d = dx.hypot(dy).max(0.1);
    let (sin, cos) = turn.sin_cos();
    [(dx * cos - dy * sin) / d, (dx * sin + dy * cos) / d]
}

/// How fast something moves over the ground, from where it is in each frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pace {
    last: Option<V2>,
    pub vel: V2,
}

impl Pace {
    pub fn see(&mut self, dt: f32, at: V2) {
        if let Some(was) = self.last.filter(|_| dt > 0.0) {
            let now = [(at[0] - was[0]) / dt, (at[1] - was[1]) / dt];
            if now[0].hypot(now[1]) > FASTEST {
                self.vel = [0.0; 2];
            } else {
                let w = (dt / 0.25).min(1.0);
                self.vel = std::array::from_fn(|i| self.vel[i] + (now[i] - self.vel[i]) * w);
            }
        }
        self.last = Some(at);
    }
}

/// A shot at an aircraft: the beam comes in from well off it, and then meets it or passes beside it.
#[derive(Clone, Copy, Debug)]
pub struct AirShot {
    hits: bool,
    /// The side it comes from (rad, round the aircraft).
    turn: f32,
}

impl AirShot {
    /// How far off it starts (m), how long it takes to come in (s), and how far off a miss stays, less and more (m).
    const FROM_M: f32 = 38.0;
    const COMES_S: f32 = 0.9;
    const MISS_M: [f32; 2] = [23.0, 4.0];

    pub fn new(hits: bool, turn: f32) -> AirShot {
        AirShot { hits, turn }
    }

    /// How far across and how far over the aircraft it is aimed, `t` s after it was fired (m).
    pub fn off(&self, t: f32) -> [f32; 2] {
        let k = (t / Self::COMES_S).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        let to = if self.hits { 0.0 } else { Self::MISS_M[0] + Self::MISS_M[1] * (1.7 * t + self.turn).sin() };
        let r = Self::FROM_M + (to - Self::FROM_M) * k;
        let (sin, cos) = (self.turn + if self.hits { 0.0 } else { 0.25 * t }).sin_cos();
        [r * cos, r * sin]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Sweep {
    /// Where it takes its target to be, and how fast it takes that to move.
    at: V2,
    vel: V2,
    /// Which way it runs, how fast, how far along it is (0: level with the target) and where it stops.
    axis: V2,
    speed: f32,
    along: f32,
    stop: f32,
    /// How far to the side of the target it passes.
    miss: f32,
    t: f32,
    seed: f32,
}

impl Sweep {
    /// `short`: how far before the target it starts (m). It stays within `half` of it.
    #[allow(clippy::too_many_arguments)]
    pub fn new(at: V2, vel: V2, axis: V2, speed: f32, short: f32, half: f32, miss: f32, seed: f32) -> Self {
        Self { at, vel, axis, speed, along: -short.min(half), stop: half, miss, t: 0.0, seed }
    }

    /// Where the beam comes down now.
    pub fn point(&self) -> V2 {
        let a = self.t * 1.9 + self.seed * 31.0;
        let stray = STRAY_M * (0.65 * a.sin() + 0.35 * (a * 2.7 + 1.0).sin());
        let side = self.miss + stray;
        [
            self.at[0] + self.axis[0] * self.along - self.axis[1] * side,
            self.at[1] + self.axis[1] * self.along + self.axis[0] * side,
        ]
    }

    /// Moves on. `vel`: how fast its target really moves.
    pub fn step(&mut self, dt: f32, vel: V2) -> V2 {
        let d = [vel[0] - self.vel[0], vel[1] - self.vel[1]];
        let gap = d[0].hypot(d[1]);
        let share = if gap > FOLLOW * dt { FOLLOW * dt / gap } else { 1.0 };
        for i in 0..2 {
            self.vel[i] += d[i] * share;
            self.at[i] += self.vel[i] * dt;
        }
        self.along = (self.along + self.speed * dt).min(self.stop);
        self.t += dt;
        self.point()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// The nearest a beam gets to somebody whose place at `t` seconds is `them`, over a burst of 4.8 s.
    fn nearest(miss: f32, seed: f32, them: impl Fn(f32) -> V2) -> f32 {
        let mut pace = Pace::default();
        for k in 0..90 {
            pace.see(DT, them(k as f32 * DT));
        }
        let begin = 90.0 * DT;
        let mut s = Sweep::new(them(begin), pace.vel, [1.0, 0.0], 9.0, 11.0, 32.0, miss, seed);
        (1..288).map(|k| {
            let p = them(begin + k as f32 * DT);
            pace.see(DT, p);
            let q = s.step(DT, pace.vel);
            (p[0] - q[0]).hypot(p[1] - q[1])
        }).fold(f32::MAX, f32::min)
    }

    #[test]
    fn it_runs_as_fast_as_in_me3() {
        let mut s = Sweep::new([0.0; 2], [0.0; 2], [0.0, 1.0], 9.0, 11.0, 40.0, 0.0, 0.3);
        let from = s.point();
        assert!((from[1] + 11.0).abs() < 0.01);
        let to = (0..120).fold(from, |_, _| s.step(DT, [0.0; 2]));
        assert!((to[1] - from[1] - 18.0).abs() < 0.1, "{from:?} {to:?}");
    }

    #[test]
    fn it_meets_those_who_go_on_as_they_were() {
        for seed in [0.0, 0.2, 0.5, 0.9] {
            assert!(nearest(0.0, seed, |_| [40.0, 7.0]) < 1.2);
            assert!(nearest(0.0, seed, |t| [2.0, 7.0 * t]) < 1.5, "a runner");
            assert!(nearest(0.0, seed, |t| [30.0 * t, 5.0]) < 1.5, "a driver");
        }
    }

    #[test]
    fn it_can_be_dodged() {
        let begin = 1.5;
        for seed in [0.0, 0.2, 0.5, 0.9] {
            // Standing there, and off to the side (or back the way it comes) half a second into the burst
            assert!(nearest(0.0, seed, |t| [0.0, 6.0 * (t - begin - 0.5).max(0.0)]) > 2.5);
            // Running, and turning round
            assert!(nearest(0.0, seed, |t| [0.0, 6.0 * if t < begin + 0.3 { t } else { 2.0 * begin + 0.6 - t }]) > 4.0);
            // Driving, and braking hard
            let v = |t: f32| (30.0 * t).min(30.0 * begin + 30.0 * (t - begin) - 4.0 * (t - begin).max(0.0).powi(2));
            assert!(nearest(0.0, seed, |t| [5.0, v(t)]) > 2.0);
        }
    }

    #[test]
    fn it_misses_by_what_it_is_told() {
        for miss in [-5.0f32, -3.0, 3.0, 5.0] {
            let d = nearest(miss, 0.4, |_| [0.0, 0.0]);
            assert!((d - miss.abs()).abs() <= STRAY_M + 0.05, "{miss}: {d}");
        }
    }

    #[test]
    fn somebody_put_elsewhere_has_no_speed() {
        let mut p = Pace::default();
        p.see(DT, [0.0; 2]);
        p.see(DT, [900.0, 0.0]);
        assert_eq!(p.vel, [0.0; 2]);
    }

    /// How many bursts of 1000 hit somebody, and how many hurt them, from a muzzle `far` m off and `high` m up.
    /// `them`: their place `t` seconds into the burst (and before it), told which way the beam runs and which
    /// way is off its line.
    fn odds(far: f32, high: f32, fire_s: f32, them: impl Fn(f32, V2, V2) -> V2) -> [u32; 2] {
        use crate::harm::{Outcome, Pass};
        let mut seed = 7u32;
        let mut rand = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as f32 / (1 << 24) as f32
        };
        let mix = |r: [f32; 2], t: f32| r[0] + (r[1] - r[0]) * t;
        let mut n = [0; 2];
        for _ in 0..1000 {
            let (speed, short, turn, wobble) = (mix(SPEED, rand()), mix(SHORT_M, rand()), TURN_RAD * (rand() * 2.0 - 1.0), rand());
            let miss = miss(turn, MISS_M, rand());
            let from = [far * 0.6, -far * 0.8, high];
            let axis = axis(from, [0.0; 3], turn);
            let off = if miss > 0.0 { [axis[1], -axis[0]] } else { [-axis[1], axis[0]] };
            let mut pace = Pace::default();
            (-60..=0).for_each(|k| pace.see(DT, them(k as f32 * DT, axis, off)));
            let mut s = Sweep::new(them(0.0, axis, off), pace.vel, axis, speed, short, speed * fire_s - short, miss, wobble);
            let mut pass = Pass::default();
            let steps = (fire_s / DT) as i32;
            for k in 1..=steps {
                let p = them(k as f32 * DT, axis, off);
                pace.see(DT, p);
                let q = s.step(DT, pace.vel);
                let body = [p[0], p[1], 1.0];
                match pass.see(crate::reaper::seg_seg_dist(body, body, from, [q[0], q[1], 0.0]), 1.0, k == steps) {
                    Some(Outcome::Hit) => n[0] += 1,
                    Some(Outcome::Near(..)) => n[1] += 1,
                    None => {}
                }
            }
        }
        n
    }

    #[test]
    fn a_shot_that_hits_gets_there() {
        for k in 0..40 {
            let shot = AirShot::new(true, k as f32 * 0.17);
            let off = |t: f32| shot.off(t)[0].hypot(shot.off(t)[1]);
            // It can be seen coming
            assert!((30.0..=45.0).contains(&off(0.0)), "{}", off(0.0));
            assert!(off(0.5) > 2.0, "{}", off(0.5));
            assert!((120..500).all(|i| off(i as f32 / 100.0) < 2.0));
        }
    }

    #[test]
    fn a_shot_that_misses_stays_off() {
        for k in 0..40 {
            let shot = AirShot::new(false, k as f32 * 0.17);
            let off = |t: f32| shot.off(t)[0].hypot(shot.off(t)[1]);
            assert!((30.0..=45.0).contains(&off(0.0)), "{}", off(0.0));
            assert!((0..500).all(|i| off(i as f32 / 100.0) > 15.0));
            // But near enough to look meant for it
            assert!((150..500).all(|i| off(i as f32 / 100.0) < 30.0));
            // And it moves on smoothly
            assert!((0..500).all(|i| (off(i as f32 / 100.0) - off(i as f32 / 100.0 + 0.01)).abs() < 1.0));
        }
    }

    #[test]
    fn moving_out_of_the_way_pays() {
        // The Destroyer near and far, and the big two
        for (far, high, fire_s) in [(110.0, 52.0, 3.4), (270.0, 50.0, 3.4), (500.0, 400.0, 4.8), (1100.0, 400.0, 4.8)] {
            let odds = |them: &dyn Fn(f32, V2, V2) -> V2| odds(far, high, fire_s, them);
            let still = odds(&|_, _, _| [0.0, 0.0]);
            let on = odds(&|t, _, _| [0.0, 6.0 * t]);
            // 0.7 s to see where it comes down, then a run: off its line, blindly to one side, or straight away
            let run = |t: f32, way: V2| way.map(|w| w * 6.0 * (t - 0.7).max(0.0));
            let aside = odds(&|t, _, off| run(t, off));
            let blind = odds(&|t, a, _| run(t, [-a[1], a[0]]));
            let away = odds(&|t, a, _| run(t, a));
            println!("{far} m off, {high} m up, {fire_s} s, [hit, hurt] of 1000: still {still:?}, running on {on:?}, off its line {aside:?}, blindly {blind:?}, away {away:?}");
            assert!((180..=450).contains(&still[0]) && (150..=500).contains(&on[0]), "{still:?} {on:?}");
            assert!(aside[0] < 80, "{aside:?}");
        }
    }
}

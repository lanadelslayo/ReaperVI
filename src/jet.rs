//! How a jet of the military flies: down at a Reaper from high up, firing on its way in, then up and past it, round,
//! and in again. Only the sums; `military.rs` has the jets themselves.
//!
//! It is held up and turned by its wings alone: they pull it the way its top points, up to six times its weight. So
//! to turn it has to roll first, a dive makes it faster and a climb slower, and its nose is a little ahead of where
//! it flies, the more so the harder it pulls. (Until 2026-12-29 it kept its height and its speed, and looked like it.)

use std::f32::consts::TAU;

use crate::flight::{wrap, Lies, Subject};

type V3 = [f32; 3];

const G: f32 = 9.81;
/// Its speed on the level (m/s): slow for a jet, but it has to be seen, and to turn within a mile or so.
const SPEED: f32 = 170.0;
/// How soon it gets back to that (1/s), and what pulling costs it (m/s2 for each time its weight, squared).
const THRUST: f32 = 0.15;
const DRAG: f32 = 0.12;
/// The most its wings carry (in times its weight), how much of that at most to go up, how soon they do (s), and how
/// fast that changes at most (1/s).
const LIFT: f32 = 6.0;
const LIFT_UP: f32 = 4.5;
const LIFT_S: f32 = 0.25;
const LIFT_MORE: f32 = 6.0;
/// It turns as hard as one does on the level at this bank (rad).
const BANK: f32 = 1.31;
/// How fast it rolls at most (rad/s), and how soon it gets to that and stops again (rad/s2).
const ROLL: f32 = 2.2;
const ROLL_UP: f32 = 5.0;
/// The steepest it climbs or dives (rad).
const CLIMB: f32 = 0.5;
const DIVE: f32 = 0.42;
/// To get its nose down it rolls onto its back and pulls this hard (in times its weight), as pilots do: letting go
/// would take it for ever. It does so once it is this far off the way it wants to fly, until it is as near as this
/// (rad); what is left goes by as it rolls back.
const OVER: f32 = 2.4;
const OVER_FROM: f32 = 0.22;
const OVER_TO: f32 = 0.15;
/// It comes in this much higher than where it fires from (m), down a line this steep (rad).
const PERCH_M: f32 = 300.0;
const LINE: f32 = 0.3;
/// Over what stands below it stops sinking no harder than this (m/s2).
const CATCH: f32 = 7.0;
/// It lets its missiles go this far from the middle of a big one, and of a Destroyer (m). From 1500 m, as it was until
/// 2026-12-29, most of what can be seen of a big one is further off than they get (`missile::REACH_M`).
const FIRE_M: [f32; 2] = [1350.0, 700.0];
/// How squarely it has to fly at it for that (cosine): not yet past it will do. The missiles find their own way, and
/// with another Reaper beside it the jet may have to pass wide.
const FACES: f32 = 0.1;
/// Past it, it flies on until it is this far off, then turns back.
const ROUND_M: [f32; 2] = [1800.0, 1400.0];
/// It passes at this many times the room a Reaper needs, and no nearer than this (m).
const ASIDE: f32 = 1.25;
const ASIDE_M: f32 = 300.0;
/// How far out one appears (m).
const FROM_M: f32 = 2600.0;
/// Over what stands below (m), how far ahead it looks for that (s), and how often it looks and thinks again (s).
const OVER_M: f32 = 75.0;
const AHEAD_S: f32 = 11.0;
const THINK_S: f32 = 0.25;
/// The jets fly this far over each other (m).
const APART_M: f32 = 45.0;

fn gap(a: V3, b: V3) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn big(sub: &Subject) -> bool {
    sub.s > 2.0
}

fn of(sub: &Subject, by: [f32; 2]) -> f32 {
    by[!big(sub) as usize]
}

/// How far from its middle it passes a Reaper (m).
fn aside(sub: &Subject) -> f32 {
    (sub.clear_m() * ASIDE).max(ASIDE_M)
}

/// How high jet `nth` is when it fires at a Reaper: over the news helicopters, and over a Destroyer. (It still sinks
/// a little before it is on its way up.)
fn low(sub: &Subject, nth: usize) -> f32 {
    sub.at[2] + if big(sub) { 80.0 } else { 500.0 } * sub.s + 70.0 + APART_M * nth as f32
}

/// Where the `nth` jet that is to attack the first of `all` appears: far from the player, with none in its way.
pub fn come_from(all: &[Subject], player: V3, nth: usize) -> V3 {
    let to = all[0];
    let mut best = (f32::MIN, to.at);
    for i in 0..32 {
        let (sin, cos) = ((i as f32 / 32.0 + 0.13 * nth as f32) * TAU).sin_cos();
        let at = [to.at[0] - sin * FROM_M, to.at[1] + cos * FROM_M, low(&to, nth) + PERCH_M];
        let mut good = gap(at, player).min(4000.0) - 200.0 * ((i * 7 + nth * 11) % 5) as f32;
        for o in &all[1..] {
            for k in 0..=10 {
                let p = std::array::from_fn(|n| at[n] + (to.at[n] - at[n]) * k as f32 / 10.0);
                good -= (aside(o) + 100.0 - gap(p, o.at)).max(0.0) * 3.0;
            }
        }
        if good > best.0 {
            best = (good, at);
        }
    }
    best.1
}

/// What it is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Leg {
    /// On its way to the Reaper, or turning back to it.
    In,
    /// It has fired, coming this way (a unit vector), and flies on past it.
    Out([f32; 2]),
    /// Away for good, this way.
    Home([f32; 2]),
}

pub struct Jet {
    pub lies: Lies,
    nth: usize,
    leg: Leg,
    /// The bank it wants, no lower than this, and when it thinks again (s).
    bank: f32,
    floor: f32,
    think_t: f32,
    /// The way it flies, which its nose is a little off: heading, and up or down (rad).
    yaw: f32,
    climb: f32,
    speed: f32,
    /// How far it is rolled to the right (rad), and how fast it rolls (rad/s).
    roll: f32,
    rolls: f32,
    /// What its wings carry (in times its weight).
    lift: f32,
    /// It is on its back, or nearly, to get its nose down.
    over: bool,
}

impl Jet {
    /// At `at`, on its way to `sub`.
    pub fn towards(at: V3, sub: &Subject, nth: usize) -> Jet {
        let yaw = (-(sub.at[0] - at[0])).atan2(sub.at[1] - at[1]);
        let vel = [-yaw.sin() * SPEED, yaw.cos() * SPEED, 0.0];
        Jet {
            lies: Lies { at, vel, yaw, ..Default::default() },
            nth,
            leg: Leg::In,
            bank: 0.0,
            floor: f32::MIN,
            think_t: 0.0,
            yaw,
            climb: 0.0,
            speed: SPEED,
            roll: 0.0,
            rolls: 0.0,
            lift: 1.0,
            over: false,
        }
    }

    /// Flies on for `dt` s. `sub` is the Reaper it attacks, `all` every one that is out; `leave`: it flies out and
    /// away. `top` is how high what stands at (x, y) is. True in the moment it fires.
    pub fn fly(&mut self, dt: f32, sub: &Subject, all: &[Subject], leave: bool, top: &mut dyn FnMut(f32, f32) -> f32) -> bool {
        let far = gap(self.lies.at, sub.at);
        let ahead = [-self.yaw.sin(), self.yaw.cos()];
        let to = [(sub.at[0] - self.lies.at[0]) / far.max(0.1), (sub.at[1] - self.lies.at[1]) / far.max(0.1)];
        let faces = ahead[0] * to[0] + ahead[1] * to[1];
        let mut fires = false;
        match self.leg {
            Leg::Home(_) => {}
            // Straight on if it is past it, or else past it first
            _ if leave => self.leg = Leg::Home(ahead),
            Leg::In if far < of(sub, FIRE_M) && faces > FACES => {
                self.leg = Leg::Out(to);
                fires = true;
            }
            Leg::Out(_) if far > of(sub, ROUND_M) && faces < 0.0 => self.leg = Leg::In,
            _ => {}
        }

        self.think_t -= dt;
        if self.think_t <= 0.0 {
            self.think_t = THINK_S;
            self.think(sub, all, top);
        }
        let climb = self.slope(sub, far, faces);
        self.pull(dt, climb);
        fires
    }

    /// How steeply it wants to climb or dive now (rad). `far`: how far from the middle of the Reaper it is (m), `faces`:
    /// how squarely it flies at it (cosine).
    fn slope(&self, sub: &Subject, far: f32, faces: f32) -> f32 {
        let (z, low) = (self.lies.at[2], low(sub, self.nth));
        // In along a line that comes down to where it fires; anywhere else high up
        let line = low + (far - of(sub, FIRE_M)) * LINE.tan();
        let dives = self.leg == Leg::In && faces > 0.0 && line < low + PERCH_M;
        let (to, along) = if dives { (line, -LINE) } else { (low + PERCH_M, 0.0) };
        let want = (along + (to.max(self.floor) - z) * 0.35 / self.speed).clamp(-DIVE, CLIMB);
        // No faster down than it can stop at over what stands below
        let sink = (2.0 * CATCH * (z - self.floor).max(0.0)).sqrt();
        want.max(-(sink / self.speed).min(1.0).asin())
    }

    /// One step of its flight, turning as hard as `self.bank` says and on its way to climb this steeply.
    fn pull(&mut self, dt: f32, climb: f32) {
        // What its wings are to do, up and to the right (in times its weight). It rolls so that its top points there
        let off = climb - self.climb;
        self.over = off < if self.over { -OVER_TO } else { -OVER_FROM };
        let up = if self.over { -OVER } else { (self.climb.cos() + off * 1.2 * self.speed / G).clamp(0.3, LIFT_UP) };
        let right = self.bank.tan();
        // (Onto its back by the side it is on already)
        let to = right + if self.over { 0.3f32.copysign(if right.abs() > 0.2 { right } else { self.roll }) } else { 0.0 };
        let off = wrap(to.atan2(up.max(if self.over { -OVER } else { 0.6 })) - self.roll);
        self.rolls += ((off * ROLL).clamp(-ROLL, ROLL) - self.rolls).clamp(-ROLL_UP * dt, ROLL_UP * dt);
        self.roll = wrap(self.roll + self.rolls * dt);
        // Until it is there, they carry only what lies the way its top points
        let (sin, cos) = self.roll.sin_cos();
        let carry = (up * cos + right * sin).clamp(0.0, LIFT);
        self.lift += ((carry - self.lift) / LIFT_S).clamp(-LIFT_MORE, LIFT_MORE) * dt;
        self.climb = (self.climb + (self.lift * cos - self.climb.cos()) * G / self.speed * dt).clamp(-0.7, 0.7);
        // (Rolled to the right it turns to the right, and there headings are less)
        self.yaw = wrap(self.yaw - self.lift * sin * G / (self.speed * self.climb.cos()) * dt);
        self.speed += ((SPEED - self.speed) * THRUST - G * self.climb.sin() - DRAG * (self.lift - 1.0).powi(2)) * dt;

        let flies = Lies { pitch: self.climb, roll: self.roll, yaw: self.yaw, ..self.lies };
        let [right, way, top] = flies.axes();
        let l = &mut self.lies;
        l.vel = way.map(|c| c * self.speed);
        for k in 0..3 {
            l.at[k] += l.vel[k] * dt;
        }
        // Its nose is off that way by what its wings need to carry so much
        let (sin, cos) = (0.015 + 0.017 * self.lift).sin_cos();
        let nose: V3 = std::array::from_fn(|k| way[k] * cos + top[k] * sin);
        let over = top[2] * cos - way[2] * sin;
        l.pitch = nose[2].clamp(-1.0, 1.0).asin();
        l.yaw = (-nose[0]).atan2(nose[1]);
        l.roll = (-right[2]).atan2(over);
    }

    /// Where it wants to get to.
    fn goal(&self, sub: &Subject) -> [f32; 2] {
        let at = self.lies.at;
        // Beside the Reaper, on the side its nose is on already
        let beside = |u: [f32; 2], on: f32| {
            let nose = [-self.yaw.sin(), self.yaw.cos()];
            let off = [sub.at[0] - at[0], sub.at[1] - at[1]];
            let side = if (off[0] * nose[1] - off[1] * nose[0]) > 0.0 { -1.0 } else { 1.0 };
            let r = aside(sub) * side;
            [sub.at[0] + u[1] * r + u[0] * on, sub.at[1] - u[0] * r + u[1] * on]
        };
        match self.leg {
            Leg::In => {
                let far = gap(at, sub.at).max(0.1);
                beside([(sub.at[0] - at[0]) / far, (sub.at[1] - at[1]) / far], 0.0)
            }
            Leg::Out(u) => beside(u, 2.0 * of(sub, ROUND_M)),
            Leg::Home(u) => [at[0] + u[0] * 5000.0, at[1] + u[1] * 5000.0],
        }
    }

    /// Weighs a turn of every size to either side, followed by straight flight, and takes the best: short, and clear
    /// of all Reapers. Also looks how high what lies ahead is.
    fn think(&mut self, sub: &Subject, all: &[Subject], top: &mut dyn FnMut(f32, f32) -> f32) {
        const STEP_M: f32 = 90.0;
        const LONG_M: f32 = 2600.0;
        let l = self.lies;
        let goal = self.goal(sub);
        // (It has to roll first, so its turns are a little wider)
        let radius = self.speed * self.speed / (G * BANK.tan()) * 1.06;
        let mut best = (f32::MAX, 0.0f32);
        for side in [1.0f32, -1.0] {
            for i in 0..=30 {
                let turn = i as f32 / 30.0 * TAU * 0.92;
                if turn == 0.0 && side < 0.0 {
                    continue;
                }
                let (mut p, mut yaw, mut flown, mut bad) = ([l.at[0], l.at[1]], self.yaw, 0.0, 0.0f32);
                let rolls = self.speed * ((self.roll - side * BANK * (turn > 0.0) as u32 as f32).abs() / ROLL + ROLL / ROLL_UP) * 0.5;
                let bow = radius * turn;
                let mut done = f32::MAX;
                while flown < (rolls + bow + 500.0).max(LONG_M) {
                    if flown >= rolls && flown < rolls + bow {
                        yaw -= side * (STEP_M / radius).min(turn);
                    }
                    p = [p[0] - yaw.sin() * STEP_M, p[1] + yaw.cos() * STEP_M];
                    flown += STEP_M;
                    for o in all {
                        let room = o.clear_m() + 0.6 * (aside(o) - o.clear_m());
                        // What is far ahead may still be avoided later
                        bad += (room - gap([p[0], p[1], 0.0], o.at)).max(0.0) / o.clear_m() * (6000.0 / (1.0 + flown / 900.0));
                    }
                    // From the end of its turn on: how much further, and how much of a turn, to where it wants to go
                    if flown >= rolls + bow && done == f32::MAX {
                        let to = [goal[0] - p[0], goal[1] - p[1]];
                        let off = wrap((-to[0]).atan2(to[1]) - yaw).abs();
                        done = flown + to[0].hypot(to[1]) + off * radius * 1.3;
                    }
                }
                let cost = done + bad;
                if cost < best.0 {
                    // A small turn is flown with little bank
                    best = (cost, side * BANK * (turn / 0.35).min(1.0));
                }
            }
        }
        self.bank = best.1;

        // What it will be over, whichever way it turns
        let mut high = f32::MIN;
        for bend in [-1.0f32, 0.0, 1.0] {
            let rate = -G * self.lift * self.roll.sin() / self.speed + bend * 0.05;
            let (mut p, mut yaw) = ([l.at[0], l.at[1]], self.yaw);
            for _ in 0..(AHEAD_S * SPEED / 24.0) as usize {
                yaw += rate * 24.0 / SPEED;
                p = [p[0] - yaw.sin() * 24.0, p[1] + yaw.cos() * 24.0];
                high = high.max(top(p[0], p[1]));
            }
        }
        self.floor = high + OVER_M;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::tests::{flat, town};

    const DT: f32 = 1.0 / 30.0;

    fn gap(a: V3, b: V3) -> f32 {
        (a[0] - b[0]).hypot(a[1] - b[1])
    }

    /// Flies one at the first of `all`, which walks, for `secs` s, or leaves after `stay` s. Gives each moment to `see`.
    fn fly(all: &[Subject], nth: usize, secs: f32, stay: f32, top: fn(f32, f32) -> f32, mut see: impl FnMut(f32, &Jet, &[Subject], bool)) {
        let mut all = all.to_vec();
        let mut j = Jet::towards(come_from(&all, [300.0, 200.0, 5.0], nth), &all[0], nth);
        for i in 0..(secs / DT) as usize {
            let t = i as f32 * DT;
            all[0].at[0] += 3.0 * all[0].s.sqrt() * DT;
            let sub = all[0];
            let fires = j.fly(DT, &sub, &all, t >= stay, &mut |x, y| top(x, y));
            see(t, &j, &all, fires);
        }
    }

    /// Alone, and with another one beside it.
    fn cases() -> Vec<Vec<Subject>> {
        let one = |s: f32, x: f32, y: f32| Subject { at: [x, y, 5.0], s };
        let (big, small) = (6.25, 0.5);
        vec![
            vec![one(big, 0.0, 0.0)],
            vec![one(small, 0.0, 0.0)],
            vec![one(big, 0.0, 0.0), one(big, 1500.0, 1400.0)],
            vec![one(big, 0.0, 0.0), one(small, -1300.0, 200.0)],
            vec![one(small, 0.0, 0.0), one(big, 0.0, 1300.0)],
            vec![one(small, 0.0, 0.0), one(small, 400.0, -100.0)],
        ]
    }

    #[test]
    fn it_comes_back_and_fires_again() {
        for (c, all) in cases().iter().enumerate() {
            for nth in 0..4 {
                let (mut last, mut runs, mut worst) = (None, 0, 0.0f32);
                fly(all, nth, 240.0, f32::MAX, flat, |t, j, all, fires| {
                    if fires {
                        let far = gap(j.lies.at, all[0].at);
                        assert!(far < if all[0].s > 2.0 { 1351.0 } else { 701.0 } && far > all[0].clear_m(), "{far}");
                        if let Some(was) = last.replace(t) {
                            assert!(t - was > 20.0, "case {c} #{nth}: again after {:.0} s", t - was);
                            worst = worst.max(t - was);
                        }
                        runs += 1;
                    }
                });
                println!("case {c} #{nth}: {runs} runs in 240 s, at most {worst:.0} s apart");
                // (Beside another one it may have to go round)
                assert!(worst < if all.len() == 1 { 45.0 } else { 75.0 } && runs >= if all.len() == 1 { 5 } else { 3 }, "case {c} #{nth}: {runs} runs, {worst:.0} s");
            }
        }
    }

    #[test]
    fn it_keeps_clear() {
        for (c, all) in cases().iter().enumerate() {
            for nth in 0..4 {
                let mut near = f32::MAX;
                fly(all, nth, 240.0, f32::MAX, town, |t, j, all, _| {
                    for sub in all {
                        let k = gap(j.lies.at, sub.at) / sub.clear_m();
                        assert!(k > 1.0, "case {c} #{nth} at {t:.0} s: {k:.2} of its room");
                        near = near.min(k);
                    }
                    let high = town(j.lies.at[0], j.lies.at[1]);
                    assert!(j.lies.at[2] > high + 40.0, "case {c} #{nth} at {t:.0} s: {:.0} over {high:.0}", j.lies.at[2]);
                });
                println!("case {c} #{nth}: nearest {near:.2} of its room");
            }
        }
    }

    #[test]
    fn it_flies_like_a_jet() {
        for all in cases() {
            let mut was: Option<(Lies, [f32; 3])> = None;
            let (mut slow, mut fast, mut over) = (f32::MAX, 0.0f32, 0.0f32);
            fly(&all, 1, 200.0, f32::MAX, town, |t, j, _, _| {
                let l = j.lies;
                let speed = l.vel[0].hypot(l.vel[1]).hypot(l.vel[2]);
                (slow, fast, over) = (slow.min(speed), fast.max(speed), over.max(l.roll.abs()));
                let turns = was.map_or([0.0; 3], |(w, _)| [(l.pitch, w.pitch), (l.roll, w.roll), (l.yaw, w.yaw)].map(|(a, b)| wrap(a - b) / DT));
                if let Some((w, before)) = was {
                    let moved = gap(l.at, w.at).hypot(l.at[2] - w.at[2]);
                    assert!((moved - speed * DT).abs() < 0.3, "{moved}");
                    // Nothing snaps: how fast it turns about any axis changes smoothly
                    assert!(turns.iter().all(|r| r.abs() < 2.6), "at {t:.1} s: {turns:?}");
                    if t > 0.1 {
                        assert!((0..3).all(|k| (turns[k] - before[k]).abs() < 9.0 * DT), "at {t:.1} s: {turns:?} after {before:?}");
                    }
                    // Only its wings and its weight bend its way, and they pull it to where its top points
                    let force: V3 = std::array::from_fn(|k| (l.vel[k] - w.vel[k]) / DT / G + if k == 2 { 1.0 } else { 0.0 });
                    let [right, _, top] = l.axes();
                    let on = |a: V3| a[0] * force[0] + a[1] * force[1] + a[2] * force[2];
                    assert!(on(right).abs() < 0.35 && (-0.2..6.3).contains(&on(top)), "at {t:.1} s: {:.2} aside, {:.2} up", on(right), on(top));
                }
                was = Some((l, turns));
            });
            println!("{slow:.0} to {fast:.0} m/s, rolled {over:.1} at most");
            assert!(over > 2.0, "it never rolled over to get its nose down: {over}");
            assert!(slow > 135.0 && fast < 215.0 && fast - slow > 15.0, "{slow} {fast}");
        }
    }

    #[test]
    fn it_dives_at_it_and_pulls_up() {
        for (c, all) in cases().iter().enumerate() {
            for nth in 0..4 {
                let (mut last, mut climbs, mut dives, mut runs) = (None, 0, 0, 0);
                let (mut best, mut top) = (0.0f32, 0.0f32);
                fly(all, nth, 240.0, f32::MAX, flat, |t, j, _, fires| {
                    let slope = (j.lies.vel[2] / j.speed).asin();
                    if let Some((when, z)) = last {
                        best = best.max(slope);
                        top = top.max(j.lies.at[2] - z);
                        if t - when > 12.0 {
                            climbs += (best > 0.3 && top > 200.0) as u32;
                            (last, best, top) = (None, 0.0, 0.0);
                        }
                    }
                    if fires {
                        runs += 1;
                        dives += (slope < -0.15) as u32;
                        last = Some((t, j.lies.at[2]));
                    }
                });
                println!("case {c} #{nth}: {runs} runs, {dives} in a dive, {climbs} up and away after it");
                // (With another beside it, it may have to come round a bend)
                let most = if all.len() == 1 { runs } else { runs / 2 };
                assert!(dives >= most && climbs + 1 >= most, "case {c} #{nth}: {runs} runs, {dives} dives, {climbs} climbs");
            }
        }
    }

    /// Prints how it flies: `cargo test trace -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn trace() {
        for all in cases().iter().take(2) {
            let mut n = 0;
            fly(all, 0, 100.0, f32::MAX, flat, |t, j, all, fires| {
                n += 1;
                if fires || n % 45 == 0 {
                    let (l, low) = (j.lies, low(&all[0], 0));
                    println!(
                        "{t:5.1} s {} {:5.0} m off, {:4.0} m over low, {:3.0} m/s, climbs {:5.2}, rolled {:5.2}, lift {:4.1} | nose {:5.2} {:5.2} {:5.2}{}",
                        ["In ", "Out"][matches!(j.leg, Leg::Out(_)) as usize], gap(l.at, all[0].at), l.at[2] - low, j.speed, j.climb, j.roll, j.lift,
                        l.pitch, l.roll, l.yaw, if fires { "  FIRES" } else { "" }
                    );
                }
            });
        }
    }

    #[test]
    fn it_leaves() {
        for all in cases() {
            for stay in [5.0, 21.0, 38.0, 55.0] {
                let mut far = 0.0;
                fly(&all, 0, stay + 32.0, stay, flat, |t, j, all, fires| {
                    assert!(t < stay || !fires);
                    assert!(all.iter().all(|s| gap(j.lies.at, s.at) > s.clear_m()));
                    far = gap(j.lies.at, all[0].at);
                });
                assert!(far > 3000.0, "{far:.0} m");
            }
        }
    }
}

//! How a helicopter flies: where round a Reaper it films from, how it gets there, and how it and a jet fall. Only
//! the sums; `news.rs` and `military.rs` have the aircraft themselves, and `jet.rs` how a jet flies.
//!
//! It keeps to the side of the Reaper the player is on, drifting to and fro along an arc round it (round and
//! round a small one), nose towards what it films, and leans the way a helicopter has to: forward into its
//! speed and into what turns it. World metres, seconds and radians; heading 0 is +Y, and to the left is more.

use std::f32::consts::{PI, TAU};

type V3 = [f32; 3];

const G: f32 = 9.81;
/// The most it speeds up or slows down along the ground and up or down (m/s2).
const ACC: f32 = 5.0;
const ACC_UP: f32 = 3.0;
/// Its top speed along the ground, and up or down (m/s).
const FAST: f32 = 62.0;
const CLIMB: f32 = 11.0;
/// How hard the air holds it back, for each m/s (m/s2): it flies this much nose-down.
const DRAG: f32 = 0.055;
/// The most it turns (rad/s) and leans (rad), and how long it takes over leaning (s).
const TURN: f32 = 0.7;
const LEAN: f32 = 0.45;
const LEAN_S: f32 = 0.7;
/// How far ahead it looks for what it has to fly over (s), how often (s), and how high over it it keeps (m).
const AHEAD_S: f32 = 14.0;
const LOOK_S: f32 = 0.25;
const OVER_ROOFS_M: f32 = 45.0;

pub fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

/// A Reaper, as a helicopter sees it.
#[derive(Clone, Copy, Debug)]
pub struct Subject {
    /// Where it stands, on the ground.
    pub at: V3,
    /// Its scale (1 = 320 m tall).
    pub s: f32,
}

impl Subject {
    pub fn big(&self) -> bool {
        self.s > 2.0
    }
    /// How far from its middle nothing of it reaches at the height they fly (m).
    pub fn clear_m(&self) -> f32 {
        if self.big() { 112.0 * self.s } else { 190.0 * self.s }
    }
    /// How high over its ground they film it from (m).
    fn height(&self) -> f32 {
        if self.big() { 40.0 * self.s } else { 250.0 * self.s }
    }
    /// Where they point their cameras: the middle of the body.
    pub fn face(&self) -> V3 {
        [self.at[0], self.at[1], self.at[2] + if self.big() { 110.0 } else { 180.0 } * self.s]
    }
}

/// Where the player is, as seen from a Reaper: which way (a heading) and how far. The way is followed no faster
/// than a helicopter can fly round after it: under a Reaper, a few steps take the player to its other side.
#[derive(Clone, Copy, Debug, Default)]
pub struct Side(Option<[f32; 2]>);

impl Side {
    pub fn follow(&mut self, dt: f32, sub: &Subject, player: V3) -> [f32; 2] {
        let to = [player[0] - sub.at[0], player[1] - sub.at[1]];
        let off = to[0].hypot(to[1]);
        let way = (-to[0]).atan2(to[1]);
        let now = match self.0 {
            None => [way, off],
            Some([was, far]) => {
                let most = 14.0 / sub.clear_m() * dt;
                [wrap(was + wrap(way - was).clamp(-most, most)), far + (off - far).clamp(-14.0 * dt, 14.0 * dt)]
            }
        };
        *self.0.insert(now)
    }
}

/// Where helicopter `nth` films from, `t` s into its round, with the player on this `side` of the Reaper.
pub fn film_from(sub: &Subject, side: [f32; 2], nth: usize, t: f32) -> V3 {
    let [side, off] = side;
    // One goes round the other way
    let way = if nth % 2 == 0 { 1.0 } else { -1.0 };
    let (r, round) = if sub.big() {
        // Between it and the player where there is room, so that they pass overhead; to and fro, at some
        // 22 m/s in the middle of it
        let r = (off * 0.72).clamp(sub.clear_m(), sub.clear_m() * 1.5) + 45.0 * nth as f32;
        let most = 1.05;
        (r, side + way * most * (22.0 / (r * most) * t + 0.9 * nth as f32).sin())
    } else {
        // Round and round, so it matters little where the player is
        let r = sub.clear_m() * 1.5 + 40.0 * nth as f32;
        (r, way * (15.0 / r * t) + 2.4 * nth as f32)
    };
    let z = sub.at[2] + sub.height() + 38.0 * nth as f32 + 9.0 * (0.11 * t + nth as f32).sin();
    [sub.at[0] - round.sin() * r, sub.at[1] + round.cos() * r, z]
}

/// Where helicopter `nth` of the military attacks from, `t` s into its round, with the player on this `side`: outside
/// of the news helicopters round a Destroyer, over them at a big one, and under the jets at both.
pub fn attack_from(sub: &Subject, side: [f32; 2], nth: usize, t: f32) -> V3 {
    let way = if nth % 2 == 0 { 1.0 } else { -1.0 };
    let (r, high) = if sub.big() { (1.35, 66.0) } else { (3.25, 340.0) };
    let r = sub.clear_m() * r + 65.0 * nth as f32;
    // To and fro on the player's side, at some 14 m/s in the middle of it
    let round = side[0] + way * (0.35 + 0.6 * (14.0 / (r * 0.6) * t).sin());
    let z = sub.at[2] + high * sub.s + 5.0 * (0.13 * t + 2.0 * nth as f32).sin();
    [sub.at[0] - round.sin() * r, sub.at[1] + round.cos() * r, z]
}

/// Where one that is to film from `to` comes from: far from the player, who shouldn't see it appear, clear of
/// the Reapers and with none of them in its way if that can be had, and over all that stands on the way.
pub fn come_from(to: V3, player: V3, all: &[Subject], top: &mut dyn FnMut(f32, f32) -> f32) -> V3 {
    const FROM_M: f32 = 1100.0;
    let far = |a: V3, b: V3| (a[0] - b[0]).hypot(a[1] - b[1]);
    let mut best = (f32::MIN, to);
    for i in 0..32 {
        let (sin, cos) = (i as f32 / 32.0 * TAU).sin_cos();
        let at = [to[0] - sin * FROM_M, to[1] + cos * FROM_M, to[2] + 30.0];
        let mut good = far(at, player).min(1500.0);
        for sub in all {
            good -= (sub.clear_m() * 1.25 - far(at, sub.at)).max(0.0) * 10.0;
        }
        if way_round(at, to, all) != to {
            good -= 350.0;
        }
        if good > best.0 {
            best = (good, at);
        }
    }
    let mut at = best.1;
    for i in 0..=(FROM_M / 12.0) as usize {
        let k = i as f32 * 12.0 / FROM_M;
        at[2] = at[2].max(top(at[0] + (to[0] - at[0]) * k, at[1] + (to[1] - at[1]) * k) + OVER_ROOFS_M);
    }
    at
}

/// Where one that leaves flies to from `at`: far away from `from`.
pub fn way_out(at: V3, from: V3) -> V3 {
    let off = (at[0] - from[0]).hypot(at[1] - from[1]).max(1.0);
    let out = [0, 1].map(|k| at[k] + (at[k] - from[k]) / off * 4000.0);
    [out[0], out[1], at[2] + 60.0]
}

/// A helicopter in the air.
#[derive(Clone, Copy, Debug, Default)]
pub struct Flight {
    pub at: V3,
    pub vel: V3,
    /// Nose up, right side down, and heading.
    pub pitch: f32,
    pub roll: f32,
    pub yaw: f32,
    /// Where it was told to go last, for how fast that moves.
    to: Option<V3>,
    /// No lower than this, and nothing over it for now: what it last saw ahead.
    floor: f32,
    wall: bool,
    look_t: f32,
}

/// The way from `at` to `to` round the Reapers in between: `to` itself, or a spot beside the first of them.
fn way_round(at: V3, to: V3, all: &[Subject]) -> V3 {
    let d = [to[0] - at[0], to[1] - at[1]];
    let len = d[0].hypot(d[1]).max(0.1);
    let u = [d[0] / len, d[1] / len];
    let mut best: Option<(f32, V3)> = None;
    for sub in all {
        // (With some room for how it swings round it)
        let r = sub.clear_m() + 12.0;
        let c = [sub.at[0] - at[0], sub.at[1] - at[1]];
        let off = c[0].hypot(c[1]).max(0.1);
        // Too near already: straight out
        if off < r * 0.97 {
            let k = r * 1.15 / off;
            return [sub.at[0] - c[0] * k, sub.at[1] - c[1] * k, to[2]];
        }
        let along = c[0] * u[0] + c[1] * u[1];
        let aside = c[0] * u[1] - c[1] * u[0];
        // (A spot it films from is at the very edge of what it keeps clear of)
        if along <= 0.0 || along >= len + r || aside.abs() >= r * 0.97 || (along > len && (to[0] - sub.at[0]).hypot(to[1] - sub.at[1]) >= r * 0.97) {
            continue;
        }
        if best.is_none_or(|b| along < b.0) {
            // Past it on the side it passes nearest, just clear of it
            let way = if aside > 0.0 { 1.0 } else { -1.0 };
            let (sin, cos) = ((r * 1.08 / off).min(1.0).asin() * way).sin_cos();
            let edge = [(c[0] * cos - c[1] * sin) / off, (c[0] * sin + c[1] * cos) / off];
            let go = (off * off - r * r).max(0.0).sqrt() + r * 0.5;
            best = Some((along, [at[0] + edge[0] * go, at[1] + edge[1] * go, to[2]]));
        }
    }
    best.map_or(to, |b| b.1)
}

impl Flight {
    pub fn lies(&self) -> Lies {
        Lies { at: self.at, vel: self.vel, pitch: self.pitch, roll: self.roll, yaw: self.yaw }
    }

    /// On its way from `at` to `to`, at speed.
    pub fn towards(at: V3, to: V3) -> Flight {
        let (x, y) = (to[0] - at[0], to[1] - at[1]);
        let yaw = (-x).atan2(y);
        Flight { at, vel: [-yaw.sin() * 40.0, yaw.cos() * 40.0, 0.0], pitch: -(40.0 * DRAG / G).atan(), roll: 0.0, yaw, ..Default::default() }
    }

    /// Flies on for `dt` s to where `spot` says it should be in so many seconds, round the Reapers `all` and over
    /// what stands in the way: `top` is how high that is at (x, y).
    pub fn fly(&mut self, dt: f32, spot: &dyn Fn(f32) -> V3, all: &[Subject], face: Option<V3>, top: &mut dyn FnMut(f32, f32) -> f32) {
        let to = way_round(self.at, spot(0.0), all);
        self.look_t -= dt;
        if self.look_t <= 0.0 {
            self.look_t = LOOK_S;
            // (As wide as its rotor, and then some: it never flies quite the line it means to)
            let mut top = |x: f32, y: f32| [(0.0, 0.0), (15.0, 0.0), (-15.0, 0.0), (0.0, 15.0), (0.0, -15.0)].iter().map(|o| top(x + o.0, y + o.1)).fold(f32::MIN, f32::max);
            let gap = [to[0] - self.at[0], to[1] - self.at[1]];
            let far = gap[0].hypot(gap[1]);
            let mut high = top(self.at[0], self.at[1]);
            // Straight there, then along with the spot
            let reach = far.min(FAST * AHEAD_S);
            for i in 1..=(reach / 12.0) as usize {
                let k = i as f32 * 12.0 / far.max(0.1);
                high = high.max(top(self.at[0] + gap[0] * k, self.at[1] + gap[1] * k));
            }
            if far < 200.0 {
                for i in 0..(AHEAD_S * 2.0) as usize {
                    let p = spot(i as f32 * 0.5);
                    high = high.max(top(p[0], p[1]));
                }
            }
            self.floor = high + OVER_ROOFS_M;
            // Something higher than it is, within the room it needs to stop
            let speed = self.vel[0].hypot(self.vel[1]);
            let stop = speed * speed / (2.0 * ACC) + speed * 1.1 + 24.0;
            let u = if speed > 1.0 { [self.vel[0] / speed, self.vel[1] / speed] } else { [gap[0] / far.max(0.1), gap[1] / far.max(0.1)] };
            self.wall = (1..=(stop / 6.0) as usize).any(|i| {
                let d = i as f32 * 6.0;
                top(self.at[0] + u[0] * d, self.at[1] + u[1] * d) + 12.0 > self.at[2]
            });
        }
        self.step(dt, to, face);
    }

    /// Flies on for `dt` s towards `to`, no lower than its floor, turning its nose to `face` once it is near
    /// where it films from (`None`: always the way it flies).
    fn step(&mut self, dt: f32, to: V3, face: Option<V3>) {
        let gap = [to[0] - self.at[0], to[1] - self.at[1]];
        let far = gap[0].hypot(gap[1]);
        // Along with the spot it goes to, which moves, or it would always trail behind it
        let last = self.to.replace(to).unwrap_or(to);
        let mut drift = [(to[0] - last[0]) / dt.max(1e-3), (to[1] - last[1]) / dt.max(1e-3)];
        let moves = drift[0].hypot(drift[1]);
        if moves > 60.0 {
            drift = [0.0; 2];
        }
        // As fast as it can still stop in the distance left
        let fast = (2.0 * ACC * 0.55 * far).sqrt().min(FAST).min(far * 0.6);
        let mut want = if far > 0.1 { [gap[0] / far * fast + drift[0], gap[1] / far * fast + drift[1]] } else { drift };
        let whole = want[0].hypot(want[1]);
        if whole > FAST {
            want = want.map(|v| v * FAST / whole);
        }
        if self.wall {
            want = [0.0; 2]; // Up first
        }
        let mut acc = [(want[0] - self.vel[0]) / 1.1, (want[1] - self.vel[1]) / 1.1];
        let hard = acc[0].hypot(acc[1]);
        if hard > ACC {
            acc = acc.map(|a| a * ACC / hard);
        }
        let up = to[2].max(self.floor) - self.at[2];
        let climb = (up * 0.45).clamp(-CLIMB, CLIMB);
        let rise = ((climb - self.vel[2]) / 0.9).clamp(-ACC_UP, ACC_UP);
        for (v, a) in self.vel.iter_mut().zip([acc[0], acc[1], rise]) {
            *v += a * dt;
        }
        for k in 0..3 {
            self.at[k] += self.vel[k] * dt;
        }

        let speed = self.vel[0].hypot(self.vel[1]);
        let along = (-self.vel[0]).atan2(self.vel[1]);
        let nose = match face {
            Some(f) if far < 260.0 => (-(f[0] - self.at[0])).atan2(f[1] - self.at[1]),
            _ if speed > 6.0 => along,
            _ => self.yaw,
        };
        let turn = wrap(nose - self.yaw);
        self.yaw = wrap(self.yaw + (turn * 1.2).clamp(-TURN, TURN) * dt);

        // What holds it up has to lean into both what speeds it up and the air
        let (sin, cos) = self.yaw.sin_cos();
        let pull = [acc[0] + self.vel[0] * DRAG, acc[1] + self.vel[1] * DRAG];
        let ahead = -pull[0] * sin + pull[1] * cos;
        let right = pull[0] * cos + pull[1] * sin;
        let ease = (dt / LEAN_S).min(1.0);
        self.pitch += (-(ahead / G).atan().clamp(-LEAN, LEAN) - self.pitch) * ease;
        self.roll += ((right / G).atan().clamp(-LEAN, LEAN) - self.roll) * ease;
    }
}

/// Where an aircraft is, how fast it flies, and how it lies in the air: nose up, right side down, and heading.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lies {
    pub at: V3,
    pub vel: V3,
    pub pitch: f32,
    pub roll: f32,
    pub yaw: f32,
}

impl Lies {
    /// Which way its right, its nose and its top point.
    pub fn axes(&self) -> [V3; 3] {
        let ((sp, cp), (sr, cr), (sy, cy)) = (self.pitch.sin_cos(), self.roll.sin_cos(), self.yaw.sin_cos());
        [
            [cy * cr - sy * sp * sr, sy * cr + cy * sp * sr, -cp * sr],
            [-sy * cp, cy * cp, sp],
            [cy * sr + sy * sp * cr, sy * sr - cy * sp * cr, cp * cr],
        ]
    }

    /// Where something on it is: so far to its right, ahead and up (m).
    pub fn spot(&self, on: V3) -> V3 {
        let [right, nose, top] = self.axes();
        std::array::from_fn(|k| self.at[k] + right[k] * on[0] + nose[k] * on[1] + top[k] * on[2])
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Heli,
    Jet,
}

/// One that was shot down, on its way to the ground.
#[derive(Clone, Copy, Debug)]
pub struct Fall {
    lies: Lies,
    kind: Kind,
    /// How fast it turns, a helicopter about its mast and a jet about its length (rad/s).
    spin: f32,
}

impl Fall {
    pub fn from(lies: &Lies, kind: Kind, left: bool) -> Fall {
        Fall { lies: *lies, kind, spin: if left { 0.5 } else { -0.5 } }
    }

    pub fn lies(&self) -> Lies {
        self.lies
    }

    /// Struck something at `at`: thrown back from it, and on down.
    pub fn bounce(&mut self, at: V3) {
        let l = &mut self.lies;
        l.at = at;
        l.vel = [-0.3 * l.vel[0], -0.3 * l.vel[1], l.vel[2]];
    }

    /// Down for `dt` s: a helicopter turning faster and faster without its tail rotor, a jet on ahead, rolling, with
    /// its nose dropping into the way it falls.
    pub fn step(&mut self, dt: f32) {
        let heli = self.kind == Kind::Heli;
        let (pull, most, drag, spins) = if heli { (7.5, 48.0, 0.12, 4.2) } else { (G, 90.0, 0.05, 2.4) };
        let l = &mut self.lies;
        l.vel[2] = (l.vel[2] - pull * dt).max(-most);
        for v in &mut l.vel[..2] {
            *v -= *v * drag * dt;
        }
        for k in 0..3 {
            l.at[k] += l.vel[k] * dt;
        }
        self.spin += self.spin.signum() * (spins - self.spin.abs()) * 0.5 * dt;
        if heli {
            l.yaw = wrap(l.yaw + self.spin * dt);
            l.pitch += (-0.55 - l.pitch) * 0.6 * dt;
            l.roll += (0.35 * self.spin.signum() - l.roll) * 0.6 * dt;
        } else {
            l.pitch += (l.vel[2].atan2(l.vel[0].hypot(l.vel[1])) - l.pitch) * 1.5 * dt;
            l.roll = wrap(l.roll + self.spin * dt);
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    fn gap(a: V3, b: V3) -> f32 {
        (a[0] - b[0]).hypot(a[1] - b[1])
    }

    /// Flies one for `secs` s after a Reaper that walks, past `others`, and gives each moment to `see`.
    fn fly(s: f32, player: V3, nth: usize, secs: f32, others: &[Subject], top: fn(f32, f32) -> f32, mut see: impl FnMut(f32, &Flight, &Subject, V3)) {
        let mut sub = Subject { at: [0.0, 0.0, 5.0], s };
        let dt = 1.0 / 30.0;
        let mut side = Side::default();
        let first = film_from(&sub, side.follow(dt, &sub, player), nth, 0.0);
        let all: Vec<Subject> = [sub].iter().chain(others).copied().collect();
        let start = come_from(first, player, &all, &mut |x, y| top(x, y));
        assert!(gap(start, player) > 900.0 && all.iter().all(|o| gap(start, o.at) > o.clear_m() * 1.2), "{start:?}");
        let mut f = Flight::towards(start, first);
        for i in 0..(secs / dt) as usize {
            let t = i as f32 * dt;
            sub.at[0] += 3.0 * s.sqrt() * dt;
            let way = side.follow(dt, &sub, player);
            let all: Vec<Subject> = [sub].iter().chain(others).copied().collect();
            f.fly(dt, &|on| film_from(&sub, way, nth, t + on), &all, Some(sub.face()), &mut |x, y| top(x, y));
            see(t, &f, &sub, film_from(&sub, way, nth, t));
        }
    }

    pub fn flat(_: f32, _: f32) -> f32 {
        5.0
    }

    const CASES: [(f32, V3); 4] = [(6.25, [900.0, 300.0, 5.0]), (6.25, [150.0, 100.0, 5.0]), (0.5, [160.0, 40.0, 5.0]), (0.5, [5.0, 3.0, 5.0])];

    #[test]
    fn the_military_keeps_clear_of_the_news() {
        for s in [6.25, 0.5] {
            let sub = Subject { at: [0.0; 3], s };
            for off in [50.0, 600.0, 3000.0] {
                let side = [0.7, off];
                for own in 0..3 {
                    for i in 0..1000 {
                        let t = i as f32 * 0.2;
                        let at = attack_from(&sub, side, own, t);
                        assert!(at[0].hypot(at[1]) > sub.clear_m() + 60.0, "{s} {own} {at:?}");
                        for nth in 0..3 {
                            for ahead in [0.0, 13.0, 47.0, 90.0] {
                                let f = film_from(&sub, side, nth, t + ahead);
                                let gap = (0..3).map(|k| (at[k] - f[k]).powi(2)).sum::<f32>().sqrt();
                                assert!(gap > 60.0, "{s} {off} {own} {nth} {t}: {gap:.0} m");
                            }
                        }
                        // And of each other
                        for o in 0..own {
                            let p = attack_from(&sub, side, o, t);
                            assert!((0..3).map(|k| (at[k] - p[k]).powi(2)).sum::<f32>().sqrt() > 50.0);
                        }
                        // It doesn't have to hurry
                        let on = attack_from(&sub, side, own, t + 0.2);
                        assert!((on[0] - at[0]).hypot(on[1] - at[1]) < 0.2 * 30.0);
                    }
                }
            }
        }
    }

    #[test]
    fn it_gets_there_and_stays_clear() {
        for (s, player) in CASES {
            for nth in 0..3 {
                let mut there = 0.0f32;
                fly(s, player, nth, 240.0, &[], flat, |t, f, sub, to| {
                    assert!(gap(f.at, sub.at) > sub.clear_m() * 0.9, "{s} #{nth} at {t:.0} s: {:.0} m from it", gap(f.at, sub.at));
                    if t > 75.0 {
                        there = there.max(gap(f.at, to));
                    }
                    assert!(f.at[2] > 45.0 && f.pitch.abs() <= LEAN && f.roll.abs() <= LEAN);
                });
                assert!(there < 90.0, "{s} #{nth}: {there:.0} m behind");
            }
        }
    }

    #[test]
    fn it_goes_round_the_other_reapers() {
        // One right in its way, and one standing in the arc it films from
        for (s, at) in [(6.25, [1500.0, 0.0, 5.0]), (0.5, [760.0, 200.0, 5.0]), (0.5, [1100.0, 60.0, 5.0])] {
            for (own, player) in CASES {
                let other = Subject { at, s };
                fly(own, player, 0, 110.0, &[other], flat, |t, f, _, _| {
                    let far = gap(f.at, at);
                    assert!(far > other.clear_m() * 0.85, "{own} past {s} at {t:.0} s: {far:.0} m");
                });
            }
        }
    }

    /// Blocks of 40 m, 96 m apart, one in three a tower.
    pub fn town(x: f32, y: f32) -> f32 {
        let (i, j) = ((x / 96.0).floor() as i32, (y / 96.0).floor() as i32);
        let built = x.rem_euclid(96.0) < 40.0 && y.rem_euclid(96.0) < 40.0;
        if !built { 5.0 } else if (i * 7 + j * 5).rem_euclid(3) == 0 { 190.0 } else { 40.0 }
    }

    #[test]
    fn it_flies_over_the_towers() {
        for (s, player) in CASES {
            for nth in 0..2 {
                fly(s, player, nth, 150.0, &[], town, |t, f, _, _| {
                    let high = town(f.at[0], f.at[1]);
                    assert!(f.at[2] > high + 5.0, "{s} #{nth} at {t:.0} s: {:.0} over {high:.0}", f.at[2]);
                });
            }
        }
    }

    #[test]
    fn it_films_what_it_flies_round() {
        let mut worst = 0.0f32;
        fly(6.25, [900.0, 300.0, 5.0], 0, 200.0, &[], flat, |t, f, sub, _| {
            if t > 75.0 {
                worst = worst.max(wrap((-(sub.at[0] - f.at[0])).atan2(sub.at[1] - f.at[1]) - f.yaw).abs());
            }
        });
        assert!(worst < 0.35, "{worst}");
    }

    #[test]
    fn it_leans_the_way_it_goes() {
        // North, speeding up: nose down. Then pulled east: right side down
        let mut f = Flight { at: [0.0, 0.0, 200.0], ..Default::default() };
        (0..60).for_each(|_| f.step(1.0 / 30.0, [0.0, 2000.0, 200.0], None));
        assert!(f.vel[1] > 5.0 && f.pitch < -0.2 && f.roll.abs() < 0.02, "{f:?}");
        (0..30).for_each(|_| f.step(1.0 / 30.0, [2000.0, f.at[1], 200.0], None));
        assert!(f.roll > 0.1, "{f:?}");
    }

    #[test]
    fn one_shot_down_comes_down_spinning() {
        let mut f = Fall::from(&Flight::towards([0.0, 0.0, 250.0], [0.0, 900.0, 250.0]).lies(), Kind::Heli, true);
        let mut t = 0.0;
        while f.lies().at[2] > 5.0 && t < 30.0 {
            f.step(1.0 / 30.0);
            t += 1.0 / 30.0;
        }
        assert!((6.0..12.0).contains(&t) && f.lies().at[1] > 100.0 && f.spin > 3.0, "{t} {f:?}");
    }

    #[test]
    fn a_jet_falls_on_ahead() {
        let mut f = Fall::from(&Lies { at: [0.0, 0.0, 400.0], vel: [0.0, 170.0, 0.0], ..Default::default() }, Kind::Jet, true);
        let mut t = 0.0;
        while f.lies().at[2] > 5.0 && t < 30.0 {
            let was = f.lies().at;
            f.step(1.0 / 30.0);
            t += 1.0 / 30.0;
            let now = f.lies().at;
            assert!(gap(was, now).hypot(now[2] - was[2]) < 8.0);
        }
        let l = f.lies();
        assert!((6.0..14.0).contains(&t) && l.at[1] > 500.0 && l.pitch < -0.4, "{t} {l:?}");
    }
}

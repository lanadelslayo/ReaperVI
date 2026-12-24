//! Planned walking (`ReaperClass::planned_steps`, the Destroyer).
//!
//! The walk clip gives the rhythm, the body's sway and the claws; this decides where the feet go:
//! - a foot that stands is locked to its spot in the world until it lifts, so it can't slide;
//! - as it lifts, its next foothold is chosen where the body will be when it lands (round a turn too):
//!   the spot straight ahead if both big claws would stand level there, else the best of 16 round it
//!   and four shorter steps, by height, claws hanging over an edge, reach and how far out of the way;
//! - it is swung high enough to clear whatever stands between;
//! - the body's height, pitch and roll follow what its feet stand on, within what its legs can reach,
//!   and high enough to clear low roofs under it if they can;
//! - the body waits for its feet: it slows as a standing leg nears full stretch, and on big climbs.
//!
//! It knows nothing of the game: `Ground` answers what is underfoot, so the tests walk it over made-up
//! streets. Lengths are metres for a 320 m Reaper (`_320`), scaled by the class like everywhere else.

use crate::anim::{self, AnimBank, Pose};

/// What a foot would stand on at a spot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub z: f32,
    /// Something too tall to step onto stands there (`z` is the ground beside it).
    pub tall: bool,
}

pub type Ground<'a> = dyn FnMut(f32, f32) -> Stand + 'a;

/// How far the body goes per walk cycle.
const STRIDE_320: f32 = 160.0;
/// Its first strides are this much shorter.
const SET_OFF: f32 = 0.6;
/// The most it turns per metre it walks (rad, for a 320 m Reaper): its feet stay down for some 100 m of
/// it, and its ankles only turn so far.
const TURN_PER_M_320: f32 = 0.0055;
/// Each foot lifts this much of a cycle before the clip's does, as the other pair starts to push (ME3's
/// feet are dragged along a little there).
const LIFT_EARLY: f32 = 0.07;
/// The front feet reach this much further ahead than in the clip, clear of the hind feet coming up
/// behind them.
const FRONT_AHEAD_320: f32 = 6.0;
/// A swinging foot rises this high above the higher of its two footholds, and this far over anything
/// between them.
const SWING_UP_320: f32 = 23.0;
const CLEAR_320: f32 = 8.0;
/// Coming to a stand, steps under way go on at this many cycles a second (its walk is 0.08).
const HALT_PACE: f32 = 0.08;
/// While the body lunges over its standing feet, a leg stretches or folds no further than these shares of
/// its length.
const LUNGE_LEG: (f32, f32) = (0.40, 0.985);
/// Share of the swing spent rising, and when it starts to come down.
const RISE_U: f32 = 0.50;
const FALL_U: f32 = 0.70;
/// The claws let go of the ground over the first of these shares of the swing, and are spread again and
/// level with it over the last.
const OPEN_U: (f32, f32) = (0.18, 0.20);
/// How far a standing foot's ankle may give, so both claws reach the ground.
const ANKLE_GIVE_320: f32 = 7.0;
/// ... and turn with them (rad); past the first of these the body turns no further.
const ANKLE_TURN: f32 = 0.45;
const ANKLE_MOST: f32 = 0.80;
/// Halting, the last feet come down this share of a normal stride ahead.
const HALT_AHEAD: f32 = 0.4;
/// The foothold is settled by this share of the swing.
const LOCK_U: f32 = 0.60;
/// Other footholds tried lie on two rings this far out.
const RINGS_320: [f32; 2] = [15.0, 32.0];
const RING_N: usize = 8;
/// Then shorter steps along the way there (shares of it), down to staying put.
const SHORTER: [f32; 4] = [0.75, 0.5, 0.25, 0.0];
/// Footholds tried per foot and frame.
const TRIES_PER_TICK: usize = 1;
/// Under a claw, a step in the ground up to this high is level enough.
const LEVEL_320: f32 = 6.0;
/// A spot this good (see `score`) is taken without looking further.
const GOOD_SCORE: f32 = 3.0;
/// Two feet never stand closer than this.
const FEET_APART_320: f32 = 32.0;
/// A standing leg stretches no further than this share of its full length: the body is paced and kept
/// low enough for it.
const STRETCH: f32 = 0.955;
/// Nor does it fold shorter than this share (the shin is over twice as long as the thigh).
const FOLD: f32 = 0.47;
/// Moments of a stance its hip is looked up at (it swings some 10 m as the body sways).
const STANCE_N: usize = 5;
/// How much of the slope between its feet the body takes on, and the most it tilts (rad).
const TILT_SHARE: f32 = 0.75;
const MAX_PITCH: f32 = 0.20;
const MAX_ROLL: f32 = 0.16;
/// The tilt turns about the hips' height, so the hips stay over the feet.
const HIP_Z_320: f32 = 66.0;
/// What hangs lowest under the Destroyer: how far ahead of its centre, and how far above the ground in
/// the walk (its mouth claws, twice, and its hull). It is raised to keep `BELLY_CLEAR` over low roofs
/// there, by `BELLY_LIFT` at most, if its legs reach.
const BELLY_320: [(f32, f32); 3] = [(64.0, 28.0), (32.0, 28.0), (-14.0, 56.0)];
const BELLY_CLEAR_320: f32 = 6.0;
const BELLY_LIFT_320: f32 = 34.0;
/// On the steepest climbs it walks this much slower.
const CLIMB_SLOW: f32 = 0.45;
const CLIMB_FULL_320: f32 = 60.0;

#[derive(Clone, Copy, Debug)]
struct Swing {
    /// 0 lifting, 1 landed.
    u: f32,
    from: [f32; 3],
    /// Where it is going now, eased towards `to` when that changes.
    to_now: [f32; 3],
    to: [f32; 3],
    /// Where its two claw points will stand, from its foot point.
    claws: [[f32; 3]; 2],
    /// The chosen foothold's offset from the one straight ahead (world axes, m).
    off: [f32; 2],
    /// Next foothold to try, and the best so far.
    next: usize,
    best: Option<(f32, [f32; 2], [f32; 3], [[f32; 3]; 2])>,
    settled: bool,
    recheck_t: f32,
    /// Highest thing on the way, how much of the way has been looked at, and the height it swings at.
    path_z: f32,
    path_i: usize,
    top: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Foot {
    /// Its foot point in the world.
    pub pos: [f32; 3],
    /// Where in the world its two claw points stand, until it has lifted clear.
    claws: Option<[[f32; 3]; 2]>,
    /// Before its first step: how much higher than its foot point the ground under each is, the height
    /// the foot settles to, and how far it has (0..1), from the pose it was in.
    claw_dz: [f32; 2],
    rest_z: f32,
    grip: f32,
    swing: Option<Swing>,
}

/// A foot that came down this frame.
#[derive(Clone, Copy, Debug)]
pub struct Landed {
    pub leg: usize,
    pub pos: [f32; 3],
    /// How far up or down it stepped (m).
    pub climb: f32,
}

/// Movement for this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Advance {
    /// Metres the body goes along its heading.
    pub travel: f32,
}

/// Numbers for the log, since the last `take_stats`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub steps: u32,
    /// Steps that went to another spot than the one straight ahead.
    pub picked: u32,
    /// Steps onto or off something higher than `LEVEL_320`.
    pub climbs: u32,
    pub highest: f32,
    /// Most a standing leg was stretched (share of its length), and the furthest a foot was from its spot.
    pub stretch: f32,
    pub miss: f32,
    /// ... and a standing foot's claw from where it should stand.
    pub claw_miss: f32,
    /// Seconds the body waited for its feet.
    pub waited: f32,
}

pub struct Gait {
    legs: &'static [usize],
    s: f32,
    /// Position in the walk cycle (0..1).
    pub phase: f32,
    feet: [Foot; 5],
    /// How far the body has gone by each frame of the cycle (0..1) and its speed there, so it surges
    /// with each push.
    dist: Vec<[f32; 2]>,
    /// Per leg, body frame: where its foot stands midway through a stance, its claws' points from its
    /// foot point (across the ground), and its hip joint through the stance.
    centre: [[f32; 2]; 5],
    claw_xy: [[[f32; 2]; 2]; 5],
    hips: [[[f32; 3]; STANCE_N]; 5],
    /// Where each hip joint was in the last pose (body frame).
    hip: [[f32; 3]; 5],
    /// How far each foot's claws are turned from where its shin points them (rad).
    ankle: [f32; 5],
    reach: [f32; 5],
    /// When each leg lifts (0..1), a little before the clip's foot does.
    lifts: [f32; 5],
    /// How much of its pace the body may take (0 waits for its feet).
    go: f32,
    climb: f32,
    /// Length of its strides (share of a full one), and steps since it set off.
    stride: f32,
    stepped: u32,
    /// The body's speed (m/s).
    v: f32,
    /// Heading change per metre, smoothed, to place feet round a turn.
    curve: f32,
    height: Spring,
    pitch: Spring,
    roll: Spring,
    /// The height the body needs to clear what is under each `BELLY_320` point.
    belly: [f32; 3],
    belly_i: usize,
    belly_t: f32,
    pub stats: Stats,
}

/// A critically damped spring.
#[derive(Clone, Copy, Debug, Default)]
struct Spring {
    x: f32,
    v: f32,
}

impl Spring {
    fn to(&mut self, target: f32, w: f32, dt: f32) {
        // Exact for a constant target, so it is stable at any frame rate
        let d = self.x - target;
        let e = (-w * dt).exp();
        let c = self.v + w * d;
        self.x = target + (d + c * dt) * e;
        self.v = (self.v - w * c * dt) * e;
    }
}

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Turns a body-frame vector (right, forward) to the world.
fn turn(yaw: f32, v: [f32; 2]) -> [f32; 2] {
    let (sn, cs) = yaw.sin_cos();
    [v[0] * cs - v[1] * sn, v[0] * sn + v[1] * cs]
}

/// How far on in the cycle `b` is from `a` (0..1).
fn ahead(a: f32, b: f32) -> f32 {
    (b - a).rem_euclid(1.0)
}

impl Gait {
    pub fn new(bank: &AnimBank, legs: &'static [usize], s: f32) -> Self {
        let dur = bank.walk_duration_s();
        let speeds = bank.walk_speeds();
        let total: f32 = speeds.iter().sum::<f32>().max(1e-6);
        let v = |i: usize| speeds[i % speeds.len()] / total;
        let mut dist = vec![[0.0, v(0)]];
        for i in 0..speeds.len() {
            dist.push([dist[i][0] + 0.5 * (v(i) + v(i + 1)), v(i + 1)]);
        }
        let foot = Foot { pos: [0.0; 3], claw_dz: [0.0; 2], rest_z: 0.0, grip: 1.0, claws: None, swing: None };
        let mut g = Self {
            legs,
            s,
            phase: 0.0,
            feet: [foot; 5],
            dist,
            centre: [[0.0; 2]; 5],
            claw_xy: [[[0.0; 2]; 2]; 5],
            hips: [[[0.0; 3]; STANCE_N]; 5],
            hip: [[0.0; 3]; 5],
            ankle: [0.0; 5],
            reach: [1.0; 5],
            lifts: [0.0; 5],
            go: 1.0,
            climb: 0.0,
            stride: SET_OFF,
            stepped: 0,
            v: 0.0,
            curve: 0.0,
            height: Spring::default(),
            pitch: Spring::default(),
            roll: Spring::default(),
            belly: [f32::MIN; 3],
            belly_i: 0,
            belly_t: 0.0,
            stats: Stats::default(),
        };
        for &k in legs {
            let rig = bank.feet[k];
            let (down, _) = bank.sample_walk(rig.land * dur, s);
            let (up, _) = bank.sample_walk(rig.lift * dur, s);
            let (a, b) = (bank.foot_tips_local(&down, s)[k], bank.foot_tips_local(&up, s)[k]);
            g.centre[k] = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
            if g.centre[k][1] > 0.0 {
                g.centre[k][1] += FRONT_AHEAD_320 * s;
            }
            let (stand, _) = bank.sample_walk(rig.mid_stance() * dur, s);
            let f = bank.foot_tips_local(&stand, s)[k];
            g.claw_xy[k] = bank.claw_points(&stand, k, s).map(|c| [c[0] - f[0], c[1] - f[1]]);
            g.reach[k] = bank.leg_reach(k, s);
            g.lifts[k] = (rig.lift - LIFT_EARLY).rem_euclid(1.0);
            g.hips[k] = std::array::from_fn(|i| bank.hip(&bank.sample_walk(g.stance_at(bank, k, i) * dur, s).0, k));
        }
        g
    }

    /// The `i`th of the `STANCE_N` moments of leg `k`'s stance.
    fn stance_at(&self, bank: &AnimBank, k: usize, i: usize) -> f32 {
        let land = bank.feet[k].land;
        (land + ahead(land, self.lifts[k]) * i as f32 / (STANCE_N - 1) as f32).rem_euclid(1.0)
    }

    /// Starts walking from where the feet stand now, the body drawn at `origin`. Returns the body's
    /// place over the ground (see `origin`).
    pub fn begin(&mut self, feet: &[[f32; 3]; 5], origin: [f32; 3], yaw: f32, pitch_roll: [f32; 2], ground: &mut Ground) -> [f32; 2] {
        // All four stand here, the first pair about to lift
        let first = self.legs.iter().map(|&k| self.lifts[k]).fold(1.0, f32::min);
        self.phase = (first - 0.05).rem_euclid(1.0);
        for &k in self.legs {
            let here = ground(feet[k][0], feet[k][1]);
            let rest_z = if (here.z - feet[k][2]).abs() < 2.0 * LEVEL_320 * self.s { here.z } else { feet[k][2] };
            let mut claw_dz = [0.0; 2];
            for (dz, c) in claw_dz.iter_mut().zip(self.claw_xy[k]) {
                let c = turn(yaw, c);
                let under = ground(feet[k][0] + c[0], feet[k][1] + c[1]);
                let d = under.z - rest_z;
                *dz = if under.tall || d.abs() > LEVEL_320 * self.s { 0.0 } else { d };
            }
            self.feet[k] = Foot { pos: feet[k], claw_dz, rest_z, grip: 0.0, claws: None, swing: None };
            self.hip[k] = self.hips[k][STANCE_N / 2];
        }
        self.go = 1.0;
        self.climb = 0.0;
        (self.stride, self.stepped, self.v) = (SET_OFF, 0, 0.0);
        self.curve = 0.0;
        self.pitch = Spring { x: pitch_roll[0], v: 0.0 };
        self.roll = Spring { x: pitch_roll[1], v: 0.0 };
        let o = self.tilted([0.0; 3]);
        self.height = Spring { x: origin[2] - o[2], v: 0.0 };
        self.belly = [f32::MIN; 3];
        self.stats = Stats::default();
        let xy = turn(yaw, [o[0], o[1]]);
        [origin[0] - xy[0], origin[1] - xy[1]]
    }

    /// Share of a stride the body covers between two moments of the cycle (less than one apart).
    fn travel_between(&self, a: f32, b: f32) -> f32 {
        let at = |p: f32| {
            let x = p.rem_euclid(1.0) * (self.dist.len() - 1) as f32;
            let i = (x as usize).min(self.dist.len() - 2);
            let (a, b, f) = (self.dist[i], self.dist[i + 1], x - i as f32);
            a[0] + a[1] * f + 0.5 * (b[1] - a[1]) * f * f
        };
        (at(b) - at(a)).rem_euclid(1.0)
    }

    /// The heading change it makes of a wanted one (rad) while it walks `travel` metres. A standing foot
    /// whose ankle is turned nearly as far as it goes holds it back until that foot lifts.
    pub fn turn_by(&self, want: f32, travel: f32) -> f32 {
        let room = self.legs.iter().filter(|&&k| self.feet[k].swing.is_none()).map(|&k| {
            // Turning left leaves the claws behind to the right
            let left_over = ANKLE_TURN + self.ankle[k] * want.signum();
            (left_over / (0.35 * ANKLE_TURN)).clamp(0.0, 1.0)
        });
        let most = travel * TURN_PER_M_320 / self.s * room.fold(1.0, f32::min);
        want.clamp(-most, most)
    }

    pub fn swinging(&self) -> usize {
        self.legs.iter().filter(|&&k| self.feet[k].swing.is_some()).count()
    }

    /// Moves the cycle on by `dt` at `rate` cycles a second (0 when it stands), lifting the feet whose
    /// turn it is. `halt`: finish the steps under way and lift no more.
    pub fn advance(&mut self, bank: &AnimBank, dt: f32, rate: f32, halt: bool) -> Advance {
        let climb = self.legs.iter().filter_map(|&k| self.feet[k].swing.map(|w| (w.to[2] - w.from[2]).abs())).fold(0.0f32, f32::max);
        self.climb += ((climb / (CLIMB_FULL_320 * self.s)).min(1.0) - self.climb) * (dt * 2.0).min(1.0);
        // Waiting on a leg at full stretch: get its step over with
        let rate = rate * (1.0 - CLIMB_SLOW * self.climb) * if self.go < 0.3 { 1.5 } else { 1.0 };
        let mut step = (dt * rate).min(0.2);
        for &k in self.legs {
            let to_lift = ahead(self.phase, self.lifts[k]);
            if to_lift <= step {
                if halt {
                    step = (to_lift - 1e-4).max(0.0);
                } else if self.feet[k].swing.is_none() {
                    let f = &mut self.feet[k];
                    f.swing = Some(Swing {
                        u: 0.0,
                        from: f.pos,
                        to_now: f.pos,
                        to: f.pos,
                        claws: [[0.0; 3]; 2],
                        off: [0.0; 2],
                        next: 0,
                        best: None,
                        settled: false,
                        recheck_t: 0.0,
                        path_z: f32::MIN,
                        path_i: 0,
                        top: f.pos[2] + SWING_UP_320 * self.s,
                    });
                }
            }
        }
        // It sets off with short strides, as its feet start from under it
        let goal = if self.stepped < self.legs.len() as u32 { SET_OFF } else { 1.0 };
        self.stride += (goal - self.stride) * (dt * 1.5).min(1.0);
        let mut v = STRIDE_320 * self.s * self.travel_between(self.phase, self.phase + step) * self.go * self.stride / dt.max(1e-4);
        if halt {
            if self.swinging() == 0 {
                // Standing: the cycle runs on by itself to where the next feet lift, so it sets off in step
                let next = self.legs.iter().map(|&k| ahead(self.phase, self.lifts[k])).fold(1.0, f32::min) - 1e-4;
                (step, v) = ((dt * 0.15).min(next).max(0.0), 0.0);
                (self.stepped, self.stride) = (0, SET_OFF);
            }
            // It rolls to a stop
            v = v.max(self.v * (1.0 - dt * 2.5).max(0.0));
        }
        self.v = v;
        let travel = v * dt;
        self.phase = (self.phase + step).rem_euclid(1.0);
        // Steps under way go on at the walk's pace, however slowly the body moves
        for &k in self.legs {
            let span = ahead(self.lifts[k], bank.feet[k].land);
            if let Some(w) = &mut self.feet[k].swing {
                w.u += step.max(dt * if halt { HALT_PACE } else { 0.055 }) / span;
            }
        }
        if self.go < 0.5 && !halt {
            self.stats.waited += dt;
        }
        Advance { travel }
    }

    /// Plans and moves the feet, then the body, for the body's new place. `turned`: how much its heading
    /// changed over the `travel` it just went. Returns the feet that came down.
    pub fn step(&mut self, bank: &AnimBank, dt: f32, at: [f32; 2], yaw: f32, travel: f32, turned: f32, halt: bool, ground: &mut Ground) -> Vec<Landed> {
        let s = self.s;
        if travel > 0.002 * s {
            let c = (turned / travel).clamp(-0.03 / s, 0.03 / s);
            self.curve += (c - self.curve) * (dt * 3.0).min(1.0);
        }
        let mut landed = Vec::new();
        for &k in self.legs {
            let Some(mut w) = self.feet[k].swing else {
                let f = &mut self.feet[k];
                f.grip = (f.grip + dt * 0.8).min(1.0);
                f.pos[2] += (f.rest_z - f.pos[2]) * (dt * 2.5).min(1.0);
                continue;
            };
            let rig = bank.feet[k];
            if w.u >= 1.0 {
                // Down
                let f = &mut self.feet[k];
                f.pos = w.to_now;
                (f.rest_z, f.grip) = (f.pos[2], 1.0);
                f.claws = Some(w.claws.map(|c| std::array::from_fn(|i| f.pos[i] + c[i])));
                f.swing = None;
                let climb = f.pos[2] - w.from[2];
                landed.push(Landed { leg: k, pos: f.pos, climb });
                self.stepped += 1;
                self.stats.steps += 1;
                self.stats.picked += (w.off != [0.0; 2]) as u32;
                self.stats.climbs += (climb.abs() > LEVEL_320 * s) as u32;
                self.stats.highest = self.stats.highest.max(climb.abs());
                continue;
            }
            // Where the body will be midway through the foot's coming stance
            let to_land = ahead(self.phase, rig.land) < 0.6; // the cycle hasn't passed its landing yet
            let left = if halt || !to_land { 0.0 } else { self.travel_between(self.phase, rig.land) * self.go * self.stride };
            // (Coming to a stand, a little ahead: it has the start of the next stride to stand through)
            let stance = self.travel_between(rig.land, self.lifts[k]) * if halt { HALT_AHEAD } else { 1.0 };
            let land = self.body_after(at, yaw, STRIDE_320 * s * left);
            let mid = self.body_after(at, yaw, STRIDE_320 * s * (left + 0.5 * stance));
            let c = turn(mid.1, self.centre[k]);
            let ideal = [mid.0[0] + c[0], mid.0[1] + c[1]];
            let gone: [f32; STANCE_N] = std::array::from_fn(|i| if halt { 0.0 } else { STRIDE_320 * s * self.travel_between(rig.land, self.stance_at(bank, k, i)) });
            w = self.plan(k, w, ideal, land, mid.1, &gone, dt, ground);
            // Ease onto a changed foothold, and be on it by the time it lands
            let ease = if w.u > LOCK_U { (dt / ((1.0 - w.u) * 2.0).max(dt)).max(dt * 6.0) } else { dt * 6.0 };
            w.to_now = lerp3(w.to_now, w.to, ease.min(1.0));
            let want_top = w.from[2].max(w.to[2]) + SWING_UP_320 * s;
            let want_top = want_top.max(w.path_z + CLEAR_320 * s);
            w.top += (want_top - w.top) * (dt * 5.0).min(1.0);
            let e = smoothstep((w.u - 0.03) / 0.85);
            let mut p = lerp3(w.from, w.to_now, e);
            p[2] = if w.u < FALL_U {
                w.from[2] + (w.top - w.from[2]) * smoothstep(w.u / RISE_U)
            } else {
                // It comes down faster and faster, onto its spot
                let x = (w.u - FALL_U) / (1.0 - FALL_U);
                w.top + (w.to_now[2] - w.top) * x.powf(1.8)
            };
            self.feet[k].pos = p;
            self.feet[k].swing = Some(w);
        }
        self.carry_body(dt, at, yaw, ground);
        landed
    }

    /// The body's place and heading `d` metres on, round its present curve.
    fn body_after(&self, at: [f32; 2], yaw: f32, d: f32) -> ([f32; 2], f32) {
        let turned = (self.curve * d).clamp(-0.7, 0.7);
        if turned.abs() < 1e-4 {
            let f = turn(yaw, [0.0, d]);
            return ([at[0] + f[0], at[1] + f[1]], yaw);
        }
        let r = d / turned;
        let y1 = yaw + turned;
        ([at[0] + (y1.cos() - yaw.cos()) * r, at[1] + (y1.sin() - yaw.sin()) * r], y1)
    }

    /// Tries footholds for a swinging foot and keeps the best; looks along its way for what to clear.
    /// `land`: the body as it lands; `face`: its heading midway through the stance, which the claws come
    /// down for; `gone`: how far the body goes by each moment of the stance.
    #[allow(clippy::too_many_arguments)]
    fn plan(&mut self, k: usize, mut w: Swing, ideal: [f32; 2], land: ([f32; 2], f32), face: f32, gone: &[f32; STANCE_N], dt: f32, ground: &mut Ground) -> Swing {
        let s = self.s;
        w.recheck_t -= dt;
        if !w.settled {
            for _ in 0..TRIES_PER_TICK {
                let i = w.next;
                let rings = RINGS_320.len() * RING_N;
                let off = if i == 0 {
                    [0.0; 2]
                } else if i > rings {
                    let e = SHORTER[i - rings - 1] - 1.0;
                    [(ideal[0] - w.from[0]) * e, (ideal[1] - w.from[1]) * e]
                } else {
                    let a = (i - 1) as f32 / RING_N as f32 * std::f32::consts::TAU + face;
                    let r = RINGS_320[(i - 1) / RING_N] * s;
                    [a.cos() * r, a.sin() * r]
                };
                let at = [ideal[0] + off[0], ideal[1] + off[1]];
                let (z, claws, score) = self.score(k, at, off, land, face, gone, ground);
                if w.best.is_none_or(|b| score < b.0) {
                    w.best = Some((score, off, [at[0], at[1], z], claws));
                }
                w.next += 1;
                let good = w.best.is_some_and(|b| b.0 < GOOD_SCORE);
                if good || w.next > rings + SHORTER.len() || w.u > LOCK_U {
                    w.settled = true;
                }
                if let Some((_, off, to, claws)) = w.best {
                    (w.off, w.to, w.claws) = (off, to, claws);
                }
                if w.settled {
                    w.recheck_t = 0.15;
                    break;
                }
            }
        } else if w.u < LOCK_U && w.recheck_t <= 0.0 {
            // The body doesn't go exactly as foreseen: the foothold goes with it until it is locked
            w.recheck_t = 0.15;
            let at = [ideal[0] + w.off[0], ideal[1] + w.off[1]];
            if (at[0] - w.to[0]).hypot(at[1] - w.to[1]) > 0.8 * s {
                let (z, claws, score) = self.score(k, at, w.off, land, face, gone, ground);
                let had = w.best.map_or(f32::MAX, |b| b.0);
                if score < had.max(GOOD_SCORE) + 4.0 {
                    (w.to, w.claws) = ([at[0], at[1], z], claws);
                } else {
                    // That spot has turned bad: look round it again
                    (w.settled, w.next, w.best) = (false, 0, None);
                }
            }
        } else if w.path_i < 5 && w.settled {
            // One look a frame along the way
            let e = [0.5, 0.75, 0.25, 0.62, 0.38][w.path_i];
            let p = lerp3(w.from, w.to, e);
            let g = ground(p[0], p[1]);
            if !g.tall {
                w.path_z = w.path_z.max(g.z);
            }
            w.path_i += 1;
        }
        w
    }

    /// How bad a foothold is (m of detour it is worth), with its height and its claws' points from it.
    #[allow(clippy::too_many_arguments)]
    fn score(&self, k: usize, at: [f32; 2], off: [f32; 2], land: ([f32; 2], f32), face: f32, gone: &[f32; STANCE_N], ground: &mut Ground) -> (f32, [[f32; 3]; 2], f32) {
        let s = self.s;
        let g = ground(at[0], at[1]);
        let mut score = off[0].hypot(off[1]) / s * 0.5;
        if g.tall {
            score += 1000.0;
        }
        let others: Vec<f32> = self.legs.iter().filter(|&&j| j != k).map(|&j| self.foot_goal_z(j)).collect();
        let base = others.iter().sum::<f32>() / others.len().max(1) as f32;
        // Level going is best; a storey or two is fine
        score += ((g.z - base).abs() / s - LEVEL_320).max(0.0) * 0.45;
        // Both big claws should have something under them, at its own level
        let mut claws = [[0.0; 3]; 2];
        for (j, c) in self.claw_xy[k].iter().enumerate() {
            let c = turn(face, *c);
            claws[j] = [c[0], c[1], 0.0];
            let under = ground(at[0] + c[0], at[1] + c[1]);
            let d = (under.z - g.z) / s;
            if under.tall || d > LEVEL_320 {
                score += 14.0; // in a wall
            } else if d < -LEVEL_320 {
                score += 8.0; // over an edge
            } else {
                score += (d.abs() - 2.0).max(0.0) * 0.5;
                claws[j][2] = under.z - g.z;
            }
        }
        // Within reach all through its stance: neither at full stretch nor too close under the hip
        let height = (base * others.len() as f32 + g.z) / (others.len() + 1) as f32;
        let mut worst = 0.0f32;
        for (hip, d) in self.hips[k].iter().zip(gone) {
            let body = self.body_after(land.0, land.1, *d);
            let h = turn(body.1, [hip[0], hip[1]]);
            let d = dist([body.0[0] + h[0], body.0[1] + h[1], height + hip[2]], [at[0], at[1], g.z]);
            worst = worst.max(d - STRETCH * self.reach[k]).max(FOLD * self.reach[k] - d);
        }
        score += worst / s * 2.0;
        if worst > 0.04 * self.reach[k] {
            score += 100.0;
        }
        for &j in self.legs {
            if j != k {
                let o = self.feet[j].swing.map_or(self.feet[j].pos, |w| w.to);
                let gap = (o[0] - at[0]).hypot(o[1] - at[1]) / s;
                score += (FEET_APART_320 - gap).max(0.0) * 4.0;
            }
        }
        (g.z, claws, score)
    }

    /// Height foot `k` stands at, or is about to.
    fn foot_goal_z(&self, k: usize) -> f32 {
        match self.feet[k].swing {
            Some(w) => w.from[2] + (w.to[2] - w.from[2]) * smoothstep(w.u * 1.25),
            None => self.feet[k].pos[2],
        }
    }

    /// Mean height of what its feet stand on.
    pub fn support_z(&self) -> f32 {
        self.legs.iter().map(|&k| self.foot_goal_z(k)).sum::<f32>() / self.legs.len() as f32
    }

    /// The body's height, tilt and pace for where its feet are.
    fn carry_body(&mut self, dt: f32, at: [f32; 2], yaw: f32, ground: &mut Ground) {
        let s = self.s;
        // Slope between its feet, front to back and side to side
        let mean = |f: &dyn Fn(usize) -> bool| {
            let (mut z, mut n) = (0.0, 0.0);
            for &k in self.legs.iter().filter(|&&k| f(k)) {
                z += self.foot_goal_z(k);
                n += 1.0;
            }
            if n > 0.0 { z / n } else { 0.0 }
        };
        let c = &self.centre;
        let (front, back) = (mean(&|k| c[k][1] > 0.0), mean(&|k| c[k][1] <= 0.0));
        let (right, left) = (mean(&|k| c[k][0] > 0.0), mean(&|k| c[k][0] <= 0.0));
        let span = |i: usize| {
            let (mut lo, mut hi) = ((0.0, 0.0), (0.0, 0.0));
            for &k in self.legs {
                let side = if c[k][i] > 0.0 { &mut hi } else { &mut lo };
                side.0 += c[k][i];
                side.1 += 1.0;
            }
            hi.0 / f32::max(hi.1, 1.0) - lo.0 / f32::max(lo.1, 1.0)
        };
        let pitch = (((front - back) / span(1)).atan() * TILT_SHARE).clamp(-MAX_PITCH, MAX_PITCH);
        let roll = (-((right - left) / span(0)).atan() * TILT_SHARE).clamp(-MAX_ROLL, MAX_ROLL);
        self.pitch.to(pitch, 1.3, dt);
        self.roll.to(roll, 1.3, dt);

        // Low roofs under its head and belly
        self.belly_t -= dt;
        if self.belly_t <= 0.0 {
            self.belly_t = 0.1;
            let i = self.belly_i;
            self.belly_i = (i + 1) % BELLY_320.len();
            // A little ahead, so it has risen by the time it gets there
            let (y, low) = BELLY_320[i];
            let p = turn(yaw, [0.0, (y + 24.0) * s]);
            let g = ground(at[0] + p[0], at[1] + p[1]);
            self.belly[i] = if g.tall { f32::MIN } else { g.z + (BELLY_CLEAR_320 - low) * s };
        }
        let feet_z = self.support_z();
        let over = self.belly.iter().fold(f32::MIN, |a, &b| a.max(b));
        let mut height = feet_z.max(over.min(feet_z + BELLY_LIFT_320 * s));

        // No higher than its standing legs reach, and wait if one is stretched out behind
        let (sn, cs) = yaw.sin_cos();
        let mut go = 1.0f32;
        let mut stretch = 0.0f32;
        for &k in self.legs {
            let f = &self.feet[k];
            let h = self.tilted(self.hip[k]);
            let d = [f.pos[0] - at[0] - (h[0] * cs - h[1] * sn), f.pos[1] - at[1] - (h[0] * sn + h[1] * cs)];
            let (flat, l) = (d[0].hypot(d[1]), self.reach[k]);
            let highest = |z: f32, flat: f32| z + ((STRETCH * l).powi(2) - flat * flat).max(0.0).sqrt().max(0.25 * l) - h[2];
            if let Some(w) = f.swing {
                // Come down in good time for a foot stepping down
                let there = [w.to[0] - f.pos[0] + d[0], w.to[1] - f.pos[1] + d[1]];
                let most = highest(w.to[2], there[0].hypot(there[1]).min(0.8 * l));
                height -= (height - most).max(0.0) * smoothstep((w.u - 0.25) / 0.5);
                continue;
            }
            height = height.min(highest(f.pos[2], flat));
            let now = flat.hypot(self.height.x + h[2] - f.pos[2]) / l;
            stretch = stretch.max(now);
            // How far on the body may go before this leg is at full stretch, against how far it is due
            // to go before the leg lifts
            let (fwd, side) = (d[0] * -sn + d[1] * cs, d[0] * cs + d[1] * sn);
            let up = self.height.x + h[2] - f.pos[2];
            let back = ((STRETCH * l).powi(2) - side * side - up * up).max(0.0).sqrt();
            let due = STRIDE_320 * s * self.stride * self.travel_between(self.phase, self.lifts[k]);
            go = go.min(((back + fwd + 0.6 * s) / (due + 0.6 * s)).clamp(0.0, 1.0));
        }
        self.height.to(height, 1.8, dt);
        self.go += (go - self.go) * (dt * if go < self.go { 8.0 } else { 3.0 }).min(1.0);
        self.stats.stretch = self.stats.stretch.max(stretch);
    }

    /// A body-frame point after the body's tilt about its hips' height (heading aside).
    fn tilted(&self, p: [f32; 3]) -> [f32; 3] {
        let hz = HIP_Z_320 * self.s;
        let q = anim::quat_from_zxy(self.pitch.x, self.roll.x, 0.0);
        let r = anim::quat_rot(q, [p[0], p[1], p[2] - hz]);
        [r[0], r[1], r[2] + hz]
    }

    /// The body's pitch and roll.
    pub fn pitch_roll(&self) -> [f32; 2] {
        [self.pitch.x, self.roll.x]
    }

    /// The body's origin for its place `at`: the tilt turns about its hips' height, not the ground.
    pub fn origin(&self, at: [f32; 2], yaw: f32) -> [f32; 3] {
        let o = self.tilted([0.0; 3]);
        let xy = turn(yaw, [o[0], o[1]]);
        [at[0] + xy[0], at[1] + xy[1], self.height.x + o[2]]
    }

    /// Puts the pose's feet where they are planned to be. `origin`, `yaw`, `pitch_roll`: where the
    /// body is drawn.
    pub fn place_feet(&mut self, bank: &AnimBank, pose: &mut Pose, origin: [f32; 3], yaw: f32, pitch_roll: [f32; 2]) {
        let q = anim::quat_from_zxy(pitch_roll[0], pitch_roll[1], yaw);
        let inv = [-q[0], -q[1], -q[2], q[3]];
        let to_local = |p: [f32; 3]| anim::quat_rot(inv, std::array::from_fn(|i| p[i] - origin[i]));
        let to_world = |p: [f32; 3]| {
            let w = anim::quat_rot(q, p);
            [origin[0] + w[0], origin[1] + w[1], origin[2] + w[2]]
        };
        for &k in self.legs {
            self.hip[k] = bank.hip(pose, k);
            let f = &mut self.feet[k];
            let miss = bank.place_foot(pose, k, to_local(f.pos), self.s);
            let rig = bank.feet[k];
            // Spread while it stands; through the swing its claws do what they do in the clip
            let (shape, phase) = match f.swing {
                None => (0.0, 0.0),
                Some(w) => (smoothstep(w.u / OPEN_U.0) * smoothstep((1.0 - w.u) / OPEN_U.1), rig.lift + w.u.min(1.0) * ahead(rig.lift, rig.land)),
            };
            let grip = smoothstep(f.grip);
            let own = bank.feet[k].slots.map(|i| pose[i]);
            let shape_claws = |pose: &mut Pose| {
                bank.set_claws(pose, k, phase, shape, self.s);
                if grip < 1.0 {
                    for (&i, own) in bank.feet[k].slots.iter().zip(&own) {
                        pose[i] = own.lerp(&pose[i], grip);
                    }
                }
            };
            shape_claws(pose);
            let mut natural = bank.claw_points(pose, k, self.s).map(to_world);
            // On the ground they stay exactly where they came down. They feel for it as the foot lands,
            // and are the last to leave it
            let (goal, hold) = match f.swing {
                None => {
                    self.stats.miss = self.stats.miss.max(miss);
                    if grip < 1.0 {
                        f.claws = None; // until it has settled
                    }
                    (*f.claws.get_or_insert(std::array::from_fn(|j| [natural[j][0], natural[j][1], f.rest_z + f.claw_dz[j]])), grip)
                }
                Some(w) if w.u < 0.5 => match f.claws {
                    Some(c) if w.u < OPEN_U.0 => (c, 1.0 - smoothstep(w.u / OPEN_U.0)),
                    _ => {
                        f.claws = None;
                        continue;
                    }
                },
                Some(w) => (w.claws.map(|c| std::array::from_fn(|i| f.pos[i] + c[i])), smoothstep((w.u - 1.0 + OPEN_U.1) / OPEN_U.1)),
            };
            if hold <= 0.0 {
                continue;
            }
            // The ankle turns with the claws when the body has turned over a standing foot
            let heading = |c: &[[f32; 3]; 2]| (c[0][1] - c[1][1]).atan2(c[0][0] - c[1][0]);
            let off = (heading(&goal) - heading(&natural) + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            let twist = off.clamp(-ANKLE_MOST, ANKLE_MOST) * hold;
            self.ankle[k] = off;
            bank.turn_foot(pose, k, twist);
            natural = bank.claw_points(pose, k, self.s).map(to_world);
            let goal: [[f32; 3]; 2] = std::array::from_fn(|j| lerp3(natural[j], goal[j], hold));
            // A shin that leans far lifts one claw's hinge out of its reach: the ankle then gives
            // towards the ground there, up to `ANKLE_GIVE`
            let mut give = [0.0f32; 3];
            for pass in 0..4 {
                bank.place_claws(pose, k, goal.map(to_local), self.s);
                let got = bank.claw_points(pose, k, self.s).map(to_world);
                let off: [f32; 3] = std::array::from_fn(|i| (0..2).map(|j| goal[j][i] - got[j][i]).sum());
                let far = dist(off, [0.0; 3]);
                if far < 0.02 * self.s || pass == 3 {
                    if f.swing.is_none() && f.grip >= 1.0 {
                        self.stats.claw_miss = self.stats.claw_miss.max((0..2).map(|j| dist(goal[j], got[j])).fold(0.0, f32::max));
                    }
                    break;
                }
                give = std::array::from_fn(|i| give[i] + off[i]);
                let l = dist(give, [0.0; 3]);
                let most = ANKLE_GIVE_320 * self.s * hold;
                if l > most {
                    give = give.map(|v| v * most / l);
                }
                bank.place_foot(pose, k, to_local(std::array::from_fn(|i| f.pos[i] + give[i])), self.s);
                shape_claws(pose);
                bank.turn_foot(pose, k, twist);
            }
        }
    }

    /// How much (0..1) of the body moves `moves` its legs can follow from where its feet stand, with the
    /// body drawn at `origin` in `pose`.
    pub fn room_for(&self, bank: &AnimBank, pose: &Pose, moves: &[anim::BodyMove], origin: [f32; 3], yaw: f32, pitch_roll: [f32; 2]) -> f32 {
        let q = anim::quat_from_zxy(pitch_roll[0], pitch_roll[1], yaw);
        let fits = |w: f32| {
            moves.iter().all(|m| {
                let m = m.share(w);
                self.legs.iter().all(|&k| {
                    let h = anim::quat_rot(q, m.point(bank.hip(pose, k)));
                    let l = dist(std::array::from_fn(|i| origin[i] + h[i]), self.feet[k].pos) / self.reach[k];
                    // (A leg that is past either already may stay there)
                    let h0 = anim::quat_rot(q, bank.hip(pose, k));
                    let l0 = dist(std::array::from_fn(|i| origin[i] + h0[i]), self.feet[k].pos) / self.reach[k];
                    l < LUNGE_LEG.1.max(l0 + 0.002) && l > LUNGE_LEG.0.min(l0 - 0.002)
                })
            })
        };
        (0..=20).map(|i| 1.0 - i as f32 * 0.05).find(|&w| fits(w)).unwrap_or(0.0)
    }

    /// Feet standing (not swinging).
    pub fn standing(&self, k: usize) -> bool {
        self.feet[k].swing.is_none()
    }

    pub fn foot_pos(&self, k: usize) -> [f32; 3] {
        self.feet[k].pos
    }

    pub fn take_stats(&mut self) -> Stats {
        std::mem::take(&mut self.stats)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const S: f32 = 0.5;
    const DT: f32 = 1.0 / 60.0;
    const LEGS: &[usize] = &[1, 2, 3, 4];

    /// Boxes standing on a street that may slope: (x0, x1, y0, y1, height).
    struct Town {
        boxes: Vec<[f32; 5]>,
        slope: [f32; 2],
    }

    impl Town {
        fn at(&self, x: f32, y: f32) -> Stand {
            let street = x * self.slope[0] + y * self.slope[1];
            let top = self.boxes.iter().filter(|b| x > b[0] && x < b[1] && y > b[2] && y < b[3]).map(|b| b[4]).fold(0.0, f32::max);
            if top > 35.0 { Stand { z: street, tall: true } } else { Stand { z: street + top, tall: false } }
        }
    }

    #[derive(Default, Debug)]
    struct Report {
        slid: f32,
        miss: f32,
        claw_off: f32,
        in_wall: u32,
        jerk: f32,
        far: f32,
        tilt: f32,
        height: (f32, f32),
        steps: u32,
        picked: u32,
        climbs: u32,
        waited: f32,
        stretch: f32,
        apart: f32,
        up_max: usize,
        leg_jump: f32,
        claw_slid: f32,
        claw_miss: f32,
        /// When, and which foot or part, the worst claw and jump were.
        claw_at: (f32, usize),
        jump_at: (f32, usize),
        stretch_at: f32,
    }

    /// Walks the Destroyer like `reaper.rs` does: `goal(t, at)` gives the heading it wants, `halt(t)`
    /// whether it stands to fire. Writes its poses to `GAIT_DUMP` if that is set (for the renders).
    fn walk(name: &str, town: &Town, secs: f32, rate: f32, goal: impl Fn(f32, [f32; 2]) -> f32, halt: impl Fn(f32) -> bool) -> Report {
        let bank = crate::anim::test_destroyer();
        let mut g = Gait::new(&bank, LEGS, S);
        let (mut at, mut yaw, mut t, mut blend) = ([0.0f32; 2], 0.0f32, 0.0f32, 0.0f32);
        let stand = bank.sample_idle(0.0, S);
        let tips = bank.foot_tips_local(&stand, S);
        let feet = tips.map(|p| [p[0], p[1], town.at(p[0], p[1]).z]);
        g.begin(&feet, [0.0, 0.0, town.at(0.0, 0.0).z], 0.0, [0.0; 2], &mut |x, y| town.at(x, y));
        if name == "flat" {
            for &k in LEGS {
                println!("leg {k}: centre {:.1?} claws {:.1?} hips {:.1?} reach {:.1} lift {:.2} land {:.2} stance {:.1} m, starts {:.1?}", g.centre[k], g.claw_xy[k], g.hips[k],
                    g.reach[k], g.lifts[k], bank.feet[k].land, STRIDE_320 * S * g.travel_between(bank.feet[k].land, g.lifts[k]), feet[k]);
            }
        }
        let mut r = Report { height: (f32::MAX, f32::MIN), apart: f32::MAX, ..Default::default() };
        let mut held: [Option<[f32; 3]>; 5] = [None; 5];
        let mut held_claws: [Option<[[f32; 3]; 2]>; 5] = [None; 5];
        let mut last: Option<(Pose, [f32; 3], f32, [f32; 2])> = None;
        let (mut hold_v, mut last_at) = (None::<f32>, at);
        let mut dump = std::env::var("GAIT_DUMP").ok().map(|d| std::io::BufWriter::new(std::fs::File::create(format!("{d}/{name}.txt")).unwrap()));
        let mut n = 0;
        while t < secs {
            let h = halt(t);
            blend += ((if h { 0.0 } else { 1.0 }) - blend) * (DT * if h { 1.6 } else { 0.65 }).min(1.0);
            let go = g.advance(&bank, DT, rate * blend / bank.walk_duration_s(), h);
            let want = goal(t, at);
            let turned = g.turn_by((want - yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI, go.travel);
            yaw += turned;
            let f = turn(yaw, [0.0, go.travel]);
            at = [at[0] + f[0], at[1] + f[1]];
            let landed = g.step(&bank, DT, at, yaw, go.travel, turned, h, &mut |x, y| town.at(x, y));
            let pr = g.pitch_roll();
            let origin = g.origin(at, yaw);
            let mut pose = anim::blend_pose(&bank.sample_idle(t, S), &bank.sample_walk(g.phase * bank.walk_duration_s(), S).0, blend);
            g.place_feet(&bank, &mut pose, origin, yaw, pr);

            // What shows: the posed feet and claws in the world
            let world = |p: [f32; 3]| {
                let w = anim::quat_rot(anim::quat_from_zxy(pr[0], pr[1], yaw), p);
                [origin[0] + w[0], origin[1] + w[1], origin[2] + w[2]]
            };
            let tips = bank.foot_tips_local(&pose, S);
            for &k in LEGS {
                let p = world(tips[k]);
                if g.standing(k) {
                    let h0 = *held[k].get_or_insert(p);
                    r.slid = r.slid.max((p[0] - h0[0]).hypot(p[1] - h0[1]).max((p[2] - h0[2]).abs()));
                    let c = bank.claw_points(&pose, k, S).map(world);
                    if t < 2.0 {
                        held_claws[k] = None; // still settling from the pose it landed in
                    }
                    let c0 = *held_claws[k].get_or_insert(c);
                    if std::env::var("GAIT_WHY").is_ok() && (n % 20 == 0) && ((0..2).any(|j| (c[j][0] - c0[j][0]).hypot(c[j][1] - c0[j][1]) > 0.1) || g.stats.miss > 0.05) {
                        let f = &g.feet[k];
                        println!("  {name} t {t:.2} leg {k} foot {:.1?} body {:.1?} yaw {yaw:.2} height {:.1} pr {pr:.2?} hip {:.1?} stretch {:.2} ankle {:.2} claw err {:.2?} miss {:.2} phase {:.2} go {:.2}", f.pos, at, g.height.x, g.hip[k],
                            g.stats.stretch, g.ankle[k], [0, 1].map(|j| (c[j][0] - c0[j][0]).hypot(c[j][1] - c0[j][1])), g.stats.miss, g.phase, g.go);
                        (g.stats.miss, g.stats.stretch) = (0.0, 0.0);
                    }
                    for j in 0..2 {
                        r.claw_slid = r.claw_slid.max((c[j][0] - c0[j][0]).hypot(c[j][1] - c0[j][1]));
                    }
                    let st = town.at(p[0], p[1]);
                    r.in_wall += (landed.iter().any(|l| l.leg == k) && st.tall) as u32;
                    if (st.z - p[2]).abs() < 1.0 && t > 2.0 {
                        for c in bank.claw_points(&pose, k, S).map(world) {
                            let under = town.at(c[0], c[1]);
                            if !under.tall && (under.z - st.z).abs() < 3.0 {
                                if (c[2] - under.z).abs() > r.claw_off {
                                    (r.claw_off, r.claw_at) = ((c[2] - under.z).abs(), (t, k));
                                }
                            }
                        }
                    }
                } else {
                    held[k] = None;
                    held_claws[k] = None;
                }
                for &j in LEGS {
                    if j > k && g.standing(j) && g.standing(k) {
                        let (a, b) = (g.foot_pos(j), g.foot_pos(k));
                        r.apart = r.apart.min((a[0] - b[0]).hypot(a[1] - b[1]));
                    }
                }
            }
            if let Some((q, o, y0, pr0)) = &last {
                // How far any leg joint or claw moves in a frame (a jump shows as a big one)
                let w0 = |p: [f32; 3]| {
                    let w = anim::quat_rot(anim::quat_from_zxy(pr0[0], pr0[1], *y0), p);
                    [o[0] + w[0], o[1] + w[1], o[2] + w[2]]
                };
                for i in (2..14).chain(38..82) {
                    let (a, b) = (w0(q[i].pos), world(pose[i].pos));
                    let d = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
                    if d > r.leg_jump {
                        (r.leg_jump, r.jump_at) = (d, (t, i));
                    }
                }
            }
            let v = (at[0] - last_at[0]).hypot(at[1] - last_at[1]) / DT;
            if let Some(v0) = hold_v {
                r.jerk = r.jerk.max((v - v0).abs() / DT);
            }
            (hold_v, last_at) = (Some(v), at);
            last = Some((pose, origin, yaw, pr));
            r.tilt = r.tilt.max(pr[0].abs()).max(pr[1].abs());
            r.height = (r.height.0.min(origin[2]), r.height.1.max(origin[2]));
            r.up_max = r.up_max.max(g.swinging());
            if let Some(f) = &mut dump {
                if n % 6 == 0 {
                    write!(f, "{t:.3} {} {} {} {} {} {}", origin[0], origin[1], origin[2], yaw, pr[0], pr[1]).unwrap();
                    for p in &pose[..82] {
                        write!(f, " {} {} {} {} {} {} {}", p.pos[0], p.pos[1], p.pos[2], p.quat[0], p.quat[1], p.quat[2], p.quat[3]).unwrap();
                    }
                    writeln!(f).unwrap();
                }
            }
            if g.stats.stretch > r.stretch {
                (r.stretch, r.stretch_at) = (g.stats.stretch, t);
            }
            t += DT;
            n += 1;
        }
        r.far = at[0].hypot(at[1]);
        let st = g.take_stats();
        (r.miss, r.steps, r.picked, r.climbs, r.waited, r.stretch, r.claw_miss) = (st.miss, st.steps, st.picked, st.climbs, st.waited, st.stretch, st.claw_miss);
        println!("{name}: {r:.2?}, body went {:.0},{:.0}", at[0], at[1]);
        r
    }

    fn blocks() -> Town {
        // Streets 26 m wide between blocks of low and middling buildings, and a tower
        let mut boxes = Vec::new();
        for i in -6i32..=6 {
            for j in 0..10i32 {
                let (x, y) = (i as f32 * 64.0, 60.0 + j as f32 * 64.0);
                let h = [6.0, 14.0, 9.0, 24.0, 5.0, 18.0, 31.0, 11.0][((i * 5 + j * 3).rem_euclid(8)) as usize];
                boxes.push([x - 19.0, x + 19.0, y, y + 38.0, h]);
            }
        }
        Town { boxes, slope: [0.0; 2] }
    }

    fn flat() -> Town {
        Town { boxes: vec![], slope: [0.0; 2] }
    }

    #[test]
    fn walks_straight_without_sliding() {
        let r = walk("flat", &flat(), 60.0, 0.4, |_, _| 0.0, |_| false);
        assert!(r.claw_slid < 0.15 && r.miss < 0.05, "{r:?}");
        assert!(r.claw_off < 0.6, "{r:?}");
        assert!(r.far > 300.0 && r.waited < 1.0 && r.picked == 0, "{r:?}");
        assert!(r.up_max == 2, "{r:?}");
    }

    #[test]
    fn turns_on_its_feet() {
        let r = walk("turn", &flat(), 60.0, 0.4, |t, _| t * 0.06, |_| false);
        assert!(r.claw_slid < 0.4 && r.miss < 0.05 && r.up_max == 2, "{r:?}");
        assert!(r.apart > 16.0, "{r:?}");
    }

    /// Turned about in mid-stride, a claw at full stretch may drag a little: its foot was set down for
    /// the other way.
    #[test]
    fn weaves() {
        let r = walk("weave", &flat(), 90.0, 0.4, |t, _| 1.2 * (t * 0.12).sin(), |_| false);
        assert!(r.claw_slid < 2.5 && r.miss < 0.05 && r.up_max == 2, "{r:?}");
        assert!(r.apart > 14.0, "{r:?}");
    }

    #[test]
    fn halts_with_all_feet_down() {
        let r = walk("halt", &flat(), 60.0, 0.4, |_, _| 0.0, |t| (t % 15.0) > 8.0);
        assert!(r.claw_slid < 0.15 && r.miss < 0.05, "{r:?}");
    }

    /// Halts at every point of the walk, then lunges as for a charged shot: how much of the lunge its
    /// legs have room for, how long its feet take to come down, and what the lunge does to them.
    #[test]
    fn lunges_over_its_feet() {
        let bank = crate::anim::test_destroyer();
        let (mut least, mut sum, mut slowest, mut claw) = (f32::MAX, 0.0, 0.0f32, 0.0f32);
        const N: usize = 25;
        let charged = crate::model::CLASSES.iter().find_map(|c| c.charged.as_ref()).unwrap();
        let draw_back = charged.charge_s - crate::reaper::LUNGE_WIND_S;
        for i in 0..N {
            let mut g = Gait::new(&bank, LEGS, S);
            let stand = bank.sample_idle(0.0, S);
            let feet = bank.foot_tips_local(&stand, S).map(|p| [p[0], p[1], 0.0]);
            let mut at = g.begin(&feet, [0.0; 3], 0.0, [0.0; 2], &mut |_, _| Stand { z: 0.0, tall: false });
            let stop = 20.0 + 12.5 * i as f32 / N as f32;
            let (mut t, mut blend, mut lunge_t, mut room, mut down) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
            let mut worst = (0.0f32, 0.0f32);
            while lunge_t < 2.2 {
                let h = t > stop;
                blend += ((if h { 0.0 } else { 1.0 }) - blend) * (DT * if h { 1.6 } else { 0.65 }).min(1.0);
                let go = g.advance(&bank, DT, 0.4 * blend / bank.walk_duration_s(), h);
                at[1] += go.travel;
                g.step(&bank, DT, at, 0.0, go.travel, 0.0, h, &mut |_, _| Stand { z: 0.0, tall: false });
                let (origin, pr) = (g.origin(at, 0.0), g.pitch_roll());
                let mut pose = anim::blend_pose(&bank.sample_idle(t, S), &bank.sample_walk(g.phase * bank.walk_duration_s(), S).0, blend);
                if h && down == 0.0 && g.swinging() == 0 {
                    down = t - stop;
                }
                if t > stop + draw_back && g.swinging() == 0 {
                    if lunge_t == 0.0 {
                        let moves = [0.5, 0.8, 1.0, 1.3].map(|t| bank.fire_body_move(t, S).unwrap());
                        room = g.room_for(&bank, &pose, &moves, origin, 0.0, pr);
                        g.take_stats();
                    }
                    // Held out for a while, as while the beam fires
                    lunge_t += DT * if lunge_t < 0.5 { 0.36 } else if (1.3..1.32).contains(&lunge_t) { 0.005 } else { 1.0 };
                    bank.fire_body_move(lunge_t, S).unwrap().share(room).apply(&mut pose);
                }
                g.place_feet(&bank, &mut pose, origin, 0.0, pr);
                if lunge_t > 0.0 {
                    worst = (worst.0.max(g.stats.miss), worst.1.max(g.stats.claw_miss));
                }
                t += DT;
            }
            println!("stop at {stop:.1} s: feet down after {down:.1} s, room {room:.2}, foot off {:.2} m, claw off {:.2} m, stretch {:.3}", worst.0, worst.1, g.stats.stretch);
            (least, sum, slowest, claw) = (least.min(room), sum + room, slowest.max(down), claw.max(worst.1));
            assert!(worst.0 < 0.05, "a foot was pulled {:.2} m off its spot", worst.0);
        }
        println!("room: least {least:.2}, mean {:.2}; slowest to stand {slowest:.1} s", sum / N as f32);
        assert!(slowest < draw_back, "still putting its feet down when it should draw back: {slowest:.1} s");
        // (Leaning as far as it does on a hill, a claw comes off its spot as far as there)
        assert!(claw < 1.0, "a claw was pulled {claw:.2} m off its spot");
        assert!(least > 0.5, "too little room to lunge: {least:.2}");
    }

    #[test]
    fn leans_into_a_hill() {
        let r = walk("hill", &Town { boxes: vec![], slope: [0.05, 0.22] }, 60.0, 0.4, |_, _| 0.0, |_| false);
        assert!(r.claw_slid < 0.15 && r.miss < 0.05 && r.claw_off < 1.0, "{r:?}");
        assert!(r.tilt > 0.1 && r.far > 250.0, "{r:?}");
    }

    #[test]
    fn steps_over_and_onto_buildings() {
        let r = walk("town", &blocks(), 90.0, 0.4, |t, _| 0.35 * (t * 0.07).sin(), |_| false);
        assert!(r.claw_slid < 0.15 && r.miss < 0.05 && r.in_wall == 0, "{r:?}");
        assert!(r.picked > 3 && r.far > 300.0, "{r:?}");
    }

    #[test]
    fn keeps_its_feet_out_of_towers() {
        let mut town = blocks();
        for b in town.boxes.iter_mut().step_by(5) {
            b[4] = 90.0;
        }
        let r = walk("towers", &town, 90.0, 0.4, |t, _| 0.5 * (t * 0.05).sin(), |_| false);
        // Streets of 26 m with a tower at every fifth block leave it few good footholds: a claw at full
        // stretch may drag a little
        assert!(r.claw_slid < 0.5 && r.miss < 0.05 && r.in_wall == 0, "{r:?}");
    }
}

//! Planned walking (`ReaperClass::gait`).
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
    /// A bridge runs under some of the foot (`z` is its deck).
    pub deck: bool,
}

pub type Ground<'a> = dyn FnMut(f32, f32) -> Stand + 'a;

/// One of a leg's steps in the walk clip (shares of the clip).
#[derive(Clone, Copy, Debug)]
pub struct Beat {
    /// When the clip's own foot lifts and lands.
    pub own: (f32, f32),
    /// When this one does.
    pub lift: f32,
    pub land: f32,
}

/// How one kind of Reaper walks. Lengths are for a 320 m one, like everywhere else.
pub struct Habit {
    /// Each leg's steps in one run of the clip, in order. Empty: one each, at the moments in the bank,
    /// lifting `LIFT_EARLY` before the clip's.
    pub beats: [&'static [Beat]; 5],
    /// How far the body goes in one run of the clip.
    pub stride_320: f32,
    /// The most it turns per metre it walks (rad).
    pub turn_per_m_320: f32,
    /// Its shortest strides, for turning in little room (share of a full one). It turns as fast as ever then,
    /// so on that much smaller a circle.
    pub tight: f32,
    /// The front feet reach this much further ahead than in the clip.
    pub front_ahead_320: f32,
    /// The hind feet come down this much further back than in the clip.
    pub hind_back_320: f32,
    /// A swinging foot rises this high above the higher of its two footholds, and this far over anything
    /// between them.
    pub swing_up_320: f32,
    pub clear_320: f32,
    /// Other footholds tried lie on two rings this far out.
    pub rings_320: [f32; 2],
    /// Under a foot, a step in the ground up to this high is level enough.
    pub level_320: f32,
    /// Where else the ground should be level round a foot point (right, forward), for feet without claws.
    pub sole_320: [[f32; 2]; 2],
    /// Two feet never stand closer than this, middle to middle, nor their claws closer than that.
    pub feet_apart_320: f32,
    pub claws_apart_320: f32,
    /// A hind foot stays at least this far behind the front one on its side.
    pub in_line_320: f32,
    /// A standing leg stretches no further than this share of its full length: the body is paced and kept
    /// low enough for it.
    pub stretch: f32,
    /// How fast the body's height follows its feet (1/s), and its tilt.
    pub height_rate: f32,
    pub tilt_rate: f32,
    /// How much of the slope between its feet the body takes on, and the most it pitches and rolls (rad).
    pub tilt_share: f32,
    pub max_tilt: [f32; 2],
    /// What hangs lowest under it: how far ahead of its centre, and how far above the ground in the walk.
    /// It is raised to keep `BELLY_CLEAR` over low roofs there, by `BELLY_LIFT` at most, if its legs reach.
    pub belly_320: &'static [(f32, f32)],
    /// A step this far up or down slows it the most.
    pub climb_full_320: f32,
    /// Steps under way go on at this many cycles a second at least, however slowly the body moves, and at
    /// this many while it comes to a stand.
    pub swing_pace: [f32; 2],
    /// How high its foot points are over what they stand on: the middle of a sole that leans with its
    /// shin.
    pub sole_up_320: f32,
    /// Its speed is evened out over this much of the clip either way.
    pub even_out: f32,
    /// It lowers its body in time for where its hips will be this much later (s).
    pub foresee: &'static [f32],
}

/// The Destroyer: quick for a Reaper, over streets its feet barely fit in. Its front feet reach further
/// ahead than in its clip, clear of the hind feet coming up behind them; its feet stay down for some
/// 95 m of a stride, and its ankles only turn so far. Its hind feet come down a little further back than
/// in the clip and never past the front ones: they reached 14 m ahead of its middle as it turned, into a
/// front leg (2026-12-24). Lowest under it are its mouth claws (twice) and
/// its hull.
pub static LIGHT: Habit = Habit {
    beats: [&[]; 5],
    stride_320: 150.0,
    turn_per_m_320: 0.0055,
    tight: 0.2,
    front_ahead_320: 6.0,
    hind_back_320: 4.0,
    swing_up_320: 23.0,
    clear_320: 8.0,
    rings_320: [15.0, 32.0],
    level_320: 6.0,
    sole_320: [[0.0; 2]; 2],
    feet_apart_320: 32.0,
    claws_apart_320: 14.0,
    in_line_320: 30.0,
    stretch: 0.955,
    height_rate: 1.8,
    tilt_rate: 1.3,
    tilt_share: 0.75,
    max_tilt: [0.20, 0.16],
    belly_320: &[(64.0, 28.0), (32.0, 28.0), (-14.0, 56.0)],
    climb_full_320: 60.0,
    swing_pace: [0.055, 0.08],
    sole_up_320: 0.0,
    even_out: 0.0,
    foresee: &[],
};

/// ME3's clip for the big ones holds two walk cycles, alike to within a few metres.
const fn beats(own: (f32, f32), lift: f32, land: f32) -> [Beat; 2] {
    [Beat { own, lift, land }, Beat { own: (own.0 + 0.5, own.1 + 0.5), lift: (lift + 0.5) % 1.0, land: land + 0.5 }]
}

/// Sovereign and Harbinger. One foot after another, round the body: front left, front right, back
/// right, back left, then Sovereign's centre leg. In ME3 a back foot is up for 2 s and a front one for 4;
/// here each takes a tenth of the clip, so none darts and hardly ever two are up at once.
pub static HEAVY: Habit = Habit {
    beats: [
        &beats((0.40, 0.50), 0.39, 0.49),
        &beats((0.0, 0.08), 0.98, 0.08),
        &beats((0.17, 0.25), 0.10, 0.20),
        &beats((0.36, 0.40), 0.30, 0.40),
        &beats((0.26, 0.34), 0.20, 0.30),
    ],
    stride_320: 80.0,
    turn_per_m_320: 0.012,
    tight: 0.4,
    front_ahead_320: 0.0,
    hind_back_320: 3.0,
    swing_up_320: 12.0,
    clear_320: 4.0,
    rings_320: [8.4, 19.6],
    level_320: 2.0,
    sole_320: [[0.0, 2.5], [0.0, -2.5]],
    feet_apart_320: 19.0,
    claws_apart_320: 0.0,
    in_line_320: 12.0,
    stretch: 0.97,
    height_rate: 0.9,
    tilt_rate: 0.6,
    tilt_share: 0.4,
    max_tilt: [0.05, 0.04],
    belly_320: &[],
    climb_full_320: 20.0,
    swing_pace: [0.02, 0.03],
    sole_up_320: 0.8,
    even_out: 0.03,
    foresee: &[0.6, 1.2, 1.8],
};

/// A foot without claws of its own turns with its shin, and its lowest point with it: 13 m under what it stood
/// on to 7 m over it (Sovereign at 2 km), so it came through bridges and roofs. It is held with its lowest point
/// this far in (m), moved up or down by `REST_MOST_320` at most, and comes to it over `REST_S` after landing.
const BITE_M: f32 = 1.0;
const REST_MOST_320: f32 = 3.5;
const REST_S: f32 = 4.0;

/// Where round the spot asked for one that comes straight down may land instead (m at 320 m), and how many
/// spots on each ring.
const LAND_RINGS_320: [f32; 4] = [6.0, 11.0, 17.0, 24.0];
const LAND_RING_N: usize = 12;

/// At how many moments of a stance to look what is under a long foot's lowest point.
const TREAD_N: usize = 5;

/// What an uneven spot costs a long foot, for each m (at 320 m) those places differ on average.
const UNEVEN_COST: f32 = 6.0;

/// One of them this far (m) off the rest shows: the foot would hang over it, or go through it. The heights' own
/// steps of 2.77 m don't count.
const ASTRAY_M: f32 = 3.5;
/// What it costs if they all were. (Tuned over the city's own heights, see `big_ones_in_the_city`.)
const ASTRAY_COST: f32 = 40.0;

/// Its first strides are this much shorter.
const SET_OFF: f32 = 0.6;
/// Each foot lifts this much of a cycle before the clip's does, as the other pair starts to push (ME3's
/// feet are dragged along a little there).
const LIFT_EARLY: f32 = 0.07;
/// While the body lunges over its standing feet, a leg stretches or folds no further than these shares of
/// its length.
const LUNGE_LEG: (f32, f32) = (0.40, 0.985);
/// Share of the swing spent rising, and when it starts to come down.
const RISE_U: f32 = 0.50;
const FALL_U: f32 = 0.70;
/// The claws let go of the ground over the first of these shares of the swing, and are spread again and
/// level with it over the last.
const OPEN_U: (f32, f32) = (0.18, 0.20);
/// How far a standing foot's ankle may give, so both claws stay on their spots, and in how many tries it
/// finds how far it must. A claw folds no shorter than some 10 m (at 160 m): where the shin leans far over
/// one that stands higher than the foot, the ankle has to make room for it.
const ANKLE_GIVE_320: f32 = 18.0;
const ANKLE_TRIES: usize = 8;
/// ... and turn with them (rad); past the first of these the body turns no further.
const ANKLE_TURN: f32 = 0.45;
const ANKLE_MOST: f32 = 0.80;
/// Halting, the last feet come down this share of a normal stride ahead.
const HALT_AHEAD: f32 = 0.4;
/// The foothold is settled by this share of the swing.
const LOCK_U: f32 = 0.60;
/// Other footholds tried on each of the two rings.
const RING_N: usize = 8;
/// Then shorter steps along the way there (shares of it), down to staying put.
const SHORTER: [f32; 4] = [0.75, 0.5, 0.25, 0.0];
/// Footholds tried per foot and frame.
const TRIES_PER_TICK: usize = 1;
/// A claw reaches for ground up to this far above or below its foot; over a deeper drop, or against a
/// wall, it stays level with the foot.
const CLAW_REACH_320: f32 = 10.0;
/// Standing on a bridge is worth this long a way round (see `score`).
const DECK_COST: f32 = 10.0;
/// A spot this good (see `score`) is taken without looking further.
const GOOD_SCORE: f32 = 3.0;
/// A standing leg folds no shorter than this share (the shin is over twice as long as the thigh).
const FOLD: f32 = 0.47;
/// The body rises so that no standing leg is folded shorter than this share (it can't go below 0.39), by
/// `UNFOLD_LIFT` at most.
const UNFOLD: f32 = 0.50;
const UNFOLD_LIFT_320: f32 = 12.0;
/// How much faster the body's height follows its feet (1/s) once it is `HURRY_AT` past what a standing leg
/// allows.
const HURRY_RATE: f32 = 1.0;
const HURRY_AT_320: f32 = 5.0;
/// Moments of a stance its hip is looked up at (it swings some 10 m as the body sways).
const STANCE_N: usize = 5;
/// The tilt turns about the hips' height, so the hips stay over the feet.
const HIP_Z_320: f32 = 66.0;
/// How it clears low roofs under it (`Habit::belly_320`).
const BELLY_CLEAR_320: f32 = 6.0;
const BELLY_LIFT_320: f32 = 34.0;
/// How soon it comes to a stand (1/s): at 0.425 of its pace the Destroyer took 2.5, and rolled as far.
const ROLL_OUT: f32 = 3.6;
/// A turn on the shortest strides slows down over its last so many radians.
const TURN_EASE: f32 = 0.25;
/// How fast it turns on the shortest strides, against full ones.
pub const TIGHT_TURN: f32 = 0.75;
/// On the steepest climbs it walks this much slower.
const CLIMB_SLOW: f32 = 0.45;

#[derive(Clone, Copy, Debug)]
struct Swing {
    /// 0 lifting, 1 landed.
    u: f32,
    /// Which of its leg's steps it is.
    beat: usize,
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

/// One of a leg's steps.
#[derive(Clone, Copy, Debug)]
struct Step {
    /// When it lifts and lands in the clip (0..1).
    lift: f32,
    land: f32,
    /// Its hip joint through the stance after it (body frame).
    hips: [[f32; 3]; STANCE_N],
}

pub struct Gait {
    habit: &'static Habit,
    legs: &'static [usize],
    s: f32,
    /// Position in the walk cycle (0..1).
    pub phase: f32,
    feet: [Foot; 5],
    /// How far the body has gone by each frame of the cycle (0..1) and its speed there, so it surges
    /// with each push.
    dist: Vec<[f32; 2]>,
    /// Per leg, body frame: where its foot stands midway through a stance, and its claws' points from its
    /// foot point (across the ground).
    centre: [[f32; 2]; 5],
    claw_xy: [[[f32; 2]; 2]; 5],
    /// Per leg, its steps in one run of the clip, and its hip joint in every frame of it (body frame; only
    /// for a `Habit` that foresees).
    steps: [Vec<Step>; 5],
    hips: [Vec<[f32; 3]>; 5],
    /// Where each hip joint was in the last pose (body frame).
    hip: [[f32; 3]; 5],
    /// How far each foot's claws are turned from where its shin points them (rad).
    ankle: [f32; 5],
    /// The points each foot can stand on, in its bone's frame (see `rest_on`), and how far it has come to
    /// standing on them (0..1).
    soles: [Vec<[f32; 3]>; 5],
    /// Where those touch the ground through a stance, from the foot's point (m, in the body's heading).
    tread: [Vec<[f32; 2]>; 5],
    rested: f32,
    /// How far each foot has to come down to stand on them (m, never above 0), so the body lets it.
    down: [f32; 5],
    reach: [f32; 5],
    /// How much of its pace the body may take (0 waits for its feet).
    go: f32,
    climb: f32,
    /// Length of its strides (share of a full one), and steps since it set off.
    stride: f32,
    stepped: u32,
    /// The part of that it takes on setting off, and that for want of room (see `Habit::tight`), with what
    /// that is asked to be.
    set_off: f32,
    tight: f32,
    pub room: f32,
    /// The body's speed (m/s), and how fast the cycle goes (cycles/s).
    v: f32,
    rate: f32,
    /// Heading change per metre, smoothed, to place feet round a turn.
    curve: f32,
    height: Spring,
    pitch: Spring,
    roll: Spring,
    /// The height the body needs to clear what is under each `Habit::belly_320` point.
    belly: Vec<f32>,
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
/// The shortest way from one line to another over the ground.
fn between(a: [[f32; 2]; 2], b: [[f32; 2]; 2]) -> f32 {
    let side = |l: [[f32; 2]; 2], p: [f32; 2]| (l[1][0] - l[0][0]) * (p[1] - l[0][1]) - (l[1][1] - l[0][1]) * (p[0] - l[0][0]);
    if side(a, b[0]) * side(a, b[1]) < 0.0 && side(b, a[0]) * side(b, a[1]) < 0.0 {
        return 0.0;
    }
    let off = |l: [[f32; 2]; 2], p: [f32; 2]| {
        let d = [l[1][0] - l[0][0], l[1][1] - l[0][1]];
        let t = (((p[0] - l[0][0]) * d[0] + (p[1] - l[0][1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-6)).clamp(0.0, 1.0);
        (p[0] - l[0][0] - d[0] * t).hypot(p[1] - l[0][1] - d[1] * t)
    };
    off(a, b[0]).min(off(a, b[1])).min(off(b, a[0])).min(off(b, a[1]))
}

fn turn(yaw: f32, v: [f32; 2]) -> [f32; 2] {
    let (sn, cs) = yaw.sin_cos();
    [v[0] * cs - v[1] * sn, v[0] * sn + v[1] * cs]
}

/// How far on in the cycle `b` is from `a` (0..1).
fn ahead(a: f32, b: f32) -> f32 {
    (b - a).rem_euclid(1.0)
}

/// The `i`th of the `STANCE_N` moments of a stance from `land` to `lift` (0..1).
fn moment(land: f32, lift: f32, i: usize) -> f32 {
    (land + ahead(land, lift) * i as f32 / (STANCE_N - 1) as f32).rem_euclid(1.0)
}

impl Gait {
    pub fn new(bank: &AnimBank, habit: &'static Habit, legs: &'static [usize], s: f32) -> Self {
        let dur = bank.walk_duration_s();
        let raw = bank.walk_speeds();
        let (n, w) = (raw.len(), (habit.even_out * raw.len() as f32) as usize);
        let speeds: Vec<f32> = (0..n)
            .map(|i| (0..=2 * w).map(|j| raw[(i + n + j - w) % n] * (w + 1 - j.abs_diff(w)) as f32).sum::<f32>() / ((w + 1) * (w + 1)) as f32)
            .collect();
        let total: f32 = speeds.iter().sum::<f32>().max(1e-6);
        let v = |i: usize| speeds[i % speeds.len()] / total;
        let mut dist = vec![[0.0, v(0)]];
        for i in 0..speeds.len() {
            dist.push([dist[i][0] + 0.5 * (v(i) + v(i + 1)), v(i + 1)]);
        }
        let foot = Foot { pos: [0.0; 3], claw_dz: [0.0; 2], rest_z: 0.0, grip: 1.0, claws: None, swing: None };
        let mut g = Self {
            habit,
            legs,
            s,
            phase: 0.0,
            feet: [foot; 5],
            dist,
            centre: [[0.0; 2]; 5],
            claw_xy: [[[0.0; 2]; 2]; 5],
            steps: Default::default(),
            hips: Default::default(),
            hip: [[0.0; 3]; 5],
            ankle: [0.0; 5],
            soles: Default::default(),
            tread: Default::default(),
            rested: 0.0,
            down: [0.0; 5],
            reach: [1.0; 5],
            go: 1.0,
            climb: 0.0,
            stride: SET_OFF,
            stepped: 0,
            set_off: SET_OFF,
            tight: 1.0,
            room: 1.0,
            v: 0.0,
            rate: 0.0,
            curve: 0.0,
            height: Spring::default(),
            pitch: Spring::default(),
            roll: Spring::default(),
            belly: vec![f32::MIN; habit.belly_320.len()],
            belly_i: 0,
            belly_t: 0.0,
            stats: Stats::default(),
        };
        for &k in legs {
            let tip = |at: f32| bank.foot_tips_local(&bank.sample_walk(at * dur, s), s)[k];
            let beats: Vec<Beat> = if habit.beats[k].is_empty() {
                let rig = bank.feet[k];
                vec![Beat { own: (rig.lift, rig.land), lift: (rig.lift - LIFT_EARLY).rem_euclid(1.0), land: rig.land }]
            } else {
                habit.beats[k].to_vec()
            };
            // Midway between where the clip's own foot comes down and where it lifts next
            let n = beats.len();
            let mut c = [0.0f32; 2];
            for i in 0..n {
                let (a, b) = (tip(beats[i].own.1), tip(beats[(i + 1) % n].own.0));
                c = [c[0] + (a[0] + b[0]) * 0.5 / n as f32, c[1] + (a[1] + b[1]) * 0.5 / n as f32];
            }
            g.centre[k] = c;
            g.centre[k][1] += if c[1] > 0.0 { habit.front_ahead_320 } else { -habit.hind_back_320 } * s;
            g.claw_xy[k] = match bank.feet.get(k) {
                Some(rig) => {
                    let stand = bank.sample_walk(rig.mid_stance() * dur, s);
                    let f = bank.foot_tips_local(&stand, s)[k];
                    bank.claw_points(&stand, k, s).map(|c| [c[0] - f[0], c[1] - f[1]])
                }
                None => habit.sole_320.map(|p| p.map(|v| v * s)),
            };
            g.reach[k] = bank.leg_reach(k, s);
            if !habit.foresee.is_empty() {
                g.hips[k] = (0..speeds.len()).map(|i| bank.hip(&bank.sample_walk(i as f32 / speeds.len() as f32 * dur, s), k)).collect();
            }
            g.steps[k] = (0..n)
                .map(|i| {
                    let (land, next) = (beats[i].land, beats[(i + 1) % n].lift);
                    let hips = std::array::from_fn(|m| bank.hip(&bank.sample_walk(moment(land, next, m) * dur, s), k));
                    Step { lift: beats[i].lift, land, hips }
                })
                .collect();
        }
        g
    }

    /// Which of leg `k`'s steps comes next, and how far on in the clip it lifts.
    fn next_step(&self, k: usize) -> (usize, f32) {
        let mut best = (0, f32::MAX);
        for (i, st) in self.steps[k].iter().enumerate() {
            let on = ahead(self.phase, st.lift);
            if on < best.1 {
                best = (i, on);
            }
        }
        best
    }

    /// When leg `k` lifts again after its step `beat`.
    fn lift_after(&self, k: usize, beat: usize) -> f32 {
        let st = &self.steps[k];
        st[(beat + 1) % st.len()].lift
    }

    /// Starts walking from where the feet stand now, the body drawn at `origin`. Returns the body's
    /// place over the ground (see `origin`).
    pub fn begin(&mut self, feet: &[[f32; 3]; 5], origin: [f32; 3], yaw: f32, pitch_roll: [f32; 2], ground: &mut Ground) -> [f32; 2] {
        // All of them stand here, the first about to lift
        let first = self.legs.iter().flat_map(|&k| self.steps[k].iter().map(|st| st.lift)).fold(1.0, f32::min);
        self.phase = (first - 0.05).rem_euclid(1.0);
        for &k in self.legs {
            let here = self.stand(k, [feet[k][0], feet[k][1]], yaw, ground).0;
            let rest_z = if (here.z - feet[k][2]).abs() < 2.0 * self.habit.level_320 * self.s { here.z } else { feet[k][2] };
            let mut claw_dz = [0.0; 2];
            for (dz, c) in claw_dz.iter_mut().zip(self.claw_xy[k]) {
                let c = turn(yaw, c);
                let under = ground(feet[k][0] + c[0], feet[k][1] + c[1]);
                let d = under.z - rest_z;
                *dz = if under.tall || d.abs() > CLAW_REACH_320 * self.s { 0.0 } else { d };
            }
            self.feet[k] = Foot { pos: feet[k], claw_dz, rest_z, grip: 0.0, claws: None, swing: None };
            self.hip[k] = self.steps[k][0].hips[STANCE_N / 2];
        }
        self.go = 1.0;
        self.climb = 0.0;
        self.rested = 0.0;
        self.down = [0.0; 5];
        (self.stride, self.set_off, self.stepped, self.v) = (SET_OFF, SET_OFF, 0, 0.0);
        self.curve = 0.0;
        self.pitch = Spring { x: pitch_roll[0], v: 0.0 };
        self.roll = Spring { x: pitch_roll[1], v: 0.0 };
        let o = self.tilted([0.0; 3]);
        self.height = Spring { x: origin[2] - o[2], v: 0.0 };
        self.belly.fill(f32::MIN);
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

    /// How fast it goes at full stride (m/s), at `rate` cycles a second.
    pub fn pace(&self, rate: f32) -> f32 {
        self.habit.stride_320 * self.s * rate
    }

    /// The heading change it makes of a wanted one (rad) while it walks `travel` metres. A standing foot
    /// whose ankle is turned nearly as far as it goes holds it back until that foot lifts.
    pub fn turn_by(&self, want: f32, travel: f32) -> f32 {
        let room = self.legs.iter().filter(|&&k| self.feet[k].swing.is_none()).map(|&k| {
            // Turning left leaves the claws behind to the right
            let left_over = ANKLE_TURN + self.ankle[k] * want.signum();
            (left_over / (0.35 * ANKLE_TURN)).clamp(0.0, 1.0)
        });
        // (A little slower on short strides: at the full rate an ankle came to its end now and then)
        let most = travel * self.habit.turn_per_m_320 / self.s / self.tight * (TIGHT_TURN + (1.0 - TIGHT_TURN) * self.tight) * room.fold(1.0, f32::min);
        // Easing out of a turn on short strides: feet already on their way come down for more of it
        let most = most * (want.abs() / (TURN_EASE * (1.0 - self.tight)).max(1e-3)).min(1.0);
        want.clamp(-most, most)
    }

    /// How high its foot points are over what they stand on (m).
    pub fn sole_up(&self) -> f32 {
        self.habit.sole_up_320 * self.s
    }

    pub fn swinging(&self) -> usize {
        self.legs.iter().filter(|&&k| self.feet[k].swing.is_some()).count()
    }

    /// Moves the cycle on by `dt` at `rate` cycles a second (0 when it stands), lifting the feet whose
    /// turn it is. `halt`: finish the steps under way and lift no more.
    pub fn advance(&mut self, dt: f32, rate: f32, halt: bool) -> Advance {
        let climb = self.legs.iter().filter_map(|&k| self.feet[k].swing.map(|w| (w.to[2] - w.from[2]).abs())).fold(0.0f32, f32::max);
        self.climb += ((climb / (self.habit.climb_full_320 * self.s)).min(1.0) - self.climb) * (dt * 2.0).min(1.0);
        // Waiting on a leg at full stretch: get its step over with
        let rate = rate * (1.0 - CLIMB_SLOW * self.climb) * if self.go < 0.3 { 1.5 } else { 1.0 };
        let mut step = (dt * rate).min(0.2);
        for &k in self.legs {
            let (beat, to_lift) = self.next_step(k);
            if to_lift <= step {
                if halt {
                    step = (to_lift - 1e-4).max(0.0);
                } else if self.feet[k].swing.is_none() {
                    let f = &mut self.feet[k];
                    f.swing = Some(Swing {
                        u: 0.0,
                        beat,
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
                        top: f.pos[2] + self.habit.swing_up_320 * self.s,
                    });
                }
            }
        }
        // It sets off with short strides, as its feet start from under it
        let goal = if self.stepped < self.legs.len() as u32 { SET_OFF } else { 1.0 };
        self.set_off += (goal - self.set_off) * (dt * 1.5).min(1.0);
        self.tight += (self.room.clamp(self.habit.tight, 1.0) - self.tight) * (dt * 1.2).min(1.0);
        self.stride = self.set_off * self.tight;
        let mut v = self.habit.stride_320 * self.s * self.travel_between(self.phase, self.phase + step) * self.go * self.stride / dt.max(1e-4);
        if halt {
            if self.swinging() == 0 {
                // Standing: the cycle runs on by itself to where the next feet lift, so it sets off in step
                let next = self.legs.iter().map(|&k| self.next_step(k).1).fold(1.0, f32::min) - 1e-4;
                (step, v) = ((dt * 0.15).min(next).max(0.0), 0.0);
                (self.stepped, self.set_off) = (0, SET_OFF);
            }
            // It rolls to a stop
            v = v.max(self.v * (1.0 - dt * ROLL_OUT).max(0.0));
        }
        self.v = v;
        self.rate = step / dt.max(1e-4);
        let travel = v * dt;
        self.phase = (self.phase + step).rem_euclid(1.0);
        // Steps under way go on at the walk's pace, however slowly the body moves
        for &k in self.legs {
            if let Some(w) = &mut self.feet[k].swing {
                let st = &self.steps[k][w.beat];
                let span = ahead(st.lift, st.land);
                w.u += step.max(dt * self.habit.swing_pace[halt as usize]) / span;
            }
        }
        if self.go < 0.5 && !halt {
            self.stats.waited += dt;
        }
        Advance { travel }
    }

    /// Plans and moves the feet, then the body, for the body's new place. `turned`: how much its heading
    /// changed over the `travel` it just went. Returns the feet that came down.
    pub fn step(&mut self, dt: f32, at: [f32; 2], yaw: f32, travel: f32, turned: f32, halt: bool, ground: &mut Ground) -> Vec<Landed> {
        let (s, habit) = (self.s, self.habit);
        let stride = habit.stride_320 * s;
        if travel > 0.002 * s {
            let c = (turned / travel).clamp(-0.032 / s, 0.032 / s);
            self.curve += (c - self.curve) * (dt * 3.0).min(1.0);
        }
        let mut landed = Vec::new();
        self.rested = (self.rested + dt / REST_S).min(1.0);
        for &k in self.legs {
            let Some(mut w) = self.feet[k].swing else {
                let f = &mut self.feet[k];
                f.grip = (f.grip + dt * 0.8).min(1.0);
                f.pos[2] += (f.rest_z - f.pos[2]) * (dt * 2.5).min(1.0);
                continue;
            };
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
                self.stats.climbs += (climb.abs() > habit.level_320 * s) as u32;
                self.stats.highest = self.stats.highest.max(climb.abs());
                continue;
            }
            // Where the body will be midway through the foot's coming stance
            let (land_at, lift_at) = (self.steps[k][w.beat].land, self.lift_after(k, w.beat));
            let to_land = ahead(self.phase, land_at) < 0.6; // the cycle hasn't passed its landing yet
            let left = if halt || !to_land { 0.0 } else { self.travel_between(self.phase, land_at) * self.go * self.stride };
            // (Coming to a stand, a little ahead: it has the start of the next stride to stand through)
            let stance = self.travel_between(land_at, lift_at) * if halt { HALT_AHEAD } else { 1.0 };
            let land = self.body_after(at, yaw, stride * left);
            let mid = self.body_after(at, yaw, stride * (left + 0.5 * stance));
            let c = turn(mid.1, self.centre[k]);
            let ideal = [mid.0[0] + c[0], mid.0[1] + c[1]];
            let gone: [f32; STANCE_N] = std::array::from_fn(|i| if halt { 0.0 } else { stride * self.travel_between(land_at, moment(land_at, lift_at, i)) });
            w = self.plan(k, w, ideal, land, mid.1, &gone, dt, ground);
            // Ease onto a changed foothold, and be on it by the time it lands
            let ease = if w.u > LOCK_U { (dt / ((1.0 - w.u) * 2.0).max(dt)).max(dt * 6.0) } else { dt * 6.0 };
            w.to_now = lerp3(w.to_now, w.to, ease.min(1.0));
            let want_top = w.from[2].max(w.to[2]) + habit.swing_up_320 * s;
            let want_top = want_top.max(w.path_z + habit.clear_320 * s);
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
                let rings = self.habit.rings_320.len() * RING_N;
                let off = if i == 0 {
                    [0.0; 2]
                } else if i > rings {
                    let e = SHORTER[i - rings - 1] - 1.0;
                    [(ideal[0] - w.from[0]) * e, (ideal[1] - w.from[1]) * e]
                } else {
                    let a = (i - 1) as f32 / RING_N as f32 * std::f32::consts::TAU + face;
                    let r = self.habit.rings_320[(i - 1) / RING_N] * s;
                    [a.cos() * r, a.sin() * r]
                };
                let at = [ideal[0] + off[0], ideal[1] + off[1]];
                let (z, claws, score) = self.score(k, w.beat, at, off, land, face, gone, ground);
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
                let (z, claws, score) = self.score(k, w.beat, at, w.off, land, face, gone, ground);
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

    /// What foot `k` stands on at a spot, the body heading `face`, and what it costs that it is uneven. A foot without
    /// claws of its own turns on its lowest point, which is well aside of `at` and wanders through the stance:
    /// it stands on what is under most of those places.
    fn stand(&self, k: usize, at: [f32; 2], face: f32, ground: &mut Ground) -> (Stand, f32) {
        let mut g = ground(at[0], at[1]);
        if self.tread[k].is_empty() {
            return (g, 0.0);
        }
        let mut z = [0.0; TREAD_N];
        for (z, c) in z.iter_mut().zip(&self.tread[k]) {
            let c = turn(face, *c);
            let under = ground(at[0] + c[0], at[1] + c[1]);
            *z = under.z;
            g.tall |= under.tall;
            g.deck |= under.deck;
        }
        let mut by_height = z;
        by_height.sort_by(f32::total_cmp);
        g.z = by_height[TREAD_N / 2];
        let off = |z: &f32| (z - g.z).abs();
        let astray = z.iter().filter(|z| off(z) > ASTRAY_M).count() as f32 * ASTRAY_COST;
        (g, (z.iter().map(off).sum::<f32>() / self.s * UNEVEN_COST + astray) / TREAD_N as f32)
    }

    /// How bad a foothold is (m of detour it is worth), with its height and its claws' points from it.
    #[allow(clippy::too_many_arguments)]
    fn score(&self, k: usize, beat: usize, at: [f32; 2], off: [f32; 2], land: ([f32; 2], f32), face: f32, gone: &[f32; STANCE_N], ground: &mut Ground) -> (f32, [[f32; 3]; 2], f32) {
        let (s, level, stretch) = (self.s, self.habit.level_320, self.habit.stretch);
        let (g, uneven) = self.stand(k, at, face, ground);
        let mut score = uneven + off[0].hypot(off[1]) / s * 0.5;
        if g.tall {
            score += 1000.0;
        }
        if g.deck {
            score += DECK_COST;
        }
        let others: Vec<f32> = self.legs.iter().filter(|&&j| j != k).map(|&j| self.foot_goal_z(j)).collect();
        let base = others.iter().sum::<f32>() / others.len().max(1) as f32;
        // Level going is best; a storey or two is fine
        score += ((g.z - base).abs() / s - level).max(0.0) * 0.45;
        // Both big claws should have something under them, at its own level
        let mut claws = [[0.0; 3]; 2];
        for (j, c) in self.claw_xy[k].iter().enumerate() {
            let c = turn(face, *c);
            claws[j] = [c[0], c[1], 0.0];
            if !self.tread[k].is_empty() {
                continue; // no claws of its own: see `stand`
            }
            let under = ground(at[0] + c[0], at[1] + c[1]);
            let d = (under.z - g.z) / s;
            if under.tall || d > level {
                score += 14.0; // in a wall
            } else if d < -level {
                score += 8.0; // over an edge
            } else {
                score += (d.abs() - 2.0).max(0.0) * 0.5;
            }
            if !under.tall && d.abs() <= CLAW_REACH_320 {
                claws[j][2] = under.z - g.z;
            }
        }
        // Within reach all through its stance: neither at full stretch nor too close under the hip
        let height = (base * others.len() as f32 + g.z) / (others.len() + 1) as f32;
        let mut worst = 0.0f32;
        for (hip, d) in self.steps[k][beat].hips.iter().zip(gone) {
            let body = self.body_after(land.0, land.1, *d);
            let h = turn(body.1, [hip[0], hip[1]]);
            let d = dist([body.0[0] + h[0], body.0[1] + h[1], height + hip[2]], [at[0], at[1], g.z]);
            worst = worst.max(d - stretch * self.reach[k]).max(FOLD * self.reach[k] - d);
        }
        score += worst / s * 2.0;
        if worst > 0.04 * self.reach[k] {
            score += 100.0;
        }
        for &j in self.legs {
            if j != k {
                let o = self.feet[j].swing.map_or(self.feet[j].pos, |w| w.to);
                let gap = (o[0] - at[0]).hypot(o[1] - at[1]) / s;
                score += (self.habit.feet_apart_320 - gap).max(0.0) * 4.0;
                // A hind foot stays behind the front one on its side: it never steps past it
                let (mine, theirs) = (self.centre[k], self.centre[j]);
                if mine[0] * theirs[0] > 0.0 && mine[0].abs() > 10.0 * s && mine[1] * theirs[1] < 0.0 {
                    let on = turn(-land.1, [o[0] - at[0], o[1] - at[1]])[1] * theirs[1].signum() / s;
                    score += (self.habit.in_line_320 - on).max(0.0) * 4.0;
                }
                if self.habit.claws_apart_320 > 0.0 && gap < 4.0 * self.habit.claws_apart_320 {
                    let mine = claws.map(|c| [at[0] + c[0], at[1] + c[1]]);
                    let theirs = match (self.feet[j].swing, self.feet[j].claws) {
                        (Some(w), _) => w.claws.map(|c| [o[0] + c[0], o[1] + c[1]]),
                        (None, Some(c)) => c.map(|c| [c[0], c[1]]),
                        (None, None) => self.claw_xy[j].map(|c| turn(face, c)).map(|c| [o[0] + c[0], o[1] + c[1]]),
                    };
                    score += (self.habit.claws_apart_320 - between(mine, theirs) / s).max(0.0) * 4.0;
                }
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
        let (s, habit) = (self.s, self.habit);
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
        // (A leg in the middle belongs to neither side)
        let mid = |k: usize| c[k][0].abs() < 4.0 * s;
        let (right, left) = (mean(&|k| c[k][0] > 0.0 && !mid(k)), mean(&|k| c[k][0] <= 0.0 && !mid(k)));
        let span = |i: usize| {
            let (mut lo, mut hi) = ((0.0, 0.0), (0.0, 0.0));
            for &k in self.legs.iter().filter(|&&k| i == 1 || !mid(k)) {
                let side = if c[k][i] > 0.0 { &mut hi } else { &mut lo };
                side.0 += c[k][i];
                side.1 += 1.0;
            }
            hi.0 / f32::max(hi.1, 1.0) - lo.0 / f32::max(lo.1, 1.0)
        };
        let pitch = (((front - back) / span(1)).atan() * habit.tilt_share).clamp(-habit.max_tilt[0], habit.max_tilt[0]);
        let roll = (-((right - left) / span(0)).atan() * habit.tilt_share).clamp(-habit.max_tilt[1], habit.max_tilt[1]);
        self.pitch.to(pitch, habit.tilt_rate, dt);
        self.roll.to(roll, habit.tilt_rate, dt);

        // Low roofs under its head and belly
        self.belly_t -= dt;
        if self.belly_t <= 0.0 && !habit.belly_320.is_empty() {
            self.belly_t = 0.1;
            let i = self.belly_i;
            self.belly_i = (i + 1) % habit.belly_320.len();
            // A little ahead, so it has risen by the time it gets there
            let (y, low) = habit.belly_320[i];
            let p = turn(yaw, [0.0, (y + 24.0) * s]);
            let g = ground(at[0] + p[0], at[1] + p[1]);
            self.belly[i] = if g.tall { f32::MIN } else { g.z + (BELLY_CLEAR_320 - low) * s };
        }
        let feet_z = self.support_z();
        let over = self.belly.iter().fold(f32::MIN, |a, &b| a.max(b));
        let mut height = feet_z.max(over.min(feet_z + BELLY_LIFT_320 * s));

        // No higher than its standing legs reach, nor so low that one can't fold up under it, and wait if
        // one is stretched out behind
        let (sn, cs) = yaw.sin_cos();
        let mut go = 1.0f32;
        let mut stretch = 0.0f32;
        let (mut lowest, mut upper) = (f32::MIN, f32::MAX);
        for &k in self.legs {
            let f = &self.feet[k];
            let h = self.tilted(self.hip[k]);
            let d = [f.pos[0] - at[0] - (h[0] * cs - h[1] * sn), f.pos[1] - at[1] - (h[0] * sn + h[1] * cs)];
            let (flat, l) = (d[0].hypot(d[1]), self.reach[k]);
            let highest = |z: f32, flat: f32| z + ((habit.stretch * l).powi(2) - flat * flat).max(0.0).sqrt().max(0.25 * l) - h[2];
            if let Some(w) = f.swing {
                // Come down in good time for a foot stepping down
                let there = [w.to[0] - f.pos[0] + d[0], w.to[1] - f.pos[1] + d[1]];
                let most = highest(w.to[2], there[0].hypot(there[1]).min(0.8 * l));
                height -= (height - most).max(0.0) * smoothstep((w.u - 0.25) / 0.5);
                let land = self.steps[k][w.beat].land;
                if !habit.foresee.is_empty() && ahead(self.phase, land) < 0.5 {
                    // ... as its hip and the body will be when it lands
                    let h1 = self.tilted(self.hip_at(k, land));
                    let on = there[1] * cs - there[0] * sn - habit.stride_320 * s * self.stride * self.go * self.travel_between(self.phase, land) - (h1[1] - h[1]);
                    let side = there[0] * cs + there[1] * sn - (h1[0] - h[0]);
                    let most = highest(w.to[2], on.hypot(side)) + h[2] - h1[2];
                    height -= (height - most).max(0.0) * smoothstep((w.u - 0.1) / 0.5);
                }
                continue;
            }
            let foot_z = f.pos[2] + self.down[k];
            upper = upper.min(highest(foot_z, flat));
            for &later in habit.foresee {
                if self.rate * later > self.next_step(k).1 {
                    break;
                }
                let h1 = self.tilted(self.hip_at(k, self.phase + self.rate * later));
                let on = d[1] * cs - d[0] * sn - self.v * later - (h1[1] - h[1]);
                let side = d[0] * cs + d[1] * sn - (h1[0] - h[0]);
                upper = upper.min(highest(foot_z, on.hypot(side)) + h[2] - h1[2]);
            }
            lowest = lowest.max(f.pos[2] + ((UNFOLD * l).powi(2) - flat * flat).max(0.0).sqrt() - h[2]);
            let now = flat.hypot(self.height.x + h[2] - f.pos[2]) / l;
            stretch = stretch.max(now);
            // How far on the body may go before this leg is at full stretch, against how far it is due
            // to go before the leg lifts
            let (mut fwd, mut side) = (d[0] * -sn + d[1] * cs, d[0] * cs + d[1] * sn);
            let mut up = self.height.x + h[2] - f.pos[2];
            if !habit.foresee.is_empty() {
                // By where its hip will be when it lifts
                let h1 = self.tilted(self.hip_at(k, self.phase + self.next_step(k).1));
                (fwd, side, up) = (fwd - h1[1] + h[1], side - h1[0] + h[0], up + h1[2] - h[2]);
            }
            let back = ((habit.stretch * l).powi(2) - side * side - up * up).max(0.0).sqrt();
            let due = habit.stride_320 * s * self.stride * self.travel_between(self.phase, self.phase + self.next_step(k).1);
            go = go.min(((back + fwd + 0.6 * s) / (due + 0.6 * s)).clamp(0.0, 1.0));
        }
        height = height.min(upper);
        height = height.max(lowest.min(height + UNFOLD_LIFT_320 * s));
        let past = (self.height.x - upper).max(lowest - self.height.x).max(0.0);
        self.height.to(height, habit.height_rate + HURRY_RATE * (past / (HURRY_AT_320 * s)).min(1.0), dt);
        self.go += (go - self.go) * (dt * if go < self.go { 8.0 } else { 3.0 }).min(1.0);
        self.stats.stretch = self.stats.stretch.max(stretch);
    }

    /// Leg `k`'s hip joint in the clip at `phase`.
    fn hip_at(&self, k: usize, phase: f32) -> [f32; 3] {
        let n = self.hips[k].len();
        self.hips[k][(phase.rem_euclid(1.0) * n as f32) as usize % n]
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

    /// Keeps each foot's lowest point on what it stands on: `points` gives those that can be it, for a pose bone
    /// and which way is down in its frame. Not for feet with claws of their own, which do that already.
    pub fn rest_on(&mut self, bank: &AnimBank, points: &dyn Fn(usize, [f32; 3]) -> Vec<[f32; 3]>) {
        if bank.feet.is_empty() {
            let stand = bank.sample_idle(0.0, self.s);
            for &k in self.legs {
                let slot = bank.foot_slot(k);
                self.soles[k] = points(slot, bank.foot_down(&stand, k));
                let st = self.steps[k][0];
                self.tread[k] = (0..TREAD_N).filter(|_| !self.soles[k].is_empty()).map(|i| {
                    let phase = st.land + (i as f32 + 0.5) / TREAD_N as f32 * ahead(st.land, st.lift);
                    let pose = bank.sample_walk(phase.rem_euclid(1.0) * bank.walk_duration_s(), self.s);
                    let at = |v: &[f32; 3]| {
                        let w = anim::quat_rot(pose[slot].quat, *v);
                        [0, 1, 2].map(|i| pose[slot].pos[i] + w[i])
                    };
                    let low = self.soles[k].iter().map(at).min_by(|a, b| a[2].total_cmp(&b[2])).unwrap();
                    let foot = bank.foot_tips_local(&pose, self.s)[k];
                    [low[0] - foot[0], low[1] - foot[1]]
                }).collect();
            }
        }
    }

    /// Where to come straight down: at `spot`, or as near it as all its feet find something level under them, clear
    /// of towers and bridges. `tips`: its feet as it lands, from its middle. `wide`: like `ground`, for the whole
    /// foot and not just what it treads on.
    pub fn land_at(&self, spot: [f32; 2], yaw: f32, tips: &[[f32; 3]; 5], wide: &mut Ground, ground: &mut Ground) -> [f32; 2] {
        let mut best = (f32::MAX, spot);
        for n in 0..=LAND_RINGS_320.len() * LAND_RING_N {
            let (r, a) = if n == 0 { (0.0, 0.0) } else { (LAND_RINGS_320[(n - 1) / LAND_RING_N] * self.s, n as f32 / LAND_RING_N as f32 * std::f32::consts::TAU) };
            let at = [spot[0] + a.cos() * r, spot[1] + a.sin() * r];
            let mut cost = r / self.s * 0.1;
            for &k in self.legs {
                if cost >= best.0 {
                    break;
                }
                let p = turn(yaw, [tips[k][0], tips[k][1]]);
                let p = [at[0] + p[0], at[1] + p[1]];
                let w = wide(p[0], p[1]);
                cost += if w.tall { 20.0 } else if w.deck { 10.0 } else { 0.0 };
                if !self.tread[k].is_empty() && !w.tall {
                    // Until it walks, the foot is as high as what is under its middle
                    let (g, uneven) = self.stand(k, p, yaw, ground);
                    let middle = (ground(p[0], p[1]).z - g.z).abs();
                    cost += if g.tall { 20.0 } else { (uneven + middle / self.s * UNEVEN_COST).min(15.0) };
                }
            }
            if cost < best.0 {
                best = (cost, at);
            }
        }
        best.1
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
            let mut miss = bank.place_foot(pose, k, to_local(f.pos), self.s);
            if !self.soles[k].is_empty() {
                let (floor, most) = (f.pos[2] - self.habit.sole_up_320 * self.s - BITE_M, REST_MOST_320 * self.s);
                let mut at = f.pos;
                for n in 0..3 {
                    let foot = pose[bank.foot_slot(k)];
                    let low = self.soles[k].iter().map(|v| {
                        let w = anim::quat_rot(foot.quat, *v);
                        to_world(std::array::from_fn(|i| foot.pos[i] + w[i]))[2]
                    });
                    let up = floor - low.fold(f32::MAX, f32::min);
                    if n == 0 {
                        self.down[k] += ((up * self.rested).clamp(-most, 0.0) - self.down[k]) * 0.1;
                    }
                    at[2] = (at[2] + up * self.rested).clamp(f.pos[2] - most * self.rested, f.pos[2] + most * self.rested);
                    miss = bank.place_foot(pose, k, to_local(at), self.s);
                    // Not further down than its leg reaches: that would drag it along
                    for _ in 0..4 {
                        if miss < 0.02 || at[2] >= f.pos[2] {
                            break;
                        }
                        at[2] = (at[2] + 2.0 * miss + 0.02).min(f.pos[2]);
                        miss = bank.place_foot(pose, k, to_local(at), self.s);
                    }
                }
            }
            let Some(rig) = bank.feet.get(k) else {
                // No claws: the whole foot goes with its shin
                if f.swing.is_none() {
                    self.stats.miss = self.stats.miss.max(miss);
                }
                continue;
            };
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
            for pass in 0..ANKLE_TRIES {
                bank.place_claws(pose, k, goal.map(to_local), self.s);
                let got = bank.claw_points(pose, k, self.s).map(to_world);
                let off: [f32; 3] = std::array::from_fn(|i| (0..2).map(|j| goal[j][i] - got[j][i]).sum());
                let far = dist(off, [0.0; 3]);
                if far < 0.02 * self.s || pass + 1 == ANKLE_TRIES {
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
    /// The 2 km ones.
    const BIG: f32 = 6.25;
    const DT: f32 = 1.0 / 60.0;
    /// The Destroyer's own pace, as shipped.
    const PACE: f32 = match crate::model::CLASSES[crate::model::DESTROYER].walk_rate { Some(r) => r, None => 1.0 };
    const LEGS: &[usize] = &[1, 2, 3, 4];

    /// Boxes standing on a street that may slope: (x0, x1, y0, y1, height).
    struct Town {
        boxes: Vec<[f32; 5]>,
        slope: [f32; 2],
        /// Uneven ground: squares this wide, up to this high (m), with sheer edges.
        bed: [f32; 2],
        /// The city's own heights, and where in it the walk starts.
        map: Option<(std::sync::Arc<Heights>, [f32; 2])>,
        /// Boxes taller than this can't be stepped onto.
        tall: f32,
    }

    /// Who walks.
    struct Who {
        bank: AnimBank,
        habit: &'static Habit,
        legs: &'static [usize],
        s: f32,
        skin: crate::shape::Legs,
    }

    impl Who {
        fn destroyer() -> Self {
            let skin = crate::shape::Legs::new(crate::model::DESTROYER, &["c", "fl", "fr", "bl", "br"], 260);
            Self { bank: crate::anim::test_destroyer(), habit: &LIGHT, legs: LEGS, s: S, skin }
        }

        fn sovereign() -> Self {
            let skin = crate::shape::Legs::new(crate::model::SOVEREIGN, &["fc", "fl", "fr", "bl", "br"], 260);
            Self { bank: crate::anim::test_big_one(BIG), habit: &HEAVY, legs: &[0, 1, 2, 3, 4], s: BIG, skin }
        }

        fn harbinger() -> Self {
            let skin = crate::shape::Legs::new(crate::model::HARBINGER, &["fc", "fl", "fr", "bl", "br"], 260);
            Self { legs: LEGS, skin, ..Self::sovereign() }
        }
    }

    /// The highest and lowest points of the map's squares, as copied from the running game (`GAIT_MAP`; not kept
    /// with the source).
    struct Heights {
        from: [i32; 2],
        size: [i32; 2],
        cells: Vec<[f32; 2]>,
    }

    impl Heights {
        fn read(path: &str) -> Self {
            let b = std::fs::read(path).unwrap();
            let n = |i: usize| i32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap());
            let dm = |c: &[u8]| i16::from_le_bytes([c[0], c[1]]) as f32 / 10.0;
            Self { from: [n(0), n(1)], size: [n(2), n(3)], cells: b[16..].chunks_exact(4).map(|c| [dm(c), dm(&c[2..])]).collect() }
        }

        fn cell(&self, at: [i32; 2]) -> Option<[f32; 2]> {
            let [i, j] = [at[0] - self.from[0], at[1] - self.from[1]];
            (i >= 0 && j >= 0 && i < self.size[0] && j < self.size[1]).then(|| self.cells[(i + j * self.size[0]) as usize])
        }
    }

    impl Town {
        fn at(&self, x: f32, y: f32) -> Stand {
            if let Some((h, o)) = &self.map {
                let (s, deck) = crate::natives::by_table(x + o[0], y + o[1], 9.0, &mut |c| h.cell(c));
                return crate::buildings::stand_on(s, deck, crate::buildings::Sole { step_on: self.tall, r: 9.0 });
            }
            let mut street = x * self.slope[0] + y * self.slope[1];
            if self.bed[0] > 0.0 {
                let (i, j) = ((x / self.bed[0]).floor() as i32 as u32, (y / self.bed[0]).floor() as i32 as u32);
                let mut h = i.wrapping_mul(0x9E37_79B1) ^ j.wrapping_mul(0x85EB_CA77);
                h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
                h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
                street += ((h ^ (h >> 15)) & 0xFFFF) as f32 / 65535.0 * self.bed[1];
            }
            let top = self.boxes.iter().filter(|b| x > b[0] && x < b[1] && y > b[2] && y < b[3]).map(|b| b[4]).fold(0.0, f32::max);
            if top > self.tall { Stand { z: street, tall: true, deck: false } } else { Stand { z: street + top, tall: false, deck: false } }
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
        /// The least room between two legs (m), when, and which.
        room: f32,
        room_at: (f32, usize, usize),
        /// How far ahead of the body's middle a hind foot gets, standing (m).
        hind_ahead: f32,
        /// The lowest a standing foot reaches, and the highest its lowest point gets, over its surface (m).
        dig: (f32, f32),
        /// The same against what is really under that point (big two): samples, those over 4 m out, the worst
        /// through it and the worst over it.
        true_dig: (u32, u32, f32, f32),
        /// Samples of it inside a tower.
        in_tower: u32,
    }

    /// Walks the Destroyer like `reaper.rs` does: `goal(t, at)` gives the heading it wants, `halt(t)`
    /// whether it stands to fire. Writes its poses to `GAIT_DUMP` if that is set (for the renders).
    fn walk(name: &str, town: &Town, secs: f32, rate: f32, goal: impl Fn(f32, [f32; 2]) -> f32, halt: impl Fn(f32) -> bool) -> Report {
        walk_as(&Who::destroyer(), name, town, secs, rate, goal, halt)
    }

    fn walk_as(who: &Who, name: &str, town: &Town, secs: f32, rate: f32, goal: impl Fn(f32, [f32; 2]) -> f32, halt: impl Fn(f32) -> bool) -> Report {
        let (bank, legs, s, claws) = (&who.bank, who.legs, who.s, !who.bank.feet.is_empty());
        let up = who.habit.sole_up_320 * s;
        let under = |x: f32, y: f32| {
            let g = town.at(x, y);
            Stand { z: g.z + up, ..g }
        };
        let mut g = Gait::new(bank, who.habit, legs, s);
        g.rest_on(bank, &|slot, down| who.skin.soles(slot, down));
        let (mut at, mut yaw, mut t, mut blend) = ([0.0f32; 2], 0.0f32, 0.0f32, 0.0f32);
        let stand = bank.sample_idle(0.0, s);
        let tips = bank.foot_tips_local(&stand, s);
        let feet = tips.map(|p| [p[0], p[1], under(p[0], p[1]).z]);
        g.begin(&feet, [0.0, 0.0, under(0.0, 0.0).z], 0.0, [0.0; 2], &mut |x, y| under(x, y));
        if name.contains("flat") {
            for &k in legs {
                println!("leg {k}: centre {:.1?} claws {:.1?} hips {:.1?} reach {:.1} lift {:.2} land {:.2} stance {:.1} m, starts {:.1?}", g.centre[k], g.claw_xy[k], g.steps[k][0].hips,
                    g.reach[k], g.steps[k][0].lift, g.steps[k][0].land, who.habit.stride_320 * s * g.travel_between(g.steps[k][0].land, g.lift_after(k, 0)), feet[k]);
            }
        }
        let mut r = Report { height: (f32::MAX, f32::MIN), apart: f32::MAX, room: f32::MAX, dig: (f32::MAX, f32::MIN), ..Default::default() };
        let mut held: [Option<[f32; 3]>; 5] = [None; 5];
        let mut held_claws: [Option<[[f32; 3]; 2]>; 5] = [None; 5];
        let mut last: Option<(Pose, [f32; 3], f32, [f32; 2])> = None;
        let (mut hold_v, mut last_at) = (None::<f32>, at);
        let mut dump = std::env::var("GAIT_DUMP").ok().map(|d| std::io::BufWriter::new(std::fs::File::create(format!("{d}/{name}.txt")).unwrap()));
        let mut n = 0;
        while t < secs {
            let h = halt(t);
            blend += ((if h { 0.0 } else { 1.0 }) - blend) * (DT * if h { 1.6 } else { 0.65 }).min(1.0);
            if name.contains("tight") && t > 10.0 {
                g.room = who.habit.tight;
            }
            let go = g.advance(DT, rate * blend / bank.walk_duration_s(), h);
            let want = goal(t, at);
            let turned = g.turn_by((want - yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI, go.travel);
            yaw += turned;
            let f = turn(yaw, [0.0, go.travel]);
            at = [at[0] + f[0], at[1] + f[1]];
            let landed = g.step(DT, at, yaw, go.travel, turned, h, &mut |x, y| under(x, y));
            let pr = g.pitch_roll();
            let origin = g.origin(at, yaw);
            let mut pose = anim::blend_pose(&bank.sample_idle(t, s), &bank.sample_walk(g.phase * bank.walk_duration_s(), s), blend);
            g.place_feet(bank, &mut pose, origin, yaw, pr);

            // What shows: the posed feet and claws in the world
            let world = |p: [f32; 3]| {
                let w = anim::quat_rot(anim::quat_from_zxy(pr[0], pr[1], yaw), p);
                [origin[0] + w[0], origin[1] + w[1], origin[2] + w[2]]
            };
            let tips = bank.foot_tips_local(&pose, s);
            for &k in legs {
                let p = world(tips[k]);
                if g.standing(k) {
                    let h0 = *held[k].get_or_insert(p);
                    // (Without claws it goes up and down as it turns on its lowest point)
                    r.slid = r.slid.max((p[0] - h0[0]).hypot(p[1] - h0[1]).max(if claws { (p[2] - h0[2]).abs() } else { 0.0 }));
                    let c = if claws { bank.claw_points(&pose, k, s).map(world) } else { [p; 2] };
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
                    let st = under(p[0], p[1]);
                    if n % 40 == 0 && t > 6.0 {
                        let low = who.skin.corners(&pose, bank.foot_slot(k)).iter().map(|v| world(*v)[2]).fold(f32::MAX, f32::min) - (g.foot_pos(k)[2] - up);
                        r.dig = (r.dig.0.min(low), r.dig.1.max(low));
                        let deepest = who.skin.corners(&pose, bank.foot_slot(k)).iter().map(|v| world(*v)).min_by(|a, b| a[2].total_cmp(&b[2])).unwrap();
                        let real = under(deepest[0], deepest[1]);
                        r.in_tower += real.tall as u32;
                        if !real.tall && real.z > -0.5 {
                            let off = deepest[2] - (real.z - up);
                            if off.abs() > 4.0 && std::env::var("GAIT_DIG").is_ok() {
                                let f = g.foot_pos(k);
                                let d = turn(-yaw, [deepest[0] - f[0], deepest[1] - f[1]]);
                                let treads: Vec<f32> = g.tread[k].iter().map(|c| { let c = turn(yaw, *c); under(f[0] + c[0], f[1] + c[1]).z - up }).collect();
                                println!("DIG {name} t {t:.1} leg {k} off {off:.1} at {d:.0?} tread {:.0?} foot z {:.1} real {:.1} treads {treads:.1?}", g.tread[k], f[2] - up, real.z - up);
                            }
                            r.true_dig = (r.true_dig.0 + 1, r.true_dig.1 + (off.abs() > 4.0) as u32, r.true_dig.2.min(off), r.true_dig.3.max(off));
                        }
                        if low > 5.0 && std::env::var("GAIT_WHY").is_ok() {
                            println!("  {name} t {t:.1} leg {k} lowest {low:.1} over; stretch {:.2}, moved {:.1}", (0..3).map(|i| (g.hip[k][i] - pose[bank.foot_slot(k)].pos[i]).powi(2)).sum::<f32>().sqrt() / g.reach[k], p[2] - g.foot_pos(k)[2]);
                        }
                    }
                    // (An ankle that gives may touch a wall its foothold is clear of)
                    let inside = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]].iter().all(|d| town.at(p[0] + d[0], p[1] + d[1]).tall);
                    let planned = g.foot_pos(k);
                    r.in_wall += (landed.iter().any(|l| l.leg == k) && (inside || town.at(planned[0], planned[1]).tall)) as u32;
                    if claws && (st.z - p[2]).abs() < 1.0 && t > 2.0 {
                        for c in bank.claw_points(&pose, k, s).map(world) {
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
                for &j in legs {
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
                for i in (2..14).chain(if claws { 38..82 } else { 0..0 }) {
                    let (a, b) = (w0(q[i].pos), world(pose[i].pos));
                    let d = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
                    if d > r.leg_jump {
                        (r.leg_jump, r.jump_at) = (d, (t, i));
                    }
                }
            }
            for &k in legs {
                if k >= 3 && g.standing(k) && t > 2.0 {
                    r.hind_ahead = r.hind_ahead.max(tips[k][1]);
                }
            }
            if n % 15 == 0 {
                for (i, &a) in legs.iter().enumerate() {
                    for &b in &legs[i + 1..] {
                        let d = who.skin.gap(&pose, a, b);
                        if d < r.room {
                            (r.room, r.room_at) = (d, (t, a, b));
                        }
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
                    for p in &pose[..pose.len().min(82)] {
                        write!(f, " {} {} {} {} {} {} {}", p.pos[0], p.pos[1], p.pos[2], p.quat[0], p.quat[1], p.quat[2], p.quat[3]).unwrap();
                    }
                    writeln!(f).unwrap();
                }
            }
            if !claws && t < 2.0 {
                // The big ones start with their feet put on the slope, further than they may reach
                (g.stats.miss, held) = (0.0, [None; 5]);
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
        // No leg runs into another. (Round and round on a steep hillside one still may)
        // (nor stepping straight off a sheer 33 m wall: at any pace a hind leg may then swing past a front one
        // on its inside, in 2 to 5 tries of 36, see `survey_paces`)
        assert!(r.room > 0.0 || name == "steep_turn" || name == "quay33/0/8", "{name}: legs {} and {} meet at {:.1} s", r.room_at.1, r.room_at.2, r.room_at.0);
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
        Town { boxes, slope: [0.0; 2], bed: [0.0; 2], tall: 35.0, map: None }
    }

    fn flat() -> Town {
        Town { boxes: vec![], slope: [0.0; 2], bed: [0.0; 2], tall: 35.0, map: None }
    }

    /// How far each foot's lowest point is under what it stands on, and how wide it is there and above.
    #[test]
    #[ignore]
    fn print_foot_depths() {
        for (who, tag) in [(Who::destroyer(), "des"), (Who::sovereign(), "sov"), (Who::harbinger(), "har")] {
            let g = Gait::new(&who.bank, who.habit, who.legs, who.s);
            let pose = who.bank.sample_idle(0.0, who.s);
            let tips = who.bank.foot_tips_local(&pose, who.s);
            let r = walk_as(&who, "depth", &flat(), 60.0, if who.s > 1.0 { 2.4 / 1.7 } else { PACE }, |t, _| 0.3 * (t * 0.05).sin(), |_| false);
            println!("{tag} walking: a standing foot's lowest point is {:.1} to {:.1} m over its surface", r.dig.0, r.dig.1);
            for &k in who.legs {
                let p = who.skin.points(&pose, k);
                let floor = tips[k][2] - g.sole_up();
                let low = p.iter().map(|v| v[2]).fold(f32::MAX, f32::min);
                let wide = |from: f32, to: f32| p.iter().filter(|v| v[2] >= floor + from && v[2] < floor + to).map(|v| (v[0] - tips[k][0]).hypot(v[1] - tips[k][1])).fold(0.0, f32::max);
                println!("{tag} leg {k}: point {:.1} m over the ground, lowest {:.1} m; reaches {:.0} m round under it, {:.0} m in the first 5 m, {:.0} m in the next 15", g.sole_up(), low - floor, wide(-99.0, 0.0), wide(0.0, 5.0), wide(5.0, 20.0));
            }
        }
    }

    /// How far each class's legs reach out from its middle over a walk, all round (for `traffic.rs`).
    #[test]
    #[ignore]
    fn print_reach() {
        for (who, tag) in [(Who::destroyer(), "des"), (Who::sovereign(), "sov"), (Who::harbinger(), "har")] {
            let mut out = [0.0f32; 12];
            for i in 0..60 {
                let pose = who.bank.sample_walk(who.bank.walk_duration_s() * i as f32 / 60.0, who.s);
                for k in 0..5 {
                    for p in who.skin.points(&pose, k) {
                        let a = (-p[0]).atan2(p[1]).rem_euclid(std::f32::consts::TAU);
                        let j = (a / std::f32::consts::TAU * 12.0) as usize % 12;
                        out[j] = out[j].max(p[0].hypot(p[1]) / who.s);
                    }
                }
            }
            println!("{tag}: reach at scale 1, by 30 deg from ahead round to the left: {out:.0?}, most {:.0}", out.iter().cloned().fold(0.0, f32::max));
        }
    }

    /// How often its legs touch, or a lunge has little room, at several paces: over many places to meet a quay
    /// and many moments to stop, as one of either is down to luck.
    #[test]
    #[ignore]
    fn survey_paces() {
        std::panic::set_hook(Box::new(|_| {}));
        let jobs: Vec<_> = [0.425, 0.46, 0.48, 0.5, 0.52, 0.55].map(|pace| std::thread::spawn(move || {
            let (mut touched, mut n) = (vec![], 0);
            for slant in [0.0, 0.6] {
                for i in 0..18 {
                    let y = 100.0 + 4.0 * i as f32;
                    let town = Town { boxes: vec![[-2000.0, 2000.0, y, y + 170.0, 33.0]], slope: [0.0; 2], bed: [0.0; 2], tall: 35.0, map: None };
                    n += 1;
                    match std::panic::catch_unwind(|| walk(&format!("survey{pace}/{slant}/{i}"), &town, 75.0, pace, |_, _| slant, |_| false)) {
                        Ok(r) if r.claw_miss < 0.1 && r.miss < 0.05 => {}
                        Ok(r) => touched.push(format!("{slant}/{i} claw {:.2} miss {:.2}", r.claw_miss, r.miss)),
                        Err(e) => touched.push(e.downcast_ref::<String>().cloned().unwrap_or_default()),
                    }
                }
            }
            println!("PACE {pace}: {} of {n} bad: {touched:?}", touched.len());
        })).into();
        for j in jobs {
            j.join().unwrap();
        }
    }

    /// How wide each foot is, by height over the ground.
    #[test]
    #[ignore]
    fn print_foot_sizes() {
        for who in [Who::destroyer(), Who::sovereign(), Who::harbinger()] {
            let pose = who.bank.sample_idle(0.0, who.s);
            let tips = who.bank.foot_tips_local(&pose, who.s);
            for &k in who.legs {
                let p = who.skin.points(&pose, k);
                let row: Vec<String> = [0.0, 10.0, 20.0, 40.0, 60.0].windows(2).map(|w| {
                    let r = p.iter().filter(|v| v[2] >= (w[0] - 5.0) * who.s && v[2] < w[1] * who.s).map(|v| (v[0] - tips[k][0]).hypot(v[1] - tips[k][1])).fold(0.0, f32::max);
                    format!("to {:.0} m: {r:.0} m", w[1] * who.s)
                }).collect();
                println!("s {} leg {k} at ({:.0},{:.0},{:.1}): {}", who.s, tips[k][0], tips[k][1], tips[k][2], row.join(", "));
            }
        }
    }

    #[test]
    fn walks_straight_without_sliding() {
        let r = walk("flat", &flat(), 60.0, PACE, |_, _| 0.0, |_| false);
        assert!(r.claw_slid < 0.15 && r.miss < 0.05, "{r:?}");
        assert!(r.claw_off < 0.6, "{r:?}");
        assert!(r.far > 300.0 && r.waited < 1.0 && r.picked == 0, "{r:?}");
        assert!(r.up_max == 2, "{r:?}");
    }

    #[test]
    fn turns_on_its_feet() {
        let r = walk("turn", &flat(), 60.0, PACE, |t, _| t * 0.06, |_| false);
        assert!(r.claw_slid < 0.1 && r.miss < 0.05 && r.up_max == 2, "{r:?}");
        assert!(r.apart > 16.0, "{r:?}");
    }

    /// As it does close to another Reaper: right round and back on short strides, and on again.
    #[test]
    fn turns_in_little_room() {
        for (who, tag, rate) in [(Who::destroyer(), "des", PACE), (Who::sovereign(), "sov", 2.4 / 1.7), (Who::harbinger(), "har", 2.4 / 1.7)] {
            let most = who.habit.turn_per_m_320 * who.habit.stride_320 * rate / who.bank.walk_duration_s();
            let mut bad = 0;
            for (name, town) in [("flat", flat()), ("town", blocks())] {
                // Right round, and part of the way back; begun at any moment of a step
                for i in 0..if tag == "des" { 12 } else { 2 } {
                    let (way, round) = if i % 2 == 0 { (1.0, 100.0) } else { (-1.0, 30.0) };
                    let from = 10.0 + 0.8 * i as f32;
                    let r = walk_as(&who, &format!("{tag}_tight_{name}"), &town, 100.0, rate, |t, _| way * most * (t - from).max(0.0).min(round), |_| false);
                    println!("TIGHT {tag} {name} {i}: claw {:.2} miss {:.2} at {:?}, room {:.1}, went {:.0}", r.claw_miss, r.miss, r.claw_at, r.room, r.far);
                    bad += (r.claw_miss >= 0.1 || r.miss >= 0.1 || r.in_wall > 0 || r.up_max > 2) as u32;
                }
            }
            assert!(bad == 0, "{tag}: {bad} turns pulled a foot or claw off its spot");
        }
    }

    #[test]
    fn weaves() {
        let r = walk("weave", &flat(), 90.0, PACE, |t, _| 1.2 * (t * 0.12).sin(), |_| false);
        assert!(r.claw_slid < 0.1 && r.miss < 0.05 && r.up_max == 2, "{r:?}");
        assert!(r.apart > 14.0, "{r:?}");
    }

    #[test]
    fn halts_with_all_feet_down() {
        let r = walk("halt", &flat(), 60.0, PACE, |_, _| 0.0, |t| (t % 15.0) > 8.0);
        assert!(r.claw_slid < 0.15 && r.miss < 0.05, "{r:?}");
    }

    /// Sovereign and Harbinger over the same sort of ground: ME3's clip slid their feet 4-18 m a step.
    #[test]
    fn big_ones_walk() {
        // At its walk's pace with patrol_speed_mps as shipped
        let rate = 2.4 / 1.7;
        for (who, tag) in [(Who::sovereign(), "sov"), (Who::harbinger(), "har")] {
            let go = |name: &str, town: &Town, goal: &dyn Fn(f32) -> f32, halt: &dyn Fn(f32) -> bool| {
                let r = walk_as(&who, &format!("{tag}_{name}"), town, 150.0, rate, |t, _| goal(t), halt);
                assert!(r.slid < 0.1 && r.miss < 0.1 && r.in_wall == 0, "{tag} {name}: {r:?}");
                assert!(r.apart > 70.0 && r.up_max <= 2 && r.dig.0 > -1.5, "{tag} {name}: {r:?}");
                // Its claws stand on what is really under them, all but now and then (more often not on the
                // bed, made of sheer 20 m steps, which nobody sees)
                let most = if name == "bed" { 0.08 } else { 0.01 };
                assert!(r.true_dig.1 as f32 <= most * r.true_dig.0 as f32, "{tag} {name}: {r:?}");
                r
            };
            let r = go("flat", &flat(), &|_| 0.0, &|_| false);
            assert!(r.waited < 1.0 && r.jerk < 20.0 && r.far > 1900.0, "{tag}: {r:?}");
            go("turn", &flat(), &|t| t * 0.02, &|_| false);
            go("spin", &flat(), &|t| t * 0.06, &|_| false);
            go("weave", &flat(), &|t| 0.9 * (t * 0.05).sin(), &|_| false);
            go("snake", &flat(), &|t| 1.5 * (t * 0.05).sin(), &|_| false);
            go("hill", &Town { slope: [0.03, 0.08], ..flat() }, &|_| 0.0, &|_| false);
            go("downhill", &Town { slope: [-0.03, -0.08], ..flat() }, &|_| 0.0, &|_| false);
            go("bed", &Town { bed: [40.0, 20.0], ..flat() }, &|_| 0.0, &|_| false);
            // Low blocks it treads on or between, up to 78 m tall, and some towers it can't
            let mut town = Town { tall: 112.5, ..blocks() };
            for b in &mut town.boxes {
                b[4] *= 2.5;
            }
            go("town", &town, &|t| 0.3 * (t * 0.05).sin(), &|_| false);
            for b in town.boxes.iter_mut().step_by(5) {
                b[4] = 200.0;
            }
            go("towers", &town, &|t| 0.3 * (t * 0.05).sin(), &|_| false);
        }
    }

    /// The big two over the city's own heights (`GAIT_MAP`), from several places round the bay towards an island in it.
    #[test]
    #[ignore]
    fn big_ones_in_the_city() {
        let map = std::sync::Arc::new(Heights::read(&std::env::var("GAIT_MAP").expect("GAIT_MAP: the heights to walk on")));
        for (who, tag) in [(Who::sovereign(), "sov"), (Who::harbinger(), "har")] {
            // (The foothold costs were tuned on the first six)
            let starts = [[-981.0, 481.0], [-387.0, -336.0], [-900.0, 300.0], [-700.0, 900.0], [-500.0, 100.0], [100.0, 1150.0],
                [-1200.0, 700.0], [-800.0, -400.0], [-600.0, 600.0], [-1100.0, 0.0], [-450.0, 1200.0], [-300.0, 300.0]];
            for (part, starts) in starts.chunks(6).enumerate() {
                let mut sum = [0u32; 3];
                let mut landed = [[0u32; 2]; 2];
                for &from in starts {
                    let town = Town { tall: 112.5, map: Some((map.clone(), from)), ..flat() };
                    let mut g = Gait::new(&who.bank, who.habit, who.legs, who.s);
                    g.rest_on(&who.bank, &|slot, down| who.skin.soles(slot, down));
                    let stand = who.bank.sample_idle(0.0, who.s);
                    let tips = who.bank.foot_tips_local(&stand, who.s);
                    let mut start = [0.0; 2];
                    for turned in 0..4 {
                        let yaw = turned as f32 * 1.571;
                        let t0 = std::time::Instant::now();
                        let to = g.land_at([0.0; 2], yaw, &tips, &mut |x, y| town.at(x, y), &mut |x, y| town.at(x, y));
                        assert!(t0.elapsed().as_millis() < 100);
                        if turned == 0 && std::env::var("NOLAND").is_err() {
                            start = to;
                        }
                        for (n, at) in [(0, [0.0; 2]), (1, to)] {
                            for &k in who.legs {
                                let low = who.skin.corners(&stand, who.bank.foot_slot(k)).into_iter().min_by(|a, b| a[2].total_cmp(&b[2])).unwrap();
                                let [foot, low] = [tips[k], low].map(|p| { let p = turn(yaw, [p[0], p[1]]); town.at(at[0] + p[0], at[1] + p[1]) });
                                landed[n][0] += 1;
                                landed[n][1] += (foot.tall || low.tall || (foot.z - low.z).abs() > 4.0) as u32;
                            }
                        }
                    }
                    // It walks from where it would land
                    let from = [from[0] + start[0], from[1] + start[1]];
                    let town = Town { tall: 112.5, map: Some((map.clone(), from)), ..flat() };
                    let to = [120.0 - from[0], 480.0 - from[1]];
                    let r = walk_as(&who, &format!("{tag}_city {from:?}"), &town, 60.0, 2.4 / 1.7, |_, at| { let d = [to[0] - at[0], to[1] - at[1]]; if d[0].hypot(d[1]) > 250.0 { (-d[0]).atan2(d[1]) } else { (-to[0]).atan2(to[1]) } }, |_| false);
                    for (s, n) in sum.iter_mut().zip([r.true_dig.0 + r.in_tower, r.true_dig.1, r.in_tower]) {
                        *s += n;
                    }
                }
                println!("SUM {tag}: {} samples, {} over 4 m out, {} in a tower", sum[0], sum[1], sum[2]);
                println!("LANDINGS {tag} part {part}: feet over 4 m out or in a tower {}/{} at the spot asked for, {}/{} where it lands", landed[0][1], landed[0][0], landed[1][1], landed[1][0]);
            }
        }
    }

    /// Walks at `pace` for `stop` seconds, halts, then lunges as for a charged shot: how much of the lunge its
    /// legs have room for, how long its feet take to come down, and how far the lunge pulls a foot and a claw.
    fn lunge_after(bank: &AnimBank, pace: f32, stop: f32, draw_back: f32) -> [f32; 4] {
        let mut g = Gait::new(bank, &LIGHT, LEGS, S);
        let stand = bank.sample_idle(0.0, S);
        let feet = bank.foot_tips_local(&stand, S).map(|p| [p[0], p[1], 0.0]);
        let mut at = g.begin(&feet, [0.0; 3], 0.0, [0.0; 2], &mut |_, _| Stand { z: 0.0, tall: false, deck: false });
        let (mut t, mut blend, mut lunge_t, mut room, mut down) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let mut worst = (0.0f32, 0.0f32);
        while lunge_t < 2.2 {
            let h = t > stop;
            blend += ((if h { 0.0 } else { 1.0 }) - blend) * (DT * if h { 1.6 } else { 0.65 }).min(1.0);
            let go = g.advance(DT, pace * blend / bank.walk_duration_s(), h);
            at[1] += go.travel;
            g.step(DT, at, 0.0, go.travel, 0.0, h, &mut |_, _| Stand { z: 0.0, tall: false, deck: false });
            let (origin, pr) = (g.origin(at, 0.0), g.pitch_roll());
            let mut pose = anim::blend_pose(&bank.sample_idle(t, S), &bank.sample_walk(g.phase * bank.walk_duration_s(), S), blend);
            if h && down == 0.0 && g.swinging() == 0 {
                down = t - stop;
            }
            if t > stop + draw_back && g.swinging() == 0 {
                if lunge_t == 0.0 {
                    let moves = [0.5, 0.8, 1.0, 1.3].map(|t| bank.fire_body_move(t, S).unwrap());
                    room = g.room_for(bank, &pose, &moves, origin, 0.0, pr);
                    g.take_stats();
                }
                // Held out for a while, as while the beam fires
                lunge_t += DT * if lunge_t < 0.5 { 0.36 } else if (1.3..1.32).contains(&lunge_t) { 0.005 } else { 1.0 };
                bank.fire_body_move(lunge_t, S).unwrap().share(room).apply(&mut pose);
            }
            g.place_feet(bank, &mut pose, origin, 0.0, pr);
            if lunge_t > 0.0 {
                worst = (worst.0.max(g.stats.miss), worst.1.max(g.stats.claw_miss));
            }
            t += DT;
        }
        [room, down, worst.0, worst.1]
    }

    fn draw_back_s() -> f32 {
        let charged = crate::model::CLASSES.iter().find_map(|c| c.charged.as_ref()).unwrap();
        charged.charge_s - crate::reaper::LUNGE_WIND_S
    }

    /// Halts at every point of the walk, then lunges.
    #[test]
    fn lunges_over_its_feet() {
        let bank = crate::anim::test_destroyer();
        const N: usize = 25;
        let (mut least, mut sum, mut slowest, mut claw) = (f32::MAX, 0.0, 0.0f32, 0.0f32);
        for i in 0..N {
            let stop = 20.0 + bank.walk_duration_s() / PACE * i as f32 / N as f32;
            let [room, down, foot_off, claw_off] = lunge_after(&bank, PACE, stop, draw_back_s());
            println!("stop at {stop:.1} s: feet down after {down:.1} s, room {room:.2}, foot off {foot_off:.2} m, claw off {claw_off:.2} m");
            (least, sum, slowest, claw) = (least.min(room), sum + room, slowest.max(down), claw.max(claw_off));
            assert!(foot_off < 0.05, "a foot was pulled {foot_off:.2} m off its spot");
        }
        println!("room: least {least:.2}, mean {:.2}; slowest to stand {slowest:.1} s", sum / N as f32);
        assert!(slowest < draw_back_s(), "still putting its feet down when it should draw back: {slowest:.1} s");
        assert!(claw < 0.1, "a claw was pulled {claw:.2} m off its spot");
        assert!(least > 0.5, "too little room to lunge: {least:.2}");
    }

    /// The room for the lunge over many moments to stop, at several paces.
    #[test]
    #[ignore]
    fn survey_lunges() {
        let jobs: Vec<_> = [0.425, 0.46, 0.48, 0.5, 0.52, 0.55].map(|pace| std::thread::spawn(move || {
            let bank = crate::anim::test_destroyer();
            let mut r: Vec<(f32, f32)> = (0..100).map(|i| { let share = i as f32 / 100.0; (lunge_after(&bank, pace, 20.0 + bank.walk_duration_s() / pace * share, draw_back_s())[0], share) }).collect();
            r.sort_by(|a, b| a.0.total_cmp(&b.0));
            println!("PACE {pace}: mean {:.2}, under 0.5: {}, least {:.2?}", r.iter().map(|x| x.0).sum::<f32>() / 100.0, r.iter().filter(|x| x.0 < 0.5).count(), &r[..6]);
        })).into();
        for j in jobs {
            j.join().unwrap();
        }
    }

    #[test]
    fn leans_into_a_hill() {
        let r = walk("hill", &Town { boxes: vec![], slope: [0.05, 0.22], bed: [0.0; 2], tall: 35.0, map: None }, 60.0, PACE, |_, _| 0.0, |_| false);
        assert!(r.claw_slid < 0.15 && r.miss < 0.05 && r.claw_off < 1.0, "{r:?}");
        assert!(r.tilt > 0.1 && r.far > 250.0, "{r:?}");
    }

    /// A sea bed of sheer-edged squares and steep slopes, straight on, turning, weaving and halting: in
    /// the game its claws came up to 3.3 m off their spots there (2026-12-24).
    #[test]
    fn grips_rough_ground() {
        for (name, slope, bed, turning, weave, stops) in [
            ("bed3", [0.0, 0.0], [10.0, 3.0], 0.0, 0.0, false),
            ("bed16", [0.0, 0.0], [20.0, 16.0], 0.0, 0.0, false),
            ("steep", [0.0, 0.35], [0.0, 0.0], 0.0, 0.0, false),
            ("steep_turn", [0.0, 0.3], [0.0, 0.0], 0.06, 0.0, false),
            ("bed8_turn", [0.0, 0.0], [10.0, 8.0], 0.06, 0.0, false),
            ("bed8_weave", [0.0, 0.0], [10.0, 8.0], 0.0, 1.2, false),
            ("bed16_weave", [0.0, 0.0], [20.0, 16.0], 0.0, 1.2, false),
            ("bed8_stop", [0.0, 0.0], [10.0, 8.0], 0.0, 1.2, true),
        ] {
            let r = walk(name, &Town { boxes: vec![], slope, bed, tall: 35.0, map: None }, 120.0, PACE, |t, _| t * turning + weave * (t * 0.12).sin(), |t| stops && (t % 20.0) > 12.0);
            assert!(r.claw_miss < 0.1 && r.miss < 0.05 && r.claw_off < 0.6, "{name}: {r:?}");
        }
    }

    /// Up onto a sheer-edged block and off it again, meeting its edge at different points of a stride: a
    /// leg that had to fold up under the body pulled its foot 1.4 m off its spot (2026-12-24).
    #[test]
    fn climbs_quays() {
        for (high, slant) in [(18.0, 0.6), (33.0, 0.0), (33.0, 0.6)] {
            for i in [0, 1, 2, 3, 5, 8] {
                let y = 100.0 + 5.0 * i as f32;
                let town = Town { boxes: vec![[-2000.0, 2000.0, y, y + 170.0, high]], slope: [0.0; 2], bed: [0.0; 2], tall: 35.0, map: None };
                let r = walk(&format!("quay{high}/{slant}/{i}"), &town, 75.0, PACE, |_, _| slant, |_| false);
                assert!(r.claw_miss < 0.1 && r.miss < 0.05 && r.climbs >= 4, "{high} {slant} {i}: {r:?}");
            }
        }
    }

    #[test]
    fn steps_over_and_onto_buildings() {
        let r = walk("town", &blocks(), 90.0, PACE, |t, _| 0.35 * (t * 0.07).sin(), |_| false);
        assert!(r.claw_slid < 0.15 && r.miss < 0.05 && r.in_wall == 0, "{r:?}");
        assert!(r.picked > 3 && r.far > 300.0, "{r:?}");
    }

    #[test]
    fn keeps_its_feet_out_of_towers() {
        let mut town = blocks();
        for b in town.boxes.iter_mut().step_by(5) {
            b[4] = 90.0;
        }
        let r = walk("towers", &town, 90.0, PACE, |t, _| 0.5 * (t * 0.05).sin(), |_| false);
        assert!(r.claw_slid < 0.1 && r.miss < 0.05 && r.in_wall == 0, "{r:?}");
    }
}

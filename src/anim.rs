//! Mass Effect 3 BioWare animation players, one bank per skeleton.
//!
//! The banks are BioWare's animation data, baked by `tools/build_reaper_props.py` from the player's
//! own copy of ME3 LE. They are read at load time from `plugins/ReaperVI_assets/` (`load_banks`),
//! not compiled in, so a prebuilt `ReaperVI.asi` carries no ME3 content (2026-12-23).
//!
//! - Sovereign (`reaper_anims.bin`, RVI2): `SOV_Idle` (6.67 s), `SOV_Walk` (47.1 s, 10 exact
//!   foot-plant stomp events, per-frame zero-slip planted-foot velocity) and the custom
//!   `LandingDescend` pose, then `SOV_TakeOff` from the invasion of Earth (18 s of it: the crouch, the
//!   spring and the climb away). Harbinger plays the same bank enlarged.
//! - Destroyer (`reaper_des_anims.bin`, RVI6): `CB_Idle`, `CB_Walk`, `CB_Fire`, a landing pose
//!   (folded for flight), an open-face-plates clip (from `CB_OpenMouthPose`) and an unfold clip
//!   (legs from Rannoch's `Idle_In_Hole` to `CB_Idle`), with its own leg chains and feet (their claws,
//!   and when each lifts and lands in the walk) in the file.
//!
//! Sovereign's bank drives 26 bones: the hull and legs (14), then its upper body, shoulders, hips and
//! upper claws. The Destroyer's drives 82 (the same 14, its face plates and mouth claws, and 11 parts in
//! each foot). Poses blend with SLERP + LERP.

use std::sync::OnceLock;

/// Pose slots a bank may use. Slots past a bank's own count stay at the identity and are unused.
pub const POSE_SLOTS: usize = 84;
/// Zero-slip SOV_Walk speed at 320 m.
pub const BIOWARE_BASE_WALK_SPEED_320: f32 = 1.70;

pub const SOV_BANK_FILE: &str = "reaper_anims.bin";
pub const DES_BANK_FILE: &str = "reaper_des_anims.bin";
static RAW_SOV: OnceLock<Vec<u8>> = OnceLock::new();
static RAW_DES: OnceLock<Vec<u8>> = OnceLock::new();

/// A bank file that is there and starts like one (`RVI2`..`RVI6`, at least 28 bytes).
fn read_bank(path: &std::path::Path) -> Option<Vec<u8>> {
    let b = std::fs::read(path).ok()?;
    (b.len() >= 28 && &b[0..3] == b"RVI" && (b'2'..=b'6').contains(&b[3])).then_some(b)
}

/// Reads both banks from `assets_dir` (once). Returns which ones are usable.
pub fn load_banks(assets_dir: &std::path::Path) -> (bool, bool) {
    let sov = RAW_SOV.get_or_init(|| read_bank(&assets_dir.join(SOV_BANK_FILE)).unwrap_or_default());
    let des = RAW_DES.get_or_init(|| read_bank(&assets_dir.join(DES_BANK_FILE)).unwrap_or_default());
    (!sov.is_empty(), !des.is_empty())
}

/// Whether the bank `bank` (`sovereign` or `destroyer`) was loaded, so a Reaper using it can spawn.
pub fn bank_ready(bank: fn() -> &'static AnimBank) -> bool {
    let raw = if std::ptr::fn_addr_eq(bank, destroyer as fn() -> &'static AnimBank) { &RAW_DES } else { &RAW_SOV };
    raw.get().is_some_and(|b| !b.is_empty())
}

/// Leg chain descriptor for 3D per-foot 2-bone IK (offsets at 320 m):
/// `(up_part_idx, mid_or_lo_idx, optional_ankle_idx, foot_bottom_local_offset)`.
pub type LegChain = (usize, usize, Option<usize>, [f32; 3]);

#[derive(Clone, Copy)]
pub struct PartTransform {
    pub pos: [f32; 3],
    pub quat: [f32; 4], // [x, y, z, w] unit quaternion in RAGE space
}

impl Default for PartTransform {
    fn default() -> Self {
        Self { pos: [0.0; 3], quat: [0.0, 0.0, 0.0, 1.0] }
    }
}

impl PartTransform {
    /// `child` in this transform's frame.
    pub fn relative(&self, child: &PartTransform) -> PartTransform {
        let inv = [-self.quat[0], -self.quat[1], -self.quat[2], self.quat[3]];
        let d = [child.pos[0] - self.pos[0], child.pos[1] - self.pos[1], child.pos[2] - self.pos[2]];
        PartTransform { pos: quat_rot(inv, d), quat: quat_norm(quat_mul(inv, child.quat)) }
    }

    /// A transform given in this one's frame, back in world space.
    pub fn compose(&self, rel: &PartTransform) -> PartTransform {
        let o = quat_rot(self.quat, rel.pos);
        PartTransform {
            pos: [self.pos[0] + o[0], self.pos[1] + o[1], self.pos[2] + o[2]],
            quat: quat_norm(quat_mul(self.quat, rel.quat)),
        }
    }

    /// A point given in this one's frame, in the frame this one is in.
    pub fn point(&self, p: [f32; 3]) -> [f32; 3] {
        let o = quat_rot(self.quat, p);
        [self.pos[0] + o[0], self.pos[1] + o[1], self.pos[2] + o[2]]
    }

    pub fn lerp(&self, b: &PartTransform, t: f32) -> PartTransform {
        PartTransform {
            pos: [
                self.pos[0] + (b.pos[0] - self.pos[0]) * t,
                self.pos[1] + (b.pos[1] - self.pos[1]) * t,
                self.pos[2] + (b.pos[2] - self.pos[2]) * t,
            ],
            quat: quat_slerp(self.quat, b.quat, t),
        }
    }
}

pub type Pose = [PartTransform; POSE_SLOTS];

/// No pose at all: every part at the origin.
pub const REST: Pose = [PartTransform { pos: [0.0; 3], quat: [0.0, 0.0, 0.0, 1.0] }; POSE_SLOTS];

/// A move of the whole body: `by` metres, and turned about the point `about`.
#[derive(Clone, Copy, Debug)]
pub struct BodyMove {
    pub by: [f32; 3],
    pub turn: [f32; 4],
    pub about: [f32; 3],
}

impl BodyMove {
    /// `w` (0..1) of this move.
    pub fn share(&self, w: f32) -> Self {
        Self { by: self.by.map(|v| v * w), turn: quat_slerp([0.0, 0.0, 0.0, 1.0], self.turn, w), about: self.about }
    }

    pub fn point(&self, p: [f32; 3]) -> [f32; 3] {
        let r = quat_rot(self.turn, std::array::from_fn(|i| p[i] - self.about[i]));
        std::array::from_fn(|i| self.about[i] + r[i] + self.by[i])
    }

    /// Moves every part of the pose with the body (the feet are put back on their spots afterwards).
    pub fn apply(&self, pose: &mut Pose) {
        for p in pose.iter_mut() {
            *p = PartTransform { pos: self.point(p.pos), quat: quat_norm(quat_mul(self.turn, p.quat)) };
        }
    }
}

/// Parts in a foot, in the bank's order: the two big claws it stands on (hinge piece and claw each),
/// the three-piece dew claw, then the big claws' two pistons (cylinder on the shin, rod on the claw).
pub const FOOT_PARTS: usize = 11;
/// Per big claw: its hinge piece, the claw, and the piston rod and cylinder that work it.
const BIG_CLAWS: [[usize; 4]; 2] = [[0, 1, 10, 8], [2, 3, 9, 7]];

/// One foot of an RVI6 bank.
#[derive(Clone, Copy)]
pub struct FootRig {
    pub slots: [usize; FOOT_PARTS],
    /// Each big claw's point in its own slot's frame (at 320 m).
    pub tips: [[f32; 3]; 2],
    /// When in the walk cycle (0..1) it lifts and lands.
    pub lift: f32,
    pub land: f32,
}

impl FootRig {
    /// The middle of its stance (0..1).
    pub fn mid_stance(&self) -> f32 {
        (self.land + 0.5 * (self.lift - self.land).rem_euclid(1.0)).rem_euclid(1.0)
    }
}

/// One skeleton's baked animations. The samplers take the Reaper's own scale `s` and enlarge or
/// shrink the bank from the scale it was baked at.
pub struct AnimBank {
    fps: f32,
    /// Geometry scale (relative to 320 m) the bank was baked at.
    scale: f32,
    /// Mean zero-slip walk speed at 320 m.
    pub base_walk_320: f32,
    chains: [LegChain; 5],
    landing: Pose,
    idle: Vec<Pose>,
    walk_vel: Vec<f32>,
    walk: Vec<Pose>,
    fire: Vec<Pose>,
    /// Open-face-plates clip, closed to open (Destroyer; empty otherwise).
    open: Vec<Pose>,
    /// Slots the head carries (face plates and mouth); they follow the head's fire graft.
    pub head_kids: Vec<usize>,
    /// Of those, the face plates: posed from the open clip rather than the playing clip.
    pub plates: Vec<usize>,
    /// Unfold clip, folded for flight (frame 0) to standing (last frame = idle frame 0) (Destroyer
    /// RVI5; empty otherwise).
    unfold: Vec<Pose>,
    /// One per leg chain (Destroyer RVI6; empty otherwise).
    pub feet: Vec<FootRig>,
    /// ME3's take-off (Sovereign's bank; empty in the Destroyer's and in banks from before 2026-12-25).
    off: TakeOffClip,
    /// Rannoch's hits, knock-down and death, by `Reel` (Destroyer; empty otherwise, and in banks from
    /// before 2026-12-25).
    reels: [Vec<Pose>; REELS],
}

/// What a Destroyer does when it is hurt badly enough: ME3's own animations from the end of Rannoch.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reel {
    /// A flinch: its feet stay where they are.
    Flinch,
    /// It staggers a few steps.
    Stagger,
    /// It goes down, lies there with its firing chamber in reach, and gets up again.
    Down,
    /// It rears up, keels over and stays down.
    Death,
}

const REELS: usize = 4;
/// Their tags in the bank, in `Reel`'s order.
const REEL_TAGS: [&[u8; 4]; REELS] = [b"HIT1", b"HIT2", b"DOWN", b"DEAD"];

/// ME3's take-off, split into the way the body goes and what it does on the way.
#[derive(Default)]
struct TakeOffClip {
    fps: f32,
    /// The poses, moved back to where the clip starts.
    poses: Vec<Pose>,
    /// How far the body has gone since then, in each frame (m, `+Y` ahead, `+Z` up).
    path: Vec<[f32; 3]>,
    /// When each foot leaves the ground (s).
    lift_s: [f32; 5],
}

/// A moment of the take-off.
pub struct TakeOffAt {
    /// The pose, moved back to where the body was as the clip started.
    pub pose: Pose,
    /// How far the body has gone since then (Reaper-local, m).
    pub gone: [f32; 3],
}

static SOV: OnceLock<AnimBank> = OnceLock::new();
static DES: OnceLock<AnimBank> = OnceLock::new();

fn read_u32(b: &[u8], o: &mut usize) -> u32 {
    let v = u32::from_le_bytes([b[*o], b[*o + 1], b[*o + 2], b[*o + 3]]);
    *o += 4;
    v
}

fn read_f32(b: &[u8], o: &mut usize) -> f32 {
    let v = f32::from_le_bytes([b[*o], b[*o + 1], b[*o + 2], b[*o + 3]]);
    *o += 4;
    v
}

fn read_pose(b: &[u8], o: &mut usize, n: usize) -> Pose {
    let mut pose = [PartTransform::default(); POSE_SLOTS];
    for p in &mut pose[..n] {
        p.pos = [read_f32(b, o), read_f32(b, o), read_f32(b, o)];
        p.quat = quat_norm([read_f32(b, o), read_f32(b, o), read_f32(b, o), read_f32(b, o)]);
    }
    pose
}

/// Sovereign's leg chains (its bank, RVI2, doesn't carry them).
const SOV_LEG_CHAINS: [LegChain; 5] = [
    (2, 3, None, [0.0, 1.6, -20.71]),       // FC: fc_up -> fc_lo
    (4, 5, None, [-1.6, -0.4, -21.44]), // FL: fl_up -> fl_lo
    (6, 7, None, [1.6, -0.4, -21.44]),  // FR: fr_up -> fr_lo
    (8, 9, Some(10), [0.0, -1.0, -19.58]),  // BL: bl_up -> bl_mid (+ bl_lo ankle)
    (11, 12, Some(13), [0.0, -1.0, -19.60]), // BR: br_up -> br_mid (+ br_lo ankle)
];

/// Sovereign's bank (Harbinger plays it too).
pub fn sovereign() -> &'static AnimBank {
    SOV.get_or_init(|| parse(RAW_SOV.get().map(Vec::as_slice).unwrap_or_default(), crate::parts_gen::MODEL.height_m / 320.0))
}

/// The Destroyer's bank.
pub fn destroyer() -> &'static AnimBank {
    DES.get_or_init(|| parse(RAW_DES.get().map(Vec::as_slice).unwrap_or_default(), 0.0))
}

/// Reads an RVI2 bank (baked at `scale`, Sovereign's chains), an RVI3 bank (its height, leg
/// chains and `CB_Fire` in the file), an RVI4 bank (RVI3 plus the head's child slots, the plate
/// slots and the open-plates clip), an RVI5 bank (RVI4 plus the unfold clip) or an RVI6 bank (RVI5
/// plus the feet). Rannoch's hits and death follow the clips of the last (`FGHT`).
fn parse(b: &[u8], scale: f32) -> AnimBank {
    let v6 = b.len() >= 28 && &b[0..4] == b"RVI6";
    let v5 = v6 || (b.len() >= 28 && &b[0..4] == b"RVI5");
    let v4 = v5 || (b.len() >= 28 && &b[0..4] == b"RVI4");
    let v3 = v4 || (b.len() >= 28 && &b[0..4] == b"RVI3");
    assert!(b.len() >= 24 && (v3 || &b[0..4] == b"RVI2"), "corrupt Reaper animation bank");
    let mut o = 4usize;
    let n = read_u32(b, &mut o) as usize;
    assert!((14..=POSE_SLOTS).contains(&n), "Reaper animation bank has {n} slots");
    let fps = read_f32(b, &mut o).max(1.0);
    let idle_n = read_u32(b, &mut o) as usize;
    let walk_n = read_u32(b, &mut o) as usize;
    let stomp_n = read_u32(b, &mut o) as usize;
    let (fire_n, scale, chains) = if v3 {
        let fire_n = read_u32(b, &mut o) as usize;
        let height = read_f32(b, &mut o);
        let mut chains = SOV_LEG_CHAINS;
        for c in &mut chains {
            let up = read_u32(b, &mut o) as usize;
            let lo = read_u32(b, &mut o) as usize;
            let ank = read_u32(b, &mut o) as i32;
            *c = (up, lo, (ank >= 0).then_some(ank as usize), [read_f32(b, &mut o), read_f32(b, &mut o), read_f32(b, &mut o)]);
        }
        (fire_n, height / 320.0, chains)
    } else {
        (0, scale, SOV_LEG_CHAINS)
    };
    let (mut open_n, mut head_kids, mut plates) = (0, Vec::new(), Vec::new());
    if v4 {
        open_n = read_u32(b, &mut o) as usize;
        let nk = read_u32(b, &mut o) as usize;
        head_kids = (0..nk).map(|_| read_u32(b, &mut o) as usize).collect();
        let np = read_u32(b, &mut o) as usize;
        plates = (0..np).map(|_| read_u32(b, &mut o) as usize).collect();
        assert!(head_kids.iter().chain(&plates).all(|&k| (2..n).contains(&k)), "bad head slot in the animation bank");
    }
    let unfold_n = if v5 { read_u32(b, &mut o) as usize } else { 0 };
    let mut feet = Vec::new();
    if v6 {
        assert_eq!(read_u32(b, &mut o) as usize, FOOT_PARTS, "the animation bank's feet have other parts");
        for _ in 0..chains.len() {
            let slots: [usize; FOOT_PARTS] = std::array::from_fn(|_| read_u32(b, &mut o) as usize);
            assert!(slots.iter().all(|&k| (14..n).contains(&k)), "bad foot slot in the animation bank");
            let tips = std::array::from_fn(|_| std::array::from_fn(|_| read_f32(b, &mut o)));
            feet.push(FootRig { slots, tips, lift: read_f32(b, &mut o), land: read_f32(b, &mut o) });
        }
    }

    let landing = read_pose(b, &mut o, n);
    let mut idle = Vec::with_capacity(idle_n);
    for _ in 0..idle_n {
        idle.push(read_pose(b, &mut o, n));
    }
    let mut walk_vel = Vec::with_capacity(walk_n);
    let mut walk = Vec::with_capacity(walk_n);
    for _ in 0..walk_n {
        walk_vel.push(read_f32(b, &mut o));
        walk.push(read_pose(b, &mut o, n));
    }
    // The clip's foot-plants (time, part, x, y, z): `gait.rs` lands the feet itself
    o += stomp_n * 20;
    let fire: Vec<Pose> = (0..fire_n).map(|_| read_pose(b, &mut o, n)).collect();
    let open: Vec<Pose> = (0..open_n).map(|_| read_pose(b, &mut o, n)).collect();
    let unfold: Vec<Pose> = (0..unfold_n).map(|_| read_pose(b, &mut o, n)).collect();
    let off = if !v3 && b.len() >= o + 12 && &b[o..o + 4] == b"TOFF" { read_take_off(b, o + 4, n, &chains, scale) } else { TakeOffClip::default() };
    let mut reels: [Vec<Pose>; REELS] = Default::default();
    if v3 {
        if b.len() >= o + 8 && &b[o..o + 4] == b"FGHT" {
            o += 4;
            for _ in 0..read_u32(b, &mut o) {
                let tag = [b[o], b[o + 1], b[o + 2], b[o + 3]];
                o += 4;
                let frames = read_u32(b, &mut o) as usize;
                let poses: Vec<Pose> = (0..frames).map(|_| read_pose(b, &mut o, n)).collect();
                if let Some(i) = REEL_TAGS.iter().position(|t| **t == tag) {
                    reels[i] = poses;
                }
            }
        }
        assert_eq!(o, b.len(), "reaper_des_anims.bin has trailing bytes");
    }
    let base_walk_320 = if v3 {
        walk_vel.iter().sum::<f32>() / (walk_vel.len().max(1) as f32) / scale
    } else {
        BIOWARE_BASE_WALK_SPEED_320
    };
    AnimBank { fps, scale, base_walk_320, chains, landing, idle, walk_vel, walk, fire, open, head_kids, plates, unfold, feet, off, reels }
}

/// The take-off at the end of Sovereign's bank: frame count, frames/s, poses.
fn read_take_off(b: &[u8], mut o: usize, n: usize, chains: &[LegChain; 5], scale: f32) -> TakeOffClip {
    let (frames, fps) = (read_u32(b, &mut o) as usize, read_f32(b, &mut o).max(1.0));
    if frames < 2 || b.len() < o + frames * n * 28 {
        return TakeOffClip::default();
    }
    let mut poses: Vec<Pose> = (0..frames).map(|_| read_pose(b, &mut o, n)).collect();
    let tip = |p: &Pose, k: usize| {
        let (_, lo, ankle, off) = chains[k];
        let foot = p[ankle.unwrap_or(lo)];
        let r = quat_rot(foot.quat, off.map(|v| v * scale));
        [foot.pos[0] + r[0], foot.pos[1] + r[1], foot.pos[2] + r[2]]
    };
    // A foot has left the ground once it is 2 m (at 320 m) from where it stood
    let lift_s = std::array::from_fn(|k| {
        let at = tip(&poses[0], k);
        let gone = |p: &Pose| (0..3).map(|i| (tip(p, k)[i] - at[i]).powi(2)).sum::<f32>().sqrt() > 2.0 * scale;
        poses.iter().position(gone).unwrap_or(0) as f32 / fps
    });
    let start = poses[0][0].pos;
    let path: Vec<[f32; 3]> = poses.iter().map(|p| std::array::from_fn(|i| p[0].pos[i] - start[i])).collect();
    for (p, by) in poses.iter_mut().zip(&path) {
        for part in &mut p[..n] {
            part.pos = std::array::from_fn(|i| part.pos[i] - by[i]);
        }
    }
    TakeOffClip { fps, poses, path, lift_s }
}

#[inline]
pub fn quat_norm(q: [f32; 4]) -> [f32; 4] {
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if l > 1e-8 {
        [q[0] / l, q[1] / l, q[2] / l, q[3] / l]
    } else {
        [0.0, 0.0, 0.0, 1.0]
    }
}

#[inline]
pub fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

#[inline]
pub fn quat_rot(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let tx = 2.0 * (q[1] * v[2] - q[2] * v[1]);
    let ty = 2.0 * (q[2] * v[0] - q[0] * v[2]);
    let tz = 2.0 * (q[0] * v[1] - q[1] * v[0]);
    [
        v[0] + q[3] * tx + (q[1] * tz - q[2] * ty),
        v[1] + q[3] * ty + (q[2] * tx - q[0] * tz),
        v[2] + q[3] * tz + (q[0] * ty - q[1] * tx),
    ]
}

#[inline]
pub fn quat_slerp(a: [f32; 4], mut b: [f32; 4], t: f32) -> [f32; 4] {
    let t = t.clamp(0.0, 1.0);
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    if dot < 0.0 {
        dot = -dot;
        b = [-b[0], -b[1], -b[2], -b[3]];
    }
    if dot > 0.9995 {
        return quat_norm([
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
            a[3] + (b[3] - a[3]) * t,
        ]);
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let sin_t = theta.sin();
    let w0 = ((1.0 - t) * theta).sin() / sin_t;
    let w1 = (t * theta).sin() / sin_t;
    quat_norm([
        a[0] * w0 + b[0] * w1,
        a[1] * w0 + b[1] * w1,
        a[2] * w0 + b[2] * w1,
        a[3] * w0 + b[3] * w1,
    ])
}

/// Builds a RAGE ZXY Euler quaternion: `Rz(yaw) * Rx(pitch) * Ry(roll)`.
#[inline]
pub fn quat_from_zxy(pitch: f32, roll: f32, yaw: f32) -> [f32; 4] {
    let qz = [0.0, 0.0, (yaw * 0.5).sin(), (yaw * 0.5).cos()];
    let qx = [(pitch * 0.5).sin(), 0.0, 0.0, (pitch * 0.5).cos()];
    let qy = [0.0, (roll * 0.5).sin(), 0.0, (roll * 0.5).cos()];
    quat_norm(quat_mul(quat_mul(qz, qx), qy))
}

/// Exact inverse of RAGE `SET_ENTITY_ROTATION` order 2 (`Rz(yaw) * Rx(pitch) * Ry(roll)`).
/// Returns `[pitch, roll, yaw]` in radians (round-trip matrix error < 3e-8).
#[inline]
pub fn quat_to_rage_zxy_rad(q: [f32; 4]) -> [f32; 3] {
    let [x, y, z, w] = quat_norm(q);
    let r00 = 1.0 - 2.0 * (y * y + z * z);
    let r01 = 2.0 * (x * y - z * w);
    let r10 = 2.0 * (x * y + z * w);
    let r11 = 1.0 - 2.0 * (x * x + z * z);
    let r20 = 2.0 * (x * z - y * w);
    let r21 = 2.0 * (y * z + x * w);
    let r22 = 1.0 - 2.0 * (x * x + y * y);

    let sp = r21.clamp(-1.0, 1.0);
    let pitch = sp.asin();
    if sp.abs() < 0.9999 {
        let yaw = (-r01).atan2(r11);
        let roll = (-r20).atan2(r22);
        [pitch, roll, yaw]
    } else {
        let yaw = r10.atan2(r00);
        [pitch, 0.0, yaw]
    }
}

pub fn blend_pose(a: &Pose, b: &Pose, t: f32) -> Pose {
    let t = t.clamp(0.0, 1.0);
    let mut out = [PartTransform::default(); POSE_SLOTS];
    for i in 0..POSE_SLOTS {
        out[i] = PartTransform {
            pos: [
                a[i].pos[0] + (b[i].pos[0] - a[i].pos[0]) * t,
                a[i].pos[1] + (b[i].pos[1] - a[i].pos[1]) * t,
                a[i].pos[2] + (b[i].pos[2] - a[i].pos[2]) * t,
            ],
            quat: quat_slerp(a[i].quat, b[i].quat, t),
        };
    }
    out
}

impl AnimBank {
    /// Enlarges a baked pose to scale `s`.
    fn rescaled(&self, mut pose: Pose, s: f32) -> Pose {
        let k = s / self.scale;
        for p in &mut pose {
            p.pos = [p.pos[0] * k, p.pos[1] * k, p.pos[2] * k];
        }
        pose
    }

    /// Frame pair and blend for `time_s` in a clip of `n` frames, looping or held at its end.
    fn frame_at(&self, time_s: f32, n: usize, looped: bool) -> (usize, usize, f32) {
        let t = if looped {
            time_s.rem_euclid(n as f32 / self.fps) * self.fps
        } else {
            (time_s * self.fps).clamp(0.0, (n - 1) as f32)
        };
        let i0 = (t.floor() as usize) % n;
        let i1 = if looped { (i0 + 1) % n } else { (i0 + 1).min(n - 1) };
        (i0, i1, t - t.floor())
    }

    pub fn sample_landing(&self, s: f32) -> Pose {
        self.rescaled(self.landing, s)
    }

    pub fn sample_idle(&self, time_s: f32, s: f32) -> Pose {
        let (i0, i1, frac) = self.frame_at(time_s, self.idle.len(), true);
        self.rescaled(blend_pose(&self.idle[i0], &self.idle[i1], frac), s)
    }

    /// The walk's pose at `time_s`.
    pub fn sample_walk(&self, time_s: f32, s: f32) -> Pose {
        let (i0, i1, frac) = self.frame_at(time_s, self.walk.len(), true);
        self.rescaled(blend_pose(&self.walk[i0], &self.walk[i1], frac), s)
    }

    /// Length of the bank's fire clip (0 if it has none).
    pub fn fire_duration_s(&self) -> f32 {
        self.fire.len() as f32 / self.fps
    }

    /// Samples the fire clip at `time_s` (held at its last frame), or `None` if the bank has none.
    pub fn sample_fire(&self, time_s: f32, s: f32) -> Option<Pose> {
        if self.fire.is_empty() {
            return None;
        }
        let (i0, i1, frac) = self.frame_at(time_s, self.fire.len(), false);
        Some(self.rescaled(blend_pose(&self.fire[i0], &self.fire[i1], frac), s))
    }

    /// How the fire clip moves the body (slot 0) by `time_s` from where it starts: how far (m), its turn,
    /// and the point it turns about (its place as the clip starts). `None` if the bank has no such clip.
    pub fn fire_body_move(&self, time_s: f32, s: f32) -> Option<BodyMove> {
        let (a, b) = (self.sample_fire(0.0, s)?[0], self.sample_fire(time_s, s)?[0]);
        let undo = [-a.quat[0], -a.quat[1], -a.quat[2], a.quat[3]];
        Some(BodyMove { by: std::array::from_fn(|i| b.pos[i] - a.pos[i]), turn: quat_norm(quat_mul(b.quat, undo)), about: a.pos })
    }

    /// Samples the unfold clip at `u` (0 folded for flight, 1 standing), or `None` if the bank has none.
    pub fn sample_unfold(&self, u: f32, s: f32) -> Option<Pose> {
        if self.unfold.is_empty() {
            return None;
        }
        let t = u.clamp(0.0, 1.0) * (self.unfold.len() - 1) as f32;
        let i0 = t.floor() as usize;
        let i1 = (i0 + 1).min(self.unfold.len() - 1);
        Some(self.rescaled(blend_pose(&self.unfold[i0], &self.unfold[i1], t - t.floor()), s))
    }

    /// The unfold clip at `u` carried on a live idle pose, so the Reaper doesn't fly frozen: every slot
    /// the clip doesn't move (body, head, mouth, plates) is `live`, and the legs (the slots it moves)
    /// ride rigidly on the live body (slot 0), which bobs up to about a metre in the Destroyer's idle.
    /// `None` if the bank has no unfold clip.
    pub fn sample_unfold_on(&self, u: f32, s: f32, live: &Pose) -> Option<Pose> {
        let unfold = self.sample_unfold(u, s)?;
        let (first, last) = (&self.unfold[0], &self.unfold[self.unfold.len() - 1]);
        let (rb, lb) = (unfold[0], live[0]);
        let dq = quat_norm(quat_mul(lb.quat, [-rb.quat[0], -rb.quat[1], -rb.quat[2], rb.quat[3]]));
        let mut out = *live;
        for k in 0..POSE_SLOTS {
            let (a, b) = (first[k], last[k]);
            let moved = (0..3).any(|j| (a.pos[j] - b.pos[j]).abs() > 0.02)
                || (a.quat[0] * b.quat[0] + a.quat[1] * b.quat[1] + a.quat[2] * b.quat[2] + a.quat[3] * b.quat[3]).abs() < 0.99999;
            if moved {
                let d = [unfold[k].pos[0] - rb.pos[0], unfold[k].pos[1] - rb.pos[1], unfold[k].pos[2] - rb.pos[2]];
                let r = quat_rot(dq, d);
                out[k] = PartTransform {
                    pos: [lb.pos[0] + r[0], lb.pos[1] + r[1], lb.pos[2] + r[2]],
                    quat: quat_norm(quat_mul(dq, unfold[k].quat)),
                };
            }
        }
        Some(out)
    }

    /// Length of the take-off clip (0 if the bank has none).
    pub fn take_off_s(&self) -> f32 {
        self.off.poses.len().saturating_sub(1) as f32 / self.off.fps.max(1.0)
    }

    /// The take-off at `time_s` (held at its end). The way it goes is a smooth curve through the
    /// frames: straight lines between them would jerk it along at a kilometre a second.
    pub fn sample_take_off(&self, time_s: f32, s: f32) -> Option<TakeOffAt> {
        let n = self.off.poses.len();
        if n < 2 {
            return None;
        }
        let t = (time_s * self.off.fps).clamp(0.0, (n - 1) as f32);
        let i = (t.floor() as usize).min(n - 2);
        let f = t - i as f32;
        let k = s / self.scale;
        let (b, c) = (self.off.path[i], self.off.path[i + 1]);
        // (Past either end it goes straight on)
        let a = if i > 0 { self.off.path[i - 1] } else { std::array::from_fn(|x| 2.0 * b[x] - c[x]) };
        let d = self.off.path.get(i + 2).copied().unwrap_or(std::array::from_fn(|x| 2.0 * c[x] - b[x]));
        let gone = std::array::from_fn(|x| {
            let (m0, m1) = (0.5 * (c[x] - a[x]), 0.5 * (d[x] - b[x]));
            let (f2, f3) = (f * f, f * f * f);
            k * ((2.0 * f3 - 3.0 * f2 + 1.0) * b[x] + (f3 - 2.0 * f2 + f) * m0 + (3.0 * f2 - 2.0 * f3) * c[x] + (f3 - f2) * m1)
        });
        Some(TakeOffAt { pose: self.rescaled(blend_pose(&self.off.poses[i], &self.off.poses[i + 1], f), s), gone })
    }

    /// When leg `k`'s foot leaves the ground in the take-off (s).
    pub fn take_off_lift_s(&self, k: usize) -> f32 {
        self.off.lift_s[k]
    }

    /// Length of a hurt clip (0 if the bank has none).
    pub fn reel_s(&self, reel: Reel) -> f32 {
        self.reels[reel as usize].len().saturating_sub(1) as f32 / self.fps
    }

    /// Samples a hurt clip at `time_s` (held at its last frame), or `None` if the bank has none.
    pub fn sample_reel(&self, reel: Reel, time_s: f32, s: f32) -> Option<Pose> {
        let clip = &self.reels[reel as usize];
        if clip.is_empty() {
            return None;
        }
        let (i0, i1, frac) = self.frame_at(time_s, clip.len(), false);
        Some(self.rescaled(blend_pose(&clip[i0], &clip[i1], frac), s))
    }

    /// Samples the open-plates clip at `u` (0 closed, 1 open), or `None` if the bank has none.
    pub fn sample_open(&self, u: f32, s: f32) -> Option<Pose> {
        if self.open.is_empty() {
            return None;
        }
        let t = u.clamp(0.0, 1.0) * (self.open.len() - 1) as f32;
        let i0 = t.floor() as usize;
        let i1 = (i0 + 1).min(self.open.len() - 1);
        Some(self.rescaled(blend_pose(&self.open[i0], &self.open[i1], t - t.floor()), s))
    }
}

/// Minimal-arc unit quaternion rotating vector `from` onto vector `to`.
pub fn quat_from_two_vecs(from: [f32; 3], to: [f32; 3]) -> [f32; 4] {
    let fl = (from[0] * from[0] + from[1] * from[1] + from[2] * from[2]).sqrt();
    let tl = (to[0] * to[0] + to[1] * to[1] + to[2] * to[2]).sqrt();
    if fl < 1e-6 || tl < 1e-6 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let a = [from[0] / fl, from[1] / fl, from[2] / fl];
    let b = [to[0] / tl, to[1] / tl, to[2] / tl];
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
    // (Turns under 0.26 degrees used to be skipped: that is 0.2 m at the end of a Destroyer's leg and over
    // a metre at the end of a 2 km Reaper's, so a planted foot twitched.)
    if dot < -0.99999 {
        let ortho = if a[0].abs() < 0.8 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let cx = a[1] * ortho[2] - a[2] * ortho[1];
        let cy = a[2] * ortho[0] - a[0] * ortho[2];
        let cz = a[0] * ortho[1] - a[1] * ortho[0];
        return quat_norm([cx, cy, cz, 0.0]);
    }
    let cx = a[1] * b[2] - a[2] * b[1];
    let cy = a[2] * b[0] - a[0] * b[2];
    let cz = a[0] * b[1] - a[1] * b[0];
    quat_norm([cx, cy, cz, 1.0 + dot])
}

/// Bends a two-piece limb (joint `h`, middle joint `k0`, end `f0`) so its end goes to `f1`, keeping the
/// plane it bends in. Returns the upper piece's turn, the new middle joint, the lower piece's turn and
/// how far short of `f1` it ends (m), or `None` if a piece has no length. `spare`: how far it stays from
/// folding flat and from locking straight (m).
#[allow(clippy::type_complexity)]
fn two_bone(h: [f32; 3], k0: [f32; 3], f0: [f32; 3], f1: [f32; 3], spare: [f32; 2]) -> Option<([f32; 4], [f32; 3], [f32; 4], f32)> {
    let hk0 = [k0[0] - h[0], k0[1] - h[1], k0[2] - h[2]];
    let kf0 = [f0[0] - k0[0], f0[1] - k0[1], f0[2] - k0[2]];
    let l1 = (hk0[0] * hk0[0] + hk0[1] * hk0[1] + hk0[2] * hk0[2]).sqrt();
    let l2 = (kf0[0] * kf0[0] + kf0[1] * kf0[1] + kf0[2] * kf0[2]).sqrt();
    if l1 < 0.5 || l2 < 0.5 {
        return None;
    }

    let hf0 = [f0[0] - h[0], f0[1] - h[1], f0[2] - h[2]];
    let hf1_raw = [f1[0] - h[0], f1[1] - h[1], f1[2] - h[2]];
    let d_raw = (hf1_raw[0] * hf1_raw[0] + hf1_raw[1] * hf1_raw[1] + hf1_raw[2] * hf1_raw[2]).sqrt();
    if d_raw < 0.5 {
        return None;
    }
    let d_min = (l1 - l2).abs() + spare[0];
    let d_max = (l1 + l2) - spare[1];
    let d = d_raw.clamp(d_min, d_max);
    let axis1 = [hf1_raw[0] / d_raw, hf1_raw[1] / d_raw, hf1_raw[2] / d_raw];
    let got = [h[0] + axis1[0] * d, h[1] + axis1[1] * d, h[2] + axis1[2] * d];

    // Preserve exact anatomical knee-bend plane from BioWare's animation
    let d0 = (hf0[0] * hf0[0] + hf0[1] * hf0[1] + hf0[2] * hf0[2]).sqrt().max(1e-5);
    let axis0 = [hf0[0] / d0, hf0[1] / d0, hf0[2] / d0];
    let proj0 = hk0[0] * axis0[0] + hk0[1] * axis0[1] + hk0[2] * axis0[2];
    let bend0 = [hk0[0] - axis0[0] * proj0, hk0[1] - axis0[1] * proj0, hk0[2] - axis0[2] * proj0];
    let q_axis = quat_from_two_vecs(axis0, axis1);
    let bend_rot = quat_rot(q_axis, bend0);
    let proj1 = bend_rot[0] * axis1[0] + bend_rot[1] * axis1[1] + bend_rot[2] * axis1[2];
    let bend1_raw = [
        bend_rot[0] - axis1[0] * proj1,
        bend_rot[1] - axis1[1] * proj1,
        bend_rot[2] - axis1[2] * proj1,
    ];
    let bl = (bend1_raw[0] * bend1_raw[0] + bend1_raw[1] * bend1_raw[1] + bend1_raw[2] * bend1_raw[2]).sqrt();
    if bl < 1e-4 {
        return None;
    }
    let bend1 = [bend1_raw[0] / bl, bend1_raw[1] / bl, bend1_raw[2] / bl];

    let cos_a = ((l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d)).clamp(-1.0, 1.0);
    let sin_a = (1.0 - cos_a * cos_a).max(0.0).sqrt();
    let k1 = [
        h[0] + axis1[0] * (l1 * cos_a) + bend1[0] * (l1 * sin_a),
        h[1] + axis1[1] * (l1 * cos_a) + bend1[1] * (l1 * sin_a),
        h[2] + axis1[2] * (l1 * cos_a) + bend1[2] * (l1 * sin_a),
    ];

    let hk1 = [k1[0] - h[0], k1[1] - h[1], k1[2] - h[2]];
    let kf1 = [got[0] - k1[0], got[1] - k1[1], got[2] - k1[2]];
    let q_up = quat_from_two_vecs(hk0, hk1);
    let q_lo = quat_from_two_vecs(kf0, kf1);
    Some((q_up, k1, q_lo, (d_raw - d).abs()))
}

impl AnimBank {
    /// Returns the 5 animated foot-bottom positions (a class without a leg ignores that entry) in Reaper-local coordinates (`+X` right, `+Y` fwd, `+Z` up).
    pub fn foot_tips_local(&self, pose: &Pose, s: f32) -> [[f32; 3]; 5] {
        let mut out = [[0.0f32; 3]; 5];
        for (k, &(_, lo_i, ank_opt, tip_off)) in self.chains.iter().enumerate() {
            let foot_i = ank_opt.unwrap_or(lo_i);
            let r = quat_rot(pose[foot_i].quat, [tip_off[0] * s, tip_off[1] * s, tip_off[2] * s]);
            out[k] = [
                pose[foot_i].pos[0] + r[0],
                pose[foot_i].pos[1] + r[1],
                pose[foot_i].pos[2] + r[2],
            ];
        }
        out
    }

    /// Applies exact 3D 2-bone Law-of-Cosines IK to the articulated legs listed in `legs`:
    ///   - Vertical (`foot_terrain_dz[k]`): conforms every foot bottom to hills, slopes, and road crowns
    ///     without clipping underground or hovering.
    ///   - Horizontal (`foot_pin_dxy[k]`): pins planted feet to their exact world touchdown spot during
    ///     step-turning so Sovereign physically turns using its legs & feet with ZERO turntable sliding!
    pub fn apply_foot_3d_ik(
        &self,
        pose: &mut Pose,
        foot_terrain_dz: [f32; 5],
        foot_pin_dxy: [[f32; 2]; 5],
        strength: f32,
        scale: f32,
        max_lift: f32,
        max_reach: f32,
        legs: &[usize],
    ) {
        let s = strength.clamp(0.0, 1.0);
        if s <= 0.01 {
            return;
        }
        for &k in legs {
            let (_, lo_i, ank_opt, tip_off) = self.chains[k];
            let tip_off = [tip_off[0] * scale, tip_off[1] * scale, tip_off[2] * scale];
            let foot_i = ank_opt.unwrap_or(lo_i);
            let tip_r = quat_rot(pose[foot_i].quat, tip_off);
            let f0 = [
                pose[foot_i].pos[0] + tip_r[0],
                pose[foot_i].pos[1] + tip_r[1],
                pose[foot_i].pos[2] + tip_r[2],
            ];

            // Preserve animated swing lift clearance above local ground, shifted to probed terrain height
            let anim_clearance = f0[2].max(0.0);
            let desired_z = foot_terrain_dz[k] + anim_clearance;
            let dz = ((desired_z - f0[2]) * s).clamp(-11.0 * scale, max_lift);

            // Clamp horizontal world-pinning offset safely inside anatomical stride reach (`max_reach`,
            // 12 x scale for Sovereign and Harbinger)
            let mut dx = foot_pin_dxy[k][0] * s;
            let mut dy = foot_pin_dxy[k][1] * s;
            let hmag = (dx * dx + dy * dy).sqrt();
            if hmag > max_reach {
                let sc = max_reach / hmag;
                dx *= sc;
                dy *= sc;
            }
            if dz.abs() < 0.03 && hmag < 0.03 {
                continue;
            }

            self.solve_leg(pose, k, f0, [f0[0] + dx, f0[1] + dy, f0[2] + dz]);
        }
    }

    /// Bends leg `k` so its foot point, now at `f0`, goes to `f1` (both Reaper-local), keeping the
    /// animation's knee plane; its foot's parts go with the shin. Stops at the leg's reach. Returns how
    /// far short of `f1` the foot ended up (m).
    fn solve_leg(&self, pose: &mut Pose, k: usize, f0: [f32; 3], f1: [f32; 3]) -> f32 {
        let (up_i, lo_i, ank_opt, _) = self.chains[k];
        let h = pose[up_i].pos;
        let k0 = pose[lo_i].pos;
        let Some((q_up, k1, q_lo, short)) = two_bone(h, k0, f0, f1, [1.6, 0.5]) else {
            return ((f1[0] - f0[0]).powi(2) + (f1[1] - f0[1]).powi(2) + (f1[2] - f0[2]).powi(2)).sqrt();
        };
        let shin = pose[lo_i];
        pose[up_i].quat = quat_norm(quat_mul(q_up, pose[up_i].quat));
        pose[lo_i].pos = k1;
        pose[lo_i].quat = quat_norm(quat_mul(q_lo, pose[lo_i].quat));

        if let Some(ank_i) = ank_opt {
            let ank_rel = [pose[ank_i].pos[0] - k0[0], pose[ank_i].pos[1] - k0[1], pose[ank_i].pos[2] - k0[2]];
            let ank_rot = quat_rot(q_lo, ank_rel);
            pose[ank_i].pos = [k1[0] + ank_rot[0], k1[1] + ank_rot[1], k1[2] + ank_rot[2]];
            pose[ank_i].quat = quat_norm(quat_mul(q_lo, pose[ank_i].quat));
        }
        if let Some(foot) = self.feet.get(k) {
            for &i in &foot.slots {
                pose[i] = pose[lo_i].compose(&shin.relative(&pose[i]));
            }
        }
        short
    }

    /// Puts leg `k`'s foot point at `target` (Reaper-local, m). Returns how far short it fell (m).
    pub fn place_foot(&self, pose: &mut Pose, k: usize, target: [f32; 3], s: f32) -> f32 {
        let f0 = self.foot_tips_local(pose, s)[k];
        self.solve_leg(pose, k, f0, target)
    }

    /// Length of the walk cycle at its own pace (s).
    pub fn walk_duration_s(&self) -> f32 {
        self.walk.len() as f32 / self.fps
    }

    /// The walk's speed in each of its frames (only the shape of it matters to the planned steps).
    pub fn walk_speeds(&self) -> &[f32] {
        &self.walk_vel
    }

    /// Hip joint to knee plus knee to foot point: how far leg `k` can reach (m).
    pub fn leg_reach(&self, k: usize, s: f32) -> f32 {
        let (up, lo, _, _) = self.chains[k];
        let p = &self.walk[0];
        let len = |a: [f32; 3], b: [f32; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
        (len(p[up].pos, p[lo].pos) + len(p[lo].pos, self.foot_tips_local(p, self.scale)[k])) * s / self.scale
    }

    /// The pose bone leg `k`'s foot goes with (its shin's, or its ankle's).
    pub fn foot_slot(&self, k: usize) -> usize {
        let (_, lo, ankle, _) = self.chains[k];
        ankle.unwrap_or(lo)
    }

    /// Which way is down in the frame of leg `k`'s foot, in `pose`.
    pub fn foot_down(&self, pose: &Pose, k: usize) -> [f32; 3] {
        let q = pose[self.foot_slot(k)].quat;
        quat_rot([-q[0], -q[1], -q[2], q[3]], [0.0, 0.0, -1.0])
    }

    /// Leg `k`'s hip joint in `pose`.
    pub fn hip(&self, pose: &Pose, k: usize) -> [f32; 3] {
        pose[self.chains[k].0].pos
    }

    /// Where foot `k`'s two big claw points are in `pose` (Reaper-local, m).
    pub fn claw_points(&self, pose: &Pose, k: usize, s: f32) -> [[f32; 3]; 2] {
        let foot = &self.feet[k];
        std::array::from_fn(|j| {
            let c = pose[foot.slots[BIG_CLAWS[j][1]]];
            let r = quat_rot(c.quat, foot.tips[j].map(|v| v * s));
            [c.pos[0] + r[0], c.pos[1] + r[1], c.pos[2] + r[2]]
        })
    }

    /// Shapes foot `k`'s parts on whatever shin the pose has: as the walk has them midway through that
    /// foot's stance (its claws spread wide), or `w` of the way to how they are at `phase` (0..1) of the
    /// cycle (closing to a point while the foot is up).
    pub fn set_claws(&self, pose: &mut Pose, k: usize, phase: f32, w: f32, s: f32) {
        let Some(foot) = self.feet.get(k) else { return };
        let lo = self.chains[k].1;
        let g = s / self.scale;
        let (l0, l1, lf) = self.frame_at(foot.mid_stance() * self.walk_duration_s(), self.walk.len(), true);
        let (i0, i1, f) = self.frame_at(phase * self.walk_duration_s(), self.walk.len(), true);
        let (shin_a, shin_b) = (self.walk[l0][lo].lerp(&self.walk[l1][lo], lf), self.walk[i0][lo].lerp(&self.walk[i1][lo], f));
        for &i in &foot.slots {
            let mut r = shin_a.relative(&self.walk[l0][i].lerp(&self.walk[l1][i], lf));
            if w > 0.0 {
                r = r.lerp(&shin_b.relative(&self.walk[i0][i].lerp(&self.walk[i1][i], f)), w);
            }
            r.pos = r.pos.map(|v| v * g);
            pose[i] = pose[lo].compose(&r);
        }
    }

    /// Turns foot `k`'s claws together about the length of its shin (anticlockwise seen from above, rad).
    pub fn turn_foot(&self, pose: &mut Pose, k: usize, angle: f32) {
        let Some(foot) = self.feet.get(k) else { return };
        if angle.abs() < 1e-4 {
            return;
        }
        // Its middle is between the two hinges; the shin runs up from there
        let (a, b) = (pose[foot.slots[BIG_CLAWS[0][0]]].pos, pose[foot.slots[BIG_CLAWS[1][0]]].pos);
        let c: [f32; 3] = std::array::from_fn(|i| (a[i] + b[i]) * 0.5);
        let knee = pose[self.chains[k].1].pos;
        let d: [f32; 3] = std::array::from_fn(|i| knee[i] - c[i]);
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-3);
        let (sn, cs) = (angle * 0.5).sin_cos();
        let q = [d[0] / l * sn, d[1] / l * sn, d[2] / l * sn, cs];
        for &i in &foot.slots {
            let r = quat_rot(q, std::array::from_fn(|j| pose[i].pos[j] - c[j]));
            pose[i].pos = std::array::from_fn(|j| c[j] + r[j]);
            pose[i].quat = quat_norm(quat_mul(q, pose[i].quat));
        }
    }

    /// Bends foot `k`'s big claws, each at its hinge and its middle joint, until their points are at
    /// `at` (Reaper-local); their pistons follow.
    pub fn place_claws(&self, pose: &mut Pose, k: usize, at: [[f32; 3]; 2], s: f32) {
        let Some(foot) = self.feet.get(k).copied() else { return };
        let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let tips = self.claw_points(pose, k, s);
        for j in 0..2 {
            let [base, claw, rod, cyl] = BIG_CLAWS[j].map(|p| foot.slots[p]);
            let (hinge, before, rod0) = (pose[base].pos, pose[claw], pose[rod]);
            let Some((q_up, mid, q_lo, _)) = two_bone(hinge, before.pos, tips[j], at[j], [0.6 * s, 0.2 * s]) else { continue };
            pose[base].quat = quat_norm(quat_mul(q_up, pose[base].quat));
            pose[claw] = PartTransform { pos: mid, quat: quat_norm(quat_mul(q_lo, before.quat)) };
            pose[rod] = pose[claw].compose(&before.relative(&rod0));
            // The cylinder and its rod keep pointing at each other
            let c = pose[cyl].pos;
            let q = quat_from_two_vecs(sub(rod0.pos, c), sub(pose[rod].pos, c));
            pose[cyl].quat = quat_norm(quat_mul(q, pose[cyl].quat));
            pose[rod].quat = quat_norm(quat_mul(q, rod0.quat));
        }
    }
}

/// The Destroyer's bank as the builder wrote it, for tests elsewhere.
#[cfg(test)]
pub fn test_destroyer() -> AnimBank {
    parse(&std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(DES_BANK_FILE)).unwrap(), 0.0)
}

/// Sovereign's and Harbinger's, made for a Reaper `s` times as tall as the 320 m one.
#[cfg(test)]
pub fn test_big_one(s: f32) -> AnimBank {
    parse(&std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(SOV_BANK_FILE)).unwrap(), s)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The banks the builder wrote to `src/` (they are git-ignored, so a fresh clone runs the
    /// setup first).
    fn test_bank(name: &str) -> Vec<u8> {
        std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(name))
            .unwrap_or_else(|_| panic!("src/{name} missing: run setup_reaper.py first"))
    }

    fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }

    #[test]
    #[ignore]
    fn print_leg_reach() {
        for (name, raw, s) in [("sov", &test_bank(SOV_BANK_FILE), 2.0f32), ("des", &test_bank(DES_BANK_FILE), 0.5)] {
            let b = parse(raw, if name == "sov" { 2.0 } else { 0.0 });
            let p = b.sample_walk(0.0, s);
            for (k, &(up, lo, ank, tip)) in b.chains.iter().enumerate() {
                let fi = ank.unwrap_or(lo);
                let t = quat_rot(p[fi].quat, [tip[0] * s, tip[1] * s, tip[2] * s]);
                let f = [p[fi].pos[0] + t[0], p[fi].pos[1] + t[1], p[fi].pos[2] + t[2]];
                println!("{name} leg{k} hip_z={:.1} l1={:.1} l2={:.1} hip-foot={:.1} foot_z={:.1}",
                    p[up].pos[2], dist(p[up].pos, p[lo].pos), dist(p[lo].pos, f), dist(p[up].pos, f), f[2]);
            }
        }
    }

    /// How far each joint of Sovereign's legs turns from the shape its mesh was cut in: in the clips,
    /// and with the feet lifted onto roofs.
    #[test]
    #[ignore]
    fn print_leg_bends() {
        let s = crate::parts_gen::MODEL.height_m / 320.0;
        let b = parse(&test_bank(SOV_BANK_FILE), s);
        let bend = |p: &Pose, up: usize, lo: usize| {
            let (a, c) = (p[up].quat, p[lo].quat);
            let d: f32 = (0..4).map(|i| a[i] * c[i]).sum();
            2.0 * d.abs().min(1.0).acos().to_degrees()
        };
        let joints = [("fc hip", 1, 2, 0), ("fc knee", 2, 3, 0), ("fl hip", 0, 4, 1), ("fl knee", 4, 5, 1), ("fr hip", 0, 6, 2), ("fr knee", 6, 7, 2),
            ("bl hip", 0, 8, 3), ("bl knee", 8, 9, 3), ("bl ankle", 9, 10, 3), ("br hip", 0, 11, 4), ("br knee", 11, 12, 4), ("br ankle", 12, 13, 4)];
        for (name, up, lo, k) in joints {
            let over = |lift: f32, reach: [f32; 2]| {
                let (mut lo_a, mut hi_a) = (f32::MAX, 0.0f32);
                for i in 0..b.walk.len() {
                    let mut p = b.sample_walk(i as f32 / b.fps, s);
                    let (mut dz, mut dxy) = ([0.0; 5], [[0.0; 2]; 5]);
                    (dz[k], dxy[k]) = (lift, reach);
                    b.apply_foot_3d_ik(&mut p, dz, dxy, 1.0, s, 15.0 * s, 12.0 * s, &[k]);
                    let a = bend(&p, up, lo);
                    (lo_a, hi_a) = (lo_a.min(a), hi_a.max(a));
                }
                format!("{lo_a:.0}-{hi_a:.0}")
            };
            println!("{name:9} idle {:.0}  walk {}  pinned {} / {}  lift 30 m {}  60 m {}  most {}",
                bend(&b.sample_idle(0.0, s), up, lo), over(0.0, [0.0; 2]), over(0.0, [0.0, 12.0 * s]), over(0.0, [0.0, -12.0 * s]),
                over(30.0, [0.0; 2]), over(60.0, [0.0; 2]), over(f32::MAX, [0.0; 2]));
        }
    }

    #[test]
    fn sovereign_bank_unchanged() {
        let b = parse(&test_bank(SOV_BANK_FILE), 2.0);
        assert!(b.head_kids.is_empty() && b.plates.is_empty() && b.open.is_empty() && b.fire.is_empty());
        assert!(b.idle.iter().all(|p| p[26..].iter().all(|t| t.quat == [0.0, 0.0, 0.0, 1.0])));
    }

    #[test]
    fn hurt_clips_start_and_end_standing() {
        let (b, s) = (test_destroyer(), 0.5);
        let stand = b.foot_tips_local(&b.sample_idle(0.0, s), s);
        for (reel, about) in [(Reel::Flinch, 2.8), (Reel::Stagger, 7.3), (Reel::Down, 20.3), (Reel::Death, 8.4)] {
            let len = b.reel_s(reel);
            assert!((len - about).abs() < 0.2, "{reel:?} is {len} s");
            let up = |t: f32| b.sample_reel(reel, t, s).unwrap()[0].pos[2];
            let off = |t: f32| {
                let tips = b.foot_tips_local(&b.sample_reel(reel, t, s).unwrap(), s);
                (1..5).map(|k| dist(tips[k], stand[k])).fold(0.0, f32::max)
            };
            println!("{reel:?}: {len:.1} s, body {:.0} m up at first, {:.0} at the end; feet {:.1} and {:.1} m off the idle stance", up(0.0), up(len), off(0.0), off(len));
            assert!(up(0.0) > 40.0);
            // All but the last end on their feet as it stands
            assert_eq!(up(len) > 40.0, reel != Reel::Death);
            if reel != Reel::Death {
                assert!(off(len) < 3.0, "{reel:?}: {}", off(len));
            }
        }
        // It lies there between these (`reaper/hurt.rs`)
        for t in [8.6, 10.0, 12.6] {
            assert!(b.sample_reel(Reel::Down, t, s).unwrap()[0].pos[2] < 25.0);
        }
        assert!(b.sample_reel(Reel::Death, 4.9, s).unwrap()[0].pos[2] < 25.0);
        // The big two have none
        assert!(test_big_one(1.0).sample_reel(Reel::Flinch, 0.0, 1.0).is_none());
    }

    #[test]
    fn destroyer_plates_open_from_the_idle_shape() {
        let b = parse(&test_bank(DES_BANK_FILE), 0.0);
        assert_eq!((b.head_kids.len(), b.plates.len(), b.open.len()), (24, 8, 11));
        let s = 0.5;
        let idle = b.sample_idle(0.0, s);
        let shut = b.sample_open(0.0, s).unwrap();
        let open = b.sample_open(1.0, s).unwrap();
        for &k in &b.plates {
            let r_idle = idle[1].relative(&idle[k]);
            let r_shut = shut[1].relative(&shut[k]);
            let r_open = open[1].relative(&open[k]);
            assert!(dist(r_idle.pos, r_shut.pos) < 0.01, "plate {k} jumps when it starts to open");
            let dot: f32 = (0..4).map(|i| r_shut.quat[i] * r_open.quat[i]).sum();
            let turn_deg = 2.0 * dot.abs().min(1.0).acos().to_degrees();
            assert!(dist(r_shut.pos, r_open.pos) > 0.5 || turn_deg > 5.0, "plate {k} never opens ({turn_deg:.1} deg)");
        }
        // the head's parts move with it in every clip (they are never left behind)
        let fire = b.sample_fire(1.0, s).unwrap();
        for &k in &b.head_kids {
            assert!(dist(fire[1].pos, fire[k].pos) < 40.0, "slot {k} is far from the head");
        }
    }

    #[test]
    #[ignore]
    fn print_fire_lunge() {
        let b = parse(&test_bank(DES_BANK_FILE), 0.0);
        let s = 0.5;
        println!("fire clip {:.2} s at {} fps, {} frames", b.fire_duration_s(), b.fps, b.fire.len());
        let gun = crate::parts_des::MODEL.guns[0];
        for i in 0..=22 {
            let t = i as f32 * 0.1;
            let m = b.fire_body_move(t, s).unwrap();
            let p = b.sample_fire(t, s).unwrap();
            let muzzle = crate::rig::ReaperRig::muzzle_local(&gun, &p, [0.0, 0.0, 0.0, 1.0]);
            let e = quat_to_rage_zxy_rad(m.turn).map(f32::to_degrees);
            println!("t {t:.1} body by {:.1?} turned (pitch, roll, yaw) {e:.1?} muzzle {muzzle:.1?}", m.by);
        }
    }

    #[test]
    fn destroyer_unfolds_into_its_idle() {
        let b = parse(&test_bank(DES_BANK_FILE), 0.0);
        assert!(!b.unfold.is_empty() && sovereign_has_no_unfold());
        let s = 0.5;
        let idle = b.sample_idle(0.0, s);
        let folded = b.sample_unfold(0.0, s).unwrap();
        let standing = b.sample_unfold(1.0, s).unwrap();
        let landing = b.sample_landing(s);
        let feet_up = |p: &Pose| b.foot_tips_local(p, s)[1..].iter().map(|f| f[2]).fold(f32::MAX, f32::min);
        for k in 0..14 {
            // ends exactly on idle frame 0, so the descent hands over to the idle without a jump
            assert!(dist(standing[k].pos, idle[k].pos) < 0.01, "slot {k} jumps at the end of the unfold");
            // the landing pose is the fold
            assert!(dist(landing[k].pos, folded[k].pos) < 0.01, "slot {k}: landing pose isn't the fold");
        }
        // folded, every foot is off the ground (7.1 m: the legs sweep back under the body); standing, down
        assert!(feet_up(&folded) > 5.0, "folded feet are only {:.1} m up", feet_up(&folded));
        assert!(feet_up(&standing) < 3.0);
        // the body and head don't move: only the legs fold
        assert!(dist(folded[0].pos, idle[0].pos) < 0.01 && dist(folded[1].pos, idle[1].pos) < 0.01);
    }

    #[test]
    fn destroyer_unfold_rides_the_live_idle() {
        let b = parse(&test_bank(DES_BANK_FILE), 0.0);
        let s = 0.5;
        let idle0 = b.sample_idle(0.0, s);
        let live = b.sample_idle(1.7, s); // the body has bobbed away from frame 0 here
        for u in [0.0f32, 0.4, 0.9] {
            let plain = b.sample_unfold(u, s).unwrap();
            // on idle frame 0 it is the plain clip
            let on0 = b.sample_unfold_on(u, s, &idle0).unwrap();
            for k in 0..POSE_SLOTS {
                assert!(dist(on0[k].pos, plain[k].pos) < 0.01, "u {u} slot {k} differs on idle frame 0");
            }
            // on a live idle the head is the live one, and each leg keeps its place relative to the body
            let on = b.sample_unfold_on(u, s, &live).unwrap();
            assert!(dist(on[1].pos, live[1].pos) < 0.01);
            for k in 2..14 {
                let rel = |p: &Pose| dist(p[k].pos, p[0].pos);
                assert!((rel(&on) - rel(&plain)).abs() < 0.01, "u {u} leg slot {k} came loose from the body");
            }
        }
    }

    #[test]
    fn sovereign_upper_body_moves_and_stays_on() {
        let b = parse(&test_bank(SOV_BANK_FILE), 2000.0 / 320.0);
        let s = b.scale;
        let stand = b.idle[0];
        let rel = |p: &Pose, k: usize| p[0].relative(&p[k]);
        // It lands in its standing shape
        for k in 14..26 {
            let (a, l) = (rel(&stand, k), rel(&b.sample_landing(s), k));
            assert!(dist(a.pos, l.pos) < 0.05, "slot {k} is {:.2} m off while landing", dist(a.pos, l.pos));
        }
        let mut turned = [0.0f32; 26];
        for p in &b.walk {
            for k in 14..26 {
                let (a, w) = (rel(&stand, k), rel(p, k));
                let dot: f32 = (0..4).map(|i| a.quat[i] * w.quat[i]).sum();
                turned[k] = turned[k].max(2.0 * dot.abs().min(1.0).acos().to_degrees());
                // Every joint but the spire's sits on the hull, so its pivot stays put
                assert!(k == 15 || dist(a.pos, w.pos) < 0.1, "slot {k} left its socket: {:.2} m", dist(a.pos, w.pos));
            }
        }
        // ... and in the walk they all move (spire, shoulders and hips the most)
        assert!(turned[14] > 8.0 && turned[16] > 30.0 && turned[17] > 30.0 && turned[19] > 20.0, "{turned:?}");
        assert!(turned[20..].iter().all(|&t| t > 1.0), "{turned:?}");
    }

    /// Its feet stay where they are while it crouches and the front ones leave the ground together; from
    /// then on it only goes up and ahead.
    #[test]
    fn sovereign_takes_off() {
        let b = test_big_one(6.25);
        let s = 1.0;
        let (stand, idle) = (b.sample_take_off(0.0, s).unwrap(), b.sample_idle(0.0, s));
        println!("take-off: {:.1} s, feet leave at {:.1?} s", b.take_off_s(), b.off.lift_s);
        for k in 0..14 {
            let off = dist(stand.pose[k].pos, idle[k].pos);
            assert!(off < 30.0 || (4..6).contains(&k), "slot {k} starts {off:.1} m from the idle");
        }
        let front = &b.off.lift_s[..3];
        assert!(front.iter().all(|&t| (2.2..3.4).contains(&t)), "the front feet leave at {front:?} s");
        let (mut up, mut ahead, mut fast) = (0.0f32, 0.0f32, 0.0f32);
        for i in 0..=(b.take_off_s() * 60.0) as usize {
            let t = i as f32 / 60.0;
            let at = b.sample_take_off(t, s).unwrap();
            assert!(dist(at.pose[0].pos, stand.pose[0].pos) < 0.05, "the way isn't all taken out at {t} s");
            if t > 3.0 {
                let v = (at.gone[2] - up) * 60.0;
                assert!(at.gone[2] >= up && at.gone[1] >= ahead, "it turns back at {t} s");
                assert!(t < 3.1 || (v - fast).abs() < 6.0, "it jerks at {t} s: {fast} to {v} m/s");
                fast = v;
            }
            (up, ahead) = (at.gone[2], at.gone[1]);
        }
        println!("it ends {ahead:.0} m ahead and {up:.0} m up (at 320 m tall)");
        assert!(up > 500.0 && ahead > 2000.0, "it only gets {up} m up and {ahead} m ahead");
    }

    fn sovereign_has_no_unfold() -> bool {
        parse(&test_bank(SOV_BANK_FILE), 2.0).unfold.is_empty()
    }
}

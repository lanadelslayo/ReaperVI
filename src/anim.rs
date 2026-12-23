//! Mass Effect 3 BioWare animation players, one bank per skeleton.
//!
//! The banks are BioWare's animation data, baked by `tools/build_reaper_props.py` from the player's
//! own copy of ME3 LE. They are read at load time from `plugins/ReaperVI_assets/` (`load_banks`),
//! not compiled in, so a prebuilt `ReaperVI.asi` carries no ME3 content (2026-12-23).
//!
//! - Sovereign (`reaper_anims.bin`, RVI2): `SOV_Idle` (6.67 s), `SOV_Walk` (47.1 s, 10 exact
//!   foot-plant stomp events, per-frame zero-slip planted-foot velocity) and the custom
//!   `LandingDescend` pose. Harbinger plays the same bank enlarged.
//! - Destroyer (`reaper_des_anims.bin`, RVI5): `CB_Idle`, `CB_Walk`, `CB_Fire`, a landing pose
//!   (folded for flight), an open-face-plates clip (from `CB_OpenMouthPose`) and an unfold clip
//!   (legs from Rannoch's `Idle_In_Hole` to `CB_Idle`), with its own leg chains in the file.
//!
//! Sovereign's bank drives 14 rigid body parts; the Destroyer's drives 38 (the same 14 plus its face
//! plates and mouth claws). Poses blend with SLERP + LERP.

use std::sync::OnceLock;

/// Pose slots a bank may use. Slots past a bank's own count stay at the identity and are unused.
pub const POSE_SLOTS: usize = 40;
/// Zero-slip SOV_Walk speed at 320 m.
pub const BIOWARE_BASE_WALK_SPEED_320: f32 = 1.70;

pub const SOV_BANK_FILE: &str = "reaper_anims.bin";
pub const DES_BANK_FILE: &str = "reaper_des_anims.bin";
static RAW_SOV: OnceLock<Vec<u8>> = OnceLock::new();
static RAW_DES: OnceLock<Vec<u8>> = OnceLock::new();

/// A bank file that is there and starts like one (`RVI2`..`RVI5`, at least 28 bytes).
fn read_bank(path: &std::path::Path) -> Option<Vec<u8>> {
    let b = std::fs::read(path).ok()?;
    (b.len() >= 28 && &b[0..3] == b"RVI" && (b'2'..=b'5').contains(&b[3])).then_some(b)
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

#[derive(Clone, Copy)]
pub struct StompEvent {
    pub time_s: f32,
    pub part_idx: u32,
    pub foot_local: [f32; 3],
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
    stomps: Vec<StompEvent>,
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
/// slots and the open-plates clip) or an RVI5 bank (RVI4 plus the unfold clip).
fn parse(b: &[u8], scale: f32) -> AnimBank {
    let v5 = b.len() >= 28 && &b[0..4] == b"RVI5";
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
    let mut stomps = Vec::with_capacity(stomp_n);
    for _ in 0..stomp_n {
        let time_s = read_f32(b, &mut o);
        let part_idx = read_u32(b, &mut o);
        let foot_local = [read_f32(b, &mut o), read_f32(b, &mut o), read_f32(b, &mut o)];
        stomps.push(StompEvent { time_s, part_idx, foot_local });
    }
    let fire: Vec<Pose> = (0..fire_n).map(|_| read_pose(b, &mut o, n)).collect();
    let open: Vec<Pose> = (0..open_n).map(|_| read_pose(b, &mut o, n)).collect();
    let unfold: Vec<Pose> = (0..unfold_n).map(|_| read_pose(b, &mut o, n)).collect();
    if v3 {
        assert_eq!(o, b.len(), "reaper_des_anims.bin has trailing bytes");
    }
    let base_walk_320 = if v3 {
        walk_vel.iter().sum::<f32>() / (walk_vel.len().max(1) as f32) / scale
    } else {
        BIOWARE_BASE_WALK_SPEED_320
    };
    AnimBank { fps, scale, base_walk_320, chains, landing, idle, walk_vel, walk, stomps, fire, open, head_kids, plates, unfold }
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

    /// Samples the walk at `time_s`, returning `(pose, zero_slip_forward_vel_mps)`.
    pub fn sample_walk(&self, time_s: f32, s: f32) -> (Pose, f32) {
        let (i0, i1, frac) = self.frame_at(time_s, self.walk.len(), true);
        let vel = self.walk_vel[i0] + (self.walk_vel[i1] - self.walk_vel[i0]) * frac;
        (self.rescaled(blend_pose(&self.walk[i0], &self.walk[i1], frac), s), vel * s / self.scale)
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
    if dot > 0.99999 {
        return [0.0, 0.0, 0.0, 1.0];
    }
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
            let (up_i, lo_i, ank_opt, tip_off) = self.chains[k];
            let tip_off = [tip_off[0] * scale, tip_off[1] * scale, tip_off[2] * scale];
            let h = pose[up_i].pos;
            let k0 = pose[lo_i].pos;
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

            let hk0 = [k0[0] - h[0], k0[1] - h[1], k0[2] - h[2]];
            let kf0 = [f0[0] - k0[0], f0[1] - k0[1], f0[2] - k0[2]];
            let l1 = (hk0[0] * hk0[0] + hk0[1] * hk0[1] + hk0[2] * hk0[2]).sqrt();
            let l2 = (kf0[0] * kf0[0] + kf0[1] * kf0[1] + kf0[2] * kf0[2]).sqrt();
            if l1 < 2.0 || l2 < 2.0 {
                continue;
            }

            let hf0 = [f0[0] - h[0], f0[1] - h[1], f0[2] - h[2]];
            let hf1_raw = [hf0[0] + dx, hf0[1] + dy, hf0[2] + dz];
            let d_raw = (hf1_raw[0] * hf1_raw[0] + hf1_raw[1] * hf1_raw[1] + hf1_raw[2] * hf1_raw[2]).sqrt();
            if d_raw < 2.0 {
                continue;
            }
            let d_min = (l1 - l2).abs() + 1.6;
            let d_max = (l1 + l2) - 0.5;
            let d = d_raw.clamp(d_min, d_max);
            let axis1 = [hf1_raw[0] / d_raw, hf1_raw[1] / d_raw, hf1_raw[2] / d_raw];
            let f1 = [h[0] + axis1[0] * d, h[1] + axis1[1] * d, h[2] + axis1[2] * d];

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
                continue;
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
            let kf1 = [f1[0] - k1[0], f1[1] - k1[1], f1[2] - k1[2]];
            let q_up = quat_from_two_vecs(hk0, hk1);
            let q_lo = quat_from_two_vecs(kf0, kf1);

            pose[up_i].quat = quat_norm(quat_mul(q_up, pose[up_i].quat));
            pose[lo_i].pos = k1;
            pose[lo_i].quat = quat_norm(quat_mul(q_lo, pose[lo_i].quat));

            if let Some(ank_i) = ank_opt {
                let ank_rel = [pose[ank_i].pos[0] - k0[0], pose[ank_i].pos[1] - k0[1], pose[ank_i].pos[2] - k0[2]];
                let ank_rot = quat_rot(q_lo, ank_rel);
                pose[ank_i].pos = [k1[0] + ank_rot[0], k1[1] + ank_rot[1], k1[2] + ank_rot[2]];
                pose[ank_i].quat = quat_norm(quat_mul(q_lo, pose[ank_i].quat));
            }
        }
    }

    /// Returns local foot position if the walk crossed an exact BioWare foot-plant timestamp
    /// between `prev_t` and `cur_t` (handling loop wrap cleanly).
    pub fn check_stomp(&self, prev_t: f32, cur_t: f32, s: f32, legs: &[usize]) -> Option<[f32; 3]> {
        let b = self;
        let dur = (b.walk.len() as f32) / b.fps;
        let a = prev_t.rem_euclid(dur);
        let c = cur_t.rem_euclid(dur);
        let k = s / self.scale;
        for ev in &b.stomps {
            // A stomp names the foot's pose part; skip feet this Reaper doesn't have
            if !legs.iter().any(|&l| self.chains[l].2.unwrap_or(self.chains[l].1) == ev.part_idx as usize) {
                continue;
            }
            let hit = if c >= a {
                ev.time_s > a && ev.time_s <= c
            } else {
                ev.time_s > a || ev.time_s <= c
            };
            if hit {
                return Some([ev.foot_local[0] * k, ev.foot_local[1] * k, ev.foot_local[2] * k]);
            }
        }
        None
    }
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
            let (p, _) = b.sample_walk(0.0, s);
            for (k, &(up, lo, ank, tip)) in b.chains.iter().enumerate() {
                let fi = ank.unwrap_or(lo);
                let t = quat_rot(p[fi].quat, [tip[0] * s, tip[1] * s, tip[2] * s]);
                let f = [p[fi].pos[0] + t[0], p[fi].pos[1] + t[1], p[fi].pos[2] + t[2]];
                println!("{name} leg{k} hip_z={:.1} l1={:.1} l2={:.1} hip-foot={:.1} foot_z={:.1}",
                    p[up].pos[2], dist(p[up].pos, p[lo].pos), dist(p[lo].pos, f), dist(p[up].pos, f), f[2]);
            }
        }
    }

    #[test]
    fn sovereign_bank_unchanged() {
        let b = parse(&test_bank(SOV_BANK_FILE), 2.0);
        assert!(b.head_kids.is_empty() && b.plates.is_empty() && b.open.is_empty() && b.fire.is_empty());
        assert!(b.idle.iter().all(|p| p[14..].iter().all(|t| t.quat == [0.0, 0.0, 0.0, 1.0])));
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

    fn sovereign_has_no_unfold() -> bool {
        parse(&test_bank(SOV_BANK_FILE), 2.0).unfold.is_empty()
    }
}

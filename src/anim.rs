//! Embedded Mass Effect 3 BioWare Sovereign animation player (`reaper_anims.bin`).
//!
//! Plays `SOV_Idle` (6.67 s), `SOV_Walk` (47.1 s, 10 exact foot-plant stomp events,
//! per-frame zero-slip planted-foot velocity), and the custom `LandingDescend` pose
//! across all 14 articulated rigid body parts with smooth SLERP + LERP blending.

use std::sync::OnceLock;

pub const BODY_PART_COUNT: usize = 14;
/// Geometry scale (relative to 320 m) the animations were baked at: Sovereign's. The samplers
/// take the Reaper's own scale `s`; Harbinger plays the same animations enlarged.
fn bank_scale() -> f32 {
    crate::parts_gen::MODEL.height_m / 320.0
}
/// Zero-slip SOV_Walk speed at 320 m.
pub const BIOWARE_BASE_WALK_SPEED_320: f32 = 1.70;

static RAW_ANIMS: &[u8] = include_bytes!("reaper_anims.bin");

#[derive(Clone, Copy, Default)]
pub struct PartTransform {
    pub pos: [f32; 3],
    pub quat: [f32; 4], // [x, y, z, w] unit quaternion in RAGE space
}

pub type Pose14 = [PartTransform; BODY_PART_COUNT];

#[derive(Clone, Copy)]
pub struct StompEvent {
    pub time_s: f32,
    pub part_idx: u32,
    pub foot_local: [f32; 3],
}

struct AnimBank {
    fps: f32,
    landing: Pose14,
    idle: Vec<Pose14>,
    walk_vel: Vec<f32>,
    walk: Vec<Pose14>,
    stomps: Vec<StompEvent>,
}

static BANK: OnceLock<AnimBank> = OnceLock::new();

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

fn read_pose(b: &[u8], o: &mut usize) -> Pose14 {
    let mut pose = [PartTransform::default(); BODY_PART_COUNT];
    for p in &mut pose {
        p.pos = [read_f32(b, o), read_f32(b, o), read_f32(b, o)];
        p.quat = quat_norm([read_f32(b, o), read_f32(b, o), read_f32(b, o), read_f32(b, o)]);
    }
    pose
}

fn bank() -> &'static AnimBank {
    BANK.get_or_init(|| {
        let b = RAW_ANIMS;
        assert!(b.len() >= 24 && &b[0..4] == b"RVI2", "corrupt reaper_anims.bin");
        let mut o = 4usize;
        let part_count = read_u32(b, &mut o) as usize;
        assert_eq!(part_count, BODY_PART_COUNT);
        let fps = read_f32(b, &mut o).max(1.0);
        let idle_n = read_u32(b, &mut o) as usize;
        let walk_n = read_u32(b, &mut o) as usize;
        let stomp_n = read_u32(b, &mut o) as usize;

        let landing = read_pose(b, &mut o);
        let mut idle = Vec::with_capacity(idle_n);
        for _ in 0..idle_n {
            idle.push(read_pose(b, &mut o));
        }
        let mut walk_vel = Vec::with_capacity(walk_n);
        let mut walk = Vec::with_capacity(walk_n);
        for _ in 0..walk_n {
            walk_vel.push(read_f32(b, &mut o));
            walk.push(read_pose(b, &mut o));
        }
        let mut stomps = Vec::with_capacity(stomp_n);
        for _ in 0..stomp_n {
            let time_s = read_f32(b, &mut o);
            let part_idx = read_u32(b, &mut o);
            let foot_local = [read_f32(b, &mut o), read_f32(b, &mut o), read_f32(b, &mut o)];
            stomps.push(StompEvent { time_s, part_idx, foot_local });
        }
        AnimBank { fps, landing, idle, walk_vel, walk, stomps }
    })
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

pub fn blend_pose(a: &Pose14, b: &Pose14, t: f32) -> Pose14 {
    let t = t.clamp(0.0, 1.0);
    let mut out = [PartTransform::default(); BODY_PART_COUNT];
    for i in 0..BODY_PART_COUNT {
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

/// Enlarges a baked pose to scale `s`.
fn rescaled(mut pose: Pose14, s: f32) -> Pose14 {
    let k = s / bank_scale();
    for p in &mut pose {
        p.pos = [p.pos[0] * k, p.pos[1] * k, p.pos[2] * k];
    }
    pose
}

pub fn sample_landing(s: f32) -> Pose14 {
    rescaled(bank().landing, s)
}

pub fn sample_idle(time_s: f32, s: f32) -> Pose14 {
    let b = bank();
    let n = b.idle.len();
    let dur = (n as f32) / b.fps;
    let t = time_s.rem_euclid(dur) * b.fps;
    let i0 = (t.floor() as usize) % n;
    let i1 = (i0 + 1) % n;
    let frac = t - t.floor();
    rescaled(blend_pose(&b.idle[i0], &b.idle[i1], frac), s)
}

#[allow(dead_code)]
pub fn walk_duration_s() -> f32 {
    let b = bank();
    (b.walk.len() as f32) / b.fps
}

/// Samples BioWare's `SOV_Walk` at `time_s`, returning `(pose, zero_slip_forward_vel_mps)`.
pub fn sample_walk(time_s: f32, s: f32) -> (Pose14, f32) {
    let b = bank();
    let n = b.walk.len();
    let dur = (n as f32) / b.fps;
    let t = time_s.rem_euclid(dur) * b.fps;
    let i0 = (t.floor() as usize) % n;
    let i1 = (i0 + 1) % n;
    let frac = t - t.floor();
    let vel = b.walk_vel[i0] + (b.walk_vel[i1] - b.walk_vel[i0]) * frac;
    (rescaled(blend_pose(&b.walk[i0], &b.walk[i1], frac), s), vel * s / bank_scale())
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

/// Leg chain descriptor for 3D per-foot 2-bone IK (offsets at 320 m):
/// `(up_part_idx, mid_or_lo_idx, optional_ankle_idx, foot_bottom_local_offset)`.
const LEG_IK_CHAINS: [(usize, usize, Option<usize>, [f32; 3]); 5] = [
    (2, 3, None, [0.0, 1.6, -20.71]),       // FC: fc_up -> fc_lo
    (4, 5, None, [-1.6, -0.4, -21.44]), // FL: fl_up -> fl_lo
    (6, 7, None, [1.6, -0.4, -21.44]),  // FR: fr_up -> fr_lo
    (8, 9, Some(10), [0.0, -1.0, -19.58]),  // BL: bl_up -> bl_mid (+ bl_lo ankle)
    (11, 12, Some(13), [0.0, -1.0, -19.60]), // BR: br_up -> br_mid (+ br_lo ankle)
];

/// Returns the 5 animated foot-bottom positions (a class without a leg ignores that entry) in Reaper-local coordinates (`+X` right, `+Y` fwd, `+Z` up).
pub fn foot_tips_local(pose: &Pose14, s: f32) -> [[f32; 3]; 5] {
    let mut out = [[0.0f32; 3]; 5];
    for (k, &(_, lo_i, ank_opt, tip_off)) in LEG_IK_CHAINS.iter().enumerate() {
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
    pose: &mut Pose14,
    foot_terrain_dz: [f32; 5],
    foot_pin_dxy: [[f32; 2]; 5],
    strength: f32,
    scale: f32,
    legs: &[usize],
) {
    let s = strength.clamp(0.0, 1.0);
    if s <= 0.01 {
        return;
    }
    for &k in legs {
        let (up_i, lo_i, ank_opt, tip_off) = LEG_IK_CHAINS[k];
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
        let dz = ((desired_z - f0[2]) * s).clamp(-11.0 * scale, 15.0 * scale);

        // Clamp horizontal world-pinning offset safely inside anatomical stride reach (× `scale`)
        let mut dx = foot_pin_dxy[k][0] * s;
        let mut dy = foot_pin_dxy[k][1] * s;
        let hmag = (dx * dx + dy * dy).sqrt();
        if hmag > 12.0 * scale {
            let sc = 12.0 * scale / hmag;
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

/// Returns local foot position if `SOV_Walk` crossed an exact BioWare foot-plant timestamp
/// between `prev_t` and `cur_t` (handling loop wrap cleanly).
pub fn check_stomp(prev_t: f32, cur_t: f32, s: f32, legs: &[usize]) -> Option<[f32; 3]> {
    let b = bank();
    let dur = (b.walk.len() as f32) / b.fps;
    let a = prev_t.rem_euclid(dur);
    let c = cur_t.rem_euclid(dur);
    let k = s / bank_scale();
    for ev in &b.stomps {
        // A stomp names the foot's pose part; skip feet this Reaper doesn't have
        if !legs.iter().any(|&l| LEG_IK_CHAINS[l].2.unwrap_or(LEG_IK_CHAINS[l].1) == ev.part_idx as usize) {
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

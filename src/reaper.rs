//! Mass Effect 3 Vancouver-style 320 m Sovereign patrolling hazard state machine:
//! - BioWare's real `SOV_Idle` & `SOV_Walk` animations + "Take Earth Back" `LandingDescend`.
//! - Red atmospheric-entry & landing lightning: real 3D storm strikes, blood-red cloud strobes,
//!   and jagged 3D-projected crimson-white lightning bolts crackling around Sovereign's 320 m hull.
//! - Foot-anchored 3D 2-bone IK step-turning (ZERO turntable axis spin!).
//! - Twin underside front-leg projectors (`FrontClav`) strictly locked to a tight `+-10 deg`
//!   (`+-14 deg` sweep) forward cone, rendering a Destroyer-style blinding white-pink core +
//!   silky Gaussian crimson aura + LOS-tested occlusion + crackling red plasma tendrils.

use std::sync::{Mutex, OnceLock};

use crate::anim::{self, BIOWARE_BASE_WALK_SPEED_MPS, Pose14};
use crate::config::{self, Config};
use crate::log;
use crate::natives;
use crate::rig::SovereignRig;
use crate::vise_abi::{self, HostPtr};

pub const MAX_LIGHTNING_ARCS: usize = 8;
pub const LIGHTNING_VERTS: usize = 7;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Inactive,
    Spawning,
    StaticPreview,
    OrbitDescend,
    LandedBrace,
    Patrol,
    BeamCharge,
    BeamSweep,
}

impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Phase::Inactive => "Inactive",
            Phase::Spawning => "Spawning 320m RAGE9 rig...",
            Phase::StaticPreview => "Static Preview",
            Phase::OrbitDescend => "Orbital Descent",
            Phase::LandedBrace => "Landfall",
            Phase::Patrol => "Colossal Patrol",
            Phase::BeamCharge => "Charging Twin Beam Projectors",
            Phase::BeamSweep => "FIRING BEAM SWEEP",
        }
    }
}

#[derive(Clone, Copy)]
pub enum Command {
    SpawnPatrol,
    SpawnStatic,
    Despawn,
    PlayHorn,
    TriggerBeam,
}

#[derive(Clone, Copy)]
pub struct LightningArc2D {
    pub active: bool,
    pub intensity: f32,
    pub width_px: f32,
    /// Normalized `[sx, sy]` points; `valid[k]` marks on-screen & unobstructed vertex.
    pub pts: [[f32; 2]; LIGHTNING_VERTS],
    pub valid: [bool; LIGHTNING_VERTS],
    /// Optional fork branch off vertex 2 or 3.
    pub has_fork: bool,
    pub fork_start_idx: usize,
    pub fork_mid: [f32; 2],
    pub fork_end: [f32; 2],
}

impl Default for LightningArc2D {
    fn default() -> Self {
        Self {
            active: false,
            intensity: 0.0,
            width_px: 2.0,
            pts: [[0.0, 0.0]; LIGHTNING_VERTS],
            valid: [false; LIGHTNING_VERTS],
            has_fork: false,
            fork_start_idx: 2,
            fork_mid: [0.0, 0.0],
            fork_end: [0.0, 0.0],
        }
    }
}

#[derive(Clone, Copy)]
pub struct BeamStream2D {
    pub proj_visible: bool,
    pub proj_sx: f32,
    pub proj_sy: f32,
    pub proj_dist_m: f32,
    /// Clipped visible beam endpoints `(start -> end)` after 3D LOS/ped occlusion.
    pub beam_visible: bool,
    pub start_sx: f32,
    pub start_sy: f32,
    pub end_sx: f32,
    pub end_sy: f32,
    pub avg_dist_m: f32,
}

impl Default for BeamStream2D {
    fn default() -> Self {
        Self {
            proj_visible: false,
            proj_sx: 0.0,
            proj_sy: 0.0,
            proj_dist_m: 150.0,
            beam_visible: false,
            start_sx: 0.0,
            start_sy: 0.0,
            end_sx: 0.0,
            end_sy: 0.0,
            avg_dist_m: 150.0,
        }
    }
}

#[derive(Clone, Copy)]
pub struct VisualFxData {
    pub clock_t: f32,
    pub eye_glow: f32,       // 0..1 (charge, fire, afterburn)
    pub beam_firing: bool,
    pub beam_prelock: f32,   // 0..1 faint targeting lock during late charge
    pub left: BeamStream2D,
    pub right: BeamStream2D,
    pub hit_visible: bool,
    pub hit_sx: f32,
    pub hit_sy: f32,
    pub hit_dist_m: f32,
    pub arcs: [LightningArc2D; MAX_LIGHTNING_ARCS],
}

impl Default for VisualFxData {
    fn default() -> Self {
        Self {
            clock_t: 0.0,
            eye_glow: 0.0,
            beam_firing: false,
            beam_prelock: 0.0,
            left: BeamStream2D::default(),
            right: BeamStream2D::default(),
            hit_visible: false,
            hit_sx: 0.0,
            hit_sy: 0.0,
            hit_dist_m: 150.0,
            arcs: [LightningArc2D::default(); MAX_LIGHTNING_ARCS],
        }
    }
}

#[derive(Clone, Copy)]
pub struct HudSnapshot {
    pub phase: Phase,
    pub ready_parts: usize,
    pub dist_m: f32,
    pub altitude_m: f32,
    pub beam_progress: f32,
    pub fx: VisualFxData,
}

impl Default for HudSnapshot {
    fn default() -> Self {
        Self {
            phase: Phase::Inactive,
            ready_parts: 0,
            dist_m: 0.0,
            altitude_m: 0.0,
            beam_progress: 0.0,
            fx: VisualFxData::default(),
        }
    }
}

struct Controller {
    host: HostPtr,
    rig: SovereignRig,
    phase: Phase,
    want_static: bool,
    pending_cmds: Vec<Command>,

    /// Sovereign's world ground origin (`God` = (x, y, z) where planted feet rest at local z = 0).
    world_pos: [f32; 3],
    world_yaw: f32,
    world_pitch_roll: [f32; 2],
    patrol_orbit_sign: f32,
    clock_t: f32,
    idle_t: f32,
    walk_t: f32,
    walk_blend: f32,
    stomp_recoil: f32,
    stomp_roll_kick: f32,
    stomp_audio_cd: f32,
    phase_t: f32,
    ground_z: f32,
    foot_ground_z: [f32; 5],
    ground_probe_t: f32,

    /// Per-foot world-space (X, Y) ground pin state so planted feet never slide sideways when turning.
    foot_pin_xy: [[f32; 2]; 5],
    foot_pin_active: [bool; 5],
    foot_pin_weight: [f32; 5],

    /// Atmospheric entry & landing red lightning timer/state
    entry_lightning_cd: f32,
    entry_bolt_seed: u32,
    touchdown_flash_t: f32,

    beam_cooldown_t: f32,
    beam_afterburn: f32,
    horn_cooldown_t: f32,
    servo_cooldown_t: f32,
    explosion_tick_t: f32,
    explosion_seq: u32,
    sweep_start: [f32; 3],
    sweep_end: [f32; 3],
    last_beam_hit: [f32; 3],

    weather_overridden: bool,
    blip: i32,
    snapshot: HudSnapshot,
}

static CTRL: OnceLock<Mutex<Option<Controller>>> = OnceLock::new();

fn slot() -> &'static Mutex<Option<Controller>> {
    CTRL.get_or_init(|| Mutex::new(None))
}

pub fn init(host: HostPtr) {
    *slot().lock().unwrap_or_else(|e| e.into_inner()) = Some(Controller {
        host,
        rig: SovereignRig::new(),
        phase: Phase::Inactive,
        want_static: false,
        pending_cmds: Vec::new(),
        world_pos: [0.0; 3],
        world_yaw: 0.0,
        world_pitch_roll: [0.0, 0.0],
        patrol_orbit_sign: 1.0,
        clock_t: 0.0,
        idle_t: 0.0,
        walk_t: 0.0,
        walk_blend: 0.0,
        stomp_recoil: 0.0,
        stomp_roll_kick: 0.0,
        stomp_audio_cd: 0.0,
        phase_t: 0.0,
        ground_z: 20.0,
        foot_ground_z: [20.0; 5],
        ground_probe_t: 0.0,
        foot_pin_xy: [[0.0; 2]; 5],
        foot_pin_active: [false; 5],
        foot_pin_weight: [0.0; 5],
        entry_lightning_cd: 0.0,
        entry_bolt_seed: 1,
        touchdown_flash_t: 0.0,
        beam_cooldown_t: 18.0,
        beam_afterburn: 0.0,
        horn_cooldown_t: 18.0,
        servo_cooldown_t: 2.0,
        explosion_tick_t: 0.0,
        explosion_seq: 0,
        sweep_start: [0.0; 3],
        sweep_end: [0.0; 3],
        last_beam_hit: [0.0; 3],
        weather_overridden: false,
        blip: 0,
        snapshot: HudSnapshot::default(),
    });
}

pub fn push_command(cmd: Command) {
    if let Ok(mut g) = slot().lock() {
        if let Some(c) = g.as_mut() {
            c.pending_cmds.push(cmd);
        }
    }
}

pub fn snapshot() -> HudSnapshot {
    if let Ok(g) = slot().try_lock() {
        if let Some(c) = g.as_ref() {
            return c.snapshot;
        }
    }
    HudSnapshot::default()
}

pub fn shutdown() {
    if let Ok(mut g) = slot().lock() {
        if let Some(c) = g.as_mut() {
            c.despawn_now();
        }
        *g = None;
    }
}

fn emit_audio(host: HostPtr, clip: &str, pos: [f32; 3], near: f32, far: f32, vol: f32) {
    let payload = format!(
        r#"{{"cmd":"play","clip":"{clip}","x":{:.2},"y":{:.2},"z":{:.2},"near":{:.1},"far":{:.1},"vol":{:.2}}}"#,
        pos[0], pos[1], pos[2], near, far, vol
    );
    host.emit_event("reaper_vi:audio", &payload);
}

fn stop_all_audio(host: HostPtr) {
    host.emit_event("reaper_vi:audio", r#"{"cmd":"stop_all"}"#);
}

fn wrap_angle(mut a: f32) -> f32 {
    while a > std::f32::consts::PI { a -= std::f32::consts::TAU; }
    while a < -std::f32::consts::PI { a += std::f32::consts::TAU; }
    a
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

fn smoothstep(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Deterministic fast hash-PRNG in `[-1.0 .. +1.0]` for crackling 3D lightning geometry.
#[allow(dead_code)]
fn hash_signed(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    ((x as f32) / (u32::MAX as f32)) * 2.0 - 1.0
}

#[allow(dead_code)]
fn hash_unit(x: u32) -> f32 {
    (hash_signed(x) + 1.0) * 0.5
}

impl Controller {
    fn despawn_now(&mut self) {
        self.rig.despawn(self.host);
        if self.blip != 0 {
            natives::remove_blip(self.host, self.blip);
            self.blip = 0;
        }
        if self.weather_overridden {
            natives::set_storm_weather(self.host, false);
            self.weather_overridden = false;
        }
        stop_all_audio(self.host);
        self.phase = Phase::Inactive;
        self.beam_afterburn = 0.0;
        self.touchdown_flash_t = 0.0;
        self.foot_pin_active = [false; 5];
        self.foot_pin_weight = [0.0; 5];
        self.snapshot = HudSnapshot::default();
        log::info("reaper: despawned cleanly");
    }

    fn start_spawn(&mut self, ped_pos: [f32; 3], ped_hdg: f32, cfg: &Config, static_mode: bool) {
        self.despawn_now();
        let fx = -ped_hdg.sin();
        let fy = ped_hdg.cos();
        let gx = ped_pos[0] + fx * 300.0;
        let gy = ped_pos[1] + fy * 300.0;
        natives::request_collision_at_coord(self.host, [gx, gy, ped_pos[2]]);
        let gz = natives::get_ground_z(self.host, gx, gy, ped_pos[2]);

        self.want_static = static_mode;
        self.ground_z = gz;
        self.foot_ground_z = [gz; 5];
        self.foot_pin_active = [false; 5];
        self.foot_pin_weight = [0.0; 5];
        let start_z = if static_mode {
            gz + cfg.hover_clearance_m
        } else {
            gz + 520.0
        };
        self.world_pos = [gx, gy, start_z];
        // Face directly toward player's avenue so twin projectors point forward at the city
        let to_player_yaw = (-(ped_pos[0] - gx)).atan2(ped_pos[1] - gy);
        self.world_yaw = wrap_angle(to_player_yaw + 0.16);
        self.world_pitch_roll = [0.0, 0.0];
        self.patrol_orbit_sign = 1.0;
        self.idle_t = 0.0;
        self.walk_t = 0.0;
        self.walk_blend = 0.0;
        self.stomp_recoil = 0.0;
        self.stomp_roll_kick = 0.0;
        self.stomp_audio_cd = 0.0;
        self.entry_lightning_cd = 0.2;
        self.entry_bolt_seed = 1;
        self.touchdown_flash_t = 0.0;
        self.beam_afterburn = 0.0;
        self.phase = Phase::Spawning;
        self.phase_t = 0.0;
        self.beam_cooldown_t = 16.0;
        self.horn_cooldown_t = 16.0;
        self.servo_cooldown_t = 2.0;

        if cfg.storm_weather && !static_mode {
            natives::set_storm_weather(self.host, true);
            natives::force_lightning_flash(self.host);
            self.weather_overridden = true;
        }
        if cfg.show_blip {
            self.blip = natives::create_reaper_blip(self.host, self.world_pos);
        }
        vise_abi::show_toast(
            "ReaperVI",
            if static_mode { "Spawning 320m Sovereign preview" } else { "REAPER SIGNAL DETECTED" },
        );
        log::info(&format!(
            "reaper: starting 320m spawn (static={static_mode}) at ({:.1}, {:.1}, {:.1}) ground_z={:.1}",
            self.world_pos[0], self.world_pos[1], self.world_pos[2], gz
        ));
    }

    fn begin_beam_charge(&mut self, ped_pos: [f32; 3], pose: &Pose14, cfg: &Config) {
        self.phase = Phase::BeamCharge;
        self.phase_t = 0.0;
        self.explosion_tick_t = 0.0;

        // STRICT forward cone directly in front of the twin underside projectors:
        //   center aim within +-8 deg (+-0.14 rad), sweep endpoints strictly inside +-14 deg (+-0.24 rad),
        //   target distance 155..350 m straight ahead. NEVER shoots sideways across the legs!
        let (pl, pr) = SovereignRig::projector_world_positions(self.world_pos, self.world_yaw, self.world_pitch_roll, pose);
        let mid = [(pl[0] + pr[0]) * 0.5, (pl[1] + pr[1]) * 0.5, (pl[2] + pr[2]) * 0.5];

        let to_px = ped_pos[0] - mid[0];
        let to_py = ped_pos[1] - mid[1];
        let p_dist = (to_px * to_px + to_py * to_py).sqrt().max(1.0);
        let p_yaw = (-to_px).atan2(to_py);
        let rel_yaw = wrap_angle(p_yaw - self.world_yaw);

        const MAX_AIM_RAD: f32 = 0.14;   // +-8 deg center aim
        const MAX_SWEEP_RAD: f32 = 0.24; // +-13.8 deg absolute outer sweep limit
        let (aim_rel, aim_dist) = if cfg.target_player && rel_yaw.abs() <= MAX_SWEEP_RAD && p_dist >= 130.0 && p_dist <= 380.0 {
            (rel_yaw.clamp(-MAX_AIM_RAD, MAX_AIM_RAD), p_dist.clamp(155.0, 350.0))
        } else {
            // Sweep straight ahead down Sovereign's forward corridor
            (rel_yaw.clamp(-0.07, 0.07), 225.0)
        };

        let sweep_half = 0.12f32; // +-6.9 deg focused forward sweep
        let yaw_a = wrap_angle(self.world_yaw + (aim_rel - sweep_half).clamp(-MAX_SWEEP_RAD, MAX_SWEEP_RAD));
        let yaw_b = wrap_angle(self.world_yaw + (aim_rel + sweep_half).clamp(-MAX_SWEEP_RAD, MAX_SWEEP_RAD));

        let x0 = mid[0] + (-yaw_a.sin()) * aim_dist;
        let y0 = mid[1] + yaw_a.cos() * aim_dist;
        let x1 = mid[0] + (-yaw_b.sin()) * aim_dist;
        let y1 = mid[1] + yaw_b.cos() * aim_dist;
        let z0 = natives::get_ground_z(self.host, x0, y0, self.ground_z);
        let z1 = natives::get_ground_z(self.host, x1, y1, self.ground_z);
        self.sweep_start = [x0, y0, z0];
        self.sweep_end = [x1, y1, z1];
        self.last_beam_hit = self.sweep_start;

        emit_audio(self.host, "beam_charge", mid, 220.0, 2200.0, cfg.audio_volume);
        log::info(&format!(
            "reaper: charging twin strict-forward lasers (rel={:.1}deg dist={:.0}m) ({:.0},{:.0}) -> ({:.0},{:.0})",
            aim_rel.to_degrees(), aim_dist,
            self.sweep_start[0], self.sweep_start[1], self.sweep_end[0], self.sweep_end[1]
        ));
    }

    /// Returns true if the camera has unobstructed 3D line-of-sight to `world_pt`
    /// (world buildings, hills, trees, vehicles, AND player ped all block LOS cleanly).
    fn has_los(&self, cam: [f32; 3], world_pt: [f32; 3]) -> bool {
        let d = dist3(cam, world_pt);
        if d < 4.0 {
            return true;
        }
        // Pull probe slightly short of target so ground/surface hits at the target itself don't self-occlude
        let frac = ((d - 4.0) / d).clamp(0.1, 0.99);
        let end = [
            lerp(cam[0], world_pt[0], frac),
            lerp(cam[1], world_pt[1], frac),
            lerp(cam[2], world_pt[2], frac),
        ];
        natives::probe_los(self.host, cam, end, [0, 0]).is_none()
    }

    /// Projects one jagged 3D lightning bolt from `a` to `b` with lateral 3D displacement `amp_m`
    /// and an optional forked sub-branch.
    #[allow(dead_code)]
    fn build_lightning_arc(
        &self,
        cam: [f32; 3],
        a: [f32; 3],
        b: [f32; 3],
        amp_m: f32,
        intensity: f32,
        seed: u32,
        check_los: bool,
    ) -> LightningArc2D {
        let mut arc = LightningArc2D::default();
        if intensity <= 0.02 {
            return arc;
        }
        let mid_w = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, (a[2] + b[2]) * 0.5];
        if check_los && !self.has_los(cam, mid_w) {
            return arc;
        }
        let d_cam = dist3(cam, mid_w).max(12.0);
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let dz = b[2] - a[2];
        let len = (dx * dx + dy * dy + dz * dz).sqrt().max(1.0);
        let dir = [dx / len, dy / len, dz / len];

        // Build two orthogonal axes perpendicular to `dir`
        let up = if dir[2].abs() < 0.85 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
        let u1_raw = [
            dir[1] * up[2] - dir[2] * up[1],
            dir[2] * up[0] - dir[0] * up[2],
            dir[0] * up[1] - dir[1] * up[0],
        ];
        let u1l = (u1_raw[0] * u1_raw[0] + u1_raw[1] * u1_raw[1] + u1_raw[2] * u1_raw[2]).sqrt().max(1e-5);
        let u1 = [u1_raw[0] / u1l, u1_raw[1] / u1l, u1_raw[2] / u1l];
        let u2 = [
            dir[1] * u1[2] - dir[2] * u1[1],
            dir[2] * u1[0] - dir[0] * u1[2],
            dir[0] * u1[1] - dir[1] * u1[0],
        ];

        let mut world_pts = [[0.0f32; 3]; LIGHTNING_VERTS];
        let mut any_valid = false;
        for k in 0..LIGHTNING_VERTS {
            let t = (k as f32) / ((LIGHTNING_VERTS - 1) as f32);
            let env = (t * std::f32::consts::PI).sin(); // 0 at endpoints, 1 at center
            let j1 = hash_signed(seed.wrapping_mul(31).wrapping_add(k as u32 * 17)) * amp_m * env;
            let j2 = hash_signed(seed.wrapping_mul(53).wrapping_add(k as u32 * 29 + 7)) * amp_m * env;
            let wp = [
                lerp(a[0], b[0], t) + u1[0] * j1 + u2[0] * j2,
                lerp(a[1], b[1], t) + u1[1] * j1 + u2[1] * j2,
                lerp(a[2], b[2], t) + u1[2] * j1 + u2[2] * j2,
            ];
            world_pts[k] = wp;
            if let Some([sx, sy]) = natives::world_to_screen(self.host, wp) {
                arc.pts[k] = [sx, sy];
                arc.valid[k] = true;
                any_valid = true;
            }
        }
        if !any_valid {
            return arc;
        }

        // Optional jagged side fork branching off vertex 2 or 3
        let fi = if (seed & 1) == 0 { 2usize } else { 3usize };
        if arc.valid[fi] && hash_unit(seed.wrapping_mul(97)) > 0.35 {
            let f_sign = if (seed & 2) == 0 { 1.0f32 } else { -1.0f32 };
            let f_len = len * 0.36;
            let base = world_pts[fi];
            let f_mid_w = [
                base[0] + dir[0] * (f_len * 0.5) + u1[0] * (amp_m * 0.9 * f_sign) + u2[0] * (amp_m * 0.5),
                base[1] + dir[1] * (f_len * 0.5) + u1[1] * (amp_m * 0.9 * f_sign) + u2[1] * (amp_m * 0.5),
                base[2] + dir[2] * (f_len * 0.5) + u1[2] * (amp_m * 0.9 * f_sign) + u2[2] * (amp_m * 0.5),
            ];
            let f_end_w = [
                base[0] + dir[0] * f_len + u1[0] * (amp_m * 1.65 * f_sign) - u2[0] * (amp_m * 0.4),
                base[1] + dir[1] * f_len + u1[1] * (amp_m * 1.65 * f_sign) - u2[1] * (amp_m * 0.4),
                base[2] + dir[2] * f_len + u1[2] * (amp_m * 1.65 * f_sign) - u2[2] * (amp_m * 0.4),
            ];
            if let (Some(fm), Some(fe)) = (
                natives::world_to_screen(self.host, f_mid_w),
                natives::world_to_screen(self.host, f_end_w),
            ) {
                arc.has_fork = true;
                arc.fork_start_idx = fi;
                arc.fork_mid = fm;
                arc.fork_end = fe;
            }
        }

        arc.active = true;
        arc.intensity = intensity.clamp(0.0, 1.0);
        arc.width_px = ((1.4 / d_cam) * 320.0).clamp(1.2, 4.8);
        arc
    }

    fn build_stream_2d(&self, cam: [f32; 3], proj: [f32; 3], hit: [f32; 3], active: bool) -> BeamStream2D {
        let mut s = BeamStream2D::default();
        s.proj_dist_m = dist3(cam, proj).max(1.0);
        if let Some([sx, sy]) = natives::world_to_screen(self.host, proj) {
            if self.has_los(cam, proj) {
                s.proj_visible = true;
                s.proj_sx = sx;
                s.proj_sy = sy;
            }
        }
        if !active {
            return s;
        }
        // Sample 5 points along `proj -> hit` for 3D LOS/ped occlusion and clip to the longest visible continuous span
        let mut first_t: Option<f32> = None;
        let mut last_t: Option<f32> = None;
        for k in 0..5usize {
            let t = (k as f32) / 4.0;
            let wp = [lerp(proj[0], hit[0], t), lerp(proj[1], hit[1], t), lerp(proj[2], hit[2], t)];
            if self.has_los(cam, wp) {
                if first_t.is_none() { first_t = Some(t); }
                last_t = Some(t);
            }
        }
        if let (Some(t0), Some(t1)) = (first_t, last_t) {
            if (t1 - t0) >= 0.24 {
                let p0 = [lerp(proj[0], hit[0], t0), lerp(proj[1], hit[1], t0), lerp(proj[2], hit[2], t0)];
                let p1 = [lerp(proj[0], hit[0], t1), lerp(proj[1], hit[1], t1), lerp(proj[2], hit[2], t1)];
                if let (Some([sx0, sy0]), Some([sx1, sy1])) = (
                    natives::world_to_screen(self.host, p0),
                    natives::world_to_screen(self.host, p1),
                ) {
                    s.beam_visible = true;
                    s.start_sx = sx0;
                    s.start_sy = sy0;
                    s.end_sx = sx1;
                    s.end_sy = sy1;
                    let mid = [(p0[0] + p1[0]) * 0.5, (p0[1] + p1[1]) * 0.5, (p0[2] + p1[2]) * 0.5];
                    s.avg_dist_m = dist3(cam, mid).max(8.0);
                }
            }
        }
        s
    }

    fn build_visual_fx(
        &self,
        pl: [f32; 3],
        pr: [f32; 3],
        hit: [f32; 3],
        eye_glow: f32,
        beam_firing: bool,
        beam_prelock: f32,
    ) -> VisualFxData {
        let mut fx = VisualFxData {
            clock_t: self.clock_t,
            eye_glow,
            beam_firing,
            beam_prelock,
            ..Default::default()
        };
        let cam = natives::get_gameplay_cam_coord(self.host).unwrap_or(self.world_pos);
        let arc_slot = 0usize;

        // 1. Destroyer-style twin crimson/white-pink beams + projector blooms (LOS-tested!)
        if eye_glow > 0.01 || beam_firing || beam_prelock > 0.01 {
            let need_line = beam_firing || beam_prelock > 0.01;
            fx.left = self.build_stream_2d(cam, pl, hit, need_line);
            fx.right = self.build_stream_2d(cam, pr, hit, need_line);
            if beam_firing {
                fx.hit_dist_m = dist3(cam, hit).max(1.0);
                if let Some([sx, sy]) = natives::world_to_screen(self.host, hit) {
                    if self.has_los(cam, hit) {
                        fx.hit_visible = true;
                        fx.hit_sx = sx;
                        fx.hit_sy = sy;
                    }
                }
            }

            // Crackling muzzle lightning disabled for now.
            let _ = arc_slot;
        }

        // Red atmospheric-entry & landing lightning disabled for now.

        fx
    }

    fn tick(&mut self, dt_raw: f64) {
        let dt = (dt_raw as f32).clamp(0.001, 0.1);
        let cfg = config::current();
        let Some(ped) = natives::player_ped_id(self.host) else { return };
        let Some(ped_pos) = natives::get_entity_coords(self.host, ped) else { return };
        let ped_hdg = natives::get_entity_heading(self.host, ped);

        let current_idle = anim::sample_idle(self.idle_t);

        let cmds: Vec<Command> = self.pending_cmds.drain(..).collect();
        for cmd in cmds {
            match cmd {
                Command::SpawnPatrol => self.start_spawn(ped_pos, ped_hdg, &cfg, false),
                Command::SpawnStatic => self.start_spawn(ped_pos, ped_hdg, &cfg, true),
                Command::Despawn => self.despawn_now(),
                Command::PlayHorn => {
                    let pos = if self.phase != Phase::Inactive {
                        [self.world_pos[0], self.world_pos[1], self.world_pos[2] + 120.0]
                    } else {
                        ped_pos
                    };
                    emit_audio(self.host, "horn", pos, 260.0, 2400.0, cfg.audio_volume);
                    natives::shake_gameplay_cam(self.host, 0.45);
                }
                Command::TriggerBeam => {
                    if matches!(self.phase, Phase::Patrol | Phase::StaticPreview | Phase::LandedBrace) {
                        self.begin_beam_charge(ped_pos, &current_idle, &cfg);
                    }
                }
            }
        }

        if self.phase == Phase::Inactive {
            crate::object_spawn::collect_abandoned(self.host);
            return;
        }

        let hull_ready = self.rig.ensure_spawned(self.host, ped_pos, dt);
        self.clock_t += dt;
        self.idle_t += dt;
        self.phase_t += dt;
        self.beam_afterburn = (self.beam_afterburn - dt * 0.65).max(0.0);
        self.touchdown_flash_t = (self.touchdown_flash_t - dt * 0.75).max(0.0);

        self.stomp_recoil = lerp(self.stomp_recoil, 0.0, (dt * 2.4).min(1.0));
        self.stomp_roll_kick = lerp(self.stomp_roll_kick, 0.0, (dt * 2.2).min(1.0));
        self.stomp_audio_cd = (self.stomp_audio_cd - dt).max(0.0);

        let target_ground_z = self.ground_z + cfg.hover_clearance_m;
        let mut eyes_visible = self.beam_afterburn > 0.05;
        let mut beam_active = false;
        let mut beam_progress = 0.0f32;
        let mut eye_glow = self.beam_afterburn;
        let mut beam_prelock = 0.0f32;
        let mut pose: Pose14;

        match self.phase {
            Phase::Inactive => return,
            Phase::Spawning => {
                pose = if self.want_static { anim::sample_idle(0.0) } else { anim::sample_landing() };
                if hull_ready && (self.rig.all_ready() || self.phase_t > 8.0) {
                    if self.want_static {
                        self.phase = Phase::StaticPreview;
                    } else {
                        self.phase = Phase::OrbitDescend;
                        emit_audio(
                            self.host,
                            "horn",
                            [self.world_pos[0], self.world_pos[1], self.world_pos[2] + 120.0],
                            300.0,
                            2600.0,
                            cfg.audio_volume,
                        );
                        natives::force_lightning_flash(self.host);
                    }
                    self.phase_t = 0.0;
                    log::info(&format!(
                        "reaper: rig ready ({}/{} parts), entering {:?}",
                        self.rig.ready_count(),
                        crate::rig::PART_COUNT,
                        self.phase
                    ));
                }
            }
            Phase::StaticPreview => {
                self.world_pos[2] = target_ground_z;
                self.world_pitch_roll = [0.0, 0.0];
                pose = anim::sample_idle(self.idle_t);
            }
            Phase::OrbitDescend => {
                let remaining = (self.world_pos[2] - target_ground_z).max(0.0);
                let descent_speed = (remaining * 0.24 + 12.0).clamp(12.0, 44.0);
                self.world_pos[2] = (self.world_pos[2] - descent_speed * dt).max(target_ground_z);

                let unfold_t = smoothstep(1.0 - (remaining / 145.0).clamp(0.0, 1.0));
                let landing_pose = anim::sample_landing();
                let idle_pose = anim::sample_idle(self.idle_t);
                pose = anim::blend_pose(&landing_pose, &idle_pose, unfold_t);
                self.world_pitch_roll = [0.0, 0.0];

                if remaining <= 0.6 {
                    self.world_pos[2] = target_ground_z;
                    self.stomp_recoil = -4.2;
                    self.phase = Phase::LandedBrace;
                    self.phase_t = 0.0;
                    emit_audio(self.host, "stomp", self.world_pos, 260.0, 2200.0, cfg.audio_volume);
                    natives::shake_gameplay_cam(self.host, 1.6);
                    natives::force_lightning_flash(self.host);
                    log::info("reaper: 320m touchdown complete -> LandedBrace (BioWare SOV_Idle)");
                }
            }
            Phase::LandedBrace => {
                self.world_pos[2] = lerp(self.world_pos[2], target_ground_z + self.stomp_recoil, (dt * 3.5).min(1.0));
                self.world_pitch_roll = [0.0, 0.0];
                pose = anim::sample_idle(self.idle_t);
                if self.phase_t >= 3.0 {
                    self.phase = Phase::Patrol;
                    self.phase_t = 0.0;
                    self.walk_blend = 0.0;
                    log::info("reaper: entering foot-pinned step-turning BioWare SOV_Walk patrol");
                }
            }
            Phase::Patrol => {
                let speed_scale = (cfg.patrol_speed_mps / BIOWARE_BASE_WALK_SPEED_MPS).clamp(0.5, 4.0);
                self.walk_blend = lerp(self.walk_blend, 1.0, (dt * 0.65).min(1.0));

                let prev_walk_t = self.walk_t;
                self.walk_t += dt * speed_scale * self.walk_blend;
                let (walk_pose, base_vel_mps) = anim::sample_walk(self.walk_t);
                let idle_pose = anim::sample_idle(self.idle_t);
                pose = anim::blend_pose(&idle_pose, &walk_pose, self.walk_blend);

                if self.walk_blend > 0.5 {
                    if let Some(foot_local) = anim::check_stomp(prev_walk_t, self.walk_t) {
                        let foot_world = SovereignRig::reaper_local_to_world(
                            self.world_pos,
                            self.world_yaw,
                            self.world_pitch_roll,
                            foot_local,
                        );
                        self.stomp_recoil = -2.4;
                        self.stomp_roll_kick = if foot_local[0] >= 0.0 { 0.022 } else { -0.022 };
                        if self.stomp_audio_cd <= 0.0 {
                            self.stomp_audio_cd = 1.5;
                            emit_audio(self.host, "stomp", foot_world, 240.0, 1800.0, cfg.audio_volume * 0.95);
                            let pdist = dist3(foot_world, ped_pos);
                            if pdist < 520.0 {
                                natives::shake_gameplay_cam(self.host, (1.0 - pdist / 520.0) * 1.10);
                            }
                        }
                    }
                }

                // Sweeping district patrol heading + foot-pinned step-turning
                let forward_speed = base_vel_mps * speed_scale * self.walk_blend;
                let step = forward_speed * dt;

                if cfg.follow_player_district {
                    let to_px = ped_pos[0] - self.world_pos[0];
                    let to_py = ped_pos[1] - self.world_pos[1];
                    let p_dist = (to_px * to_px + to_py * to_py).sqrt().max(1.0);
                    let to_player_yaw = (-to_px).atan2(to_py);
                    let radius = cfg.patrol_radius_m.max(240.0);
                    let radial_bias = ((radius - p_dist) / 140.0).clamp(-0.65, 0.75);
                    let tangent_offset = self.patrol_orbit_sign * (0.95 + radial_bias * 0.55);
                    let want_yaw = wrap_angle(to_player_yaw + tangent_offset);
                    let dyaw = wrap_angle(want_yaw - self.world_yaw);
                    let max_turn = (step / 135.0).min(0.038 * dt);
                    self.world_yaw = wrap_angle(self.world_yaw + dyaw.clamp(-max_turn, max_turn));
                }

                let fx = -self.world_yaw.sin();
                let fy = self.world_yaw.cos();
                self.world_pos[0] += fx * step;
                self.world_pos[1] += fy * step;
                self.world_pos[2] = lerp(
                    self.world_pos[2],
                    target_ground_z + self.stomp_recoil,
                    (dt * 3.0).min(1.0),
                );
                self.world_pitch_roll = [0.0, self.stomp_roll_kick];

                let spine_hi = SovereignRig::reaper_local_to_world(self.world_pos, self.world_yaw, self.world_pitch_roll, [0.0, -14.0, 210.0]);
                let spine_lo = SovereignRig::reaper_local_to_world(self.world_pos, self.world_yaw, self.world_pitch_roll, [0.0, -2.0, 128.0]);
                natives::draw_light(self.host, spine_hi, 75, 115, 255, 130.0, 240.0);
                natives::draw_light(self.host, spine_lo, 75, 115, 255, 110.0, 180.0);

                let hull_world = [self.world_pos[0], self.world_pos[1], self.world_pos[2] + 120.0];
                self.horn_cooldown_t -= dt;
                if self.horn_cooldown_t <= 0.0 {
                    self.horn_cooldown_t = 34.0;
                    emit_audio(self.host, "horn", hull_world, 280.0, 2600.0, cfg.audio_volume);
                    let pdist = dist3(hull_world, ped_pos);
                    if pdist < 650.0 {
                        natives::shake_gameplay_cam(self.host, (1.0 - pdist / 650.0) * 0.55);
                    }
                }
                self.servo_cooldown_t -= dt;
                if self.servo_cooldown_t <= 0.0 {
                    self.servo_cooldown_t = 65.0;
                    emit_audio(self.host, "servos", hull_world, 180.0, 1200.0, cfg.audio_volume * 0.55);
                }

                if cfg.beam_enabled {
                    self.beam_cooldown_t -= dt;
                    let to_px = ped_pos[0] - self.world_pos[0];
                    let to_py = ped_pos[1] - self.world_pos[1];
                    let p_dist = (to_px * to_px + to_py * to_py).sqrt();
                    let rel_yaw = wrap_angle((-to_px).atan2(to_py) - self.world_yaw).abs();
                    if self.beam_cooldown_t <= 0.0 && p_dist < 620.0 && (!cfg.target_player || rel_yaw <= 0.45 || self.beam_cooldown_t <= -10.0) {
                        self.begin_beam_charge(ped_pos, &pose, &cfg);
                    }
                }
            }
            Phase::BeamCharge => {
                const CHARGE_S: f32 = 2.8;
                eyes_visible = true;
                beam_progress = (self.phase_t / CHARGE_S).clamp(0.0, 1.0);
                eye_glow = (0.25 + 0.75 * smoothstep(beam_progress)).clamp(0.0, 1.0);
                beam_prelock = ((beam_progress - 0.62) / 0.38).clamp(0.0, 1.0);

                self.walk_blend = lerp(self.walk_blend, 0.0, (dt * 1.4).min(1.0));
                let (walk_pose, _) = anim::sample_walk(self.walk_t);
                let idle_pose = anim::sample_idle(self.idle_t);
                pose = anim::blend_pose(&idle_pose, &walk_pose, self.walk_blend);

                self.world_pos[2] = lerp(self.world_pos[2], target_ground_z - 1.4, (dt * 2.0).min(1.0));
                self.world_pitch_roll = [lerp(self.world_pitch_roll[0], -0.025, dt * 1.5), 0.0];

                let (pl, pr) = SovereignRig::projector_world_positions(self.world_pos, self.world_yaw, self.world_pitch_roll, &pose);
                let pulse = 0.85 + 0.15 * (self.phase_t * 24.0).sin();
                let inten = (420.0 + 1850.0 * beam_progress) * pulse;
                natives::draw_light(self.host, pl, 255, 28, 36, 220.0, inten);
                natives::draw_light(self.host, pr, 255, 28, 36, 220.0, inten);
                if beam_prelock > 0.01 {
                    natives::draw_light(
                        self.host,
                        [self.sweep_start[0], self.sweep_start[1], self.sweep_start[2] + 4.0],
                        255, 36, 28,
                        65.0 + 55.0 * beam_prelock,
                        (220.0 + 620.0 * beam_prelock) * pulse,
                    );
                }
                if dist3(self.world_pos, ped_pos) < 520.0 && beam_progress > 0.45 {
                    natives::shake_gameplay_cam(self.host, (beam_progress - 0.45) * 0.45);
                }

                if self.phase_t >= CHARGE_S {
                    self.phase = Phase::BeamSweep;
                    self.phase_t = 0.0;
                    self.explosion_tick_t = 0.0;
                    self.explosion_seq = 0;
                    let mid = [(pl[0] + pr[0]) * 0.5, (pl[1] + pr[1]) * 0.5, (pl[2] + pr[2]) * 0.5];
                    emit_audio(self.host, "beam_sweep", mid, 260.0, 2400.0, cfg.audio_volume);
                    natives::force_lightning_flash(self.host);
                    natives::add_explosion(self.host, self.sweep_start, 0, 3.6, 1.1);
                    natives::start_script_fire(self.host, self.sweep_start);
                }
            }
            Phase::BeamSweep => {
                const SWEEP_S: f32 = 4.8;
                eyes_visible = true;
                beam_active = true;
                eye_glow = 1.0;
                beam_progress = (self.phase_t / SWEEP_S).clamp(0.0, 1.0);
                self.walk_blend = lerp(self.walk_blend, 0.0, (dt * 2.5).min(1.0));
                let (walk_pose, _) = anim::sample_walk(self.walk_t);
                let idle_pose = anim::sample_idle(self.idle_t);
                pose = anim::blend_pose(&idle_pose, &walk_pose, self.walk_blend);
                self.world_pitch_roll = [lerp(self.world_pitch_roll[0], -0.025, dt * 1.5), 0.0];

                let aim = [
                    lerp(self.sweep_start[0], self.sweep_end[0], beam_progress),
                    lerp(self.sweep_start[1], self.sweep_end[1], beam_progress),
                    lerp(self.sweep_start[2], self.sweep_end[2], beam_progress),
                ];
                let (pl, pr) = SovereignRig::projector_world_positions(self.world_pos, self.world_yaw, self.world_pitch_roll, &pose);
                let mid = [(pl[0] + pr[0]) * 0.5, (pl[1] + pr[1]) * 0.5, (pl[2] + pr[2]) * 0.5];
                let rdx = aim[0] - mid[0];
                let rdy = aim[1] - mid[1];
                let rdz = aim[2] - mid[2];
                let far_pt = [mid[0] + rdx * 1.18, mid[1] + rdy * 1.18, mid[2] + rdz * 1.18];
                let hit = natives::probe_los(self.host, mid, far_pt, self.rig.hull_handle()).unwrap_or(aim);
                self.last_beam_hit = hit;

                // Crimson-rose Destroyer world illumination down both beams + fiery crater
                let flicker = 0.88 + 0.12 * (self.clock_t * 47.0).sin();
                natives::draw_light(self.host, pl, 255, 34, 48, 250.0, 2300.0 * flicker);
                natives::draw_light(self.host, pr, 255, 34, 48, 250.0, 2300.0 * flicker);
                for k in 1..10usize {
                    let frac = (k as f32) / 10.0;
                    let src = if (k & 1) == 0 { pl } else { pr };
                    let lp = [lerp(src[0], hit[0], frac), lerp(src[1], hit[1], frac), lerp(src[2], hit[2], frac)];
                    natives::draw_light(self.host, lp, 255, 28, 36, 135.0, 960.0 * flicker);
                }
                natives::draw_light(self.host, [hit[0], hit[1], hit[2] + 5.0], 255, 70, 28, 195.0, 2600.0 * flicker);

                self.explosion_tick_t -= dt;
                if self.explosion_tick_t <= 0.0 {
                    self.explosion_tick_t = 0.085;
                    self.explosion_seq = self.explosion_seq.wrapping_add(1);
                    let exp_type = match self.explosion_seq % 3 {
                        0 => 0,
                        1 => 2,
                        _ => 3,
                    };
                    let scale = if (self.explosion_seq % 3) == 0 { 2.8 } else { 1.9 };
                    natives::add_explosion(self.host, hit, exp_type, scale, 0.55);
                    natives::start_script_fire(self.host, hit);
                    let s1 = if (self.explosion_seq & 1) == 0 { 3.8 } else { -3.8 };
                    let s2 = if (self.explosion_seq & 2) == 0 { 3.2 } else { -3.2 };
                    natives::start_script_fire(self.host, [hit[0] + s1, hit[1] + s2, hit[2]]);
                    natives::start_script_fire(self.host, [hit[0] - s2, hit[1] + s1, hit[2]]);
                    let d_hit = dist3(hit, ped_pos);
                    if d_hit < 360.0 {
                        natives::shake_gameplay_cam(self.host, (1.0 - d_hit / 360.0) * 1.0);
                    }
                }

                if self.phase_t >= SWEEP_S {
                    self.beam_afterburn = 1.0;
                    self.phase = if self.want_static { Phase::StaticPreview } else { Phase::Patrol };
                    self.phase_t = 0.0;
                    self.beam_cooldown_t = cfg.beam_interval_s;
                }
            }
        }

        // 1. Probe exact terrain Z directly under all 5 animated foot bottoms
        let tips_local = anim::foot_tips_local(&pose);
        self.ground_probe_t += dt;
        if self.ground_probe_t >= 0.16 {
            self.ground_probe_t = 0.0;
            let mut sum_gz = 0.0f32;
            let mut valid_cnt = 0.0f32;
            for k in 0..5usize {
                let fw = SovereignRig::reaper_local_to_world(
                    self.world_pos,
                    self.world_yaw,
                    self.world_pitch_roll,
                    tips_local[k],
                );
                let gz = natives::get_ground_z(self.host, fw[0], fw[1], self.foot_ground_z[k]);
                if (gz - self.ground_z).abs() < 36.0 {
                    self.foot_ground_z[k] = lerp(self.foot_ground_z[k], gz, 0.55);
                }
                sum_gz += self.foot_ground_z[k];
                valid_cnt += 1.0;
            }
            if valid_cnt > 0.0 {
                self.ground_z = lerp(self.ground_z, sum_gz / valid_cnt, 0.35);
            }
        }

        // 2. Foot-anchored 3D IK
        let ik_strength = match self.phase {
            Phase::StaticPreview | Phase::LandedBrace | Phase::Patrol | Phase::BeamCharge | Phase::BeamSweep => 1.0,
            Phase::OrbitDescend => {
                let rem = (self.world_pos[2] - target_ground_z).max(0.0);
                (1.0 - rem / 30.0).clamp(0.0, 1.0)
            }
            _ => 0.0,
        };
        if ik_strength > 0.01 {
            let mut foot_dz = [0.0f32; 5];
            let mut foot_pin_dxy = [[0.0f32; 2]; 5];
            let allow_pin = matches!(self.phase, Phase::Patrol | Phase::BeamCharge | Phase::BeamSweep);
            let cos_y = self.world_yaw.cos();
            let sin_y = self.world_yaw.sin();

            for k in 0..5usize {
                foot_dz[k] = self.foot_ground_z[k] + cfg.hover_clearance_m - self.world_pos[2];

                let fw = SovereignRig::reaper_local_to_world(
                    self.world_pos,
                    self.world_yaw,
                    self.world_pitch_roll,
                    tips_local[k],
                );
                let is_planted = allow_pin && tips_local[k][2] < 1.35;
                if is_planted {
                    if !self.foot_pin_active[k] {
                        self.foot_pin_xy[k] = [fw[0], fw[1]];
                        self.foot_pin_active[k] = true;
                    }
                    self.foot_pin_weight[k] = lerp(self.foot_pin_weight[k], 1.0, (dt * 10.0).min(1.0));
                } else {
                    self.foot_pin_active[k] = false;
                    self.foot_pin_weight[k] = lerp(self.foot_pin_weight[k], 0.0, (dt * 5.0).min(1.0));
                }

                if self.foot_pin_weight[k] > 0.01 {
                    let wdx = self.foot_pin_xy[k][0] - fw[0];
                    let wdy = self.foot_pin_xy[k][1] - fw[1];
                    let d2 = wdx * wdx + wdy * wdy;
                    if d2 > 14.0 * 14.0 {
                        let d = d2.sqrt();
                        self.foot_pin_xy[k][0] = fw[0] + wdx * (14.0 / d);
                        self.foot_pin_xy[k][1] = fw[1] + wdy * (14.0 / d);
                    }
                    let fdx = self.foot_pin_xy[k][0] - fw[0];
                    let fdy = self.foot_pin_xy[k][1] - fw[1];
                    let ldx = fdx * cos_y + fdy * sin_y;
                    let ldy = -fdx * sin_y + fdy * cos_y;
                    foot_pin_dxy[k] = [ldx * self.foot_pin_weight[k], ldy * self.foot_pin_weight[k]];
                }
            }
            anim::apply_foot_3d_ik(&mut pose, foot_dz, foot_pin_dxy, ik_strength);
        } else {
            self.foot_pin_active = [false; 5];
            self.foot_pin_weight = [0.0; 5];
        }

        // 3. Apply 16 body parts + twin projectors + sleek white-hot 3D laser cores
        self.rig.apply_anim_pose(
            self.host,
            self.world_pos,
            self.world_yaw,
            self.world_pitch_roll,
            &pose,
            self.clock_t,
            eyes_visible,
        );
        let (pl, pr) = SovereignRig::projector_world_positions(self.world_pos, self.world_yaw, self.world_pitch_roll, &pose);
        if self.beam_afterburn > 0.05 && !beam_active {
            natives::draw_light(self.host, pl, 255, 32, 42, 180.0, 900.0 * self.beam_afterburn);
            natives::draw_light(self.host, pr, 255, 32, 42, 180.0, 900.0 * self.beam_afterburn);
        }
        self.rig.apply_dual_beams(self.host, beam_active, pl, pr, self.last_beam_hit, self.clock_t);

        let fx = self.build_visual_fx(pl, pr, self.last_beam_hit, eye_glow, beam_active, beam_prelock);

        if self.blip != 0 {
            natives::move_blip(self.host, self.blip, self.world_pos);
        }

        self.snapshot = HudSnapshot {
            phase: self.phase,
            ready_parts: self.rig.ready_count(),
            dist_m: dist3(self.world_pos, ped_pos),
            altitude_m: (self.world_pos[2] - self.ground_z).max(0.0),
            beam_progress,
            fx,
        };
    }
}

fn dist3(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

pub unsafe extern "C" fn on_tick(_user: *mut std::ffi::c_void, dt_seconds: f64) {
    let Ok(mut guard) = slot().try_lock() else { return };
    if let Some(ctrl) = guard.as_mut() {
        ctrl.tick(dt_seconds);
    }
}

pub unsafe extern "C" fn on_key(
    _user: *mut std::ffi::c_void,
    vk_code: u32,
    down: i32,
    modifiers: u32,
) {
    if down == 0 { return; }
    let blocked = vise_abi::VISE_KEY_MOD_SHIFT
        | vise_abi::VISE_KEY_MOD_CTRL
        | vise_abi::VISE_KEY_MOD_ALT
        | vise_abi::VISE_KEY_MOD_REPEAT;
    if (modifiers & blocked) != 0 { return; }
    let cfg = config::current();
    if cfg.hotkey_vk > 0 && vk_code == cfg.hotkey_vk as u32 {
        let snap = snapshot();
        if snap.phase == Phase::Inactive {
            push_command(Command::SpawnPatrol);
        } else {
            push_command(Command::Despawn);
        }
    }
}

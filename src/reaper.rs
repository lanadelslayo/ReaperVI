//! Mass Effect 3 Vancouver-style Reaper patrolling hazard, one state machine per Reaper class
//! (`model::CLASSES`: Sovereign, Harbinger). Both can be out at once.
//! - BioWare's real `SOV_Idle` & `SOV_Walk` animations + "Take Earth Back" `LandingDescend`.
//! - Foot-anchored 3D 2-bone IK step-turning (ZERO turntable axis spin!).
//! - Projectors that charge and fire independently while the Reaper keeps walking. Each has its own
//!   cone, its own randomised timing, and picks its own target: the player, else the closest
//!   vehicle, else the closest ped, else open ground. Destroyer-style white-pink core + Gaussian
//!   crimson aura + LOS-tested occlusion.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::anim::{self, BIOWARE_BASE_WALK_SPEED_320, Pose14};
use crate::config::{self, Config};
use crate::log;
use crate::natives::{self, Entity};
use crate::model::{CLASS_COUNT, CLASSES, MAX_EYES, MAX_GUNS, ReaperClass};
use crate::rig::{Aim, ReaperRig};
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
}

impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Phase::Inactive => "Inactive",
            Phase::Spawning => "Assembling",
            Phase::StaticPreview => "Static Preview",
            Phase::OrbitDescend => "Orbital Descent",
            Phase::LandedBrace => "Landfall",
            Phase::Patrol => "Colossal Patrol",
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
    /// 1 / camera distance at the drawn start and end points. 1/depth is linear along a projected
    /// line in screen space, so the UI interpolates it to taper the beam with perspective.
    pub start_inv_d: f32,
    pub end_inv_d: f32,
    /// Further visible stretches of the same beam (it can pass behind a leg and come out again).
    /// The fields above hold the longest stretch.
    pub extra: [BeamSeg2D; 3],
    pub extra_count: usize,
    /// Per-projector state (each projector charges and fires on its own).
    pub glow: f32,      // 0..1 (charge, fire, afterburn)
    pub firing: bool,
    pub prelock: f32,   // 0..1 faint targeting lock during late charge
    pub hit_visible: bool,
    pub hit_sx: f32,
    pub hit_sy: f32,
    pub hit_dist_m: f32,
}

/// One visible stretch of a beam on screen: normalized endpoints and 1/distance at each end.
#[derive(Clone, Copy, Default)]
pub struct BeamSeg2D {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub inv_a: f32,
    pub inv_b: f32,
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
            start_inv_d: 0.0,
            end_inv_d: 0.0,
            extra: [BeamSeg2D::default(); 3],
            extra_count: 0,
            glow: 0.0,
            firing: false,
            prelock: 0.0,
            hit_visible: false,
            hit_sx: 0.0,
            hit_sy: 0.0,
            hit_dist_m: 150.0,
        }
    }
}

/// One of Harbinger's eyes on screen, for its halo and lens flare.
#[derive(Clone, Copy, Default)]
pub struct EyeGlow2D {
    pub sx: f32,
    pub sy: f32,
    pub dist_m: f32,
    /// 0 when hidden or facing away.
    pub glow: f32,
}

#[derive(Clone, Copy)]
pub struct VisualFxData {
    pub clock_t: f32,
    /// The Reaper's size relative to 320 m.
    pub scale: f32,
    pub beams: [BeamStream2D; MAX_GUNS],
    pub eyes: [EyeGlow2D; MAX_EYES],
    pub arcs: [LightningArc2D; MAX_LIGHTNING_ARCS],
    /// The beam is drawn as 3D rods: the overlay draws glow only (no 2D core), or nothing.
    pub rods_3d: bool,
    pub glow_2d: bool,
}

impl Default for VisualFxData {
    fn default() -> Self {
        Self {
            clock_t: 0.0,
            scale: 1.0,
            beams: [BeamStream2D::default(); MAX_GUNS],
            eyes: [EyeGlow2D::default(); MAX_EYES],
            arcs: [LightningArc2D::default(); MAX_LIGHTNING_ARCS],
            rods_3d: false,
            glow_2d: true,
        }
    }
}

#[derive(Clone, Copy)]
pub struct HudSnapshot {
    pub label: &'static str,
    pub phase: Phase,
    pub ready_parts: usize,
    pub total_parts: usize,
    pub dist_m: f32,
    pub altitude_m: f32,
    pub beam_progress: f32,
    /// Busiest projector's status for the HUD banner ("" when both are idle).
    pub beam_label: &'static str,
    /// What Sovereign is hunting ("" when it is ringing the player with no target).
    pub hunt_label: &'static str,
    pub fx: VisualFxData,
}

impl Default for HudSnapshot {
    fn default() -> Self {
        Self {
            label: "",
            phase: Phase::Inactive,
            ready_parts: 0,
            total_parts: 0,
            dist_m: 0.0,
            altitude_m: 0.0,
            beam_progress: 0.0,
            beam_label: "",
            hunt_label: "",
            fx: VisualFxData::default(),
        }
    }
}

struct Controller {
    host: HostPtr,
    class: &'static ReaperClass,
    /// Size relative to 320 m: every distance below was tuned at that height.
    s: f32,
    /// The other Reaper's position and scale while it's out (refreshed every tick).
    other: Option<([f32; 3], f32)>,
    rig: ReaperRig,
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

    /// Counts down to the next horn while hunting.
    horn_cooldown_t: f32,
    /// `clock_t` of the last horn.
    last_horn_t: f32,
    /// The landing horn has sounded for this descent.
    landing_horn_done: bool,
    /// Each projector's turn about its pivot, Reaper-local (identity = rest).
    proj_aim: Aim,
    servo_cooldown_t: f32,
    /// One per projector of the class. Each has its own cone, target and timing.
    guns: Vec<Projector>,
    gun_seed: u32,
    force_fire: bool,
    /// Primary target Sovereign walks to engage (player, vehicle or ped) instead of ringing the player.
    hunt_active: bool,
    hunt_kind: TargetKind,
    hunt_target: Entity,
    hunt_pos: [f32; 3],
    hunt_t: f32,
    hunt_commit_s: f32,
    hunt_retry_t: f32,
    nearby_logged: bool,
    /// Sovereign's leg segments in world space this frame, `(a, b, radius_m)`, for beam/leg tests.
    leg_caps: Vec<([f32; 3], [f32; 3], f32)>,
    legs_valid: bool,
    /// Shots refused or cut short because a leg was in the way (logged every 10th).
    leg_blocks: u32,
    leg_skip_logged: bool,

    blip: i32,
    snapshot: HudSnapshot,
}

/// One controller per entry of `CLASSES`, in the same order (empty until `init`).
static CTRL: OnceLock<Mutex<Vec<Controller>>> = OnceLock::new();
/// The storm is on because of us. Shared: it stays until the last Reaper leaves.
static STORM_ON: AtomicBool = AtomicBool::new(false);

fn slot() -> &'static Mutex<Vec<Controller>> {
    CTRL.get_or_init(|| Mutex::new(Vec::new()))
}

pub fn init(host: HostPtr) {
    *slot().lock().unwrap_or_else(|e| e.into_inner()) = CLASSES.iter().map(|c| new_controller(host, c)).collect();
}

fn new_controller(host: HostPtr, class: &'static ReaperClass) -> Controller {
    let s = class.scale();
    Controller {
        host,
        class,
        s,
        other: None,
        // The longest shot (380 m x scale, probed 18% past its target, plus the drop) with a rod to spare
        rig: ReaperRig::new(class.model, 560.0 * s),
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
        horn_cooldown_t: 18.0,
        last_horn_t: -100.0,
        landing_horn_done: false,
        proj_aim: [[0.0, 0.0, 0.0, 1.0]; MAX_GUNS],
        servo_cooldown_t: 2.0,
        guns: Projector::all_of(class),
        gun_seed: 0x5EED_1234,
        force_fire: false,
        hunt_active: false,
        hunt_kind: TargetKind::Ground,
        hunt_target: [0, 0],
        hunt_pos: [0.0; 3],
        hunt_t: 0.0,
        hunt_commit_s: 25.0,
        hunt_retry_t: 0.0,
        nearby_logged: false,
        leg_caps: vec![([0.0; 3], [0.0; 3], 0.0); class.model.leg_capsules.len()],
        legs_valid: false,
        leg_blocks: 0,
        leg_skip_logged: false,
        blip: 0,
        snapshot: HudSnapshot::default(),
    }
}

/// Queues a command for one Reaper (an index into `CLASSES`).
pub fn push_command(class: usize, cmd: Command) {
    if let Ok(mut g) = slot().lock() {
        if let Some(c) = g.get_mut(class) {
            c.pending_cmds.push(cmd);
        }
    }
}

/// Every Reaper's latest state, in `CLASSES` order.
pub fn snapshots() -> [HudSnapshot; CLASS_COUNT] {
    let mut out = [HudSnapshot::default(); CLASS_COUNT];
    if let Ok(g) = slot().try_lock() {
        for (o, c) in out.iter_mut().zip(g.iter()) {
            *o = c.snapshot;
        }
    }
    out
}

pub fn shutdown() {
    if let Ok(mut g) = slot().lock() {
        for i in 0..g.len() {
            g[i].other = other_of(&g, i);
            g[i].despawn_now();
        }
        g.clear();
    }
}

/// Position and scale of the first other Reaper that is out.
fn other_of(all: &[Controller], me: usize) -> Option<([f32; 3], f32)> {
    all.iter()
        .enumerate()
        .find(|(i, c)| *i != me && c.phase != Phase::Inactive)
        .map(|(_, c)| (c.world_pos, c.s))
}

fn emit_audio(host: HostPtr, clip: &str, pos: [f32; 3], near: f32, far: f32, vol: f32) {
    let payload = format!(
        r#"{{"cmd":"play","clip":"{clip}","x":{:.2},"y":{:.2},"z":{:.2},"near":{:.1},"far":{:.1},"vol":{:.2}}}"#,
        pos[0], pos[1], pos[2], near, far, vol
    );
    host.emit_event("reaper_vi:audio", &payload);
}

/// The horn is heard at full volume within `HORN_NEAR_320` and fades out by `HORN_FAR_320`; both
/// scale with the Reaper, so it's heard across the map. `HORN_GAIN` multiplies the
/// ini's `audio_volume` (the audio script caps the result at 4). The horn clips peak at 0 dBFS,
/// so no boost.
const HORN_NEAR_320: f32 = 450.0;
const HORN_FAR_320: f32 = 4000.0;
const HORN_GAIN: f32 = 1.0;
/// Harbinger's growls are recorded about 12 dB quieter than the horns.
const VOX_GAIN: f32 = 2.0;

fn call_gain(clip: &str) -> f32 {
    if clip == "har_vox" { VOX_GAIN } else { HORN_GAIN }
}

/// Seconds after a horn before a hunt may sound another (the clip is 8.7 s).
const HORN_MIN_GAP_S: f32 = 12.0;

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

// --- Independent twin projectors -------------------------------------------------------------
const CHARGE_S: f32 = 2.8;
const FIRE_S: f32 = 4.8;
/// Half-width of each projector's cone (its centre is the class's `cone_bias`).
const CONE_HALF_RAD: f32 = 0.24; // +-14 deg
const RANGE_MAX_320: f32 = 380.0;
/// Lateral distance the beam sweeps across its target (each side of it).
const SWEEP_HALF_320: f32 = 22.0;
/// Two Reapers keep at least this far apart, x the sum of their scales.
const CLEARANCE_320: f32 = 170.0;
/// Seconds between one projector's impact explosions.
const EXPLOSION_STEP_S: f32 = 0.11;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum GunState {
    Ready,
    Charging,
    Firing,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TargetKind {
    Ground,
    Player,
    Vehicle,
    Ped,
}

#[derive(Clone, Copy)]
struct Projector {
    name: &'static str,
    /// Its cone's centre off the heading (rad, + = left).
    cone_bias: f32,
    state: GunState,
    t: f32,
    cooldown_t: f32,
    kind: TargetKind,
    target: Entity,
    /// Last known target position (or fixed ground point).
    aim_center: [f32; 3],
    /// Horizontal unit vector across the line of fire; the beam sweeps along it through the target.
    sweep_axis: [f32; 2],
    /// Half-length of this shot's sweep (m). Shortened when a full sweep would cross a leg.
    sweep_half: f32,
    /// Seconds the line of fire has been blocked by a leg during this burst.
    blocked_t: f32,
    /// Last hit point with a clear line from the projector; the beam holds here while blocked.
    last_clear_hit: [f32; 3],
    hit: [f32; 3],
    afterburn: f32,
    explosion_tick_t: f32,
    explosion_seq: u32,
}

impl Projector {
    fn all_of(class: &ReaperClass) -> Vec<Self> {
        class.gun_names.iter().zip(class.cone_bias).map(|(n, b)| Self::new(n, *b, class.scale())).collect()
    }

    fn new(name: &'static str, cone_bias: f32, s: f32) -> Self {
        Self {
            name,
            cone_bias,
            state: GunState::Ready,
            t: 0.0,
            cooldown_t: 16.0,
            kind: TargetKind::Ground,
            target: [0, 0],
            aim_center: [0.0; 3],
            sweep_axis: [1.0, 0.0],
            sweep_half: SWEEP_HALF_320 * s,
            blocked_t: 0.0,
            last_clear_hit: [0.0; 3],
            hit: [0.0; 3],
            afterburn: 0.0,
            explosion_tick_t: 0.0,
            explosion_seq: 0,
        }
    }

    /// 0..1 glow of this projector's orb.
    fn glow(&self) -> f32 {
        match self.state {
            GunState::Ready => self.afterburn,
            GunState::Charging => (0.25 + 0.75 * smoothstep(self.t / CHARGE_S)).clamp(0.0, 1.0),
            GunState::Firing => 1.0,
        }
    }

    fn prelock(&self) -> f32 {
        if self.state == GunState::Charging {
            ((self.t / CHARGE_S - 0.62) / 0.38).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

impl Controller {
    fn despawn_now(&mut self) {
        self.rig.despawn(self.host);
        if self.blip != 0 {
            natives::remove_blip(self.host, self.blip);
            self.blip = 0;
        }
        // The storm and the sounds are shared: leave them while the other Reaper is out
        if self.other.is_none() {
            if STORM_ON.swap(false, Ordering::Relaxed) {
                natives::set_storm_weather(self.host, false);
            }
            stop_all_audio(self.host);
        }
        self.phase = Phase::Inactive;
        self.guns = Projector::all_of(self.class);
        self.force_fire = false;
        self.hunt_active = false;
        self.hunt_target = [0, 0];
        self.touchdown_flash_t = 0.0;
        self.foot_pin_active = [false; 5];
        self.foot_pin_weight = [0.0; 5];
        self.snapshot = HudSnapshot::default();
        log::info(&format!("reaper: {} despawned cleanly", self.class.tag));
    }

    fn start_spawn(&mut self, ped_pos: [f32; 3], ped_hdg: f32, cfg: &Config, static_mode: bool) {
        self.despawn_now();
        // Straight ahead of the player, unless the other Reaper is standing there
        let spot = |off: f32| {
            let h = ped_hdg + off;
            [ped_pos[0] - h.sin() * 300.0 * self.s, ped_pos[1] + h.cos() * 300.0 * self.s, ped_pos[2]]
        };
        let mut at = spot(0.0);
        if let Some((op, os)) = self.other {
            let clear = CLEARANCE_320 * (self.s + os);
            for off in [0.7f32, -0.7, 1.4, -1.4, 2.4] {
                if Self::horiz_dist(at, op) >= clear {
                    break;
                }
                at = spot(off);
            }
        }
        let (gx, gy) = (at[0], at[1]);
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
            gz + 520.0 * self.s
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
        self.phase = Phase::Spawning;
        self.phase_t = 0.0;
        // Staggered first shots; afterwards each projector keeps its own randomised interval
        self.guns = Projector::all_of(self.class);
        for (i, g) in self.guns.iter_mut().enumerate() {
            g.cooldown_t = 14.0 + 7.0 * i as f32;
        }
        self.force_fire = false;
        self.hunt_active = false;
        self.hunt_target = [0, 0];
        self.hunt_retry_t = 0.0;
        self.horn_cooldown_t = 16.0;
        self.landing_horn_done = false;
        self.servo_cooldown_t = 2.0;

        if cfg.storm_weather && !static_mode {
            natives::set_storm_weather(self.host, true);
            natives::force_lightning_flash(self.host);
            STORM_ON.store(true, Ordering::Relaxed);
        }
        if cfg.show_blip {
            self.blip = natives::create_reaper_blip(self.host, self.world_pos);
        }
        vise_abi::show_toast(
            "ReaperVI",
            &if static_mode {
                format!("Spawning {} preview", self.class.label)
            } else {
                format!("REAPER SIGNAL DETECTED: {}", self.class.label)
            },
        );
        log::info(&format!(
            "reaper: starting {:.0} m {} spawn (static={static_mode}) at ({:.1}, {:.1}, {:.1}) ground_z={:.1}",
            self.class.model.height_m, self.class.tag, self.world_pos[0], self.world_pos[1], self.world_pos[2], gz
        ));
    }

    fn next_rand(&mut self) -> f32 {
        self.gun_seed = self.gun_seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        hash_unit(self.gun_seed)
    }

    /// World yaw of projector `idx`'s cone centre.
    fn cone_yaw(&self, idx: usize) -> f32 {
        wrap_angle(self.world_yaw + self.guns[idx].cone_bias)
    }

    /// Returns `(rel_yaw, horizontal_dist)` if `p` lies inside projector `idx`'s cone and range.
    fn in_cone(&self, origin: [f32; 3], idx: usize, p: [f32; 3]) -> Option<(f32, f32)> {
        let dx = p[0] - origin[0];
        let dy = p[1] - origin[1];
        let dist = (dx * dx + dy * dy).sqrt();
        if !(self.class.range_min_320 * self.s..=RANGE_MAX_320 * self.s).contains(&dist) {
            return None;
        }
        let rel = wrap_angle((-dx).atan2(dy) - self.cone_yaw(idx));
        if rel.abs() <= CONE_HALF_RAD { Some((rel, dist)) } else { None }
    }

    /// Updates the world-space leg capsules from this frame's final (post-IK) pose. The capsules
    /// are fitted to the leg meshes by the asset builder (`parts_gen::LEG_CAPSULES`, 4 per leg
    /// part following its arch), in each part's bone frame.
    fn update_leg_caps(&mut self, pose: &Pose14) {
        for (k, c) in self.class.model.leg_capsules.iter().enumerate() {
            let bone = pose[c.pose_idx];
            let to_local = |p: [f32; 3]| {
                let r = anim::quat_rot(bone.quat, p);
                [bone.pos[0] + r[0], bone.pos[1] + r[1], bone.pos[2] + r[2]]
            };
            self.leg_caps[k] = (
                ReaperRig::reaper_local_to_world(self.world_pos, self.world_yaw, self.world_pitch_roll, to_local(c.a)),
                ReaperRig::reaper_local_to_world(self.world_pos, self.world_yaw, self.world_pitch_roll, to_local(c.b)),
                c.r,
            );
        }
        self.legs_valid = true;
    }

    /// True if a beam from `origin` to `target` would pass through one of Sovereign's legs.
    /// A leg whose capsule already contains the projector is skipped (logged once), so a wrong
    /// radius can't stop the projectors from ever firing.
    fn beam_blocked(&mut self, origin: [f32; 3], target: [f32; 3]) -> bool {
        if !self.legs_valid {
            return false;
        }
        let d = dist3(origin, target).max(1.0);
        let start = [
            origin[0] + (target[0] - origin[0]) * 4.0 * self.s / d,
            origin[1] + (target[1] - origin[1]) * 4.0 * self.s / d,
            origin[2] + (target[2] - origin[2]) * 4.0 * self.s / d,
        ];
        for k in 0..self.leg_caps.len() {
            // The fitted capsules wrap the whole leg (92nd-percentile radius, armour included), which
            // is right for hiding the beam on screen. For "would the shot pass through the leg" use
            // the leg's core (70% radius, no margin): grazing the armour envelope isn't a hit, and the
            // full radius blocked up to 29/42 sample directions mid-stride (offline check).
            let (a, b, r_full) = self.leg_caps[k];
            let r = r_full * 0.7;
            if seg_seg_dist(origin, origin, a, b) < r + 0.5 {
                if !self.leg_skip_logged {
                    self.leg_skip_logged = true;
                    log::info(&format!("reaper: projector sits inside leg capsule {k} (r={r:.1}m); that leg is skipped in beam tests"));
                }
                continue;
            }
            if seg_seg_dist(start, target, a, b) < r {
                return true;
            }
        }
        false
    }

    /// True if a leg hides `pt` from the camera at `cam`. The sight line stops up to 5 m × S short of
    /// `pt` so points on or beside a leg (the projectors) aren't hidden by that same leg.
    fn sight_blocked_by_legs(&self, cam: [f32; 3], pt: [f32; 3]) -> bool {
        if !self.legs_valid {
            return false;
        }
        let d = dist3(cam, pt);
        if d < 12.0 * self.s {
            return false;
        }
        let back = (5.0 * self.s).min(d * 0.5) / d;
        let end = [lerp(pt[0], cam[0], back), lerp(pt[1], cam[1], back), lerp(pt[2], cam[2], back)];
        self.leg_caps.iter().any(|&(a, b, r)| {
            seg_seg_dist(cam, cam, a, b) > r && seg_seg_dist(cam, end, a, b) < r
        })
    }

    /// Sweep half-length that keeps a shot at `pos` clear of the legs: the full sweep, a short one,
    /// none, or `None` if even the centre line is blocked.
    fn sweep_clearance(&mut self, origin: [f32; 3], pos: [f32; 3]) -> Option<f32> {
        if self.beam_blocked(origin, pos) {
            return None;
        }
        let dx = pos[0] - origin[0];
        let dy = pos[1] - origin[1];
        let dl = (dx * dx + dy * dy).sqrt().max(1.0);
        let axis = [-dy / dl, dx / dl];
        let full = SWEEP_HALF_320 * self.s;
        for half in [full, full * 0.35] {
            let a = [pos[0] + axis[0] * half, pos[1] + axis[1] * half, pos[2]];
            let b = [pos[0] - axis[0] * half, pos[1] - axis[1] * half, pos[2]];
            if !self.beam_blocked(origin, a) && !self.beam_blocked(origin, b) {
                return Some(half);
            }
        }
        Some(0.0)
    }

    /// Picks projector `idx`'s target: player in its cone, else closest vehicle, else closest ped,
    /// else a random ground point in its cone. Never the entity another projector is already on,
    /// and never one Sovereign would have to fire through its own legs to hit. `None` if every
    /// choice is blocked by a leg. Returns the target and its clear sweep half-length.
    fn pick_target(&mut self, idx: usize, origin: [f32; 3], ped: Entity, ped_pos: [f32; 3], cfg: &Config) -> Option<(TargetKind, Entity, [f32; 3], f32)> {
        let taken: Vec<Entity> = self
            .guns
            .iter()
            .enumerate()
            .filter(|(i, g)| *i != idx && g.state != GunState::Ready && g.target != [0, 0])
            .map(|(_, g)| g.target)
            .collect();

        // Sovereign's current hunt target comes first, then the player
        if self.hunt_active && !taken.contains(&self.hunt_target) && self.in_cone(origin, idx, self.hunt_pos).is_some() {
            if let Some(half) = self.sweep_clearance(origin, self.hunt_pos) {
                return Some((self.hunt_kind, self.hunt_target, self.hunt_pos, half));
            }
        }
        if cfg.target_player && !taken.contains(&ped) && self.in_cone(origin, idx, ped_pos).is_some() {
            if let Some(half) = self.sweep_clearance(origin, ped_pos) {
                return Some((TargetKind::Player, ped, ped_pos, half));
            }
        }

        // Vehicles, then peds, from the game's lists around the player; the one nearest the cone centre
        let cands = self.scan_candidates(ped, ped_pos);
        for want in [TargetKind::Vehicle, TargetKind::Ped] {
            let mut best: Option<(f32, Entity, [f32; 3], f32)> = None;
            for &(kind, e, pos) in &cands {
                if kind != want || taken.contains(&e) {
                    continue;
                }
                if let Some((rel, _)) = self.in_cone(origin, idx, pos) {
                    if best.map_or(true, |b| rel.abs() < b.0) {
                        if let Some(half) = self.sweep_clearance(origin, pos) {
                            best = Some((rel.abs(), e, pos, half));
                        }
                    }
                }
            }
            if let Some((_, e, pos, half)) = best {
                return Some((want, e, pos, half));
            }
        }

        // A random ground point in the cone; a few tries to find one the legs don't cover
        let cy = self.cone_yaw(idx);
        for _ in 0..6 {
            let rel = (self.next_rand() * 2.0 - 1.0) * CONE_HALF_RAD * 0.8;
            let dist = (170.0 + self.next_rand() * 160.0) * self.s;
            let yaw = wrap_angle(cy + rel);
            let gx = origin[0] - yaw.sin() * dist;
            let gy = origin[1] + yaw.cos() * dist;
            let gz = natives::get_ground_z(self.host, gx, gy, self.ground_z);
            if let Some(half) = self.sweep_clearance(origin, [gx, gy, gz]) {
                return Some((TargetKind::Ground, [0, 0], [gx, gy, gz], half));
            }
        }
        None
    }

    /// Turns each projector arm so its barrel points from the muzzle at what its gun is aiming at
    /// (the charge point, then the moving hit point), up to `PROJ_MAX_AIM_RAD` from rest; back to
    /// rest when it's idle. Uses last frame's gun state, so the arm trails the beam by a frame.
    /// The muzzle sits off the pivot, so the turn is refined over 3 passes from the muzzle.
    fn update_proj_aim(&mut self, dt: f32, pose: &Pose14) {
        let world_q = anim::quat_from_zxy(self.world_pitch_roll[0], self.world_pitch_roll[1], self.world_yaw);
        let inv_q = [-world_q[0], -world_q[1], -world_q[2], world_q[3]];
        for (side, mount) in self.class.model.guns.iter().enumerate() {
            if mount.part.is_none() {
                continue; // a fixed muzzle
            }
            let g = &self.guns[side];
            let target = match g.state {
                GunState::Firing => Some(g.hit),
                GunState::Charging => Some(g.aim_center),
                _ => None,
            };
            let (want, rate) = match target {
                Some(t) => {
                    let rel = [t[0] - self.world_pos[0], t[1] - self.world_pos[1], t[2] - self.world_pos[2]];
                    let loc = anim::quat_rot(inv_q, rel);
                    let (_, axis) = ReaperRig::barrel_pivot_axis_local(mount, pose);
                    let mut q = self.proj_aim[side];
                    for _ in 0..3 {
                        let m = ReaperRig::muzzle_local(mount, pose, q);
                        q = anim::quat_from_two_vecs(axis, [loc[0] - m[0], loc[1] - m[1], loc[2] - m[2]]);
                    }
                    let ang = 2.0 * q[3].abs().clamp(0.0, 1.0).acos();
                    let q = if ang > crate::rig::PROJ_MAX_AIM_RAD {
                        anim::quat_slerp([0.0, 0.0, 0.0, 1.0], q, crate::rig::PROJ_MAX_AIM_RAD / ang)
                    } else {
                        q
                    };
                    (q, 0.9) // rad/s while tracking
                }
                None => ([0.0, 0.0, 0.0, 1.0], 0.35),
            };
            let cur = self.proj_aim[side];
            let dot = (cur[0] * want[0] + cur[1] * want[1] + cur[2] * want[2] + cur[3] * want[3]).abs().min(1.0);
            let gap = 2.0 * dot.acos();
            let step = rate * dt;
            self.proj_aim[side] = if gap <= step { want } else { anim::quat_slerp(cur, want, step / gap) };
        }
    }

    /// Counts a shot refused or cut short by a leg; logs the 1st and every 10th.
    fn note_leg_block(&mut self, what: &str) {
        self.leg_blocks += 1;
        if self.leg_blocks == 1 || self.leg_blocks % 10 == 0 {
            log::info(&format!("reaper: {what}: a leg is in the line of fire ({} so far)", self.leg_blocks));
        }
    }

    fn begin_charge(&mut self, idx: usize, origin: [f32; 3], ped: Entity, ped_pos: [f32; 3], cfg: &Config) {
        let Some((kind, target, pos, sweep_half)) = self.pick_target(idx, origin, ped, ped_pos, cfg) else {
            // Every target is behind a leg; look again shortly (Sovereign keeps turning while it hunts)
            self.guns[idx].cooldown_t = 0.75;
            let name = self.guns[idx].name;
            self.note_leg_block(&format!("{name} projector holds fire"));
            return;
        };
        let sweep_sign = if self.next_rand() < 0.5 { 1.0 } else { -1.0 };
        let g = &mut self.guns[idx];
        g.state = GunState::Charging;
        g.t = 0.0;
        g.kind = kind;
        g.target = target;
        g.aim_center = pos;
        g.sweep_half = sweep_half;
        let dx = pos[0] - origin[0];
        let dy = pos[1] - origin[1];
        let dl = (dx * dx + dy * dy).sqrt().max(1.0);
        g.sweep_axis = [-dy / dl * sweep_sign, dx / dl * sweep_sign];
        g.hit = [
            pos[0] - g.sweep_axis[0] * sweep_half,
            pos[1] - g.sweep_axis[1] * sweep_half,
            pos[2],
        ];
        let name = g.name;
        let (rel, dist) = self.in_cone(origin, idx, pos).unwrap_or((0.0, dl));
        emit_audio(self.host, "beam_charge", origin, 220.0, 2200.0, cfg.audio_volume);
        log::info(&format!(
            "reaper: {} {name} projector charging -> {kind:?} at ({:.0},{:.0}) rel={:.1}deg dist={:.0}m",
            self.class.tag, pos[0], pos[1], rel.to_degrees(), dist
        ));
    }

    /// Updates one projector's tracking point: follows a live target while it stays in the cone.
    fn track_target(&mut self, idx: usize, origin: [f32; 3]) {
        let g = self.guns[idx];
        if g.kind == TargetKind::Ground || !natives::does_entity_exist(self.host, g.target) {
            return;
        }
        if let Some(p) = natives::get_entity_coords(self.host, g.target) {
            if self.in_cone(origin, idx, p).is_some() {
                self.guns[idx].aim_center = p;
            }
        }
    }

    fn horiz_dist(a: [f32; 3], b: [f32; 3]) -> f32 {
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        (dx * dx + dy * dy).sqrt()
    }

    /// Vehicles and peds the game lists around the player (about 50-66 m, up to 32 each), with
    /// positions. Excludes the player and anything within 6 m of them (their own vehicle).
    fn scan_candidates(&mut self, ped: Entity, ped_pos: [f32; 3]) -> Vec<(TargetKind, Entity, [f32; 3])> {
        let mut list = Vec::new();
        let mut buf = [[0u64; 2]; natives::NEARBY_MAX];
        let (nv, hv) = natives::get_ped_nearby_vehicles(self.host, ped, &mut buf);
        for &v in buf.iter().take(nv) {
            if let Some(p) = natives::get_entity_coords(self.host, v) {
                if Self::horiz_dist(p, ped_pos) > 6.0 {
                    list.push((TargetKind::Vehicle, v, p));
                }
            }
        }
        let (np, hp) = natives::get_ped_nearby_peds(self.host, ped, &mut buf);
        for &e in buf.iter().take(np) {
            if e == ped {
                continue;
            }
            if let Some(p) = natives::get_entity_coords(self.host, e) {
                list.push((TargetKind::Ped, e, p));
            }
        }
        if !self.nearby_logged {
            self.nearby_logged = true;
            log::info(&format!(
                "reaper: nearby lists: {nv} vehicles (hdr {:#x} {:#x} {:#x}), {np} peds (hdr {:#x} {:#x} {:#x})",
                hv[0], hv[1], hv[2], hp[0], hp[1], hp[2]
            ));
        }
        list
    }

    /// Sounds a horn from high on the hull and shakes the camera when the player is near.
    /// `clip` "horn_land" is the landing horn; "horn" a random hunting horn and "har_vox" a random
    /// Harbinger call (the script picks).
    fn sound_horn(&mut self, clip: &str, ped_pos: [f32; 3], cfg: &Config, why: &str) {
        let hull = [self.world_pos[0], self.world_pos[1], self.world_pos[2] + 120.0 * self.s];
        emit_audio(self.host, clip, hull, HORN_NEAR_320 * self.s, HORN_FAR_320 * self.s, cfg.audio_volume * call_gain(clip));
        self.last_horn_t = self.clock_t;
        let pdist = dist3(hull, ped_pos);
        if pdist < 650.0 * self.s {
            natives::shake_gameplay_cam(self.host, (1.0 - pdist / (650.0 * self.s)) * 0.55);
        }
        log::info(&format!("reaper: {} {clip} ({why}), {:.0} m from the player", self.class.tag, pdist));
    }

    fn hunt_clip(&mut self) -> &'static str {
        let clips = self.class.hunt_clips;
        clips[((self.next_rand() * clips.len() as f32) as usize).min(clips.len() - 1)]
    }

    /// Chooses a new primary target: the player, the closest vehicle or the closest ped ahead of
    /// the Reaper, weighted at random so it alternates between them. Commits for 20..35 s.
    fn pick_hunt(&mut self, ped: Entity, ped_pos: [f32; 3], cfg: &Config) {
        let hunt_range_m = 900.0 * self.s;
        let prev = self.hunt_target;
        let mut cands: [(TargetKind, Entity, [f32; 3], f32); 3] = [(TargetKind::Ground, [0, 0], [0.0; 3], 0.0); 3];
        let mut n = 0usize;
        if cfg.target_player && Self::horiz_dist(self.world_pos, ped_pos) < hunt_range_m {
            cands[n] = (TargetKind::Player, ped, ped_pos, 0.45);
            n += 1;
        }
        // One random vehicle and one random ped from the game's lists around the player
        let found = self.scan_candidates(ped, ped_pos);
        for (kind, weight) in [(TargetKind::Vehicle, 0.35f32), (TargetKind::Ped, 0.20f32)] {
            let of_kind: Vec<&(TargetKind, Entity, [f32; 3])> = found
                .iter()
                .filter(|c| c.0 == kind && Self::horiz_dist(self.world_pos, c.2) < hunt_range_m)
                .collect();
            if !of_kind.is_empty() {
                let i = ((self.next_rand() * of_kind.len() as f32) as usize).min(of_kind.len() - 1);
                let c = of_kind[i];
                cands[n] = (kind, c.1, c.2, weight);
                n += 1;
            }
        }
        if n == 0 {
            return;
        }
        // Prefer something new over the target just dropped
        let mut total = 0.0;
        for c in cands.iter_mut().take(n) {
            if n > 1 && c.1 == prev {
                c.3 *= 0.25;
            }
            total += c.3;
        }
        let mut r = self.next_rand() * total;
        let mut pick = cands[n - 1];
        for c in cands.iter().take(n) {
            if r < c.3 {
                pick = *c;
                break;
            }
            r -= c.3;
        }
        self.hunt_active = true;
        self.hunt_kind = pick.0;
        self.hunt_target = pick.1;
        self.hunt_pos = pick.2;
        self.hunt_t = 0.0;
        self.hunt_commit_s = 20.0 + 15.0 * self.next_rand();
        log::info(&format!(
            "reaper: {} hunting {:?} at ({:.0},{:.0}) d={:.0}m for {:.0}s",
            self.class.tag, pick.0, pick.2[0], pick.2[1], Self::horiz_dist(self.world_pos, pick.2), self.hunt_commit_s
        ));
        // A horn as each hunt begins, unless one sounded moments ago; then every 22-34 s
        if self.clock_t - self.last_horn_t >= HORN_MIN_GAP_S {
            let clip = self.hunt_clip();
            self.sound_horn(clip, ped_pos, cfg, "hunt begins");
            self.horn_cooldown_t = 22.0 + 12.0 * self.next_rand();
        }
    }

    /// Heading that takes this Reaper round the other one when that is close and ahead of it.
    fn steer_clear_yaw(&self) -> Option<f32> {
        let (op, os) = self.other?;
        if Self::horiz_dist(self.world_pos, op) > CLEARANCE_320 * (self.s + os) {
            return None;
        }
        let bearing = (-(op[0] - self.world_pos[0])).atan2(op[1] - self.world_pos[1]);
        let off = wrap_angle(self.world_yaw - bearing);
        // Already pointing well away: carry on as normal
        if off.abs() > 1.4 {
            return None;
        }
        Some(wrap_angle(bearing + if off >= 0.0 { 1.6 } else { -1.6 }))
    }

    /// Keeps the hunt target's position current and drops it when gone, too far or committed long enough.
    fn update_hunt(&mut self, dt: f32, ped: Entity, ped_pos: [f32; 3], cfg: &Config) {
        self.hunt_t += dt;
        if self.hunt_active {
            let mut ok = true;
            if self.hunt_kind == TargetKind::Player {
                self.hunt_target = ped;
                self.hunt_pos = ped_pos;
                ok = cfg.target_player;
            } else if natives::does_entity_exist(self.host, self.hunt_target) {
                match natives::get_entity_coords(self.host, self.hunt_target) {
                    Some(p) => self.hunt_pos = p,
                    None => ok = false,
                }
            } else {
                ok = false;
            }
            if Self::horiz_dist(self.world_pos, self.hunt_pos) > 1000.0 * self.s || self.hunt_t > self.hunt_commit_s {
                ok = false;
            }
            if !ok {
                self.hunt_active = false;
                self.hunt_retry_t = 0.0;
            }
        }
        if !self.hunt_active {
            self.hunt_retry_t -= dt;
            if self.hunt_retry_t <= 0.0 {
                self.hunt_retry_t = 3.0;
                self.pick_hunt(ped, ped_pos, cfg);
            }
        }
    }

    /// Runs every projector for this frame: auto-trigger, charge, fire, lights and explosions.
    fn update_guns(&mut self, dt: f32, origins: [[f32; 3]; MAX_GUNS], ped: Entity, ped_pos: [f32; 3], can_fire: bool, cfg: &Config) {
        let near_player = dist3(self.world_pos, ped_pos) < 700.0 * self.s;
        let mut force = std::mem::take(&mut self.force_fire);

        for idx in 0..self.guns.len() {
            let origin = origins[idx];
            {
                let g = &mut self.guns[idx];
                g.t += dt;
                g.afterburn = (g.afterburn - dt * 0.65).max(0.0);
            }
            match self.guns[idx].state {
                GunState::Ready => {
                    self.guns[idx].cooldown_t -= dt;
                    let auto = cfg.beam_enabled
                        && near_player
                        && self.phase == Phase::Patrol
                        && self.guns[idx].cooldown_t <= 0.0;
                    if can_fire && (auto || force) {
                        force = false;
                        self.begin_charge(idx, origin, ped, ped_pos, cfg);
                    }
                    let ab = self.guns[idx].afterburn;
                    if ab > 0.05 {
                        natives::draw_light(self.host, origin, 255, 32, 42, 180.0, 900.0 * ab);
                    }
                }
                GunState::Charging => {
                    self.track_target(idx, origin);
                    let g = self.guns[idx];
                    let progress = (g.t / CHARGE_S).clamp(0.0, 1.0);
                    let pulse = 0.85 + 0.15 * (g.t * 24.0).sin();
                    natives::draw_light(self.host, origin, 255, 28, 36, 220.0, (420.0 + 1850.0 * progress) * pulse);
                    let pre = g.prelock();
                    if pre > 0.01 {
                        natives::draw_light(
                            self.host,
                            [g.hit[0], g.hit[1], g.hit[2] + 4.0],
                            255, 36, 28,
                            65.0 + 55.0 * pre,
                            (220.0 + 620.0 * pre) * pulse,
                        );
                    }
                    if dist3(origin, ped_pos) < 520.0 * self.s && progress > 0.45 {
                        natives::shake_gameplay_cam(self.host, (progress - 0.45) * 0.35);
                    }
                    if g.t >= CHARGE_S && self.beam_blocked(origin, g.aim_center) {
                        // The target moved behind a leg while charging: stand down instead of firing through it
                        let name = g.name;
                        let gm = &mut self.guns[idx];
                        gm.state = GunState::Ready;
                        gm.t = 0.0;
                        gm.afterburn = 0.6;
                        gm.cooldown_t = 0.75;
                        gm.target = [0, 0];
                        self.note_leg_block(&format!("{name} projector stands down"));
                    } else if g.t >= CHARGE_S {
                        let gm = &mut self.guns[idx];
                        gm.state = GunState::Firing;
                        gm.t = 0.0;
                        gm.explosion_tick_t = 0.0;
                        gm.explosion_seq = 0;
                        gm.blocked_t = 0.0;
                        gm.last_clear_hit = gm.aim_center;
                        let first = gm.hit;
                        for clip in self.class.fire_clips {
                            emit_audio(self.host, clip, origin, 260.0, 2400.0, cfg.audio_volume);
                        }
                        natives::force_lightning_flash(self.host);
                        natives::add_explosion(self.host, first, 0, 3.6, 1.1);
                        natives::start_script_fire(self.host, first);
                    }
                }
                GunState::Firing => {
                    self.track_target(idx, origin);
                    let g = self.guns[idx];
                    let progress = (g.t / FIRE_S).clamp(0.0, 1.0);
                    let off = lerp(-g.sweep_half, g.sweep_half, progress);
                    let aim = [
                        g.aim_center[0] + g.sweep_axis[0] * off,
                        g.aim_center[1] + g.sweep_axis[1] * off,
                        g.aim_center[2],
                    ];
                    let far_pt = [
                        origin[0] + (aim[0] - origin[0]) * 1.18,
                        origin[1] + (aim[1] - origin[1]) * 1.18,
                        origin[2] + (aim[2] - origin[2]) * 1.18,
                    ];
                    let hit = natives::probe_los(self.host, origin, far_pt, self.rig.hull_handle()).unwrap_or(aim);
                    let hit = if self.beam_blocked(origin, hit) {
                        // The sweep or the target crossed behind a leg: hold the beam at the last clear
                        // point (the leg's edge) instead of firing through it. Only if the line stays
                        // blocked for over 1.2 s (target walked behind the leg) does the burst end.
                        let blocked_t = self.guns[idx].blocked_t + dt;
                        self.guns[idx].blocked_t = blocked_t;
                        if blocked_t > 1.2 {
                            let name = g.name;
                            let interval = cfg.beam_interval_s.max(4.0);
                            let gm = &mut self.guns[idx];
                            gm.state = GunState::Ready;
                            gm.t = 0.0;
                            gm.afterburn = 1.0;
                            gm.cooldown_t = interval * 0.4;
                            gm.target = [0, 0];
                            self.note_leg_block(&format!("{name} projector ends its burst (target behind a leg)"));
                            continue;
                        }
                        self.guns[idx].last_clear_hit
                    } else {
                        let gm = &mut self.guns[idx];
                        gm.blocked_t = 0.0;
                        gm.last_clear_hit = hit;
                        hit
                    };
                    self.guns[idx].hit = hit;

                    let flicker = 0.88 + 0.12 * (self.clock_t * 47.0 + idx as f32 * 1.7).sin();
                    natives::draw_light(self.host, origin, 255, 34, 48, 250.0, 2300.0 * flicker);
                    natives::draw_light(self.host, [hit[0], hit[1], hit[2] + 5.0], 255, 70, 28, 195.0, 2600.0 * flicker);

                    let gm = &mut self.guns[idx];
                    gm.explosion_tick_t -= dt;
                    if gm.explosion_tick_t <= 0.0 {
                        gm.explosion_tick_t = EXPLOSION_STEP_S;
                        gm.explosion_seq = gm.explosion_seq.wrapping_add(1);
                        let seq = gm.explosion_seq;
                        let exp_type = match seq % 3 {
                            0 => 0,
                            1 => 2,
                            _ => 3,
                        };
                        let scale = if (seq % 3) == 0 { 2.8 } else { 1.9 };
                        natives::add_explosion(self.host, hit, exp_type, scale, 0.55);
                        natives::start_script_fire(self.host, hit);
                        let s1 = if (seq & 1) == 0 { 3.8 } else { -3.8 };
                        let s2 = if (seq & 2) == 0 { 3.2 } else { -3.2 };
                        natives::start_script_fire(self.host, [hit[0] + s1, hit[1] + s2, hit[2]]);
                        natives::start_script_fire(self.host, [hit[0] - s2, hit[1] + s1, hit[2]]);
                        let d_hit = dist3(hit, ped_pos);
                        if d_hit < 360.0 {
                            natives::shake_gameplay_cam(self.host, (1.0 - d_hit / 360.0) * 0.8);
                        }
                    }

                    if g.t >= FIRE_S {
                        let interval = cfg.beam_interval_s.max(4.0);
                        let jitter = 0.6 + 0.8 * self.next_rand();
                        let gm = &mut self.guns[idx];
                        gm.state = GunState::Ready;
                        gm.t = 0.0;
                        gm.afterburn = 1.0;
                        gm.cooldown_t = interval * jitter;
                        gm.target = [0, 0];
                    }
                }
            }
        }
    }

    fn has_los(&self, cam: [f32; 3], world_pt: [f32; 3]) -> bool {
        // The Reaper's props have no collision, so test its legs separately (cheap, and done first)
        !self.sight_blocked_by_legs(cam, world_pt) && self.world_los(cam, world_pt)
    }

    /// Nothing in the game world stands between the camera and `world_pt`.
    fn world_los(&self, cam: [f32; 3], world_pt: [f32; 3]) -> bool {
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
        // The beam is drawn as a 2D line, so it is clipped here twice:
        //  - to the screen: GET_SCREEN_COORD_FROM_WORLD_COORD fails for off-screen points, so the old
        //    code drew nothing unless the projector AND the impact were both in view. Now the
        //    on-screen part is found, and an end that runs off-screen is extended to the screen edge
        //    along the projected line (a straight line projects to a straight line);
        //  - by occluders: world, peds, vehicles and Sovereign's own legs (`has_los`).
        // 17 cheap screen samples; LOS probes only on on-screen samples (every 2nd, odd ones inferred).
        const N: usize = 17;
        let step = 1.0 / ((N - 1) as f32);
        let at = |t: f32| [lerp(proj[0], hit[0], t), lerp(proj[1], hit[1], t), lerp(proj[2], hit[2], t)];
        let mut scr: [Option<[f32; 2]>; N] = [None; N];
        for (k, v) in scr.iter_mut().enumerate() {
            *v = natives::world_to_screen(self.host, at(k as f32 * step));
        }
        let mut los = [false; N];
        for k in (0..N).step_by(2) {
            if scr[k].is_some() {
                los[k] = self.has_los(cam, at(k as f32 * step));
            }
        }
        for k in (1..N).step_by(2) {
            if scr[k].is_some() {
                los[k] = if scr[k - 1].is_some() && scr[k + 1].is_some() {
                    los[k - 1] && los[k + 1]
                } else {
                    self.has_los(cam, at(k as f32 * step))
                };
            }
        }
        // Every continuous visible run (on screen and unoccluded), longest first, up to 4: the beam
        // can leave the projector, pass behind a leg and come out again.
        let mut runs: Vec<(usize, usize)> = Vec::new();
        let mut k = 0usize;
        while k < N {
            if scr[k].is_some() && los[k] {
                let s0 = k;
                while k + 1 < N && scr[k + 1].is_some() && los[k + 1] {
                    k += 1;
                }
                runs.push((s0, k));
            }
            k += 1;
        }
        runs.sort_by(|x, y| (y.1 - y.0).cmp(&(x.1 - x.0)));
        runs.truncate(4);
        // (t at the run's end, t of the neighbour outside it, whether that neighbour is off-screen)
        let mut spans: Vec<((f32, Option<(f32, bool)>), (f32, Option<(f32, bool)>))> = Vec::new();
        for &(k0, k1) in &runs {
            let t0 = k0 as f32 * step;
            let t1 = k1 as f32 * step;
            let n0 = if k0 > 0 { Some((t0 - step, scr[k0 - 1].is_none())) } else { None };
            let n1 = if k1 + 1 < N { Some((t1 + step, scr[k1 + 1].is_none())) } else { None };
            spans.push(((t0, n0), (t1, n1)));
        }
        if spans.is_empty() {
            if let Some(rot) = natives::get_final_rendered_cam_rot(self.host) {
                // Camera close to the beam, looking across it: no sample landed on screen. Try the beam
                // point nearest the camera's forward ray.
                let (pitch, yaw) = (rot[0], rot[2]);
                let fwd = [-yaw.sin() * pitch.cos(), yaw.cos() * pitch.cos(), pitch.sin()];
                let far = [cam[0] + fwd[0] * 4000.0, cam[1] + fwd[1] * 4000.0, cam[2] + fwd[2] * 4000.0];
                let (tc, _, _) = seg_seg_closest(proj, hit, cam, far);
                if natives::world_to_screen(self.host, at(tc)).is_some() && self.has_los(cam, at(tc)) {
                    let n0 = if tc > 0.0 { Some(((tc - step).max(0.0), true)) } else { None };
                    let n1 = if tc < 1.0 { Some(((tc + step).min(1.0), true)) } else { None };
                    spans.push(((tc, n0), (tc, n1)));
                }
            }
        }
        // Bisect each open end towards its outside neighbour: off-screen ends by the (cheap)
        // screen test, occluded ends by 2 LOS probes.
        let refine = |t_in: f32, n: Option<(f32, bool)>| -> (f32, bool) {
            let Some((t_out, off)) = n else { return (t_in, false) };
            let (mut lo, mut hi) = (t_in, t_out);
            let steps = if off { 5 } else { 2 };
            for _ in 0..steps {
                let mid = (lo + hi) * 0.5;
                let ok = natives::world_to_screen(self.host, at(mid)).is_some()
                    && (off || self.has_los(cam, at(mid)));
                if ok { lo = mid; } else { hi = mid; }
            }
            (lo, off)
        };
        let mut segs: Vec<BeamSeg2D> = Vec::new();
        for ((t0, n0), (t1, n1)) in spans {
            let (t0, ext0) = refine(t0, n0);
            let (t1, ext1) = refine(t1, n1);
            let p0 = at(t0);
            let p1 = at(t1);
            let (Some(a_raw), Some(b_raw)) = (
                natives::world_to_screen(self.host, p0),
                natives::world_to_screen(self.host, p1),
            ) else {
                continue;
            };
            let (mut a, mut b) = (a_raw, b_raw);
            let span = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
            if span > 0.002 {
                if ext0 { a = extend_to_screen_edge(b, a); }
                if ext1 { b = extend_to_screen_edge(a, b); }
            }
            // A stub at the projector (the beam vanishing behind a leg right away) is kept short but
            // visible; anything else under ~0.4% of the screen is dropped.
            let min_len = if t0 <= 0.0 { 0.0015 } else { 0.004 };
            if ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt() <= min_len {
                continue;
            }
            // 1/distance at the drawn ends: linear in the screen parameter along the line
            let inv_a = 1.0 / dist3(cam, p0).max(6.0);
            let inv_b = 1.0 / dist3(cam, p1).max(6.0);
            let ab = [b_raw[0] - a_raw[0], b_raw[1] - a_raw[1]];
            let ab2 = (ab[0] * ab[0] + ab[1] * ab[1]).max(1e-9);
            let inv_at = |p: [f32; 2]| {
                let u = ((p[0] - a_raw[0]) * ab[0] + (p[1] - a_raw[1]) * ab[1]) / ab2;
                lerp_unclamped(inv_a, inv_b, u).clamp(1.0 / 4000.0, 1.0 / 6.0)
            };
            segs.push(BeamSeg2D {
                a,
                b,
                inv_a: inv_at(a),
                inv_b: inv_at(b),
                avg_dist_m: dist3(cam, at((t0 + t1) * 0.5)).max(8.0),
            });
        }
        if let Some(first) = segs.first() {
            s.beam_visible = true;
            s.start_sx = first.a[0];
            s.start_sy = first.a[1];
            s.end_sx = first.b[0];
            s.end_sy = first.b[1];
            s.start_inv_d = first.inv_a;
            s.end_inv_d = first.inv_b;
            s.avg_dist_m = first.avg_dist_m;
            for (i, seg) in segs.iter().skip(1).take(3).enumerate() {
                s.extra[i] = *seg;
                s.extra_count = i + 1;
            }
        }
        s
    }

    fn build_visual_fx(&self, origins: [[f32; 3]; MAX_GUNS], pose: &Pose14, dt: f32) -> VisualFxData {
        let mut fx = VisualFxData {
            clock_t: self.clock_t,
            scale: self.s,
            ..Default::default()
        };
        let cam = natives::get_gameplay_cam_coord(self.host).unwrap_or(self.world_pos);

        // 1. Destroyer-style crimson/white-pink beam + projector bloom per projector (LOS-tested!)
        for idx in 0..self.guns.len() {
            let g = &self.guns[idx];
            let glow = g.glow();
            let firing = g.state == GunState::Firing;
            let prelock = g.prelock();
            let mut s = BeamStream2D::default();
            if glow > 0.01 || firing || prelock > 0.01 {
                s = self.build_stream_2d(cam, origins[idx], g.hit, firing || prelock > 0.01);
                if firing {
                    s.hit_dist_m = dist3(cam, g.hit).max(1.0);
                    // Test 3 m above the impact: the hit point sits on the surface, so a ray to it grazes
                    // the ground at low camera angles and hid the impact orb
                    let hit_up = [g.hit[0], g.hit[1], g.hit[2] + 3.0];
                    if let Some([sx, sy]) = natives::world_to_screen(self.host, g.hit) {
                        if self.has_los(cam, hit_up) {
                            s.hit_visible = true;
                            s.hit_sx = sx;
                            s.hit_sy = sy;
                        }
                    }
                }
            }
            s.glow = glow;
            s.firing = firing;
            s.prelock = prelock;
            fx.beams[idx] = s;
        }

        // 2. Harbinger's eyes: seen only from ahead of the front plate they sit on. The hull has no
        // collision, so that is tested by facing. One LOS probe covers the world; its own legs are tested
        // per eye. The glow eases in and out instead of popping.
        let eyes = self.class.model.eyes;
        if !eyes.is_empty() {
            let root = pose[0];
            let on_root = |p: [f32; 3]| {
                let q = anim::quat_rot(root.quat, p);
                ReaperRig::reaper_local_to_world(
                    self.world_pos,
                    self.world_yaw,
                    self.world_pitch_roll,
                    [root.pos[0] + q[0], root.pos[1] + q[1], root.pos[2] + q[2]],
                )
            };
            let mut mid = [0.0f32; 3];
            for e in eyes {
                for k in 0..3 {
                    mid[k] += e[k] / eyes.len() as f32;
                }
            }
            let centre = on_root(mid);
            let ahead = on_root([mid[0], mid[1] + 1.0, mid[2]]);
            let d = dist3(cam, centre).max(1.0);
            let facing = (0..3).map(|k| (cam[k] - centre[k]) / d * (ahead[k] - centre[k])).sum::<f32>();
            let glow = smoothstep(facing / 0.35);
            let clear = glow > 0.01 && self.world_los(cam, centre);
            let ease = (dt * 10.0).clamp(0.0, 1.0);
            for (i, (o, e)) in fx.eyes.iter_mut().zip(eyes).enumerate() {
                let w = on_root(*e);
                let seen = clear && !self.sight_blocked_by_legs(cam, w);
                let glow = lerp(self.snapshot.fx.eyes[i].glow, if seen { glow } else { 0.0 }, ease);
                if glow > 0.01 {
                    if let Some([sx, sy]) = natives::world_to_screen(self.host, w) {
                        *o = EyeGlow2D { sx, sy, dist_m: dist3(cam, w).max(1.0), glow };
                    }
                }
            }
        }

        // Crackling muzzle lightning and red atmospheric-entry & landing lightning disabled for now.

        fx
    }

    fn tick(&mut self, dt_raw: f64) {
        let dt = (dt_raw as f32).clamp(0.001, 0.1);
        let cfg = config::current();
        let Some(ped) = natives::player_ped_id(self.host) else { return };
        let Some(ped_pos) = natives::get_entity_coords(self.host, ped) else { return };
        let ped_hdg = natives::get_entity_heading(self.host, ped);

        let cmds: Vec<Command> = self.pending_cmds.drain(..).collect();
        for cmd in cmds {
            match cmd {
                Command::SpawnPatrol => self.start_spawn(ped_pos, ped_hdg, &cfg, false),
                Command::SpawnStatic => self.start_spawn(ped_pos, ped_hdg, &cfg, true),
                Command::Despawn => self.despawn_now(),
                Command::PlayHorn => {
                    let pos = if self.phase != Phase::Inactive {
                        [self.world_pos[0], self.world_pos[1], self.world_pos[2] + 120.0 * self.s]
                    } else {
                        ped_pos
                    };
                    let clip = self.hunt_clip();
                    emit_audio(self.host, clip, pos, HORN_NEAR_320 * self.s, HORN_FAR_320 * self.s, cfg.audio_volume * call_gain(clip));
                    natives::shake_gameplay_cam(self.host, 0.45);
                }
                Command::TriggerBeam => {
                    // Charges the next Ready projector on this frame's update
                    self.force_fire = true;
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
        self.touchdown_flash_t = (self.touchdown_flash_t - dt * 0.75).max(0.0);

        self.stomp_recoil = lerp(self.stomp_recoil, 0.0, (dt * 2.4).min(1.0));
        self.stomp_roll_kick = lerp(self.stomp_roll_kick, 0.0, (dt * 2.2).min(1.0));
        self.stomp_audio_cd = (self.stomp_audio_cd - dt).max(0.0);

        let target_ground_z = self.ground_z + cfg.hover_clearance_m;
        let mut pose: Pose14;

        match self.phase {
            Phase::Inactive => return,
            Phase::Spawning => {
                pose = if self.want_static { anim::sample_idle(0.0, self.s) } else { anim::sample_landing(self.s) };
                if hull_ready && (self.rig.all_ready() || self.phase_t > 8.0) {
                    if self.want_static {
                        self.phase = Phase::StaticPreview;
                    } else {
                        self.phase = Phase::OrbitDescend;
                        natives::force_lightning_flash(self.host);
                    }
                    self.phase_t = 0.0;
                    log::info(&format!(
                        "reaper: {} rig ready ({}/{} parts), entering {:?}",
                        self.class.tag,
                        self.rig.ready_count(),
                        self.rig.part_count(),
                        self.phase
                    ));
                }
            }
            Phase::StaticPreview => {
                self.world_pos[2] = target_ground_z;
                self.world_pitch_roll = [0.0, 0.0];
                pose = anim::sample_idle(self.idle_t, self.s);
            }
            Phase::OrbitDescend => {
                let remaining = (self.world_pos[2] - target_ground_z).max(0.0);
                let descent_speed = (remaining * 0.24 + 12.0 * self.s).clamp(12.0 * self.s, 44.0 * self.s);
                self.world_pos[2] = (self.world_pos[2] - descent_speed * dt).max(target_ground_z);

                let unfold_t = smoothstep(1.0 - (remaining / (145.0 * self.s)).clamp(0.0, 1.0));
                let landing_pose = anim::sample_landing(self.s);
                let idle_pose = anim::sample_idle(self.idle_t, self.s);
                pose = anim::blend_pose(&landing_pose, &idle_pose, unfold_t);
                self.world_pitch_roll = [0.0, 0.0];
                // The landing horn as the legs start to unfold
                if !self.landing_horn_done && remaining <= 145.0 * self.s {
                    self.landing_horn_done = true;
                    self.sound_horn("horn_land", ped_pos, &cfg, "landing");
                }

                if remaining <= 0.6 {
                    self.world_pos[2] = target_ground_z;
                    self.stomp_recoil = -4.2;
                    self.phase = Phase::LandedBrace;
                    self.phase_t = 0.0;
                    emit_audio(self.host, "stomp", self.world_pos, 260.0, 2200.0, cfg.audio_volume);
                    natives::shake_gameplay_cam(self.host, 1.6);
                    natives::force_lightning_flash(self.host);
                    log::info(&format!("reaper: {} touchdown complete -> LandedBrace (BioWare SOV_Idle)", self.class.tag));
                }
            }
            Phase::LandedBrace => {
                self.world_pos[2] = lerp(self.world_pos[2], target_ground_z + self.stomp_recoil, (dt * 3.5).min(1.0));
                self.world_pitch_roll = [0.0, 0.0];
                pose = anim::sample_idle(self.idle_t, self.s);
                if self.phase_t >= 3.0 {
                    self.phase = Phase::Patrol;
                    self.phase_t = 0.0;
                    self.walk_blend = 0.0;
                    log::info("reaper: entering foot-pinned step-turning BioWare SOV_Walk patrol");
                }
            }
            Phase::Patrol => {
                let speed_scale = (cfg.patrol_speed_mps / BIOWARE_BASE_WALK_SPEED_320).clamp(0.5, 4.0);
                self.walk_blend = lerp(self.walk_blend, 1.0, (dt * 0.65).min(1.0));

                let prev_walk_t = self.walk_t;
                self.walk_t += dt * speed_scale * self.walk_blend;
                let (walk_pose, base_vel_mps) = anim::sample_walk(self.walk_t, self.s);
                let idle_pose = anim::sample_idle(self.idle_t, self.s);
                pose = anim::blend_pose(&idle_pose, &walk_pose, self.walk_blend);

                if self.walk_blend > 0.5 {
                    if let Some(foot_local) = anim::check_stomp(prev_walk_t, self.walk_t, self.s, self.class.legs) {
                        let foot_world = ReaperRig::reaper_local_to_world(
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
                            if pdist < 520.0 * self.s {
                                natives::shake_gameplay_cam(self.host, (1.0 - pdist / (520.0 * self.s)) * 1.10);
                            }
                        }
                    }
                }

                // Sweeping district patrol heading + foot-pinned step-turning
                let forward_speed = base_vel_mps * speed_scale * self.walk_blend;
                let step = forward_speed * dt;

                self.update_hunt(dt, ped, ped_pos, &cfg);
                if let Some(want_yaw) = self.steer_clear_yaw() {
                    let dyaw = wrap_angle(want_yaw - self.world_yaw);
                    let max_turn = (step / (100.0 * self.s)).min(0.06 * dt);
                    self.world_yaw = wrap_angle(self.world_yaw + dyaw.clamp(-max_turn, max_turn));
                } else if self.hunt_active {
                    // Engage: close to ~240 m (inside both projector ranges), then hold an arc that keeps
                    // the target in front; swing aside if it gets under the hull, then come back round.
                    let tx = self.hunt_pos[0] - self.world_pos[0];
                    let ty = self.hunt_pos[1] - self.world_pos[1];
                    let d = (tx * tx + ty * ty).sqrt().max(1.0);
                    let bearing = (-tx).atan2(ty);
                    // Sovereign's cones sit 6..33 deg either side of the heading (its front-centre leg
                    // covers straight ahead), so it keeps the target ~19.5 deg off the bow from 450 m in.
                    let offset = if d > 450.0 * self.s {
                        0.0
                    } else if d < self.class.swing_aside_320 * self.s {
                        self.patrol_orbit_sign * 1.25
                    } else {
                        self.patrol_orbit_sign * self.class.hunt_offset
                    };
                    let want_yaw = wrap_angle(bearing + offset);
                    let dyaw = wrap_angle(want_yaw - self.world_yaw);
                    let max_turn = (step / (100.0 * self.s)).min(0.06 * dt);
                    self.world_yaw = wrap_angle(self.world_yaw + dyaw.clamp(-max_turn, max_turn));
                } else if cfg.follow_player_district {
                    let to_px = ped_pos[0] - self.world_pos[0];
                    let to_py = ped_pos[1] - self.world_pos[1];
                    let p_dist = (to_px * to_px + to_py * to_py).sqrt().max(1.0);
                    let to_player_yaw = (-to_px).atan2(to_py);
                    let radius = (cfg.patrol_radius_m * self.s).max(240.0 * self.s);
                    let radial_bias = ((radius - p_dist) / (140.0 * self.s)).clamp(-0.65, 0.75);
                    let tangent_offset = self.patrol_orbit_sign * (0.95 + radial_bias * 0.55);
                    let want_yaw = wrap_angle(to_player_yaw + tangent_offset);
                    let dyaw = wrap_angle(want_yaw - self.world_yaw);
                    let max_turn = (step / (135.0 * self.s)).min(0.038 * dt);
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

                let spine_hi = ReaperRig::reaper_local_to_world(self.world_pos, self.world_yaw, self.world_pitch_roll, [0.0, -14.0 * self.s, 210.0 * self.s]);
                let spine_lo = ReaperRig::reaper_local_to_world(self.world_pos, self.world_yaw, self.world_pitch_roll, [0.0, -2.0 * self.s, 128.0 * self.s]);
                natives::draw_light(self.host, spine_hi, 75, 115, 255, 130.0 * self.s, 240.0);
                natives::draw_light(self.host, spine_lo, 75, 115, 255, 110.0 * self.s, 180.0);

                let hull_world = [self.world_pos[0], self.world_pos[1], self.world_pos[2] + 120.0 * self.s];
                // Periodic horn while hunting (every 22-34 s)
                if self.hunt_active {
                    self.horn_cooldown_t -= dt;
                    if self.horn_cooldown_t <= 0.0 {
                        self.horn_cooldown_t = 22.0 + 12.0 * self.next_rand();
                        let clip = self.hunt_clip();
                        self.sound_horn(clip, ped_pos, &cfg, "hunting");
                    }
                }
                self.servo_cooldown_t -= dt;
                if self.servo_cooldown_t <= 0.0 {
                    self.servo_cooldown_t = 65.0;
                    emit_audio(self.host, "servos", hull_world, 180.0, 1200.0, cfg.audio_volume * 0.55);
                }

            }
        }

        // 1. Probe exact terrain Z directly under every animated foot bottom
        let legs = self.class.legs;
        let tips_local = anim::foot_tips_local(&pose, self.s);
        self.ground_probe_t += dt;
        if self.ground_probe_t >= 0.16 {
            self.ground_probe_t = 0.0;
            let mut sum_gz = 0.0f32;
            let mut valid_cnt = 0.0f32;
            for &k in legs {
                let fw = ReaperRig::reaper_local_to_world(
                    self.world_pos,
                    self.world_yaw,
                    self.world_pitch_roll,
                    tips_local[k],
                );
                let gz = natives::get_ground_z(self.host, fw[0], fw[1], self.foot_ground_z[k]);
                if (gz - self.ground_z).abs() < 36.0 * self.s {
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
            Phase::StaticPreview | Phase::LandedBrace | Phase::Patrol => 1.0,
            Phase::OrbitDescend => {
                let rem = (self.world_pos[2] - target_ground_z).max(0.0);
                (1.0 - rem / (30.0 * self.s)).clamp(0.0, 1.0)
            }
            _ => 0.0,
        };
        if ik_strength > 0.01 {
            let mut foot_dz = [0.0f32; 5];
            let mut foot_pin_dxy = [[0.0f32; 2]; 5];
            let allow_pin = self.phase == Phase::Patrol;
            let cos_y = self.world_yaw.cos();
            let sin_y = self.world_yaw.sin();

            for &k in legs {
                foot_dz[k] = self.foot_ground_z[k] + cfg.hover_clearance_m - self.world_pos[2];

                let fw = ReaperRig::reaper_local_to_world(
                    self.world_pos,
                    self.world_yaw,
                    self.world_pitch_roll,
                    tips_local[k],
                );
                let is_planted = allow_pin && tips_local[k][2] < 0.675 * self.s;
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
                    if d2 > (14.0 * self.s) * (14.0 * self.s) {
                        let d = d2.sqrt();
                        self.foot_pin_xy[k][0] = fw[0] + wdx * (14.0 * self.s / d);
                        self.foot_pin_xy[k][1] = fw[1] + wdy * (14.0 * self.s / d);
                    }
                    let fdx = self.foot_pin_xy[k][0] - fw[0];
                    let fdy = self.foot_pin_xy[k][1] - fw[1];
                    let ldx = fdx * cos_y + fdy * sin_y;
                    let ldy = -fdx * sin_y + fdy * cos_y;
                    foot_pin_dxy[k] = [ldx * self.foot_pin_weight[k], ldy * self.foot_pin_weight[k]];
                }
            }
            anim::apply_foot_3d_ik(&mut pose, foot_dz, foot_pin_dxy, ik_strength, self.s, legs);
        } else {
            self.foot_pin_active = [false; 5];
            self.foot_pin_weight = [0.0; 5];
        }

        // 3. Turn the projector barrels, then place the body parts, barrels and projector cores
        self.update_proj_aim(dt, &pose);
        let eyes_visible = self.guns.iter().any(|g| g.glow() > 0.05);
        self.rig.apply_anim_pose(
            self.host,
            self.world_pos,
            self.world_yaw,
            self.world_pitch_roll,
            &pose,
            self.clock_t,
            eyes_visible,
            &self.proj_aim,
        );
        let muzzles = self.rig.projector_world_positions(self.world_pos, self.world_yaw, self.world_pitch_roll, &pose, &self.proj_aim);
        let can_fire = matches!(self.phase, Phase::Patrol | Phase::StaticPreview | Phase::LandedBrace);
        self.update_leg_caps(&pose);
        self.update_guns(dt, muzzles, ped, ped_pos, can_fire, &cfg);
        // Self-lit 3D rods (emissive shader); the 2D overlay adds glow around them
        let mut firing = [false; MAX_GUNS];
        let mut hits = [[0.0f32; 3]; MAX_GUNS];
        for (i, g) in self.guns.iter().enumerate() {
            firing[i] = cfg.beam_3d && g.state == GunState::Firing;
            hits[i] = g.hit;
        }
        self.rig.apply_beams(self.host, firing, &muzzles, &hits, self.clock_t);

        let mut fx = self.build_visual_fx(muzzles, &pose, dt);
        fx.rods_3d = cfg.beam_3d;
        fx.glow_2d = cfg.beam_2d_glow;

        // HUD: report the busiest projector
        let mut beam_label = "";
        let mut beam_progress = 0.0f32;
        for g in &self.guns {
            match g.state {
                GunState::Firing => {
                    beam_label = "FIRING BEAM";
                    beam_progress = beam_progress.max((g.t / FIRE_S).clamp(0.0, 1.0));
                }
                GunState::Charging if beam_label.is_empty() => {
                    beam_label = "Charging Projector";
                    beam_progress = beam_progress.max((g.t / CHARGE_S).clamp(0.0, 1.0));
                }
                _ => {}
            }
        }
        let hunt_label = if !self.hunt_active || self.phase != Phase::Patrol {
            ""
        } else {
            match self.hunt_kind {
                TargetKind::Player => "Hunting You",
                TargetKind::Vehicle => "Hunting Vehicle",
                TargetKind::Ped => "Hunting Pedestrian",
                TargetKind::Ground => "",
            }
        };

        if self.blip != 0 {
            natives::move_blip(self.host, self.blip, self.world_pos);
        }

        self.snapshot = HudSnapshot {
            label: self.class.label,
            phase: self.phase,
            ready_parts: self.rig.ready_count(),
            total_parts: self.rig.part_count(),
            dist_m: dist3(self.world_pos, ped_pos),
            altitude_m: (self.world_pos[2] - self.ground_z).max(0.0),
            beam_progress,
            beam_label,
            hunt_label,
            fx,
        };
    }
}

/// Shortest distance between segments `p1-q1` and `p2-q2` (Ericson, Real-Time Collision Detection 5.1.9).
fn seg_seg_dist(p1: [f32; 3], q1: [f32; 3], p2: [f32; 3], q2: [f32; 3]) -> f32 {
    seg_seg_closest(p1, q1, p2, q2).2
}

/// Closest points of segments `p1-q1` and `p2-q2`: `(s, t, distance)` with `s`, `t` in 0..1.
fn seg_seg_closest(p1: [f32; 3], q1: [f32; 3], p2: [f32; 3], q2: [f32; 3]) -> (f32, f32, f32) {
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let d1 = sub(q1, p1);
    let d2 = sub(q2, p2);
    let r = sub(p1, p2);
    let a = dot(d1, d1);
    let e = dot(d2, d2);
    let f = dot(d2, r);
    const EPS: f32 = 1e-6;
    let (s, t) = if a <= EPS && e <= EPS {
        (0.0, 0.0)
    } else if a <= EPS {
        (0.0, (f / e).clamp(0.0, 1.0))
    } else {
        let c = dot(d1, r);
        if e <= EPS {
            ((-c / a).clamp(0.0, 1.0), 0.0)
        } else {
            let b = dot(d1, d2);
            let denom = a * e - b * b;
            let mut s = if denom > EPS { ((b * f - c * e) / denom).clamp(0.0, 1.0) } else { 0.0 };
            let mut t = (b * s + f) / e;
            if t < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            }
            (s, t)
        }
    };
    let c1 = [p1[0] + d1[0] * s, p1[1] + d1[1] * s, p1[2] + d1[2] * s];
    let c2 = [p2[0] + d2[0] * t, p2[1] + d2[1] * t, p2[2] + d2[2] * t];
    (s, t, dist3(c1, c2))
}

/// Extends the screen-space line `from -> to` past `to` until it leaves the screen (normalized
/// 0..1 coordinates, with a small margin). Used where the beam runs off the edge of the view.
fn extend_to_screen_edge(from: [f32; 2], to: [f32; 2]) -> [f32; 2] {
    let d = [to[0] - from[0], to[1] - from[1]];
    if d[0].abs() < 1e-6 && d[1].abs() < 1e-6 {
        return to;
    }
    let mut s_max = f32::MAX;
    for ax in 0..2 {
        if d[ax] > 1e-6 {
            s_max = s_max.min((1.02 - to[ax]) / d[ax]);
        } else if d[ax] < -1e-6 {
            s_max = s_max.min((-0.02 - to[ax]) / d[ax]);
        }
    }
    if !s_max.is_finite() || s_max <= 0.0 {
        return to;
    }
    [to[0] + d[0] * s_max, to[1] + d[1] * s_max]
}

fn lerp_unclamped(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn dist3(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

pub unsafe extern "C" fn on_tick(_user: *mut std::ffi::c_void, dt_seconds: f64) {
    let Ok(mut guard) = slot().try_lock() else { return };
    for i in 0..guard.len() {
        guard[i].other = other_of(&guard, i);
        guard[i].tick(dt_seconds);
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
    let snaps = snapshots();
    for (class, vk) in [
        (crate::model::SOVEREIGN, cfg.hotkey_vk),
        (crate::model::HARBINGER, cfg.hotkey_harbinger_vk),
    ] {
        if vk > 0 && vk_code == vk as u32 {
            let cmd = if snaps[class].phase == Phase::Inactive { Command::SpawnPatrol } else { Command::Despawn };
            push_command(class, cmd);
        }
    }
}

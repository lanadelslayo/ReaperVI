//! Mass Effect 3 Vancouver-style Reaper patrolling hazard, one state machine per Reaper class
//! (`model::CLASSES`: Sovereign, Harbinger, Destroyer). All can be out at once.
//! - BioWare's real `SOV_Idle` & `SOV_Walk` animations + "Take Earth Back" `LandingDescend`.
//! - Foot-anchored 3D 2-bone IK step-turning (ZERO turntable axis spin!).
//! - Projectors that charge and fire independently while the Reaper keeps walking. Each has its own
//!   cone, its own randomised timing, and picks its own target: the player, else the closest
//!   vehicle, else the closest ped, else open ground. Destroyer-style white-pink core + Gaussian
//!   crimson aura + LOS-tested occlusion.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::gait::{Gait, Stand};
use crate::glide::{self, Glide};
use crate::harm::{self, Pass};
use crate::buildings::{self, Buildings};
use crate::anim::{self, AnimBank, Pose};
use crate::config::{self, Config};
use crate::log;
use crate::perf;
use crate::natives::{self, Entity};
use crate::invasion::{Invasion, Order, Out, Rules, Seen, Stage, WARNING_S};
use crate::military::{self, Support};
use crate::model::{CLASS_COUNT, CLASSES, MAX_EYES, MAX_GUNS, ReaperClass};
use crate::rig::{Aim, ReaperRig};
use crate::sweep::{self, Pace, Sweep};
use crate::traffic::{self, Traffic, Walker, Way};
use crate::vise_abi::{self, HostPtr};

mod hurt;
use hurt::Stance;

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
    /// Hit hard: it plays one of ME3's hurt clips, then walks on (`reaper/hurt.rs`).
    Reeling,
    /// Destroyed: it falls, lies there smoking for a while, and fades away.
    Wreck,
    /// It has had enough: up and away, folding as it goes.
    TakeOff,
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
            Phase::Reeling => "Staggering",
            Phase::Wreck => "Destroyed",
            Phase::TakeOff => "Leaving",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    SpawnPatrol,
    SpawnStatic,
    Despawn,
    PlayHorn,
    TriggerBeam,
    /// The class's charged shot (the Destroyer's), if it can take one now.
    TriggerCharged,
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
    pub extra: [BeamSeg2D; MAX_RUNS - 1],
    pub extra_count: usize,
    /// Per-projector state (each projector charges and fires on its own).
    pub glow: f32,      // 0..1 (charge, fire, afterburn)
    pub firing: bool,
    pub prelock: f32,   // 0..1 faint targeting lock during late charge
    /// 0..1 through the charge-up (0 when not charging): drives ME3's charge glow and crackle.
    pub charge: f32,
    /// How many times as thick as the class's ordinary beam (1, or more for a charged shot).
    pub width: f32,
    pub hit_visible: bool,
    pub hit_sx: f32,
    pub hit_sy: f32,
    pub hit_dist_m: f32,
}

/// The most visible stretches drawn of one beam.
const MAX_RUNS: usize = 8;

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
            extra: [BeamSeg2D::default(); MAX_RUNS - 1],
            extra_count: 0,
            glow: 0.0,
            firing: false,
            prelock: 0.0,
            charge: 0.0,
            width: 1.0,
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
    /// Firing muzzles get the ME3 bloom and streak (see `ReaperClass::muzzle_flare`).
    pub muzzle_flare: bool,
    /// Beam rod radius (m), for the overlay's glow and aura round the rods.
    pub beam_r_m: f32,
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
            muzzle_flare: false,
            beam_r_m: 1.0,
        }
    }
}

#[derive(Clone, Copy)]
pub struct HudSnapshot {
    pub label: &'static str,
    /// Its class (an index into `CLASSES`).
    pub class: usize,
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
    /// What is left of its health (1: unhurt).
    pub health: f32,
    /// It fights the player, so its health shows even when it is unhurt.
    pub in_fight: bool,
    pub fx: VisualFxData,
}

impl Default for HudSnapshot {
    fn default() -> Self {
        Self {
            label: "",
            class: 0,
            phase: Phase::Inactive,
            ready_parts: 0,
            total_parts: 0,
            dist_m: 0.0,
            altitude_m: 0.0,
            beam_progress: 0.0,
            beam_label: "",
            hunt_label: "",
            health: 1.0,
            in_fight: false,
            fx: VisualFxData::default(),
        }
    }
}

struct Controller {
    host: HostPtr,
    class: &'static ReaperClass,
    /// Its place in the list of controllers: the first of each class, in the order of `CLASSES`, then those
    /// made for invasions.
    index: usize,
    /// Its name in the log.
    tag: &'static str,
    /// It came with an invasion.
    invader: bool,
    /// Its number in `shape`.
    shape_id: usize,
    /// Where its beams come from, as of the last frame.
    muzzles: [[f32; 3]; MAX_GUNS],
    crusher: crate::crush::Crusher,
    /// Vehicles and people crushed since it was last logged, and the wait until it is.
    crushed: [u32; 2],
    crush_at: [f32; 3],
    crush_log_t: f32,
    /// Size relative to 320 m: every distance below was tuned at that height.
    s: f32,
    /// The other Reaper's position and scale while it's out (refreshed every tick).
    others: Vec<([f32; 3], f32)>,
    /// The others as they walk, and what it does about them (`traffic.rs`).
    walkers: Vec<Walker>,
    traffic: Traffic,
    /// The heading it is turning to, its pace at full stride (m/s; 0 while it stands), and when it last told
    /// the log that it makes way.
    want_yaw: f32,
    pace: f32,
    way_log_t: f32,
    /// Script entity slots the other Reapers' parts have yet to take (refreshed every tick).
    slots_spoken_for: usize,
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
    /// Index into the class's legs of the foot whose ground is probed next.
    next_foot: usize,
    check_t: f32,
    /// Steering probes it may make this frame: its share of `buildings::PROBES_PER_TICK`.
    probe_share: usize,

    /// Per-foot world-space (X, Y) ground pin state so planted feet never slide sideways when turning.
    foot_pin_xy: [[f32; 2]; 5],
    foot_pin_active: [bool; 5],
    foot_pin_weight: [f32; 5],

    /// Gliding approach (`glide_landing`): how it comes in, the distance left to touchdown and the
    /// touchdown spot.
    glide: Option<Glide>,
    glide_d: f32,
    glide_touch: [f32; 2],
    /// Its front feet have touched down after the derotation.
    glide_front_done: bool,
    /// The planned walk (`gait.rs`) in patrol, the body's place over the ground, and where its feet were
    /// shown as its landing ended (world).
    gait: Option<Gait>,
    walk_at: [f32; 2],
    shown_feet: [[f32; 3]; 5],
    /// How far the body gives and rolls as its feet land, eased.
    dip: f32,
    kick: f32,
    step_log_t: f32,
    /// It takes off once its shot is over.
    leave_soon: bool,
    /// How long it has been on its way out while still on its feet (s).
    leave_t: f32,
    /// The dust, lightning and vapour it takes off in.
    show: crate::takeoff::Show,
    away: Away,
    /// What it has taken (`reaper/hurt.rs`).
    hurt: hurt::Hurt,
    /// The pose it was last shown in.
    shown_pose: Pose,

    /// Atmospheric entry & landing red lightning timer/state
    entry_lightning_cd: f32,
    entry_bolt_seed: u32,
    touchdown_flash_t: f32,

    /// Counts down to the next horn while hunting.
    horn_cooldown_t: f32,
    /// `clock_t` of the last horn.
    last_horn_t: f32,
    /// When the ground can be heard tearing again.
    rip_at: f32,
    /// The landing horn has sounded for this descent.
    landing_horn_done: bool,
    /// Each projector's turn about its pivot, Reaper-local (identity = rest).
    proj_aim: Aim,
    servo_cooldown_t: f32,
    /// Time in the class's fire clip (`CB_Fire`) and how much of it shows.
    fire_anim_t: f32,
    fire_anim_w: f32,
    /// How far the face plates are open (0 shut, 1 open): Destroyer, while a projector charges and fires.
    plates_open: f32,
    /// How much the "hemmed in by towers" slow-down applies (0..1).
    boxed_w: f32,
    roof_log_t: f32,
    /// One per projector of the class. Each has its own cone, target and timing.
    guns: Vec<Projector>,
    gun_seed: u32,
    force_fire: bool,
    /// Ordinary shots still to come before the next charged one (`ReaperClass::charged`); below 0 while
    /// one is due but has only the ground to fire at.
    shots_left: i32,
    force_charged: bool,
    /// Its body's lunge in a charged shot: the time in its fire clip (s, 0 when it isn't moving), and how
    /// much of it its legs can follow from where they stand.
    lunge_t: f32,
    lunge_w: f32,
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
    buildings: Buildings,
    legs_valid: bool,
    /// Shots refused or cut short because a leg was in the way (logged every 10th).
    leg_blocks: u32,
    /// Shots not taken because another Reaper stood in the way.
    other_blocks: u32,
    leg_skip_logged: bool,

    blip: i32,
    snapshot: HudSnapshot,
}

/// A take-off: where the body's middle left from and how it was held, and how far it has come.
#[derive(Clone, Copy)]
struct Away {
    /// The Reaper's place as it left, and its pose there with its tilt worked into it (ME3's clip).
    start: [f32; 3],
    level: Pose,
    /// Where each foot stands until the clip lifts it (`None`: it was in the air).
    pins: [Option<[f32; 3]>; 5],
    /// How far the clip has played (s).
    t: f32,
    from: [f32; 3],
    pose: Pose,
    tilt: [f32; 2],
    /// The body's middle in its own space, which it turns about.
    pivot: [f32; 3],
    v: f32,
    up: f32,
    ahead: f32,
    /// How much of it shows (1: all) as the end of its flight comes.
    shows: f32,
}

/// One controller per entry of `CLASSES`, in the same order, and after them those made for invasions, which
/// stay for the next one (empty until `init`).
static CTRL: OnceLock<Mutex<Vec<Controller>>> = OnceLock::new();
/// The storm is on (frozen) because of us. Shared: it is held while any Reaper is still coming
/// down, and released once all of them have landed or left: it then clears at a natural pace and the
/// weather is handed back to the game (`weather.rs`), so the game's weather runs as normal from then
/// on (user, 2026-12-22).
static STORM_ON: AtomicBool = AtomicBool::new(false);
/// One bit per Reaper (`Controller::index`) spawned under the storm that hasn't landed yet, and
/// `INVASION_BIT` while an invasion has more to send.
static STORM_LANDING: AtomicU32 = AtomicU32::new(0);
const INVASION_BIT: u32 = 1 << 31;

/// Seconds between ground probes of the same foot.
const FOOT_PROBE_S: f32 = 0.16;
/// How far into its patrol (s) the timing log checks a Reaper's parts.
const PART_CHECK_T: f32 = 20.0;

/// Asks the Luau script to hold down the storm's haze (fog, rain fog, aerosol haze; see
/// `scripts/reaper_vi_audio.luau`), or with `fade_s` to fade the hold out over that long.
fn emit_haze(host: HostPtr, cfg: &Config, fade_s: Option<f32>) {
    let payload = match fade_s {
        None => format!(
            r#"{{"cmd":"fog_hold","density":{:.6},"rain_keep":{:.3},"aerosol_max":{:.3}}}"#,
            cfg.storm_fog_density, cfg.storm_rain_fog_keep, cfg.storm_aerosol_max
        ),
        Some(s) => format!(r#"{{"cmd":"fog_release","fade_s":{s:.1}}}"#),
    };
    host.emit_event("reaper_vi:audio", &payload);
}

/// The Reaper with this bit has landed or left: once no Reaper is still coming down, release the storm. It
/// clears over `storm_clear_s` (the haze hold fades out with it) before the weather is the game's again.
fn storm_landed(host: HostPtr, bit: u32, who: &str) {
    let left = STORM_LANDING.fetch_and(!bit, Ordering::Relaxed) & !bit;
    if left == 0 && STORM_ON.swap(false, Ordering::Relaxed) {
        let cfg = config::current();
        crate::weather::release(host, cfg.storm_clear_s);
        emit_haze(host, &cfg, Some(cfg.storm_clear_s.max(8.0)));
        log::info(&format!("reaper: {who} down, the storm clears and the weather goes back to the game"));
    }
}

fn slot() -> &'static Mutex<Vec<Controller>> {
    CTRL.get_or_init(|| Mutex::new(Vec::new()))
}

pub fn init(host: HostPtr) {
    *slot().lock().unwrap_or_else(|e| e.into_inner()) = CLASSES.iter().enumerate().map(|(i, c)| new_controller(host, c, i)).collect();
}

fn new_controller(host: HostPtr, class: &'static ReaperClass, index: usize) -> Controller {
    let s = class.scale();
    Controller {
        host,
        class,
        index,
        // (A handful in a session, kept for good)
        tag: if index < CLASS_COUNT { class.tag } else { Box::leak(format!("{} #{index}", class.tag).into_boxed_str()) },
        invader: false,
        shape_id: crate::shape::new_id(),
        muzzles: [[0.0; 3]; MAX_GUNS],
        crusher: Default::default(),
        crushed: [0; 2],
        crush_at: [0.0; 3],
        crush_log_t: 0.0,
        s,
        others: Vec::new(),
        walkers: Vec::new(),
        traffic: Traffic::default(),
        want_yaw: 0.0,
        pace: 0.0,
        way_log_t: 0.0,
        slots_spoken_for: 0,
        // The longest shot (probed 18% past its target, from about 110 m x scale up) with a rod to spare
        rig: ReaperRig::new(class.model, (class.range_max_320 * 1.18).hypot(110.0).max(560.0) * s),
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
        next_foot: 0,
        check_t: 0.0,
        probe_share: buildings::PROBES_PER_TICK,
        foot_pin_xy: [[0.0; 2]; 5],
        foot_pin_active: [false; 5],
        foot_pin_weight: [0.0; 5],
        glide: None,
        glide_d: 0.0,
        glide_touch: [0.0; 2],
        glide_front_done: false,
        gait: None,
        walk_at: [0.0; 2],
        shown_feet: [[0.0; 3]; 5],
        dip: 0.0,
        kick: 0.0,
        step_log_t: 30.0,
        leave_soon: false,
        leave_t: 0.0,
        show: Default::default(),
        away: Away { start: [0.0; 3], level: anim::REST, pins: [None; 5], t: 0.0, from: [0.0; 3], pose: anim::REST, tilt: [0.0; 2], pivot: [0.0; 3], v: 0.0, up: 0.0, ahead: 0.0, shows: 1.0 },
        hurt: hurt::Hurt::new(class.health),
        shown_pose: anim::REST,
        entry_lightning_cd: 0.0,
        entry_bolt_seed: 1,
        touchdown_flash_t: 0.0,
        horn_cooldown_t: 18.0,
        last_horn_t: -100.0,
        rip_at: 0.0,
        landing_horn_done: false,
        proj_aim: [[0.0, 0.0, 0.0, 1.0]; MAX_GUNS],
        servo_cooldown_t: 2.0,
        fire_anim_t: 0.0,
        fire_anim_w: 0.0,
        plates_open: 0.0,
        boxed_w: 0.0,
        roof_log_t: 0.0,
        guns: Projector::all_of(class),
        gun_seed: 0x5EED_1234,
        force_fire: false,
        shots_left: 0,
        force_charged: false,
        lunge_t: 0.0,
        lunge_w: 1.0,
        hunt_active: false,
        hunt_kind: TargetKind::Ground,
        hunt_target: [0, 0],
        hunt_pos: [0.0; 3],
        hunt_t: 0.0,
        hunt_commit_s: 25.0,
        hunt_retry_t: 0.0,
        nearby_logged: false,
        leg_caps: vec![([0.0; 3], [0.0; 3], 0.0); class.model.leg_capsules.len()],
        buildings: Buildings::new(class.model.leg_capsules.len()),
        legs_valid: false,
        leg_blocks: 0,
        other_blocks: 0,
        leg_skip_logged: false,
        blip: 0,
        snapshot: HudSnapshot::default(),
    }
}

/// Queues a command for the Reapers of one class (an index into `CLASSES`). Sending away goes for all of
/// them, anything else for one that is out: the player's own, if it is.
pub fn push_command(class: usize, cmd: Command) {
    let Ok(mut g) = slot().lock() else { return };
    let is = |c: &Controller| std::ptr::eq(c.class, &CLASSES[class]);
    match cmd {
        Command::Despawn => {
            for c in g.iter_mut().filter(|c| is(c) && c.phase != Phase::Inactive) {
                c.pending_cmds.push(cmd);
            }
        }
        Command::SpawnPatrol | Command::SpawnStatic => g[class].pending_cmds.push(cmd),
        _ => {
            let i = g.iter().position(|c| is(c) && c.phase != Phase::Inactive).unwrap_or(class);
            g[i].pending_cmds.push(cmd);
        }
    }
}

/// What the overlay, the menu and the hotkeys go by.
#[derive(Clone, Default)]
pub struct Shown {
    /// Every Reaper that is out.
    pub reapers: Vec<HudSnapshot>,
    pub banner: Option<Banner>,
    /// How the invasions stand, and whether the game can say that a mission runs. `None` before the first tick.
    pub invasion: Option<(Stage, bool)>,
    pub support: Support,
    /// No aircraft can be made (`clear.rs`).
    pub grounded: bool,
}

/// Each tick leaves a copy here. They run on threads of their own: when they asked the controllers, a tick
/// in progress left them with nothing, and the beams' glow and the banners blinked out for that frame.
static SHOWN: Mutex<Shown> = Mutex::new(Shown { reapers: Vec::new(), banner: None, invasion: None, support: Support::Nobody, grounded: false });

pub fn shown() -> Shown {
    SHOWN.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn publish(all: &[Controller]) {
    let d = DIRECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let now = Shown {
        reapers: all.iter().filter(|c| c.phase != Phase::Inactive).map(|c| c.snapshot).collect(),
        banner: d.as_ref().and_then(|d| d.banner),
        invasion: d.as_ref().map(|d| (d.inv.stage, d.scene.mission.is_some())),
        support: military::support(),
        grounded: crate::clear::grounded(),
    };
    *SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = now;
}

pub fn shutdown() {
    if let Ok(mut g) = slot().lock() {
        for i in 0..g.len() {
            g[i].others = others_of(&g, i);
            g[i].despawn_now();
        }
        if let Some(c) = g.first() {
            crate::harm::shutdown(c.host);
            crate::news::shutdown(c.host);
            military::shutdown(c.host);
            crate::craft::clear_wrecks(c.host);
            crate::weather::shutdown(c.host);
        }
        g.clear();
    }
    *DIRECTOR.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = Shown::default();
}

/// Position and scale of every other Reaper that is out.
fn others_of(all: &[Controller], me: usize) -> Vec<([f32; 3], f32)> {
    all.iter().enumerate().filter(|(i, c)| *i != me && c.phase != Phase::Inactive).map(|(_, c)| (c.world_pos, c.s)).collect()
}

/// Every other Reaper that is out, as this one has to walk round it.
fn walkers_of(all: &[Controller], me: usize) -> Vec<Walker> {
    let mut to = Vec::new();
    for (_, c) in all.iter().enumerate().filter(|(i, c)| *i != me && c.phase != Phase::Inactive) {
        let w = c.walker();
        to.push(w);
        // One gliding in needs its way in clear too
        if c.glide.is_some() && matches!(c.phase, Phase::Spawning | Phase::OrbitDescend) {
            let gap = 300.0 * c.s;
            to.extend((1..=(c.glide_d / gap).ceil() as usize).map(|i| {
                let back = (i as f32 * gap).min(c.glide_d);
                Walker { at: [w.at[0] + w.yaw.sin() * back, w.at[1] - w.yaw.cos() * back], ..w }
            }));
        }
    }
    to
}

/// How far apart two Reapers of these scales keep, middle to middle (m). The hull of one much bigger
/// hangs well over the other's head, so that one only keeps clear of its feet.
fn clearance(a: f32, b: f32) -> f32 {
    let (big, small) = (a.max(b), a.min(b));
    CLEARANCE_320 * small + if big > 4.0 * small { FEET_CLEARANCE_320 } else { CLEARANCE_320 } * big
}

/// How far `p` is from the line from `a` to `b`.
fn off_line(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-6)).clamp(0.0, 1.0);
    (p[0] - a[0] - d[0] * t).hypot(p[1] - a[1] - d[1] * t)
}

/// Where a Reaper comes down: how far to the side of the player's heading (rad) and how far off (m).
/// Straight ahead and `near` out if that will do, else the nearest spot that keeps clear of the `others`
/// (each with how far off it that is) one way round in turn, no more than a tenth past `far`. If no
/// way has one, the nearest spot all round. `run`: one that glides in needs this much clear beyond its spot.
fn landing_spot(ped: [f32; 2], hdg: f32, near: f32, far: f32, run: f32, others: &[([f32; 2], f32)]) -> (f32, f32) {
    // The spot that way, and whether the way in to it is clear
    let look = |off: f32| {
        let (dx, dy) = (-(hdg + off).sin(), (hdg + off).cos());
        let mut d = near;
        // (Stepping clear of one may lead into another)
        for _ in 0..=others.len() {
            for (o, clear) in others {
                // |d * dir - o| < clear for d between the roots of d^2 - 2 b d + c
                let (ox, oy) = (o[0] - ped[0], o[1] - ped[1]);
                let b = dx * ox + dy * oy;
                let disc = b * b - (ox * ox + oy * oy - clear * clear);
                if disc > 0.0 && d > b - disc.sqrt() && d < b + disc.sqrt() {
                    d = b + disc.sqrt();
                }
            }
        }
        let open = others.iter().all(|(o, clear)| {
            let (ox, oy) = (o[0] - ped[0], o[1] - ped[1]);
            let t = (dx * ox + dy * oy).clamp(d, d + run);
            (dx * t - ox).hypot(dy * t - oy) > clear - 1.0
        });
        (d, open)
    };
    for off in [0.0f32, 0.7, -0.7, 1.4, -1.4, 2.4] {
        let (d, open) = look(off);
        if open && d <= far * 1.1 {
            return (off, d);
        }
    }
    let mut best = (f32::MAX, 0.0, near);
    for i in -11..=12 {
        let off = i as f32 * std::f32::consts::PI / 12.0;
        let (d, open) = look(off);
        // A little further ahead of the player is better than behind them
        let cost = d * (1.0 + 0.15 * off.abs()) + if open { 0.0 } else { 1.0e5 };
        if cost < best.0 {
            best = (cost, off, d);
        }
    }
    (best.1, best.2)
}

pub(crate) fn emit_audio(host: HostPtr, clip: &str, pos: [f32; 3], near: f32, far: f32, vol: f32) {
    emit_audio_as(host, None, clip, pos, near, far, vol);
}

/// Under this name it can be moved and stopped while it plays.
pub(crate) fn emit_audio_as(host: HostPtr, key: Option<&str>, clip: &str, pos: [f32; 3], near: f32, far: f32, vol: f32) {
    let key = key.map_or(String::new(), |k| format!(r#","key":"{k}""#));
    let payload = format!(
        r#"{{"cmd":"play","clip":"{clip}","x":{:.2},"y":{:.2},"z":{:.2},"near":{:.1},"far":{:.1},"vol":{:.2}{key}}}"#,
        pos[0], pos[1], pos[2], near, far, vol
    );
    host.emit_event("reaper_vi:audio", &payload);
}

pub(crate) fn move_audio(host: HostPtr, key: &str, pos: [f32; 3]) {
    let payload = format!(r#"{{"cmd":"move","key":"{key}","x":{:.2},"y":{:.2},"z":{:.2}}}"#, pos[0], pos[1], pos[2]);
    host.emit_event("reaper_vi:audio", &payload);
}

pub(crate) fn stop_audio(host: HostPtr, key: &str) {
    host.emit_event("reaper_vi:audio", &format!(r#"{{"cmd":"stop","key":"{key}"}}"#));
}

/// The horn is heard at full volume within `HORN_NEAR_320` and fades out by `HORN_FAR_320`; both
/// scale with the Reaper, so it's heard across the map. `HORN_GAIN` multiplies the
/// ini's `audio_volume` (the audio script caps the result at 4). The horn clips peak at 0 dBFS,
/// so no boost.
/// Taking off (at 320 m tall): how hard it speeds up (m/s2) once it has eased into it over `AWAY_EASE_S`,
/// a glider's top speed (m/s), and how high it is out of sight and taken away (m). The big ones never
/// stop speeding up: 2 km of Reaper takes a lot of sky to get lost in.
const AWAY_EASE_S: f32 = 2.5;
const AWAY_ACC_320: f32 = 8.0;
const AWAY_UP_320: f32 = 2400.0;
/// As it leaves, a Reaper fades into the haze over these distances from the camera (m). The game draws
/// nothing further off than 10 km, whatever a model and an entity ask for: 2 km of Reaper used to be cut
/// off there leg by leg, still 10 degrees tall (2026-12-25).
const FADE_M: [f32; 2] = [5500.0, 8700.0];
const AWAY_ACC_GLIDE_320: f32 = 50.0;
const AWAY_FAST_GLIDE_320: f32 = 500.0;
const AWAY_UP_GLIDE_320: f32 = 5000.0;
/// The slope a glider climbs away at, and how far its nose comes up.
const AWAY_CLIMB_RAD: f32 = 0.55;
const AWAY_NOSE_RAD: f32 = 0.30;
/// How fast ME3's take-off plays for the big ones: slowly as they crouch and push off, then faster, from
/// and until these moments of the clip (s). At its own pace 2 km of Reaper hopped off like a flea.
const OFF_RATE: [f32; 2] = [0.5, 0.8];
const OFF_FASTER_S: [f32; 2] = [3.0, 7.0];
/// The pose it stood in eases into the clip's over this long, and a foot into the clip's once it lifts.
const OFF_BLEND_S: f32 = 1.2;
const OFF_LIFT_S: f32 = 0.5;
/// It takes off with a foot still in the air if they aren't all down after this long.
const STAND_WAIT_S: f32 = 8.0;

const HORN_NEAR_320: f32 = 450.0;
const HORN_FAR_320: f32 = 4000.0;
const HORN_GAIN: f32 = 1.0;
/// Its other sounds are heard in full from less far than its size would make it, or every foot of a 2 km
/// Reaper would be as loud as the nearest (see `say`).
const LOUD_NEAR: f32 = 0.6;
/// The seconds between two sounds of the ground tearing under its beams.
const RIP_S: f32 = 1.2;
/// Harbinger's growls are recorded about 12 dB quieter than the horns.
const VOX_GAIN: f32 = 2.0;

/// The Destroyer's landing roar (Rannoch's reveal) is recorded about 8 dB quieter than the horns.
const ROAR_GAIN: f32 = 1.5;

fn call_gain(clip: &str) -> f32 {
    match clip {
        "har_vox" => VOX_GAIN,
        "des_land" => ROAR_GAIN,
        _ => HORN_GAIN,
    }
}

/// Seconds after a horn before a hunt may sound another (the clip is 8.7 s).
const HORN_MIN_GAP_S: f32 = 12.0;
/// And at least this long (s) after any other Reaper's, landings aside.
const HORN_TURN_S: f32 = 7.0;
/// When any Reaper last sounded its horn.
static HORN_AT: Mutex<Option<std::time::Instant>> = Mutex::new(None);

fn stop_all_audio(host: HostPtr) {
    host.emit_event("reaper_vi:audio", r#"{"cmd":"stop_all"}"#);
}

fn wrap_angle(mut a: f32) -> f32 {
    while a > std::f32::consts::PI { a -= std::f32::consts::TAU; }
    while a < -std::f32::consts::PI { a += std::f32::consts::TAU; }
    a
}

/// What a foot of the planned walk would stand on.
fn underfoot(host: HostPtr, on_buildings: bool, x: f32, y: f32, hint: f32, sole: buildings::Sole, up: f32) -> Stand {
    let g = if on_buildings {
        buildings::stand_at(host, x, y, hint, sole)
    } else {
        Stand { z: natives::get_ground_z(host, x, y, hint), tall: false, deck: false }
    };
    Stand { z: g.z + up, ..g }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// Where a sight line from `cam` to `p` ends: a little short of it, so that what `p` lies on doesn't hide
/// it. `None` if the camera is at it.
fn short_of(cam: [f32; 3], p: [f32; 3]) -> Option<[f32; 3]> {
    let d = dist3(cam, p);
    let t = ((d - 4.0) / d).clamp(0.1, 0.99);
    (d >= 4.0).then(|| std::array::from_fn(|i| lerp(cam[i], p[i], t)))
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
/// Half-width of each projector's cone (its centre is the class's `cone_bias`).
const CONE_HALF_RAD: f32 = 0.24; // +-14 deg
/// How much further than the highest roof it steps onto a foot may be lifted: the body's own ground lies
/// between its feet's.
const LIFT_SPARE_320: f32 = 4.5;
/// How far below the body's own ground a foot may stand (its legs reach 11 down, see `apply_foot_3d_ik`).
const REACH_DOWN_320: f32 = 10.0;
/// Two Reapers keep at least this far apart, x the sum of their scales.
const CLEARANCE_320: f32 = 170.0;
/// The share of one much bigger, whose hull a small one fits under (Sovereign's and Harbinger's are over 300 m
/// up at 2 km). Their feet reach 69 out from the middle over a whole walk; the rest is room to turn away.
const FEET_CLEARANCE_320: f32 = 90.0;

// A charged shot's lunge, in seconds of ME3's `CB_Fire` (2.2 s): the body is drawn back 4 m with its nose
// going down until LUNGE_BACK_S, then thrust forward, 9.5 m ahead of where it stood by LUNGE_OUT_S. It is
// held there while the beam fires, and the rest of the clip brings it back (measured at 160 m, `anim.rs`
// `print_fire_lunge`).
const LUNGE_BACK_S: f32 = 0.5;
const LUNGE_OUT_S: f32 = 1.3;
/// Drawing back is slowed down to take this long, over the end of the charge.
pub(crate) const LUNGE_WIND_S: f32 = 1.4;
/// ... and straightening up again is a little slower than in ME3.
const LUNGE_RECOVER: f32 = 0.7;
/// A shot fired on the move is broken off once its target is this far off the bow, or nearer than this
/// (m at 320 m): the beam leaves the head straight ahead.
const MOVING_SHOT_MAX_RAD: f32 = 0.45;
const MOVING_SHOT_MIN_320: f32 = 50.0;
/// ... so it isn't begun at anything nearer than this, which it would walk up to before it is over.
const MOVING_SHOT_NEAR_320: f32 = 130.0;
/// A charged shot isn't begun at anything nearer than this: the head comes 9 m nearer in the lunge.
const CHARGED_NEAR_320: f32 = 100.0;

/// Ordinary shots a charged one is put off by, at most, for want of a target other than the ground.
const CHARGED_WAIT: i32 = 2;
/// A shot at the ground, fired on the move, leaves the steering alone until it is this far off the bow.
const MOVING_SHOT_SLACK_RAD: f32 = 0.22;
/// How much louder a charged shot is.
const CHARGED_GAIN: f32 = 1.5;
/// Blasts round the first impact of a charged shot, and how far out (m at 320 m).
const CHARGED_RING: usize = 6;
const CHARGED_RING_320: f32 = 26.0;

/// Seconds between one projector's impact explosions.
const EXPLOSION_STEP_S: f32 = 0.11;

/// Beyond what a beam is aimed at, where it meets the ground at the latest.
fn past(from: [f32; 3], aim: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| from[i] + (aim[i] - from[i]) * 1.18)
}

/// A beam aimed at what is this far over the ground (m) is one into the sky.
const SKY_M: f32 = 15.0;

/// Where a beam ends at the latest if it meets nothing: just past what it is aimed at, or, if that is up in the air,
/// after `range` (m) or where it comes down to the `ground`.
fn beam_end(from: [f32; 3], aim: [f32; 3], ground: f32, range: f32) -> [f32; 3] {
    if aim[2] < ground + SKY_M {
        return past(from, aim);
    }
    let mut far = range / dist3(from, aim).max(1.0);
    let down = from[2] - aim[2];
    if down > 0.0 {
        far = far.min((from[2] - ground).max(0.0) / down);
    }
    std::array::from_fn(|i| from[i] + (aim[i] - from[i]) * far)
}

/// Where a beam ends that is aimed at `aim` and gets to `end` at the furthest, if it meets something `there`, and
/// whether it meets anything at all. The game may have no ground loaded that far off; it meets that all the same.
fn ends_at(there: Option<[f32; 3]>, aim: [f32; 3], end: [f32; 3], ground: f32) -> ([f32; 3], bool) {
    match there {
        Some(at) => (at, true),
        None if aim[2] < ground + SKY_M => (aim, true),
        None => (end, end[2] < ground + 1.0),
    }
}

/// How often a shot is one at an aircraft of the military, and how often that is a good one.
const AT_AIRCRAFT: f32 = 1.0 / 3.0;
const GOOD_SHOT: f32 = 0.5;
/// How far off its cone's middle a projector may turn after one, as it picks it and once it fires (rad), and how
/// steeply up (rad).
const AIR_CONE: [f32; 2] = [0.45, 0.75];
const STEEP: f32 = 0.87;
/// A beam this near to an aircraft (m) meets it. The shot is over so long after that (s).
const MEETS_M: f32 = 7.0;
const MET_S: f32 = 0.7;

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
    /// One of the military's.
    Aircraft,
}

#[derive(Clone, Copy)]
struct Projector {
    name: &'static str,
    /// Its cone's centre off the heading (rad, + = left).
    cone_bias: f32,
    state: GunState,
    t: f32,
    /// Seconds it charges, then fires (the class's).
    charge_s: f32,
    fire_s: f32,
    /// This is a charged shot (`ReaperClass::charged`).
    charged: bool,
    /// Nothing nearer than this is a target (m, across the ground).
    near: f32,
    cooldown_t: f32,
    kind: TargetKind,
    target: Entity,
    /// Last known target position (or fixed ground point).
    aim_center: [f32; 3],
    /// How fast its target moves.
    pace: Pace,
    /// Which way the beam runs over the ground: this far off the line of fire (rad), and that as a unit vector.
    sweep_turn: f32,
    sweep_axis: [f32; 2],
    /// This shot's speed over the ground (m/s), and how far short of the target it comes down (m).
    sweep_speed: f32,
    sweep_short: f32,
    /// How far from its target it may run (m). Shortened when it would cross a leg.
    sweep_half: f32,
    /// Its path, while it fires, and what the burst did to the player.
    sweep: Option<Sweep>,
    /// The ground (or roof) under what it was aimed at as it fired.
    ground: f32,
    /// How it is off an aircraft it fires at.
    air: Option<sweep::AirShot>,
    /// It meets something where it ends: not when that is up in the sky.
    met: bool,
    pass: Pass,
    /// Seconds the line of fire has been blocked by a leg during this burst.
    blocked_t: f32,
    /// Last hit point with a clear line from the projector; the beam holds here while blocked.
    last_clear_hit: [f32; 3],
    hit: [f32; 3],
    afterburn: f32,
    explosion_tick_t: f32,
    explosion_seq: u32,
    /// Times the firing clip has been played again during this burst (`Sounds::fire_again_s`).
    clip_again: u32,
}

impl Projector {
    fn all_of(class: &ReaperClass) -> Vec<Self> {
        class.gun_names.iter().zip(class.cone_bias).map(|(n, b)| Self::new(n, *b, class)).collect()
    }

    fn new(name: &'static str, cone_bias: f32, class: &ReaperClass) -> Self {
        let s = class.scale();
        Self {
            name,
            cone_bias,
            state: GunState::Ready,
            t: 0.0,
            charge_s: class.charge_s,
            fire_s: class.fire_s,
            charged: false,
            near: class.range_min_320 * s,
            cooldown_t: 16.0,
            kind: TargetKind::Ground,
            target: [0, 0],
            aim_center: [0.0; 3],
            pace: Pace::default(),
            sweep_turn: 0.0,
            sweep_axis: [1.0, 0.0],
            sweep_speed: sweep::SPEED[0],
            sweep_short: sweep::SHORT_M[0],
            sweep_half: 0.0,
            sweep: None,
            ground: 0.0,
            air: None,
            met: true,
            pass: Pass::default(),
            blocked_t: 0.0,
            last_clear_hit: [0.0; 3],
            hit: [0.0; 3],
            afterburn: 0.0,
            explosion_tick_t: 0.0,
            explosion_seq: 0,
            clip_again: 0,
        }
    }

    /// Where the beam would come down if it fired now.
    fn comes_down(&self) -> [f32; 3] {
        let short = self.sweep_short.min(self.sweep_half);
        [self.aim_center[0] - self.sweep_axis[0] * short, self.aim_center[1] - self.sweep_axis[1] * short, self.aim_center[2]]
    }

    /// The furthest from its target this shot runs (m).
    fn sweep_reach(&self) -> f32 {
        (self.sweep_speed * self.fire_s - self.sweep_short).max(self.sweep_short)
    }

    /// 0..1 glow of this projector's orb.
    fn glow(&self) -> f32 {
        match self.state {
            GunState::Ready => self.afterburn,
            GunState::Charging => (0.25 + 0.75 * smoothstep(self.t / self.charge_s)).clamp(0.0, 1.0),
            GunState::Firing => 1.0,
        }
    }

    /// Charging or firing a charged shot.
    fn heavy(&self) -> bool {
        self.charged && self.state != GunState::Ready
    }

    fn prelock(&self) -> f32 {
        if self.state == GunState::Charging {
            ((self.t / self.charge_s - 0.62) / 0.38).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

impl Controller {
    /// It leaves: once its shot is over, or `now`.
    fn leave(&mut self, now: bool) {
        match self.phase {
            Phase::Inactive | Phase::TakeOff => {}
            Phase::Wreck => self.clear_wreck(),
            // (Not to be seen yet)
            Phase::Spawning | Phase::StaticPreview => self.despawn_now(),
            _ if now => self.take_off(),
            _ => {
                self.leave_soon = true;
                if self.takes_off_as_in_me3() {
                    crate::takeoff::Show::get_ready(self.host);
                }
            }
        }
    }

    /// Whether it plays ME3's take-off: the big ones, unless their bank is from before it had that.
    fn takes_off_as_in_me3(&self) -> bool {
        !self.class.glide_landing && (self.class.anims)().take_off_s() > 0.0
    }

    fn take_off(&mut self) {
        self.hurt.reel = None;
        let pivot = (self.class.anims)().sample_idle(0.0, self.s)[0].pos;
        // As it stands, with its lean worked into the pose: the clip starts upright
        let lean = anim::quat_from_zxy(self.world_pitch_roll[0], self.world_pitch_roll[1], 0.0);
        let level = self.shown_pose.map(|p| anim::PartTransform { pos: anim::quat_rot(lean, p.pos), quat: anim::quat_norm(anim::quat_mul(lean, p.quat)) });
        let tips = (self.class.anims)().foot_tips_local(&level, self.s);
        let mut pins = [None; 5];
        for &k in self.class.legs {
            if self.gait.as_ref().is_none_or(|g| g.standing(k)) {
                pins[k] = Some(ReaperRig::reaper_local_to_world(self.world_pos, self.world_yaw, [0.0; 2], tips[k]));
            }
        }
        self.away = Away {
            start: self.world_pos,
            level,
            pins,
            t: 0.0,
            from: ReaperRig::reaper_local_to_world(self.world_pos, self.world_yaw, self.world_pitch_roll, pivot),
            pose: self.shown_pose,
            tilt: self.world_pitch_roll,
            pivot,
            v: 0.0,
            up: 0.0,
            ahead: 0.0,
            shows: 1.0,
        };
        storm_landed(self.host, 1 << self.index, self.tag);
        self.rig.let_go(self.host);
        self.phase = Phase::TakeOff;
        let volume = config::current().audio_volume;
        if self.takes_off_as_in_me3() {
            // Its engines as it pushes off come in `fly_off_as_in_me3`
            if let Some(clip) = self.class.sounds.fly_away {
                self.say(clip, self.away.from, 450.0, 3000.0, volume);
            }
        } else if let Some(clip) = self.class.sounds.leave {
            self.say(clip, self.away.from, 450.0, 3000.0, volume * 1.3);
        }
        self.phase_t = 0.0;
        self.leave_soon = false;
        self.guns = Projector::all_of(self.class);
        self.force_fire = false;
        self.force_charged = false;
        self.lunge_t = 0.0;
        self.hunt_active = false;
        self.hunt_target = [0, 0];
        log::info(&format!("reaper: {} takes off", self.tag));
    }

    /// One frame of ME3's take-off: it crouches on its planted feet, springs off, climbs away ahead with
    /// its nose coming up, and folds its legs behind it. The pose, or `None` once the clip is over.
    fn fly_off_as_in_me3(&mut self, dt: f32) -> Option<Pose> {
        let s = self.s;
        let bank = (self.class.anims)();
        let a = &mut self.away;
        let faster = smoothstep((a.t - OFF_FASTER_S[0]) / (OFF_FASTER_S[1] - OFF_FASTER_S[0]));
        let lift_s = self.class.legs.iter().map(|&k| bank.take_off_lift_s(k)).fold(f32::MAX, f32::min);
        let before = a.t;
        a.t += dt * lerp(OFF_RATE[0], OFF_RATE[1], faster);
        let pushes_off = before < lift_s && a.t >= lift_s;
        if a.t >= bank.take_off_s() {
            return None;
        }
        a.shows = smoothstep(bank.take_off_s() - a.t);
        let (first, now) = (bank.sample_take_off(0.0, s)?, bank.sample_take_off(a.t, s)?);
        // The clip carries on from where the body is, not from where the clip has it
        let by: [f32; 3] = std::array::from_fn(|i| a.level[0].pos[i] - first.pose[0].pos[i]);
        let clip = now.pose.map(|p| anim::PartTransform { pos: std::array::from_fn(|i| p.pos[i] + by[i]), ..p });
        let mut pose = anim::blend_pose(&a.level, &clip, smoothstep(a.t / OFF_BLEND_S));

        self.world_pitch_roll = [0.0, 0.0];
        self.world_pos = ReaperRig::reaper_local_to_world(a.start, self.world_yaw, [0.0; 2], now.gone);
        let tips = bank.foot_tips_local(&pose, s);
        let (sy, cy) = self.world_yaw.sin_cos();
        for &k in self.class.legs {
            let Some(pin) = a.pins[k] else { continue };
            let gone = smoothstep((a.t - bank.take_off_lift_s(k)) / OFF_LIFT_S);
            if gone >= 1.0 {
                continue;
            }
            let d: [f32; 3] = std::array::from_fn(|i| pin[i] - self.world_pos[i]);
            let stand = [d[0] * cy + d[1] * sy, -d[0] * sy + d[1] * cy, d[2]];
            bank.place_foot(&mut pose, k, std::array::from_fn(|i| lerp(stand[i], tips[k][i], gone)), s);
        }
        let (t, pins, from) = (a.t, a.pins, a.from);
        let (place, yaw) = (self.world_pos, self.world_yaw);
        self.show.update(self.host, dt, t, lift_s, &pins, &pose, s, |p| ReaperRig::reaper_local_to_world(place, yaw, [0.0; 2], p));
        if pushes_off {
            if let Some(clip) = self.class.sounds.leave {
                self.say(clip, from, 450.0, 3000.0, config::current().audio_volume * 1.3);
            }
            natives::force_lightning_flash(self.host);
            let far = natives::get_gameplay_cam_coord(self.host).map_or(f32::MAX, |c| dist3(c, from));
            natives::shake_gameplay_cam(self.host, 1.4 * (1.0 - far / (700.0 * s)).clamp(0.0, 1.0));
        }
        Some(pose)
    }

    /// Fades it into the haze as it gets far from the camera, and at the end of its flight. Whether there is
    /// still something to see.
    fn fade_away(&mut self, pose: &Pose) -> bool {
        let mid = ReaperRig::reaper_local_to_world(self.world_pos, self.world_yaw, self.world_pitch_roll, pose[0].pos);
        let far = natives::get_gameplay_cam_coord(self.host).map_or(0.0, |c| dist3(c, mid));
        self.away.shows *= 1.0 - smoothstep((far - FADE_M[0]) / (FADE_M[1] - FADE_M[0]));
        self.rig.fade(self.host, self.away.shows);
        self.away.shows > 0.03
    }

    /// One frame of its take-off: the pose, or `None` once it is out of sight. The body rises, its legs
    /// hang and then fold; a gliding lander leans forward and climbs away. The big ones play ME3's (with
    /// a bank from before it had that, they go straight up).
    fn fly_off(&mut self, dt: f32) -> Option<Pose> {
        let s = self.s;
        if self.takes_off_as_in_me3() {
            return self.fly_off_as_in_me3(dt);
        }
        let glide = self.class.glide_landing;
        let (acc, fast) = if glide { (AWAY_ACC_GLIDE_320, AWAY_FAST_GLIDE_320) } else { (AWAY_ACC_320, f32::MAX / s) };
        let a = &mut self.away;
        a.v = (a.v + acc * s * smoothstep(self.phase_t / AWAY_EASE_S) * dt).min(fast * s);
        let lean = if glide { smoothstep((a.up / s - 30.0) / 90.0) } else { 0.0 };
        let climb = lerp(std::f32::consts::FRAC_PI_2, AWAY_CLIMB_RAD, lean);
        a.up += a.v * climb.sin() * dt;
        a.ahead += a.v * climb.cos() * dt;
        let top = if glide { AWAY_UP_GLIDE_320 } else { AWAY_UP_320 } * s;
        if a.up > top {
            return None;
        }
        a.shows = 1.0 - smoothstep((a.up / top - 0.85) / 0.15);

        // Its legs trail off the ground as they were, then fold for flight
        let bank = (self.class.anims)();
        let stand = 1.0 - smoothstep((a.up / s - 15.0) / 130.0);
        let idle = bank.sample_idle(self.idle_t, s);
        let flight = match bank.sample_unfold_on(stand, s, &idle) {
            Some(p) => p,
            None => anim::blend_pose(&bank.sample_landing(s), &idle, stand),
        };
        let pose = anim::blend_pose(&a.pose, &flight, smoothstep(a.up / s / 50.0));

        let level = smoothstep(a.up / s / 40.0);
        self.world_pitch_roll = [lerp(a.tilt[0], AWAY_NOSE_RAD * lean, level), lerp(a.tilt[1], 0.0, level)];
        let (sy, cy) = self.world_yaw.sin_cos();
        let mid = [a.from[0] - sy * a.ahead, a.from[1] + cy * a.ahead, a.from[2] + a.up];
        let off = ReaperRig::reaper_local_to_world([0.0; 3], self.world_yaw, self.world_pitch_roll, a.pivot);
        self.world_pos = [mid[0] - off[0], mid[1] - off[1], mid[2] - off[2]];
        Some(pose)
    }

    fn despawn_now(&mut self) {
        self.remove(false);
    }

    /// Takes it away. `flown_off`: its sounds go on, the roar of its flight fades out by itself.
    fn remove(&mut self, flown_off: bool) {
        self.rig.despawn(self.host);
        self.show.end(self.host);
        self.hurt.end(self.host);
        crate::shape::remove(self.shape_id);
        self.crusher = Default::default();
        if self.blip != 0 {
            natives::remove_blip(self.host, self.blip);
            self.blip = 0;
        }
        // The storm is released once no Reaper is still coming down; the sounds are shared, so they
        // stay while the other Reaper is out
        storm_landed(self.host, 1 << self.index, self.tag);
        if self.others.is_empty() && !flown_off {
            stop_all_audio(self.host);
        }
        self.phase = Phase::Inactive;
        self.leave_soon = false;
        self.guns = Projector::all_of(self.class);
        self.force_fire = false;
        self.force_charged = false;
        self.lunge_t = 0.0;
        self.hunt_active = false;
        self.hunt_target = [0, 0];
        self.touchdown_flash_t = 0.0;
        self.foot_pin_active = [false; 5];
        self.foot_pin_weight = [0.0; 5];
        self.snapshot = HudSnapshot::default();
        log::info(&format!("reaper: {} despawned cleanly", self.tag));
    }

    /// Puts the gliding lander's body at `p`, over ground at `ground_z`.
    fn glide_put(&mut self, ground_z: f32, p: glide::Place) {
        let Some(c) = self.glide.as_ref().map(|g| g.pivot()) else { return };
        self.world_pitch_roll = [p.pitch, p.roll];
        let c_touch = ReaperRig::reaper_local_to_world([self.glide_touch[0], self.glide_touch[1], ground_z], self.world_yaw, [0.0, 0.0], c);
        let fwd = [-self.world_yaw.sin(), self.world_yaw.cos()];
        let centre = [c_touch[0] + fwd[0] * p.on, c_touch[1] + fwd[1] * p.on, c_touch[2] + p.up];
        let off = ReaperRig::reaper_local_to_world([0.0; 3], self.world_yaw, self.world_pitch_roll, c);
        self.world_pos = [centre[0] - off[0], centre[1] - off[1], centre[2] - off[2]];
    }

    /// Starts the planned walk from where its feet stand at the end of its landing.
    fn start_gait(&mut self, bank: &AnimBank, cfg: &Config) {
        let mut g = Gait::new(bank, self.class.gait, self.class.legs, self.s);
        g.rest_on(bank, &|slot, down| crate::shape::soles(self.class.model, slot, down));
        let (host, hint, sole, up) = (self.host, self.ground_z, self.class.sole(), cfg.hover_clearance_m + g.sole_up());
        let mut ground = |x: f32, y: f32| underfoot(host, cfg.buildings, x, y, hint, sole, up);
        self.walk_at = g.begin(&self.shown_feet, self.world_pos, self.world_yaw, self.world_pitch_roll, &mut ground);
        self.gait = Some(g);
    }

    /// The planned walk's feet and body for this frame: `step` m on, `turned` rad round.
    #[allow(clippy::too_many_arguments)]
    fn walk_planned(&mut self, dt: f32, step: f32, turned: f32, halt: bool, ped_pos: [f32; 3], cfg: &Config) {
        let Some(mut g) = self.gait.take() else { return };
        let (host, hint, sole, up) = (self.host, self.ground_z, self.class.sole(), cfg.hover_clearance_m + g.sole_up());
        let span = perf::span("feet");
        let mut ground = |x: f32, y: f32| underfoot(host, cfg.buildings, x, y, hint, sole, up);
        let landed = g.step(dt, self.walk_at, self.world_yaw, step, turned, halt, &mut ground);
        drop(span);
        for l in landed {
            self.stomp_recoil = -2.4;
            self.stomp_roll_kick = if ReaperRig::reaper_local_to_world([0.0; 3], -self.world_yaw, [0.0; 2], [l.pos[0] - self.walk_at[0], l.pos[1] - self.walk_at[1], 0.0])[0] >= 0.0 { 0.022 } else { -0.022 };
            // Its feet come down in pairs, one just after the other: the second is quieter
            let vol = if self.stomp_audio_cd <= 0.0 { 0.95 } else { 0.5 };
            self.stomp_audio_cd = 1.5;
            self.say(self.class.sounds.step, l.pos, 240.0, 1800.0, cfg.audio_volume * vol);
            let d = dist3(l.pos, ped_pos);
            if d < 520.0 * self.s {
                natives::shake_gameplay_cam(self.host, (1.0 - d / (520.0 * self.s)) * 1.15 * vol);
            }
            if perf::enabled() {
                log::info(&format!("reaper: {} foot {} down at ({:.0},{:.0},{:.0}), {:+.0} m", self.tag, l.leg, l.pos[0], l.pos[1], l.pos[2], l.climb));
            }
        }
        // The body gives a little as they land
        self.dip = lerp(self.dip, self.stomp_recoil, (dt * 3.0).min(1.0));
        self.kick = lerp(self.kick, self.stomp_roll_kick, (dt * 5.0).min(1.0));
        let pr = g.pitch_roll();
        self.world_pitch_roll = [pr[0], pr[1] + self.kick];
        self.world_pos = g.origin(self.walk_at, self.world_yaw);
        self.world_pos[2] += self.dip;
        self.ground_z = lerp(self.ground_z, g.support_z() - up, (dt * 2.0).min(1.0));
        let legs = self.class.legs;
        for &k in legs {
            if g.standing(k) {
                self.foot_ground_z[k] = g.foot_pos(k)[2] - up;
            }
        }
        // On roofs: how high its feet stand over its lowest one
        self.roof_log_t -= dt;
        if self.roof_log_t <= 0.0 {
            let low = legs.iter().map(|&k| self.foot_ground_z[k]).fold(f32::MAX, f32::min);
            let up_on: Vec<f32> = legs.iter().filter(|&&k| g.standing(k)).map(|&k| self.foot_ground_z[k] - low).filter(|&z| z > 4.0).collect();
            if !up_on.is_empty() {
                self.roof_log_t = 6.0;
                log::info(&format!("reaper: {} standing on roofs or steps: {} feet, up to {:.0} m above its lowest foot", self.tag, up_on.len(), up_on.iter().fold(0.0f32, |a, &b| a.max(b))));
            }
        }
        self.gait = Some(g);
    }

    /// Calls it down. `drop`: how far round from the player's heading (rad) and how far off (m) an invasion
    /// wants it; the player's own come down straight ahead.
    fn start_spawn(&mut self, ped_pos: [f32; 3], ped_hdg: f32, cfg: &Config, static_mode: bool, drop: Option<[f32; 2]>) {
        if self.phase != Phase::Inactive {
            self.despawn_now();
        }
        self.invader = drop.is_some();
        // The animation bank comes from the player's own ME3 files (`plugins/ReaperVI_assets/`)
        if !anim::bank_ready(self.class.anims) {
            log::warn(&format!(
                "reaper: can't spawn {}: its animation bank isn't in plugins\\ReaperVI_assets (run the ReaperVI setup)",
                self.tag
            ));
            return;
        }
        // Every part takes one of the game's script entity slots, and the game stops when they run out
        let need = self.rig.part_count();
        if let Some(free) = crate::pools::free_slots().map(|n| n.saturating_sub(self.slots_spoken_for)) {
            if free < need {
                log::warn(&format!(
                    "reaper: no room for {}: it needs {need} script entity slots and {free} are free",
                    self.tag
                ));
                vise_abi::show_toast("ReaperVI", &format!("No room for {} right now. Send another Reaper away first.", self.class.label));
                return;
            }
        }
        // Straight ahead of the player, unless another Reaper is standing there. 300 m out at 320 m
        // tall, but no further than `spawn_dist_max_m`, so a 2 km Reaper doesn't land 1.9 km off, lost
        // in its own storm (user, 2026-12-22); further out only if the others leave no room.
        let far = 300.0 * self.s;
        let near = if cfg.spawn_dist_max_m > 0.0 { far.min(cfg.spawn_dist_max_m) } else { far };
        let (near, far, ped_hdg) = drop.map_or((near, far, ped_hdg), |[round, off]| (off, off * 1.5, ped_hdg + round));
        let others: Vec<_> = self.others.iter().map(|&(p, s)| ([p[0], p[1]], clearance(self.s, s))).collect();
        let gliding = self.class.glide_landing && !static_mode;
        let run = if gliding { glide::DIST_320 * self.s } else { 0.0 };
        let (off, d) = landing_spot([ped_pos[0], ped_pos[1]], ped_hdg, near, far, run, &others);
        let (mut gx, mut gy) = (ped_pos[0] - (ped_hdg + off).sin() * d, ped_pos[1] + (ped_hdg + off).cos() * d);
        // Face directly toward player's avenue so twin projectors point forward at the city
        let mut yaw = wrap_angle((-(ped_pos[0] - gx)).atan2(ped_pos[1] - gy) + 0.16);
        self.glide = None;
        if gliding {
            // Comes in along its heading from a run's length behind the touchdown spot (from beyond it, as the
            // player sees it) and lands there facing the player, or nearby where no building is in its way
            let mut g = Glide::new((self.class.anims)(), self.class.legs, self.s);
            let clock = std::time::Instant::now();
            if let Some(at) = self.glide_landing(&mut g, ped_pos, ped_hdg + off, d, run, &others) {
                log::info(&format!(
                    "reaper: {} lands {:.0} m from the straight way in, turned {:.2} rad ({:.0} m of building in its way, {:.1} ms)",
                    self.tag, (at.spot[0] - gx).hypot(at.spot[1] - gy), wrap_angle(at.yaw - yaw), at.cost, clock.elapsed().as_secs_f32() * 1000.0
                ));
                [gx, gy] = at.spot;
                yaw = wrap_angle(at.yaw);
            }
            self.glide = Some(g);
        } else if cfg.buildings {
            [gx, gy] = self.firm_spot([gx, gy], yaw, ped_pos[2]);
        }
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
        self.world_yaw = yaw;
        self.world_pitch_roll = [0.0, 0.0];
        self.glide_d = run;
        self.glide_front_done = false;
        self.gait = None;
        self.traffic = Traffic::default();
        (self.want_yaw, self.pace) = (yaw, 0.0);
        self.step_log_t = 30.0;
        self.leave_soon = false;
        self.dip = 0.0;
        self.kick = 0.0;
        self.glide_touch = [gx, gy];
        if let Some(p) = self.glide.as_ref().map(|g| g.way_in(run)) {
            self.glide_put(gz + cfg.hover_clearance_m, p);
        }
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
        self.hurt = hurt::Hurt::new(self.full_health(cfg));
        // Staggered first shots; afterwards each projector keeps its own randomised interval
        self.guns = Projector::all_of(self.class);
        for (i, g) in self.guns.iter_mut().enumerate() {
            g.cooldown_t = 14.0 + 7.0 * i as f32;
        }
        self.shots_left = self.shots_until_charged();
        self.force_fire = false;
        self.hunt_active = false;
        self.hunt_target = [0, 0];
        self.hunt_retry_t = 0.0;
        self.horn_cooldown_t = 16.0;
        self.landing_horn_done = false;
        self.servo_cooldown_t = 2.0;
        self.fire_anim_t = 0.0;
        self.fire_anim_w = 0.0;
        self.plates_open = 0.0;

        // (An invasion brings its own storm, over its first landings)
        if cfg.storm_weather && !static_mode && !self.invader {
            crate::weather::begin(self.host);
            natives::force_lightning_flash(self.host);
            STORM_ON.store(true, Ordering::Relaxed);
            STORM_LANDING.fetch_or(1 << self.index, Ordering::Relaxed);
            emit_haze(self.host, cfg, None);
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
            self.class.model.height_m, self.tag, self.world_pos[0], self.world_pos[1], self.world_pos[2], gz
        ));
    }

    /// Where one that comes straight down lands: at `spot`, or as near it as its feet find room beside
    /// bridges and towers.
    fn firm_spot(&self, spot: [f32; 2], yaw: f32, hint: f32) -> [f32; 2] {
        let bank = (self.class.anims)();
        let tips = bank.foot_tips_local(&bank.sample_idle(0.0, self.s), self.s);
        let mut g = Gait::new(bank, self.class.gait, self.class.legs, self.s);
        g.rest_on(bank, &|slot, down| crate::shape::soles(self.class.model, slot, down));
        // (All of the foot, not just its sole, stays off bridges)
        let sole = self.class.sole();
        let whole = buildings::Sole { r: self.class.foot_r_320 * self.s, ..sole };
        let host = self.host;
        let at = g.land_at(spot, yaw, &tips, &mut |x, y| buildings::stand_at(host, x, y, hint, whole), &mut |x, y| buildings::stand_at(host, x, y, hint, sole));
        if at != spot {
            log::info(&format!("reaper: {} lands {:.0} m aside, where its feet find level ground", self.tag, (at[0] - spot[0]).hypot(at[1] - spot[1])));
        }
        at
    }

    /// Where a gliding lander comes down, `round` (rad) and `off` (m) from the player or nearby, and its
    /// heading: no building in its way in, and clear of the `others` for its `run`.
    fn glide_landing(&self, g: &mut Glide, ped: [f32; 3], round: f32, off: f32, run: f32, others: &[([f32; 2], f32)]) -> Option<glide::Landing> {
        let host = self.host;
        let deepest = -0.06 * self.class.model.height_m;
        let mut grounds: Vec<([f32; 2], f32)> = Vec::new();
        let mut fits = |spot: [f32; 2], yaw: f32| {
            let ground = grounds.iter().find(|g| g.0 == spot).map(|g| g.1).unwrap_or_else(|| {
                let z = natives::surface(host, spot[0], spot[1], ped[2]).street;
                grounds.push((spot, z));
                z
            });
            let from = [spot[0] + yaw.sin() * run, spot[1] - yaw.cos() * run];
            (ground > deepest && others.iter().all(|&(o, clear)| off_line(o, spot, from) > clear - 1.0)).then_some(ground)
        };
        let mut top = |x: f32, y: f32| natives::known_cell(host, x, y).map(|c| c[0]);
        g.find_landing([ped[0], ped[1]], round, off, self.class.step_on_320 * self.s, &mut fits, &mut top)
    }

    fn next_rand(&mut self) -> f32 {
        self.gun_seed = self.gun_seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        hash_unit(self.gun_seed)
    }

    /// A new number of ordinary shots to fire before the next charged one.
    fn shots_until_charged(&mut self) -> i32 {
        let Some(c) = &self.class.charged else { return 0 };
        let [least, most] = c.after;
        (least + (self.next_rand() * (most - least + 1) as f32) as u32) as i32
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
        if !(self.guns[idx].near..=self.class.range_max_320 * self.s).contains(&dist) {
            return None;
        }
        let rel = wrap_angle((-dx).atan2(dy) - self.cone_yaw(idx));
        if rel.abs() <= CONE_HALF_RAD { Some((rel, dist)) } else { None }
    }

    /// Updates the world-space leg capsules from this frame's final (post-IK) pose. The capsules
    /// are fitted to the leg meshes by the asset builder (`parts_gen::LEG_CAPSULES`, 4 per leg
    /// part following its arch), in each part's bone frame.
    fn update_leg_caps(&mut self, pose: &Pose) {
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

    /// True if a beam from `origin` to `target` would pass through one of its own legs or meet another Reaper.
    fn shot_blocked(&mut self, origin: [f32; 3], target: [f32; 3]) -> bool {
        if self.beam_blocked(origin, target) {
            return true;
        }
        let other = crate::shape::first_other(self.shape_id, origin, target).is_some();
        if other {
            self.other_blocks += 1;
            if matches!(self.other_blocks, 1 | 10 | 100 | 1000) {
                log::info(&format!("reaper: {} doesn't fire at what is behind another Reaper ({} so far)", self.tag, self.other_blocks));
            }
        }
        other
    }

    /// True if a beam from `origin` to `target` would pass through one of Sovereign's legs.
    /// A leg whose capsule already contains the projector is skipped (logged once), so a wrong
    /// radius can't stop the projectors from ever firing.
    fn beam_blocked(&mut self, origin: [f32; 3], target: [f32; 3]) -> bool {
        if !self.legs_valid {
            return false;
        }
        let d = dist3(origin, target).max(1.0);
        // Past the armour the beam leaves through (Sovereign's eyes sit behind its shoulder plating)
        let port = self.class.beam_port_320 * self.s;
        let start = [
            origin[0] + (target[0] - origin[0]) * port / d,
            origin[1] + (target[1] - origin[1]) * port / d,
            origin[2] + (target[2] - origin[2]) * port / d,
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
        // (`sight_clear` goes by the legs' real shapes when it has them)
        if !self.legs_valid || crate::shape::ready() {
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
    fn sweep_clearance(&mut self, idx: usize, origin: [f32; 3], pos: [f32; 3]) -> Option<f32> {
        if self.shot_blocked(origin, pos) {
            return None;
        }
        let axis = sweep::axis(origin, pos, self.guns[idx].sweep_turn);
        let full = self.guns[idx].sweep_reach();
        for half in [full, full * 0.35] {
            let a = [pos[0] + axis[0] * half, pos[1] + axis[1] * half, pos[2]];
            let b = [pos[0] - axis[0] * half, pos[1] - axis[1] * half, pos[2]];
            if !self.shot_blocked(origin, a) && !self.shot_blocked(origin, b) {
                return Some(half);
            }
        }
        Some(0.0)
    }

    /// Picks projector `idx`'s target: player in its cone, else closest vehicle, else closest ped,
    /// else a random ground point in its cone. Never the entity another projector is already on,
    /// and never one it would have to fire through its own legs or another Reaper to hit. `None` if
    /// every choice is blocked. Returns the target and its clear sweep half-length.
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
            if let Some(half) = self.sweep_clearance(idx, origin, self.hunt_pos) {
                return Some((self.hunt_kind, self.hunt_target, self.hunt_pos, half));
            }
        }
        if cfg.target_player && !taken.contains(&ped) && self.in_cone(origin, idx, ped_pos).is_some() {
            if let Some(half) = self.sweep_clearance(idx, origin, ped_pos) {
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
                        if let Some(half) = self.sweep_clearance(idx, origin, pos) {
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
        // (One that fires as it walks: on the side it is turning to, so it can go on turning)
        let side = (self.class.bow_gun && self.hunt_active).then(|| {
            wrap_angle((origin[0] - self.hunt_pos[0]).atan2(self.hunt_pos[1] - origin[1]) - self.world_yaw).signum()
        });
        for _ in 0..6 {
            let rel = match side {
                Some(side) => side * self.next_rand(),
                None => self.next_rand() * 2.0 - 1.0,
            } * CONE_HALF_RAD * 0.8;
            let dist = (170.0 + self.next_rand() * 160.0) * self.s;
            let yaw = wrap_angle(cy + rel);
            let gx = origin[0] - yaw.sin() * dist;
            let gy = origin[1] + yaw.cos() * dist;
            let gz = natives::surface(self.host, gx, gy, self.ground_z).top;
            if let Some(half) = self.sweep_clearance(idx, origin, [gx, gy, gz]) {
                return Some((TargetKind::Ground, [0, 0], [gx, gy, gz], half));
            }
        }
        None
    }

    /// Plays the class's fire clip on the head while a projector charges and fires: the head lunges
    /// to its firing pose as the charge completes, holds it through the burst, then pulls back.
    /// Only the head's motion relative to the body is used, so it rides on the walk or idle. The
    /// head's own parts (Destroyer: mouth claws, face plates) are carried along: the claws blend to
    /// the fire clip's motion, and the face plates swing open from the bank's open clip early in the
    /// charge, so the projector is bare before the beam fires, and close after the burst.
    fn graft_fire_head(&mut self, dt: f32, pose: &mut Pose, bank: &anim::AnimBank) {
        /// The bank's head and body slots (Destroyer: Head, Pelvis).
        const HEAD: usize = 1;
        const BODY: usize = 0;
        /// Face plates: seconds to swing fully open (well inside the 1.4 s charge) and to close.
        const PLATES_OPEN_S: f32 = 0.8;
        const PLATES_CLOSE_S: f32 = 1.6;
        let clip = bank.fire_duration_s();
        if clip <= 0.0 {
            return;
        }
        // CB_Fire reaches its firing pose at frame 40 of 65 (30 fps)
        let peak = clip * 40.0 / 65.0;
        let charging = self.guns.iter().find(|g| g.state == GunState::Charging).map(|g| g.t / g.charge_s);
        let firing = self.guns.iter().any(|g| g.state == GunState::Firing);
        let hangs_open = self.hurt.lying();
        let heavy = self.lunge_t > 0.0 || self.guns.iter().any(Projector::heavy);
        if heavy {
            // The head goes with the body's lunge
            self.fire_anim_t = self.lunge_t;
        } else if firing {
            self.fire_anim_t = peak;
        } else if let Some(p) = charging {
            self.fire_anim_t = p.clamp(0.0, 1.0) * peak;
        } else if self.fire_anim_t > 0.0 {
            self.fire_anim_t += dt;
            if self.fire_anim_t >= clip {
                self.fire_anim_t = 0.0;
            }
        }
        let want = if heavy || firing || charging.is_some() || self.fire_anim_t > 0.0 { 1.0 } else { 0.0 };
        self.fire_anim_w = lerp(self.fire_anim_w, want, (dt * 4.0).min(1.0));
        self.plates_open = if firing || charging.is_some() || hangs_open {
            (self.plates_open + dt / PLATES_OPEN_S).min(1.0)
        } else {
            (self.plates_open - dt / PLATES_CLOSE_S).max(0.0)
        };
        let graft = self.fire_anim_w >= 0.01;
        if !graft && self.plates_open <= 0.0 {
            return;
        }
        let fire = if graft { bank.sample_fire(self.fire_anim_t, self.s) } else { None };
        let open = if self.plates_open > 0.0 { bank.sample_open(smoothstep(self.plates_open), self.s) } else { None };

        // The head's parts relative to the head, before it moves
        let mut kids = [anim::PartTransform::default(); anim::POSE_SLOTS];
        for &k in &bank.head_kids {
            let mut r = pose[HEAD].relative(&pose[k]);
            if let Some(f) = &fire {
                r = r.lerp(&f[HEAD].relative(&f[k]), self.fire_anim_w);
            }
            kids[k] = r;
        }
        if let Some(o) = &open {
            for &k in &bank.plates {
                kids[k] = o[HEAD].relative(&o[k]);
            }
        }

        if let Some(f) = &fire {
            let w = self.fire_anim_w;
            let r = pose[BODY].relative(&pose[HEAD]).lerp(&f[BODY].relative(&f[HEAD]), w);
            pose[HEAD] = pose[BODY].compose(&r);
        }
        let head = pose[HEAD];
        for &k in &bank.head_kids {
            pose[k] = head.compose(&kids[k]);
        }
    }

    /// A charged shot's body move, on the whole pose (its feet are put back on their spots after): drawn
    /// back over the end of the charge once all its feet are down, thrust forward as the beam fires, held
    /// there, then straightened up.
    fn lunge(&mut self, dt: f32, pose: &mut Pose, bank: &AnimBank) {
        let clip = bank.fire_duration_s();
        let Some(g) = &self.gait else {
            self.lunge_t = 0.0;
            return;
        };
        match self.guns.iter().find(|g| g.heavy()) {
            Some(gun) if gun.state == GunState::Firing => self.lunge_t = (self.lunge_t + dt).min(LUNGE_OUT_S),
            Some(gun) => {
                if self.lunge_t <= 0.0 && g.swinging() == 0 && gun.t >= gun.charge_s - LUNGE_WIND_S {
                    let moves: Vec<_> = [LUNGE_BACK_S, 0.8, 1.0, LUNGE_OUT_S].iter().filter_map(|&t| bank.fire_body_move(t, self.s)).collect();
                    self.lunge_w = g.room_for(bank, pose, &moves, self.world_pos, self.world_yaw, self.world_pitch_roll);
                    self.lunge_t = 1e-3;
                    log::info(&format!("reaper: {} braced after {:.1} s, lunging {:.0}% of the way", self.tag, gun.t, self.lunge_w * 100.0));
                }
                if self.lunge_t > 0.0 {
                    self.lunge_t = (self.lunge_t + dt * LUNGE_BACK_S / LUNGE_WIND_S).min(LUNGE_BACK_S);
                }
            }
            // Broken off before it fired: back the way it came
            None if self.lunge_t <= LUNGE_BACK_S => self.lunge_t = (self.lunge_t - dt * 0.5).max(0.0),
            None => {
                self.lunge_t += dt * LUNGE_RECOVER;
                if self.lunge_t >= clip {
                    self.lunge_t = 0.0;
                }
            }
        }
        if self.lunge_t > 0.0 {
            if let Some(m) = bank.fire_body_move(self.lunge_t, self.s) {
                m.share(self.lunge_w).apply(pose);
            }
        }
    }

    /// Turns each projector arm so its barrel points from the muzzle at what its gun is aiming at
    /// (the charge point, then the moving hit point), up to `PROJ_MAX_AIM_RAD` from rest; back to
    /// rest when it's idle. Uses last frame's gun state, so the arm trails the beam by a frame.
    /// The muzzle sits off the pivot, so the turn is refined over 3 passes from the muzzle.
    fn update_proj_aim(&mut self, dt: f32, pose: &Pose) {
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
            log::info(&format!("reaper: {what}: a leg or another Reaper is in the line of fire ({} so far)", self.leg_blocks));
        }
    }

    /// Sets projector `idx` up for a charged or an ordinary shot.
    fn load(&mut self, idx: usize, charged: bool) {
        let (class, s) = (self.class, self.s);
        let c = class.charged.as_ref().filter(|_| charged);
        // (In a fight it stands, so it needn't mind walking up to what it fires at)
        let (slow, nearest, fights) = (self.fight_charge(), self.shortest_shot(), self.hurt.engaged.is_some());
        let speed = lerp(sweep::SPEED[0], sweep::SPEED[1], self.next_rand());
        let short = lerp(sweep::SHORT_M[0], sweep::SHORT_M[1], self.next_rand());
        let turn = sweep::TURN_RAD * (self.next_rand() * 2.0 - 1.0);
        let g = &mut self.guns[idx];
        (g.sweep_speed, g.sweep_short, g.sweep_turn) = (speed, short, turn);
        g.charged = c.is_some();
        (g.charge_s, g.fire_s) = c.map_or((class.charge_s * slow, class.fire_s), |c| (c.charge_s, c.fire_s));
        g.near = if fights {
            nearest
        } else if g.charged {
            CHARGED_NEAR_320 * s
        } else if class.bow_gun {
            MOVING_SHOT_NEAR_320 * s
        } else {
            nearest
        };
    }

    fn begin_charge(&mut self, idx: usize, origin: [f32; 3], ped: Entity, ped_pos: [f32; 3], cfg: &Config) {
        // A charged shot after every few ordinary ones, kept for something worth it for a while
        let force = std::mem::take(&mut self.force_charged);
        let mut picked = None;
        if self.class.charged.is_some() && self.gait.is_some() && (force || self.shots_left <= 0) {
            self.load(idx, true);
            picked = self.pick_target(idx, origin, ped, ped_pos, cfg).filter(|p| force || p.0 != TargetKind::Ground || self.shots_left <= -CHARGED_WAIT);
        }
        if picked.is_none() {
            self.load(idx, false);
            picked = self.pick_aircraft(idx, origin).or_else(|| self.pick_target(idx, origin, ped, ped_pos, cfg));
        }
        // Once it has begun, it follows its target nearer
        self.guns[idx].near = self.shortest_shot();
        let Some((kind, target, pos, sweep_half)) = picked else {
            // Every target is behind a leg; look again shortly (Sovereign keeps turning while it hunts)
            self.guns[idx].cooldown_t = 0.75;
            let name = self.guns[idx].name;
            self.note_leg_block(&format!("{name} projector holds fire"));
            return;
        };
        let g = &mut self.guns[idx];
        g.state = GunState::Charging;
        g.t = 0.0;
        g.kind = kind;
        g.target = target;
        g.aim_center = pos;
        g.sweep_half = sweep_half;
        g.pace = Pace::default();
        (g.sweep, g.air) = (None, None);
        let dx = pos[0] - origin[0];
        let dy = pos[1] - origin[1];
        let dl = (dx * dx + dy * dy).sqrt().max(1.0);
        g.sweep_axis = sweep::axis(origin, pos, g.sweep_turn);
        g.hit = g.comes_down();
        let (name, charged) = (g.name, g.charged);
        let (rel, dist) = self.in_cone(origin, idx, pos).unwrap_or((0.0, dl));
        let (clips, gain) = if charged { (self.class.sounds.charged_charge, CHARGED_GAIN) } else { (self.class.sounds.charge, 1.0) };
        for clip in clips {
            self.say(clip, origin, 220.0, 2200.0, cfg.audio_volume * gain);
        }
        let what = if charged { "charging fully" } else { "charging" };
        log::info(&format!(
            "reaper: {} {name} projector {what} -> {kind:?} at ({:.0},{:.0}) rel={:.1}deg dist={:.0}m",
            self.tag, pos[0], pos[1], rel.to_degrees(), dist
        ));
    }

    /// Updates where one projector's target is and how fast it moves, while it stays in the cone. The shot is
    /// aimed there until it fires; from then on the beam runs its own way (`Sweep`).
    fn track_target(&mut self, dt: f32, idx: usize, origin: [f32; 3]) {
        let g = self.guns[idx];
        if g.kind == TargetKind::Aircraft {
            let at = military::in_the_air().into_iter().find(|(e, _)| *e == g.target).map(|(_, l)| l.at);
            if let Some(at) = at.filter(|at| self.in_air_cone(origin, idx, *at, 1).is_some()) {
                self.guns[idx].aim_center = at;
            }
            return;
        }
        if g.kind == TargetKind::Ground || !natives::does_entity_exist(self.host, g.target) {
            return;
        }
        if let Some(p) = natives::get_entity_coords(self.host, g.target) {
            self.guns[idx].pace.see(dt, [p[0], p[1]]);
            if self.in_cone(origin, idx, p).is_some() {
                self.guns[idx].aim_center = p;
            }
        }
    }

    /// How far off its cone's middle an aircraft at `p` is, if projector `idx` can turn that far: to one it picks (0),
    /// or while it charges and fires (1).
    fn in_air_cone(&self, origin: [f32; 3], idx: usize, p: [f32; 3], once: usize) -> Option<f32> {
        let (dx, dy) = (p[0] - origin[0], p[1] - origin[1]);
        let far = dx.hypot(dy);
        let reach = [self.shortest_shot(), self.class.range_max_320 * self.s];
        let rel = wrap_angle((-dx).atan2(dy) - self.cone_yaw(idx)).abs();
        let ok = (reach[0]..=reach[1]).contains(&far) && (p[2] - origin[2]).atan2(far) < STEEP && rel < AIR_CONE[once];
        ok.then_some(rel)
    }

    /// Now and then a shot is one at an aircraft: the one that will be furthest inside its cone when it fires. One of
    /// the big two always keeps its other projectors for the rest.
    fn pick_aircraft(&mut self, idx: usize, origin: [f32; 3]) -> Option<(TargetKind, Entity, [f32; 3], f32)> {
        let all = military::in_the_air();
        let taken = self.guns.iter().any(|g| g.state != GunState::Ready && g.kind == TargetKind::Aircraft);
        if all.is_empty() || taken || self.next_rand() > AT_AIRCRAFT {
            return None;
        }
        let charge_s = self.guns[idx].charge_s;
        let then = |l: &crate::flight::Lies| std::array::from_fn(|k| l.at[k] + l.vel[k] * charge_s);
        let mut good: Vec<_> = all.iter().filter_map(|(e, l)| self.in_air_cone(origin, idx, then(l), 0).map(|rel| (rel, *e, l.at))).collect();
        good.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (_, e, at) = good.into_iter().find(|(_, _, at)| !self.shot_blocked(origin, *at))?;
        Some((TargetKind::Aircraft, e, at, 0.0))
    }

    /// Where projector `idx`'s beam is aimed now, and where it ends if it meets nothing.
    fn beam_line(&self, origin: [f32; 3], g: &Projector, xy: [f32; 2], t: f32) -> ([f32; 3], [f32; 3]) {
        let mut aim = [xy[0], xy[1], g.aim_center[2]];
        if let Some(shot) = &g.air {
            let c = g.aim_center;
            let (dx, dy) = (c[0] - origin[0], c[1] - origin[1]);
            let (d, [across, up]) = (dx.hypot(dy).max(0.1), shot.off(t));
            aim = [c[0] - dy / d * across, c[1] + dx / d * across, c[2] + up];
        }
        let range = (self.class.range_max_320 * 1.18).hypot(80.0) * self.s;
        (aim, beam_end(origin, aim, g.ground, range))
    }

    /// Lets projector `idx`'s beam go: past its target, by as much as it misses.
    fn start_sweep(&mut self, idx: usize, origin: [f32; 3]) {
        let c = self.guns[idx].aim_center;
        self.guns[idx].ground = natives::surface(self.host, c[0], c[1], self.ground_z).top;
        if self.guns[idx].kind == TargetKind::Aircraft {
            let hits = self.next_rand() < GOOD_SHOT;
            let turn = self.next_rand() * std::f32::consts::TAU;
            // (Over the ground, whatever stands under it)
            let ground = self.guns[idx].ground.min(c[2] - SKY_M);
            let g = &mut self.guns[idx];
            (g.air, g.pass, g.ground) = (Some(sweep::AirShot::new(hits, turn)), Pass::default(), ground);
            self.set_hit(idx, origin, [c[0], c[1]], 0.0);
            return;
        }
        let most = match self.guns[idx].kind {
            TargetKind::Player => sweep::MISS_M,
            TargetKind::Vehicle | TargetKind::Ped => sweep::MISS_OTHERS_M,
            TargetKind::Ground | TargetKind::Aircraft => 0.0,
        };
        let miss = sweep::miss(self.guns[idx].sweep_turn, most, self.next_rand());
        let seed = self.next_rand();
        let g = &mut self.guns[idx];
        let sweep = Sweep::new([g.aim_center[0], g.aim_center[1]], g.pace.vel, g.sweep_axis, g.sweep_speed, g.sweep_short, g.sweep_half, miss, seed);
        g.sweep = Some(sweep);
        g.pass = Pass::default();
        self.set_hit(idx, origin, sweep.point(), 0.0);
    }

    /// What projector `idx`'s beam meets, `t` s after it was fired, over `xy` on the ground.
    fn set_hit(&mut self, idx: usize, origin: [f32; 3], xy: [f32; 2], t: f32) {
        let (aim, end) = self.beam_line(origin, &self.guns[idx], xy, t);
        let there = natives::probe_los(self.host, origin, end, self.rig.hull_handle());
        let g = &mut self.guns[idx];
        (g.hit, g.met) = ends_at(there, aim, end, g.ground);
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
    /// `clip` is the class's landing call or one of its hunting calls (`model::Sounds`): "horn_land" is
    /// the landing horn, "horn" a random hunting horn and "har_vox" a random Harbinger call (the script
    /// picks); the Destroyer has "des_land", "des_horn" and "des_call".
    /// Plays a clip at `pos`: in full up to `near` m away, gone at `far` (for one up to 320 m tall; the
    /// bigger they are, the further they are heard).
    fn say(&self, clip: &str, pos: [f32; 3], near: f32, far: f32, vol: f32) {
        emit_audio(self.host, clip, pos, near * (LOUD_NEAR * self.s).max(1.0), far * self.s.max(1.0), vol);
    }

    /// None of the Reapers has sounded its horn just now: with several out they take turns.
    fn horns_quiet() -> bool {
        HORN_AT.lock().unwrap_or_else(|e| e.into_inner()).is_none_or(|t| t.elapsed().as_secs_f32() >= HORN_TURN_S)
    }

    fn sound_horn(&mut self, clip: &str, ped_pos: [f32; 3], cfg: &Config, why: &str) {
        let hull = [self.world_pos[0], self.world_pos[1], self.world_pos[2] + 120.0 * self.s];
        emit_audio(self.host, clip, hull, HORN_NEAR_320 * self.s, HORN_FAR_320 * self.s, cfg.audio_volume * call_gain(clip));
        self.last_horn_t = self.clock_t;
        *HORN_AT.lock().unwrap_or_else(|e| e.into_inner()) = Some(std::time::Instant::now());
        let pdist = dist3(hull, ped_pos);
        if pdist < 650.0 * self.s {
            natives::shake_gameplay_cam(self.host, (1.0 - pdist / (650.0 * self.s)) * 0.55);
        }
        log::info(&format!("reaper: {} {clip} ({why}), {:.0} m from the player", self.tag, pdist));
    }

    fn hunt_clip(&mut self) -> &'static str {
        let clips = self.class.sounds.hunt;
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
            self.tag, pick.0, pick.2[0], pick.2[1], Self::horiz_dist(self.world_pos, pick.2), self.hunt_commit_s
        ));
        // A horn as each hunt begins, unless one sounded moments ago; then every 22-34 s
        if self.clock_t - self.last_horn_t >= HORN_MIN_GAP_S && Self::horns_quiet() {
            let clip = self.hunt_clip();
            self.sound_horn(clip, ped_pos, cfg, "hunt begins");
            self.horn_cooldown_t = 22.0 + 12.0 * self.next_rand();
        }
    }

    /// This Reaper as the others have to walk round it: where it comes down, until it has landed.
    fn walker(&self) -> Walker {
        let walking = self.phase == Phase::Patrol;
        let at = match self.phase {
            Phase::Patrol if self.gait.is_some() => self.walk_at,
            Phase::Spawning | Phase::OrbitDescend | Phase::LandedBrace => self.glide_touch,
            _ => [self.world_pos[0], self.world_pos[1]],
        };
        let habit = self.class.gait;
        Walker {
            at,
            yaw: self.world_yaw,
            want: self.want_yaw,
            speed: if walking { self.pace } else { 0.0 },
            turn_per_m: habit.turn_per_m_320 / self.s,
            tight: habit.tight,
            short: self.traffic.short(),
            s: self.s,
        }
    }

    /// A heading round the towers between this Reaper and `goal_yaw`, if any stand in the way.
    fn tower_detour(&mut self, dt: f32, cfg: &Config, goal_yaw: f32) -> Option<f32> {
        if !cfg.buildings {
            return None;
        }
        let _span = perf::span("steer");
        let target = if self.hunt_active { Self::horiz_dist(self.world_pos, self.hunt_pos) } else { f32::MAX };
        self.buildings.steer(self.host, dt, self.world_pos, goal_yaw, self.s, self.ground_z, self.class.tower_z_320 * self.s, target, self.probe_share)
    }

    /// What its feet come down on or run into.
    fn crush(&mut self, dt: f32, pose: &Pose) {
        let local = (self.class.anims)().foot_tips_local(pose, self.s);
        let mut tips = [None; 5];
        for &k in self.class.legs {
            tips[k] = Some(ReaperRig::reaper_local_to_world(self.world_pos, self.world_yaw, self.world_pitch_roll, local[k]));
        }
        let now = self.crusher.update(self.host, dt, tips, self.class.claw_r_320 * self.s, self.shape_id);
        self.crushed[0] += now.vehicles;
        self.crushed[1] += now.people;
        if now.vehicles + now.people > 0 {
            self.crush_at = now.at;
        }
        self.crush_log_t -= dt;
        if self.crushed != [0; 2] && self.crush_log_t <= 0.0 {
            self.crush_log_t = 5.0;
            let ([cars, people], at) = (std::mem::take(&mut self.crushed), self.crush_at);
            log::info(&format!("reaper: {} crushed {cars} vehicles and {people} people, the last at ({:.0},{:.0},{:.0})", self.tag, at[0], at[1], at[2]));
        }
    }

    /// Blast, crash sound and shake where a leg goes into a building.
    fn smash_buildings(&mut self, dt: f32, ped_pos: [f32; 3], cfg: &Config) {
        let Some(hit) = self.buildings.leg_impact(self.host, dt, &self.leg_caps, self.ground_z, self.class.step_on_320 * self.s) else { return };
        let d = dist3(hit.pos, ped_pos);
        // 40 = tank shell, 58 = breaching charge: masonry blasts rather than fireballs
        let (kind, scale) = if hit.first { (40, 2.6) } else { (58, 1.5) };
        natives::add_explosion(self.host, hit.pos, kind, scale, 0.0);
        let vol = if hit.first { 0.8 } else { 0.4 };
        self.say(self.class.sounds.step, hit.pos, 160.0, 1500.0, cfg.audio_volume * vol);
        let reach = 300.0 * self.s;
        if d < reach {
            natives::shake_gameplay_cam(self.host, (1.0 - d / reach) * if hit.first { 0.9 } else { 0.4 });
        }
        if hit.first {
            log::info(&format!(
                "reaper: {} leg hit a building at ({:.0},{:.0},{:.0}), {:.0} m from the player",
                self.tag, hit.pos[0], hit.pos[1], hit.pos[2], d
            ));
        }
    }

    /// Keeps the hunt target's position current and drops it when gone, too far or committed long enough.
    fn update_hunt(&mut self, dt: f32, ped: Entity, ped_pos: [f32; 3], cfg: &Config) {
        self.hunt_t += dt;
        if self.fights_player(cfg) {
            (self.hunt_active, self.hunt_kind, self.hunt_t) = (true, TargetKind::Player, 0.0);
        }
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

    /// Projector `idx` stops firing and cools down.
    fn end_burst(&mut self, idx: usize, cfg: &Config) {
        let jitter = (0.6 + 0.8 * self.next_rand()) * self.fight_haste();
        let g = &mut self.guns[idx];
        g.state = GunState::Ready;
        g.t = 0.0;
        g.afterburn = 1.0;
        g.cooldown_t = cfg.beam_interval_s.max(4.0) * jitter;
        g.target = [0, 0];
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
                    self.track_target(dt, idx, origin);
                    self.guns[idx].hit = self.guns[idx].comes_down();
                    let g = self.guns[idx];
                    let progress = (g.t / g.charge_s).clamp(0.0, 1.0);
                    let pulse = 0.85 + 0.15 * (g.t * 24.0).sin();
                    let power = if g.charged { CHARGED_GAIN } else { 1.0 };
                    natives::draw_light(self.host, origin, 255, 28, 36, 220.0 * power, (420.0 + 1850.0 * progress) * pulse * power);
                    let pre = g.prelock();
                    if pre > 0.01 && g.kind != TargetKind::Aircraft {
                        natives::draw_light(
                            self.host,
                            [g.hit[0], g.hit[1], g.hit[2] + 4.0],
                            255, 36, 28,
                            65.0 + 55.0 * pre,
                            (220.0 + 620.0 * pre) * pulse,
                        );
                    }
                    if dist3(origin, ped_pos) < 520.0 * self.s && progress > 0.45 {
                        natives::shake_gameplay_cam(self.host, (progress - 0.45) * 0.35 * power);
                    }
                    // A charged shot waits until it has planted its feet and drawn back
                    let ready = g.t >= g.charge_s && (!g.charged || self.lunge_t >= LUNGE_BACK_S);
                    if ready && self.shot_blocked(origin, g.aim_center) {
                        // The target moved behind a leg or another Reaper while charging: stand down instead of
                        // firing through it
                        let name = g.name;
                        let gm = &mut self.guns[idx];
                        gm.state = GunState::Ready;
                        gm.t = 0.0;
                        gm.afterburn = 0.6;
                        gm.cooldown_t = 0.75;
                        gm.target = [0, 0];
                        self.note_leg_block(&format!("{name} projector stands down"));
                    } else if ready {
                        self.start_sweep(idx, origin);
                        let gm = &mut self.guns[idx];
                        gm.state = GunState::Firing;
                        gm.t = 0.0;
                        gm.explosion_tick_t = 0.0;
                        gm.explosion_seq = 0;
                        gm.clip_again = 0;
                        gm.blocked_t = 0.0;
                        gm.last_clear_hit = gm.hit;
                        let first = gm.hit;
                        let name = gm.name;
                        self.shots_left = if g.charged { self.shots_until_charged() } else { self.shots_left - 1 };
                        let what = if g.charged { "charged shot" } else { "projector" };
                        let len = Self::horiz_dist(origin, first).hypot(first[2] - origin[2]);
                        log::info(&format!(
                            "reaper: {} {name} {what} fires: muzzle ({:.1}, {:.1}, {:.1}) -> ({:.1}, {:.1}, {:.1}), {len:.0} m",
                            self.tag, origin[0], origin[1], origin[2], first[0], first[1], first[2]
                        ));
                        let clips = if g.charged { self.class.sounds.charged_fire } else { self.class.sounds.fire };
                        for clip in clips {
                            self.say(clip, origin, 260.0, 2400.0, cfg.audio_volume * power);
                        }
                        natives::force_lightning_flash(self.host);
                        if self.guns[idx].met {
                            natives::add_explosion(self.host, first, 0, 3.6 * power, 1.1);
                        }
                        if let Some(c) = self.class.charged.as_ref().filter(|_| g.charged) {
                            // It lands with a ring of blasts, and the ground shakes a long way off
                            for i in 0..CHARGED_RING {
                                let a = i as f32 / CHARGED_RING as f32 * std::f32::consts::TAU;
                                let r = CHARGED_RING_320 * self.s;
                                natives::add_explosion(self.host, [first[0] + a.cos() * r, first[1] + a.sin() * r, first[2]], 2, 1.9 * c.blast, 0.4);
                            }
                            let d = dist3(first, ped_pos).min(dist3(origin, ped_pos));
                            natives::shake_gameplay_cam(self.host, 1.8 * (1.0 - d / 900.0).max(0.0));
                        }
                    }
                }
                GunState::Firing => {
                    self.track_target(dt, idx, origin);
                    let g = self.guns[idx];
                    // Fired on the move, it can walk past its target or turn away from it round a tower
                    if self.class.bow_gun && !g.charged {
                        let (dx, dy) = (g.hit[0] - origin[0], g.hit[1] - origin[1]);
                        let off_bow = wrap_angle((-dx).atan2(dy) - self.world_yaw).abs();
                        let most = if g.air.is_some() { AIR_CONE[1] } else { MOVING_SHOT_MAX_RAD };
                        if off_bow > most || dx.hypot(dy) < MOVING_SHOT_MIN_320 * self.s {
                            log::info(&format!(
                                "reaper: {} breaks off its shot after {:.1} s: the target is {:.0} deg off its bow, {:.0} m away",
                                self.tag, g.t, off_bow.to_degrees(), dx.hypot(dy)
                            ));
                            self.guns[idx].t = g.fire_s;
                            self.end_burst(idx, cfg);
                            continue;
                        }
                    }
                    let [x, y] = match &mut self.guns[idx].sweep {
                        Some(s) => s.step(dt, g.pace.vel),
                        None => [g.aim_center[0], g.aim_center[1]],
                    };
                    self.set_hit(idx, origin, [x, y], g.t);
                    let hit = self.guns[idx].hit;
                    // Another Reaper walked into the beam: it ends on its hull
                    let other = crate::shape::first_other(self.shape_id, origin, hit);
                    let leg = self.beam_blocked(origin, hit);
                    let hit = if leg || other.is_some() {
                        // The sweep or the target crossed behind a leg: hold the beam at the last clear
                        // point (the leg's edge) instead of firing through it. Only if the line stays
                        // blocked for over 1.2 s (target walked behind the leg, or another Reaper stands in
                        // the way) does the burst end.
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
                            self.note_leg_block(&format!("{name} projector ends its burst (target behind {})", if leg { "a leg" } else { "another Reaper" }));
                            continue;
                        }
                        other.filter(|_| !leg).unwrap_or(self.guns[idx].last_clear_hit)
                    } else {
                        let gm = &mut self.guns[idx];
                        gm.blocked_t = 0.0;
                        gm.last_clear_hit = hit;
                        hit
                    };
                    self.guns[idx].hit = hit;
                    // (Held at a leg's edge, it is where it was)
                    let met = if leg { g.met } else { self.guns[idx].met || other.is_some() };
                    self.guns[idx].met = met;
                    for (e, l) in military::in_the_air() {
                        if seg_seg_dist(l.at, l.at, origin, hit) < MEETS_M {
                            log::info(&format!("reaper: {}'s beam meets an aircraft, {:.0} m away", self.tag, dist3(origin, l.at)));
                            military::struck(self.host, e);
                            if e == g.target {
                                self.guns[idx].t = g.t.max(g.fire_s - MET_S);
                            }
                        }
                    }
                    if let Some(every) = self.class.sounds.fire_again_s.filter(|_| !g.charged) {
                        // Not in the last second, where it would outlast the beam
                        if (g.t / every) as u32 > g.clip_again && g.fire_s - g.t >= 1.0 {
                            self.guns[idx].clip_again += 1;
                            for clip in self.class.sounds.fire {
                                self.say(clip, origin, 260.0, 2400.0, cfg.audio_volume);
                            }
                        }
                    }

                    if let Some(rip) = self.class.sounds.rip.filter(|_| met && self.clock_t >= self.rip_at) {
                        self.rip_at = self.clock_t + RIP_S;
                        self.say(rip, hit, 200.0, 1800.0, cfg.audio_volume * 0.7);
                    }

                    let flicker = 0.88 + 0.12 * (self.clock_t * 47.0 + idx as f32 * 1.7).sin();
                    let blast = self.class.charged.as_ref().filter(|_| g.charged).map_or(1.0, |c| c.blast);
                    natives::draw_light(self.host, origin, 255, 34, 48, 250.0 * blast, 2300.0 * flicker * blast);
                    if met {
                        natives::draw_light(self.host, [hit[0], hit[1], hit[2] + 5.0], 255, 70, 28, 195.0 * blast, 2600.0 * flicker * blast);
                    }

                    let gm = &mut self.guns[idx];
                    gm.explosion_tick_t -= dt;
                    if gm.explosion_tick_t <= 0.0 && met {
                        gm.explosion_tick_t = EXPLOSION_STEP_S;
                        gm.explosion_seq = gm.explosion_seq.wrapping_add(1);
                        let seq = gm.explosion_seq;
                        let exp_type = match seq % 3 {
                            0 => 0,
                            1 => 2,
                            _ => 3,
                        };
                        let scale = blast * if (seq % 3) == 0 { 2.8 } else { 1.9 };
                        natives::add_explosion(self.host, hit, exp_type, scale, 0.55);
                        let d_hit = dist3(hit, ped_pos);
                        let far = 360.0 * blast;
                        if d_hit < far {
                            natives::shake_gameplay_cam(self.host, (1.0 - d_hit / far) * 0.8 * blast);
                        }
                    }

                    let ends = g.t >= g.fire_s;
                    let width = self.class.model.charged_beam.filter(|_| g.charged).map_or(1.0, |b| b.width);
                    harm::beam(self.host, &mut self.guns[idx].pass, &self.tag, origin, hit, width, ends);
                    if ends {
                        self.end_burst(idx, cfg);
                    }
                }
            }
        }
    }

    fn has_los(&self, cam: [f32; 3], world_pt: [f32; 3]) -> bool {
        !self.sight_blocked_by_legs(cam, world_pt) && self.world_los(cam, world_pt)
    }

    /// Nothing in the game world stands between the camera and `world_pt`.
    fn world_los(&self, cam: [f32; 3], world_pt: [f32; 3]) -> bool {
        // Own parts block too, except within 8 m x scale of the point (a projector's or eye's housing)
        short_of(cam, world_pt).is_none_or(|end| natives::sight_clear(self.host, cam, end, 8.0 * self.s))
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
        // Points behind the camera are dropped first: GET_SCREEN_COORD_FROM_WORLD_COORD can answer
        // for them with a mirrored position, which drew a stray line pointing away from the real beam
        // whenever the beam ran past the camera (seen 2026-12-22 with a camera in front of the Destroyer).
        // 33 samples of it, the on-screen ones tested against the Reapers and the far map, which costs
        // little. Rays (dear) are only cast along what that leaves in view: its ends and every 4th
        // sample, and to find where it changes between two that differ.
        let cam_fwd = natives::get_final_rendered_cam_rot(self.host).map(|rot| {
            let (pitch, yaw) = (rot[0], rot[2]);
            [-yaw.sin() * pitch.cos(), yaw.cos() * pitch.cos(), pitch.sin()]
        });
        let host = self.host;
        let to_screen = |p: [f32; 3]| -> Option<[f32; 2]> {
            if let Some(f) = cam_fwd {
                if (p[0] - cam[0]) * f[0] + (p[1] - cam[1]) * f[1] + (p[2] - cam[2]) * f[2] < 0.5 {
                    return None;
                }
            }
            natives::world_to_screen(host, p)
        };
        const N: usize = 33;
        const RAY: usize = 4;
        let step = 1.0 / ((N - 1) as f32);
        let at = |t: f32| [lerp(proj[0], hit[0], t), lerp(proj[1], hit[1], t), lerp(proj[2], hit[2], t)];
        let mut scr: [Option<[f32; 2]>; N] = [None; N];
        for (k, v) in scr.iter_mut().enumerate() {
            *v = to_screen(at(k as f32 * step));
        }
        let own = 8.0 * self.s;
        let big = |p: [f32; 3]| short_of(cam, p).is_none_or(|end| natives::clear_of_big_things(host, cam, end, own));
        let ray = |p: [f32; 3]| {
            !self.sight_blocked_by_legs(cam, p) && short_of(cam, p).is_none_or(|end| natives::ray_clear(host, cam, end, own))
        };
        let open: [bool; N] = std::array::from_fn(|k| scr[k].is_some() && big(at(k as f32 * step)));
        let mut los = [false; N];
        let mut k = 0;
        while k < N {
            if !open[k] {
                k += 1;
                continue;
            }
            let end = (k..N).take_while(|&i| open[i]).last().unwrap_or(k);
            los[k] = ray(at(k as f32 * step));
            while k < end {
                let next = (k + RAY).min(end);
                los[next] = ray(at(next as f32 * step));
                let (mut a, mut b) = (k, next);
                while los[k] != los[next] && b - a > 1 {
                    let mid = (a + b) / 2;
                    if ray(at(mid as f32 * step)) == los[k] { a = mid } else { b = mid }
                }
                for i in k + 1..next {
                    los[i] = if i <= a { los[k] } else { los[next] };
                }
                k = next;
            }
            k += 1;
        }
        // Every continuous visible run (on screen and unoccluded), longest first, up to `MAX_RUNS`: the beam
        // can leave the projector, pass behind a leg and come out again, and then pass behind towers.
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
        runs.truncate(MAX_RUNS);
        // What a run ends at
        #[derive(Clone, Copy, PartialEq)]
        enum End {
            Screen,
            Big,
            Ray,
        }
        let ends_at = |k: usize| if scr[k].is_none() { End::Screen } else if !open[k] { End::Big } else { End::Ray };
        // (t at the run's end, t of the neighbour outside it and what hides that)
        type Edge = (f32, Option<(f32, End)>);
        let mut spans: Vec<(Edge, Edge)> = Vec::new();
        for &(k0, k1) in &runs {
            let t0 = k0 as f32 * step;
            let t1 = k1 as f32 * step;
            let n0 = if k0 > 0 { Some((t0 - step, ends_at(k0 - 1))) } else { None };
            let n1 = if k1 + 1 < N { Some((t1 + step, ends_at(k1 + 1))) } else { None };
            spans.push(((t0, n0), (t1, n1)));
        }
        if spans.is_empty() {
            if let Some(fwd) = cam_fwd {
                // Camera close to the beam, looking across it: no sample landed on screen. Try the beam
                // point nearest the camera's forward ray.
                let far = [cam[0] + fwd[0] * 4000.0, cam[1] + fwd[1] * 4000.0, cam[2] + fwd[2] * 4000.0];
                let (tc, _, _) = seg_seg_closest(proj, hit, cam, far);
                if to_screen(at(tc)).is_some() && self.has_los(cam, at(tc)) {
                    let n0 = if tc > 0.0 { Some(((tc - step).max(0.0), End::Screen)) } else { None };
                    let n1 = if tc < 1.0 { Some(((tc + step).min(1.0), End::Screen)) } else { None };
                    spans.push(((tc, n0), (tc, n1)));
                }
            }
        }
        // Bisect each open end towards its outside neighbour, by the test that hid that one
        let refine = |(t_in, n): Edge| -> (f32, bool) {
            let Some((t_out, end)) = n else { return (t_in, false) };
            let (mut lo, mut hi) = (t_in, t_out);
            for _ in 0..if end == End::Ray { 3 } else { 5 } {
                let mid = (lo + hi) * 0.5;
                let p = at(mid);
                let ok = to_screen(p).is_some()
                    && match end {
                        End::Screen => true,
                        End::Big => big(p),
                        End::Ray => ray(p),
                    };
                if ok { lo = mid; } else { hi = mid; }
            }
            (lo, end == End::Screen)
        };
        let mut segs: Vec<BeamSeg2D> = Vec::new();
        for (e0, e1) in spans {
            let ((t0, ext0), (t1, ext1)) = (refine(e0), refine(e1));
            let p0 = at(t0);
            let p1 = at(t1);
            let (Some(a_raw), Some(b_raw)) = (to_screen(p0), to_screen(p1)) else {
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
            for (i, seg) in segs.iter().skip(1).take(MAX_RUNS - 1).enumerate() {
                s.extra[i] = *seg;
                s.extra_count = i + 1;
            }
        }
        s
    }

    fn build_visual_fx(&self, origins: [[f32; 3]; MAX_GUNS], pose: &Pose, dt: f32) -> VisualFxData {
        let mut fx = VisualFxData {
            clock_t: self.clock_t,
            scale: self.s,
            muzzle_flare: self.class.muzzle_flare,
            beam_r_m: crate::model::BEAM_R_M,
            ..Default::default()
        };
        let cam = natives::get_gameplay_cam_coord(self.host).unwrap_or(self.world_pos);

        // 1. Destroyer-style crimson/white-pink beam + projector bloom per projector (LOS-tested!)
        for idx in 0..self.guns.len() {
            let g = &self.guns[idx];
            let glow = g.glow().max(self.open_core_glow());
            let firing = g.state == GunState::Firing;
            let prelock = g.prelock();
            let mut s = BeamStream2D::default();
            if glow > 0.01 || firing || prelock > 0.01 {
                s = self.build_stream_2d(cam, origins[idx], g.hit, firing || prelock > 0.01);
                if firing {
                    let hit = at_the_surface(origins[idx], g.hit);
                    s.hit_dist_m = dist3(cam, hit).max(1.0);
                    // Test 3 m above the impact: the hit point sits on the surface, so a ray to it grazes
                    // the ground at low camera angles and hid the impact orb
                    let hit_up = [hit[0], hit[1], hit[2] + 3.0];
                    if let Some([sx, sy]) = natives::world_to_screen(self.host, hit) {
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
            s.width = self.class.model.charged_beam.filter(|_| g.charged).map_or(1.0, |b| b.width);
            s.charge = if g.state == GunState::Charging { (g.t / g.charge_s).clamp(0.0, 1.0) } else { 0.0 };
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
                Command::SpawnPatrol => self.start_spawn(ped_pos, ped_hdg, &cfg, false, None),
                Command::SpawnStatic => self.start_spawn(ped_pos, ped_hdg, &cfg, true, None),
                // Sent away it takes off; asked again, or not on its feet yet, it is just gone
                Command::Despawn if self.phase == Phase::Wreck && !self.wreck_fades() => self.clear_wreck(),
                Command::Despawn if self.leave_soon || !matches!(self.phase, Phase::Patrol | Phase::LandedBrace | Phase::Reeling) => self.despawn_now(),
                Command::Despawn => {
                    log::info(&format!("reaper: {} is sent away", self.tag));
                    self.leave(false);
                }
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
                Command::TriggerCharged => {
                    self.force_fire = true;
                    self.force_charged = self.class.charged.is_some();
                }
            }
        }

        if self.phase == Phase::Inactive {
            crate::object_spawn::collect_abandoned(self.host);
            return;
        }

        // It leaves once its shot is over and it stands on all its feet
        let on_its_feet = self.gait.as_ref().is_none_or(|g| g.swinging() == 0);
        self.leave_t = if self.leave_soon && self.phase == Phase::Patrol { self.leave_t + dt } else { 0.0 };
        if self.leave_t > 0.0 && (on_its_feet || self.leave_t > STAND_WAIT_S) && self.lunge_t <= 0.0 && self.guns.iter().all(|g| g.state == GunState::Ready) {
            self.take_off();
            if Self::horns_quiet() {
                let clip = self.hunt_clip();
                self.sound_horn(clip, ped_pos, &cfg, "leaving");
            }
        }

        let hull_ready = self.rig.ensure_spawned(self.host, ped_pos, dt, cfg.solid_body && !matches!(self.phase, Phase::TakeOff));
        self.clock_t += dt;
        self.idle_t += dt;
        self.phase_t += dt;
        self.touchdown_flash_t = (self.touchdown_flash_t - dt * 0.75).max(0.0);

        self.stomp_recoil = lerp(self.stomp_recoil, 0.0, (dt * 2.4).min(1.0));
        self.stomp_roll_kick = lerp(self.stomp_roll_kick, 0.0, (dt * 2.2).min(1.0));
        self.stomp_audio_cd = (self.stomp_audio_cd - dt).max(0.0);

        let target_ground_z = self.ground_z + cfg.hover_clearance_m;
        let mut pose: Pose;

        match self.phase {
            Phase::Inactive => return,
            Phase::Spawning => {
                let bank = (self.class.anims)();
                pose = if self.want_static { bank.sample_idle(0.0, self.s) } else { bank.sample_landing(self.s) };
                // The first spawn of a session registers the models over a few seconds; the wait
                // for the parts starts after that
                if crate::maptypes::registering() {
                    self.phase_t = 0.0;
                }
                // Up to 8 s, or 0.1 s a part for the big rigs (124 parts at 2 km)
                let wait_s = (0.1 * self.rig.part_count() as f32).max(8.0);
                if hull_ready && (self.rig.all_ready() || self.phase_t > wait_s) {
                    self.rig.reveal(self.host);
                    self.check_t = 0.0;
                    if cfg.attach_parts {
                        self.rig.attach_parts();
                    }
                    if self.want_static {
                        self.phase = Phase::StaticPreview;
                    } else {
                        self.phase = Phase::OrbitDescend;
                        natives::force_lightning_flash(self.host);
                    }
                    self.phase_t = 0.0;
                    log::info(&format!(
                        "reaper: {} rig ready ({}/{} parts), entering {:?}",
                        self.tag,
                        self.rig.ready_count(),
                        self.rig.part_count(),
                        self.phase
                    ));
                }
            }
            Phase::TakeOff => match self.fly_off(dt) {
                Some(p) if self.fade_away(&p) => pose = p,
                _ => {
                    self.remove(true);
                    return;
                }
            },
            Phase::Reeling | Phase::Wreck => {
                let there = self.hurt_effects(dt, &cfg);
                match self.reel(dt, &cfg) {
                    Some(p) if there => pose = p,
                    _ => {
                        self.despawn_now();
                        return;
                    }
                }
            }
            Phase::StaticPreview => {
                self.world_pos[2] = target_ground_z;
                self.world_pitch_roll = [0.0, 0.0];
                pose = (self.class.anims)().sample_idle(self.idle_t, self.s);
            }
            Phase::OrbitDescend if self.class.glide_landing => {
                let Some((v, p)) = self.glide.as_ref().map(|g| {
                    let v = g.speed(self.glide_d);
                    let d = (self.glide_d - v * dt).max(0.0);
                    self.glide_d = if d <= 0.3 { 0.0 } else { d };
                    (v, g.way_in(self.glide_d))
                }) else {
                    self.despawn_now();
                    return;
                };
                self.glide_put(target_ground_z, p);
                let unfold_t = p.unfold;
                let bank = (self.class.anims)();
                let idle_pose = bank.sample_idle(self.idle_t, self.s);
                // Head, mouth and claws keep their idle motion in flight; the legs ride the body
                pose = match bank.sample_unfold_on(unfold_t, self.s, &idle_pose) {
                    Some(unfold_pose) => {
                        anim::blend_pose(&unfold_pose, &idle_pose, ((unfold_t - 0.92) / 0.08).clamp(0.0, 1.0))
                    }
                    None => anim::blend_pose(&bank.sample_landing(self.s), &idle_pose, unfold_t),
                };
                if !self.landing_horn_done && unfold_t > 0.0 {
                    self.landing_horn_done = true;
                    self.sound_horn(self.class.sounds.land, ped_pos, &cfg, "landing");
                }
                if self.glide_d == 0.0 {
                    // Hind feet down (the front ones follow once it has derotated, in LandedBrace)
                    self.phase = Phase::LandedBrace;
                    self.phase_t = 0.0;
                    self.glide_front_done = false;
                    self.say(self.class.sounds.touchdown, self.world_pos, 240.0, 1800.0, cfg.audio_volume * 0.75);
                    natives::shake_gameplay_cam(self.host, 0.9);
                    log::info(&format!(
                        "reaper: {} glided in, hind feet down at {:.0} m/s -> LandedBrace",
                        self.tag, v
                    ));
                }
            }
            Phase::OrbitDescend => {
                let remaining = (self.world_pos[2] - target_ground_z).max(0.0);
                let descent_speed = (remaining * 0.24 + 12.0 * self.s).clamp(12.0 * self.s, 44.0 * self.s);
                self.world_pos[2] = (self.world_pos[2] - descent_speed * dt).max(target_ground_z);

                let unfold_t = smoothstep(1.0 - (remaining / (145.0 * self.s)).clamp(0.0, 1.0));
                let bank = (self.class.anims)();
                let idle_pose = bank.sample_idle(self.idle_t, self.s);
                pose = match bank.sample_unfold(unfold_t, self.s) {
                    // Destroyer: the legs unfold joint by joint from the flight fold (the clip ends on
                    // idle frame 0), then ease into the live idle over the last 20%
                    Some(unfold_pose) => {
                        anim::blend_pose(&unfold_pose, &idle_pose, ((unfold_t - 0.8) / 0.2).clamp(0.0, 1.0))
                    }
                    None => anim::blend_pose(&bank.sample_landing(self.s), &idle_pose, unfold_t),
                };
                self.world_pitch_roll = [0.0, 0.0];
                // The landing horn as the legs start to unfold
                if !self.landing_horn_done && remaining <= 145.0 * self.s {
                    self.landing_horn_done = true;
                    self.sound_horn(self.class.sounds.land, ped_pos, &cfg, "landing");
                }

                if remaining <= 0.6 {
                    self.world_pos[2] = target_ground_z;
                    self.stomp_recoil = -4.2;
                    self.phase = Phase::LandedBrace;
                    self.phase_t = 0.0;
                    self.say(self.class.sounds.touchdown, self.world_pos, 260.0, 2200.0, cfg.audio_volume);
                    natives::shake_gameplay_cam(self.host, 1.6);
                    natives::force_lightning_flash(self.host);
                    log::info(&format!("reaper: {} touchdown complete -> LandedBrace (BioWare SOV_Idle)", self.tag));
                }
            }
            Phase::LandedBrace => {
                if self.class.glide_landing {
                    // Derotation onto its front feet, then crouch, nose dip and wobble, sliding on over
                    // its pinned feet (the legs take it)
                    let side = if (self.glide_touch[0] + self.glide_touch[1]).rem_euclid(2.0) < 1.0 { 1.0 } else { -1.0 };
                    if let Some(p) = self.glide.as_ref().map(|g| g.brace(self.phase_t, side)) {
                        self.glide_put(target_ground_z, p);
                    }
                    if !self.glide_front_done && self.phase_t >= glide::DEROT_S {
                        self.glide_front_done = true;
                        self.say(self.class.sounds.touchdown, self.world_pos, 260.0, 2200.0, cfg.audio_volume);
                        natives::shake_gameplay_cam(self.host, 1.6);
                        natives::force_lightning_flash(self.host);
                        log::info(&format!("reaper: {} front feet down", self.tag));
                    }
                } else {
                    self.world_pos[2] = lerp(self.world_pos[2], target_ground_z + self.stomp_recoil, (dt * 3.5).min(1.0));
                    self.world_pitch_roll = [0.0, 0.0];
                }
                pose = (self.class.anims)().sample_idle(self.idle_t, self.s);
                let brace_s = if self.class.glide_landing { glide::BRACE_S } else { 3.0 };
                if self.phase_t >= brace_s {
                    self.phase = Phase::Patrol;
                    self.phase_t = 0.0;
                    self.walk_blend = 0.0;
                    log::info("reaper: entering foot-pinned step-turning BioWare SOV_Walk patrol");
                    storm_landed(self.host, 1 << self.index, self.tag);
                }
            }
            Phase::Patrol => {
                let bank = (self.class.anims)();
                let speed_scale = match self.class.walk_rate {
                    None => (cfg.patrol_speed_mps / bank.base_walk_320).clamp(0.5, 4.0),
                    // Its own pace, scaled by patrol_speed_mps against the 2.4 m/s default
                    Some(r) => (r * cfg.patrol_speed_mps / 2.4).clamp(0.25, 2.0),
                };
                // Hemmed in by towers on every heading: slow right down while it turns out of them
                // (walk and ground speed scale together, so the feet stay pinned)
                self.boxed_w = lerp(self.boxed_w, if self.buildings.boxed_in() { 1.0 } else { 0.0 }, (dt * 1.5).min(1.0));
                let speed_scale = speed_scale * (1.0 - 0.65 * self.boxed_w);
                // For a charged shot it eases into its idle (walk and ground speed together, so its feet
                // stay where they are) until the shot is over and it has straightened up, then walks on
                let halt = self.lunge_t > 0.0 || self.guns.iter().any(Projector::heavy);
                // It also stands to let another Reaper by, and while it fights somebody it faces
                let stance = self.stance(dt, ped_pos, &cfg);
                let halt = halt || self.traffic.waiting() || self.leave_soon || stance == Some(Stance::Hold);
                let (walk_to, walk_rate) = if halt { (0.0, 1.6) } else { (1.0, 0.65) };
                self.walk_blend = lerp(self.walk_blend, walk_to, (dt * walk_rate).min(1.0));

                // The planned walk paces itself by its feet (`gait.rs`)
                let mut step = 0.0;
                if self.gait.is_none() {
                    self.start_gait(bank, &cfg);
                }
                let full = self.gait.as_ref().map_or(0.0, |g| g.pace(speed_scale / bank.walk_duration_s()));
                self.pace = if halt { 0.0 } else { full };
                let me = Walker { speed: full, ..self.walker() };
                if let Some(g) = &mut self.gait {
                    // Short strides where another Reaper leaves it little room, and to turn away from one
                    // (nor does it leave the place where it fights)
                    g.room = if stance.is_some() || self.traffic.turning_short(self.world_yaw) { 0.0 } else { traffic::room_ahead(&me, &self.walkers) };
                    step = g.advance(dt, speed_scale * self.walk_blend / bank.walk_duration_s(), halt).travel;
                    self.walk_t = g.phase * bank.walk_duration_s();
                }
                let walk_pose = bank.sample_walk(self.walk_t, self.s);
                let idle_pose = (self.class.anims)().sample_idle(self.idle_t, self.s);
                pose = anim::blend_pose(&idle_pose, &walk_pose, self.walk_blend);

                {
                    let _span = perf::span("hunt");
                    self.update_hunt(dt, ped, ped_pos, &cfg);
                }
                // Where it wants to go and how fast it may turn: after the hunt target, else on patrol. Then
                // round any other Reaper or tower in the way, turning twice as fast.
                let turn_fast = (step * self.class.turn_rate / (100.0 * self.s)).min(0.06 * self.class.turn_rate * dt);
                // Firing straight ahead on the move, it walks at what it is shooting; at the ground, only
                // if that would be left too far to one side
                let aim_yaw = self.guns.iter().find(|g| self.class.bow_gun && g.state != GunState::Ready).and_then(|g| {
                    let (tx, ty) = (g.aim_center[0] - self.world_pos[0], g.aim_center[1] - self.world_pos[1]);
                    let yaw = (-tx).atan2(ty);
                    (g.target != [0, 0] || wrap_angle(yaw - self.world_yaw).abs() > MOVING_SHOT_SLACK_RAD).then_some(yaw)
                });
                let mut want: Option<(f32, f32)> = None;
                if let Some(stance) = stance {
                    if let Stance::Face(yaw) = stance {
                        want = Some((yaw, turn_fast));
                    }
                } else if let Some(yaw) = aim_yaw {
                    want = Some((yaw, turn_fast));
                } else if self.hunt_active {
                    // Engage: close to ~240 m (inside both projector ranges), then hold an arc that keeps
                    // the target in front; swing aside if it gets under the hull, then come back round.
                    let tx = self.hunt_pos[0] - self.world_pos[0];
                    let ty = self.hunt_pos[1] - self.world_pos[1];
                    let d = (tx * tx + ty * ty).sqrt().max(1.0);
                    let bearing = (-tx).atan2(ty);
                    // Each class keeps the target `hunt_offset` off the bow from 450 m in, inside the cone
                    // on that side (Sovereign's: 2 deg across to 26 out on the left, 4 across to 24 out on the right).
                    let offset = if d > 450.0 * self.s {
                        0.0
                    } else if d < self.class.swing_aside_320 * self.s {
                        self.patrol_orbit_sign * 1.25
                    } else {
                        self.patrol_orbit_sign * self.class.hunt_offset
                    };
                    want = Some((wrap_angle(bearing + offset), turn_fast));
                } else if cfg.follow_player_district {
                    let to_px = ped_pos[0] - self.world_pos[0];
                    let to_py = ped_pos[1] - self.world_pos[1];
                    let p_dist = (to_px * to_px + to_py * to_py).sqrt().max(1.0);
                    let to_player_yaw = (-to_px).atan2(to_py);
                    let radius = (cfg.patrol_radius_m * self.s).max(240.0 * self.s);
                    let radial_bias = ((radius - p_dist) / (140.0 * self.s)).clamp(-0.65, 0.75);
                    let tangent_offset = self.patrol_orbit_sign * (0.95 + radial_bias * 0.55);
                    let max_turn = (step * self.class.turn_rate / (135.0 * self.s)).min(0.038 * self.class.turn_rate * dt);
                    want = Some((wrap_angle(to_player_yaw + tangent_offset), max_turn));
                }
                let goal = want.map_or(self.world_yaw, |w| w.0);
                let detour = self.tower_detour(dt, &cfg, goal);
                let me = Walker { yaw: self.world_yaw, ..me };
                let see = |yaw: f32| if cfg.buildings { self.buildings.open(yaw) } else { 1.0 };
                let before = self.traffic.way();
                let way = self.traffic.choose(dt, &me, &self.walkers, goal, &see);
                match way {
                    Way::Turn { yaw, .. } => want = Some((yaw, turn_fast * 2.0)),
                    Way::Free | Way::Wait => want = detour.filter(|_| stance.is_none()).map(|d| (d, turn_fast * 2.0)).or(want),
                }
                self.want_yaw = want.map_or(self.world_yaw, |w| w.0);
                self.way_log_t -= dt;
                if way.what() != before.what() && (self.way_log_t <= 0.0 || way == Way::Wait) {
                    self.way_log_t = 4.0;
                    let near = self.walkers.iter().map(|o| (o.at[0] - me.at[0]).hypot(o.at[1] - me.at[1])).fold(f32::MAX, f32::min);
                    log::info(&format!("reaper: {} {} (the nearest other Reaper is {near:.0} m off)", self.tag, way.what()));
                }
                let mut turned = 0.0;
                if let Some((want_yaw, max_turn)) = want {
                    let dyaw = wrap_angle(want_yaw - self.world_yaw);
                    turned = match &self.gait {
                        Some(g) => g.turn_by(dyaw, step),
                        None => dyaw.clamp(-max_turn, max_turn),
                    };
                    self.world_yaw = wrap_angle(self.world_yaw + turned);
                }

                let fx = -self.world_yaw.sin();
                let fy = self.world_yaw.cos();
                self.walk_at = [self.walk_at[0] + fx * step, self.walk_at[1] + fy * step];
                self.walk_planned(dt, step, turned, halt, ped_pos, &cfg);

                if self.class.spine_lights {
                    let spine_hi = ReaperRig::reaper_local_to_world(self.world_pos, self.world_yaw, self.world_pitch_roll, [0.0, -14.0 * self.s, 210.0 * self.s]);
                    let spine_lo = ReaperRig::reaper_local_to_world(self.world_pos, self.world_yaw, self.world_pitch_roll, [0.0, -2.0 * self.s, 128.0 * self.s]);
                    natives::draw_light(self.host, spine_hi, 75, 115, 255, 130.0 * self.s, 240.0);
                    natives::draw_light(self.host, spine_lo, 75, 115, 255, 110.0 * self.s, 180.0);
                }

                let hull_world = [self.world_pos[0], self.world_pos[1], self.world_pos[2] + 120.0 * self.s];
                // Periodic horn while hunting (every 22-34 s)
                if self.hunt_active {
                    self.horn_cooldown_t -= dt;
                    if self.horn_cooldown_t <= 0.0 && Self::horns_quiet() {
                        self.horn_cooldown_t = 22.0 + 12.0 * self.next_rand();
                        let clip = self.hunt_clip();
                        self.sound_horn(clip, ped_pos, &cfg, "hunting");
                    }
                }
                self.servo_cooldown_t -= dt;
                if self.servo_cooldown_t <= 0.0 {
                    let [least, most] = self.class.sounds.servo_s;
                    self.servo_cooldown_t = least + (most - least) * self.next_rand();
                    self.say(self.class.sounds.servo, hull_world, 180.0, 1200.0, cfg.audio_volume * self.class.sounds.servo_gain);
                }

            }
        }

        // 1. Probe exact terrain Z directly under every animated foot bottom
        let legs = self.class.legs;
        let bank = (self.class.anims)();
        self.graft_fire_head(dt, &mut pose, bank);
        self.lunge(dt, &mut pose, bank);
        let tips_local = bank.foot_tips_local(&pose, self.s);
        if cfg.buildings && self.phase == Phase::Patrol {
            let feet: Vec<[f32; 3]> = legs
                .iter()
                .map(|&k| ReaperRig::reaper_local_to_world(self.world_pos, self.world_yaw, self.world_pitch_roll, tips_local[k]))
                .collect();
            self.buildings.report_collision(self.host, dt, self.tag, &feet);
        }
        // One foot at a time, each every `FOOT_PROBE_S`: all of them in one frame was a spike. (The
        // planned walk knows what its feet stand on.)
        let walking = self.phase == Phase::Patrol;
        let foot_gap = FOOT_PROBE_S / legs.len() as f32;
        self.ground_probe_t = (self.ground_probe_t + dt).min(FOOT_PROBE_S);
        let mut round_done = false;
        // (A wreck has settled by then)
        let away = self.phase == Phase::TakeOff || self.phase == Phase::Wreck && self.phase_t > 12.0;
        while !walking && !away && self.ground_probe_t >= foot_gap && !round_done {
            let _span = perf::span("feet");
            self.ground_probe_t -= foot_gap;
            let k = legs[self.next_foot];
            self.next_foot = (self.next_foot + 1) % legs.len();
            round_done = self.next_foot == 0;
            let fw = ReaperRig::reaper_local_to_world(self.world_pos, self.world_yaw, self.world_pitch_roll, tips_local[k]);
            let step_on = self.class.step_on_320 * self.s;
            // A gliding lander's feet look where they will come down
            let to_land = match (&self.glide, self.phase) {
                (Some(g), Phase::Spawning | Phase::OrbitDescend | Phase::LandedBrace) if !self.foot_pin_active[k] => {
                    let at = g.foothold(k);
                    Some(ReaperRig::reaper_local_to_world([self.glide_touch[0], self.glide_touch[1], self.ground_z], self.world_yaw, [0.0; 2], [at[0], at[1], 0.0]))
                }
                _ => None,
            };
            let gz = if cfg.buildings {
                if let Some(at) = to_land {
                    buildings::foothold_z(self.host, at[0], at[1], self.foot_ground_z[k], self.class.sole())
                } else if self.foot_pin_active[k] {
                    // A planted foot stands where it is pinned, so look there
                    let at = self.foot_pin_xy[k];
                    buildings::foothold_z(self.host, at[0], at[1], self.foot_ground_z[k], self.class.sole())
                } else if matches!(self.phase, Phase::Reeling | Phase::Wreck) {
                    buildings::foothold_z(self.host, fw[0], fw[1], self.foot_ground_z[k], self.class.sole())
                } else {
                    // A swinging foot also looks a stride ahead, so it rises before the wall
                    let (fx, fy) = (-self.world_yaw.sin(), self.world_yaw.cos());
                    let ahead = 12.0 * self.s;
                    let here = buildings::foothold_z(self.host, fw[0], fw[1], self.foot_ground_z[k], self.class.sole());
                    let next = buildings::foothold_z(self.host, fw[0] + fx * ahead, fw[1] + fy * ahead, self.foot_ground_z[k], self.class.sole());
                    here.max(next)
                }
            } else {
                let at = to_land.unwrap_or(fw);
                natives::get_ground_z(self.host, at[0], at[1], self.foot_ground_z[k])
            };
            if (gz - self.ground_z).abs() < (36.0 * self.s).max(step_on + 10.0 * self.s) {
                self.foot_ground_z[k] = lerp(self.foot_ground_z[k], gz, 0.55);
            }
        }
        if round_done {
            // A gliding lander comes down on its hind feet, so for what they will stand on
            let hind_first = |k: usize| self.phase != Phase::OrbitDescend || self.glide.as_ref().is_none_or(|g| g.is_hind(k));
            let on: Vec<f32> = legs.iter().filter(|&&k| hind_first(k)).map(|&k| self.foot_ground_z[k]).collect();
            let mean_gz = on.iter().sum::<f32>() / on.len().max(1) as f32;
            // No higher than its lowest foot can still reach down from
            let low = on.iter().copied().fold(f32::MAX, f32::min);
            let mean_gz = mean_gz.min(low + REACH_DOWN_320 * self.s);
            self.ground_z = lerp(self.ground_z, mean_gz, 0.35);
        }

        // 2. Foot-anchored 3D IK
        let ik_strength = match self.phase {
            Phase::StaticPreview | Phase::LandedBrace | Phase::Patrol => 1.0,
            Phase::OrbitDescend if self.class.glide_landing => {
                let h = self.glide.as_ref().map_or(f32::MAX, |g| g.height(self.glide_d));
                (1.0 - h / (30.0 * self.s)).clamp(0.0, 1.0)
            }
            Phase::OrbitDescend => {
                let rem = (self.world_pos[2] - target_ground_z).max(0.0);
                (1.0 - rem / (30.0 * self.s)).clamp(0.0, 1.0)
            }
            _ => 0.0,
        };
        if walking {
            if let Some(g) = &mut self.gait {
                g.place_feet(bank, &mut pose, self.world_pos, self.world_yaw, self.world_pitch_roll);
            }
        } else if ik_strength > 0.01 {
            let mut foot_dz = [0.0f32; 5];
            let mut foot_pin_dxy = [[0.0f32; 2]; 5];
            let cos_y = self.world_yaw.cos();
            let sin_y = self.world_yaw.sin();
            let gliding = self.class.glide_landing && matches!(self.phase, Phase::OrbitDescend | Phase::LandedBrace);
            // A gliding lander's front feet are down once it has derotated after its hind feet touched
            let front_down = self.phase == Phase::LandedBrace && self.phase_t >= glide::DEROT_S;

            // A gliding lander lands pitched up to 12 degrees: allow for how far that pitch alone moves
            // each foot up or down, or its hind feet are pushed into the ground (only then, so patrol
            // on slopes is as before)
            for &k in legs {
                foot_dz[k] = self.foot_ground_z[k] + cfg.hover_clearance_m - self.world_pos[2];
                if gliding {
                    let t = tips_local[k];
                    foot_dz[k] -= ReaperRig::reaper_local_to_world([0.0; 3], 0.0, self.world_pitch_roll, t)[2] - t[2];
                }
                // The gliding lander's feet that haven't touched down yet are only lifted out of anything
                // they would go into, never pulled down to the ground: pulled down, they skated along
                // the ground before it landed (seen in game 2026-12-22). Its hind feet touch first,
                // then its front feet once it has derotated.
                let hind = self.glide.as_ref().is_some_and(|g| g.is_hind(k));
                let touched = self.phase == Phase::LandedBrace && (hind || front_down);
                if gliding && !touched {
                    // They reach out for ground that is higher or lower there than on the whole
                    foot_dz[k] = foot_dz[k].max(self.foot_ground_z[k] - self.ground_z);
                }
                // Pinned while a gliding lander's touched-down feet take its momentum
                let allow_pin = gliding && touched;

                let fw = ReaperRig::reaper_local_to_world(
                    self.world_pos,
                    self.world_yaw,
                    self.world_pitch_roll,
                    tips_local[k],
                );
                let is_planted = allow_pin && tips_local[k][2] < self.class.planted_z_320 * self.s;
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

                let slack = self.class.pin_slack_320 * self.s;
                if self.foot_pin_weight[k] > 0.01 {
                    let wdx = self.foot_pin_xy[k][0] - fw[0];
                    let wdy = self.foot_pin_xy[k][1] - fw[1];
                    let d2 = wdx * wdx + wdy * wdy;
                    if d2 > slack * slack {
                        let d = d2.sqrt();
                        self.foot_pin_xy[k][0] = fw[0] + wdx * (slack / d);
                        self.foot_pin_xy[k][1] = fw[1] + wdy * (slack / d);
                    }
                    let fdx = self.foot_pin_xy[k][0] - fw[0];
                    let fdy = self.foot_pin_xy[k][1] - fw[1];
                    let ldx = fdx * cos_y + fdy * sin_y;
                    let ldy = -fdx * sin_y + fdy * cos_y;
                    foot_pin_dxy[k] = [ldx * self.foot_pin_weight[k], ldy * self.foot_pin_weight[k]];
                }
            }
            // Room to lift a foot onto the highest roof it walks on (their legs fold this far: checked
            // over the whole walk, 2026-12-24)
            let max_lift = (self.class.step_on_320 + LIFT_SPARE_320) * self.s;
            let max_reach = self.class.ik_reach_320 * self.s;
            bank.apply_foot_3d_ik(&mut pose, foot_dz, foot_pin_dxy, ik_strength, self.s, max_lift, max_reach, legs);
        } else {
            self.foot_pin_active = [false; 5];
            self.foot_pin_weight = [0.0; 5];
        }
        self.shown_pose = pose;
        if matches!(self.phase, Phase::LandedBrace | Phase::Reeling | Phase::Patrol) && self.gait.is_none() {
            // The planned walk sets off from here
            let tips = bank.foot_tips_local(&pose, self.s);
            self.shown_feet = tips.map(|p| ReaperRig::reaper_local_to_world(self.world_pos, self.world_yaw, self.world_pitch_roll, p));
        }
        // How its feet are doing, every 30 s of patrol
        if walking {
            self.step_log_t -= dt;
            if self.step_log_t <= 0.0 {
                self.step_log_t = 30.0;
                if let Some(st) = self.gait.as_mut().map(|g| g.take_stats()) {
                    log::info(&format!(
                        "reaper: {} feet: {} steps in the last 30 s ({} to another spot than straight ahead, {} up or down, {:.0} m at most), legs at most {:.0}% stretched, feet {:.2} m and claws {:.2} m off their spots, waited {:.1} s",
                        self.tag, st.steps, st.picked, st.climbs, st.highest, st.stretch * 100.0, st.miss, st.claw_miss, st.waited
                    ));
                }
            }
        }

        // 3. Turn the projector barrels, then place the body parts, barrels and projector cores
        self.update_proj_aim(dt, &pose);
        // The self-lit projector cores (three white-pink balls showing whenever any projector had any
        // glow) are kept hidden: the user disliked them, 2026-12-22. The overlay draws ME3's charge-up
        // (a pulsing red glow and electric crackle) in their place.
        let eyes_visible = false;
        let view = natives::get_gameplay_cam_coord(self.host).unwrap_or(ped_pos);
        let fov = natives::get_cam_fov(self.host).unwrap_or(0.9);
        let span = perf::span("place");
        self.rig.apply_anim_pose(
            self.host,
            self.world_pos,
            self.world_yaw,
            self.world_pitch_roll,
            &pose,
            self.clock_t,
            eyes_visible,
            &self.proj_aim,
            view,
            fov,
        );
        drop(span);
        // With perf_log on, checks once that its parts are in place and solid
        if perf::enabled() && self.phase == Phase::Patrol && self.check_t < PART_CHECK_T {
            self.check_t += dt;
            if self.check_t >= PART_CHECK_T {
                let _span = perf::span("check (only with perf_log)");
                self.rig.check_parts(self.host, self.world_pos, self.world_yaw, self.world_pitch_roll, &pose, self.tag);
            }
        }
        let muzzles = self.rig.projector_world_positions(self.world_pos, self.world_yaw, self.world_pitch_roll, &pose, &self.proj_aim);
        let can_fire = matches!(self.phase, Phase::Patrol | Phase::StaticPreview | Phase::LandedBrace) && !self.leave_soon;
        self.update_leg_caps(&pose);
        if let Some(i) = crate::model::CLASSES.iter().position(|c| std::ptr::eq(c, self.class)) {
            crate::shape::place(self.shape_id, i, self.world_pos, self.world_yaw, self.world_pitch_roll, &pose);
        }
        if cfg.crush && matches!(self.phase, Phase::OrbitDescend | Phase::LandedBrace | Phase::Patrol) {
            let _span = perf::span("crush");
            self.crush(dt, &pose);
        }
        if cfg.buildings && self.phase == Phase::Patrol {
            let _span = perf::span("legs");
            self.smash_buildings(dt, ped_pos, &cfg);
        }
        if self.hurt.hangs_open() {
            for &m in muzzles.iter().take(self.guns.len()) {
                self.open_core_light(m);
            }
        }
        let span = perf::span("hits");
        self.muzzles = muzzles;
        self.take_hits(dt, &muzzles, ped, ped_pos, &cfg);
        drop(span);
        let span = perf::span("guns");
        self.update_guns(dt, muzzles, ped, ped_pos, can_fire, &cfg);
        drop(span);
        // Self-lit 3D rods (emissive shader); the 2D overlay adds glow around them
        let mut firing = [false; MAX_GUNS];
        let mut hits = [[0.0f32; 3]; MAX_GUNS];
        let mut charged = [false; MAX_GUNS];
        for (i, g) in self.guns.iter().enumerate() {
            charged[i] = g.charged;
            firing[i] = cfg.beam_3d && g.state == GunState::Firing;
            hits[i] = g.hit;
        }
        let cam = natives::get_gameplay_cam_coord(self.host).unwrap_or(self.world_pos);
        let span = perf::span("beams");
        self.rig.apply_beams(self.host, firing, charged, &muzzles, &hits, cam, self.clock_t);

        drop(span);
        let span = perf::span("glows");
        let mut fx = self.build_visual_fx(muzzles, &pose, dt);
        drop(span);
        if self.phase == Phase::TakeOff {
            fx.eyes.iter_mut().for_each(|e| e.glow *= self.away.shows);
        }
        fx.rods_3d = cfg.beam_3d;
        fx.glow_2d = cfg.beam_2d_glow;

        // HUD: report the busiest projector
        let mut beam_label = "";
        let mut beam_progress = 0.0f32;
        for g in &self.guns {
            match g.state {
                GunState::Firing => {
                    beam_label = if g.charged { "FIRING CHARGED BEAM" } else { "FIRING BEAM" };
                    beam_progress = beam_progress.max((g.t / g.fire_s).clamp(0.0, 1.0));
                }
                GunState::Charging if beam_label.is_empty() => {
                    beam_label = match g.kind {
                        TargetKind::Aircraft => "Hunting Aircraft",
                        _ if g.charged => "CHARGING FULL BEAM",
                        _ => "Charging Projector",
                    };
                    beam_progress = beam_progress.max((g.t / g.charge_s).clamp(0.0, 1.0));
                }
                _ => {}
            }
        }
        let hunt_label = if !self.hurt.label().is_empty() {
            self.hurt.label()
        } else if self.leave_soon {
            "Leaving"
        } else if !self.hunt_active || self.phase != Phase::Patrol {
            ""
        } else {
            match self.hunt_kind {
                TargetKind::Player => "Hunting You",
                TargetKind::Vehicle => "Hunting Vehicle",
                TargetKind::Ped => "Hunting Pedestrian",
                TargetKind::Ground | TargetKind::Aircraft => "",
            }
        };

        if self.blip != 0 {
            natives::move_blip(self.host, self.blip, self.world_pos);
        }

        self.snapshot = HudSnapshot {
            label: self.class.label,
            class: CLASSES.iter().position(|c| std::ptr::eq(c, self.class)).unwrap_or(0),
            phase: self.phase,
            ready_parts: self.rig.ready_count(),
            total_parts: self.rig.part_count(),
            dist_m: dist3(self.world_pos, ped_pos),
            altitude_m: (self.world_pos[2] - self.ground_z).max(0.0),
            beam_progress,
            beam_label,
            hunt_label,
            health: self.hurt.health.share(),
            in_fight: self.hurt.in_fight(),
            fx,
        };
    }
}

/// Shortest distance between segments `p1-q1` and `p2-q2` (Ericson, Real-Time Collision Detection 5.1.9).
pub fn seg_seg_dist(p1: [f32; 3], q1: [f32; 3], p2: [f32; 3], q2: [f32; 3]) -> f32 {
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

pub fn dist3(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// The invasions, and what they need to know between ticks.
struct Director {
    inv: Invasion,
    /// Looked at twice a second.
    look_t: f32,
    scene: natives::Scene,
    was_dead: bool,
    /// The game couldn't say whether a mission runs (logged once).
    told: bool,
    /// What a frame of the Reapers costs the plugin, and how long the game's frames are (ms, eased).
    cost_ms: f32,
    frame_ms: f32,
    banner: Option<Banner>,
}

/// The invasion's own line over the Reapers' banners.
#[derive(Clone, Copy)]
pub struct Banner {
    pub text: &'static str,
    /// Seconds until they leave, while they are here.
    pub left_s: Option<f32>,
}

static DIRECTOR: Mutex<Option<Director>> = Mutex::new(None);

/// The plugin may take this long a frame (ms) with one more Reaper out, and the game's frames be this long
/// (ms), for an invasion to send another.
const BUDGET_MS: f32 = 5.0;
const SLOW_FRAME_MS: f32 = 40.0;
/// Its first sign is a horn this far off (m).
const WARNING_HORN_M: f32 = 2500.0;

fn rules(cfg: &Config) -> Rules {
    Rules {
        on: cfg.invasions,
        gap_s: [cfg.invasion_gap_min * 60.0, cfg.invasion_gap_max.max(cfg.invasion_gap_min) * 60.0],
        length_s: cfg.invasion_length * 60.0,
        most: cfg.invasion_most as usize,
    }
}

/// Starts an invasion now, or ends the one there is.
pub fn ask_invasion(start: bool) {
    if let Some(d) = DIRECTOR.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        d.inv.ask(start);
    }
}

/// How the invasions stand, for the menu.
pub fn invasion_state(at: Option<(Stage, bool)>) -> String {
    let Some((stage, can_tell)) = at else { return "waiting for the game".into() };
    let min = |s: f32| (s / 60.0).ceil() as i32;
    match stage {
        Stage::Quiet { .. } if !can_tell => "VISE can't say whether a mission runs, so none will start".into(),
        Stage::Quiet { left } if config::current().invasions => format!("next after about {} min of free roam", min(left)),
        Stage::Quiet { .. } => "none will start by themselves".into(),
        Stage::Warning { left } => format!("the first Reaper comes in {left:.0} s"),
        Stage::Landing { .. } => "they are landing".into(),
        Stage::Here { left } => format!("they leave in about {} min", min(left)),
        Stage::Leaving { .. } => "they are leaving".into(),
    }
}

/// Where a Reaper of an invasion comes down, near where it was asked to (round from the player's heading,
/// rad, and off, m): of a dozen spots, the first with the fewest squares of the map too tall for it to stand
/// on. `None` if they are all under too much water for it.
fn landing_ground(host: HostPtr, class: &ReaperClass, ped: [f32; 3], hdg: f32, round: f32, off: f32) -> Option<[f32; 2]> {
    let size = class.model.height_m;
    let deepest = -0.06 * size;
    let tall = class.tower_z_320 * class.scale();
    let mut best: Option<(usize, [f32; 2])> = None;
    for i in 0..12 {
        // To either side by turns, and a little further off each time
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let (r, d) = (round + side * ((i + 1) / 2) as f32 * 0.35, off * (1.0 + 0.04 * i as f32));
        let (x, y) = (ped[0] - (hdg + r).sin() * d, ped[1] + (hdg + r).cos() * d);
        let street = natives::surface(host, x, y, ped[2]).street;
        if street < deepest {
            continue;
        }
        let mut towers = 0;
        for a in -3..=3 {
            for b in -3..=3 {
                let step = 0.12 * size;
                let cell = natives::height_cell(host, x + a as f32 * step, y + b as f32 * step);
                towers += cell.is_some_and(|c| c[0] > street + tall) as usize;
            }
        }
        if best.is_none_or(|b| towers < b.0) {
            best = Some((towers, [r, d]));
            if towers == 0 {
                break;
            }
        }
    }
    best.map(|b| b.1)
}

/// The invasions' share of a tick, after the Reapers have had theirs.
fn direct(all: &mut Vec<Controller>, dt: f32) {
    let Some(host) = all.first().map(|c| c.host) else { return };
    let Some(ped) = natives::player_ped_id(host) else { return };
    let cfg = config::current();
    let rules = rules(&cfg);
    let mut slot = DIRECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let d = slot.get_or_insert_with(|| {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |t| t.subsec_nanos() ^ t.as_secs() as u32);
        Director {
            inv: Invasion::new(seed, &rules),
            look_t: 0.0,
            scene: natives::Scene::default(),
            was_dead: false,
            told: false,
            cost_ms: 0.0,
            frame_ms: 16.0,
            banner: None,
        }
    });
    d.frame_ms += (dt * 1000.0 - d.frame_ms) * 0.02;
    let mut back = false;
    d.look_t -= dt;
    if d.look_t <= 0.0 {
        d.look_t = 0.5;
        d.scene = natives::scene(host, ped);
        let dead = d.scene.dead == Some(true);
        back = d.was_dead && !dead;
        d.was_dead = dead;
        if d.scene.mission.is_none() && !d.told {
            d.told = true;
            log::warn("invasion: VISE can't say whether a mission runs, so none will start (it needs VISE 0.6 or later)");
        }
    }
    let sc = d.scene;
    let on = |b: Option<bool>| b == Some(true);
    let out: Vec<Out> = all
        .iter()
        .filter(|c| c.invader && !matches!(c.phase, Phase::Inactive | Phase::Wreck))
        .map(|c| Out {
            id: c.index,
            class: CLASSES.iter().position(|k| std::ptr::eq(k, c.class)).unwrap_or(0),
            dist_m: c.snapshot.dist_m,
            leaving: c.leave_soon || c.phase == Phase::TakeOff,
        })
        .collect();
    let seen = Seen {
        dt,
        free_roam: sc.mission.map(|m| !m && !on(sc.cutscene) && !on(sc.dead) && !on(sc.indoors) && on(sc.faded_in)),
        mission: on(sc.mission) || on(sc.cutscene),
        // (Back on their feet after dying: the picture was cut in between)
        dark: on(sc.faded_out) || back,
        out: &out,
        harbinger_out: all.iter().any(|c| c.phase != Phase::Inactive && std::ptr::eq(c.class, &CLASSES[crate::model::HARBINGER])),
    };
    // Wrecks aren't part of it any more, but they don't lie about in a mission either
    for i in 0..all.len() {
        if all[i].phase == Phase::Wreck && (seen.mission || seen.dark) {
            if seen.dark {
                all[i].others = others_of(all, i);
                all[i].despawn_now();
            } else {
                all[i].clear_wreck();
            }
        }
    }
    let there = all.iter().filter(|c| c.phase != Phase::Inactive).count();
    let to_come: usize = all.iter().filter(|c| c.phase != Phase::Inactive).map(|c| c.rig.parts_to_come()).sum();
    let (cost, frame) = (d.cost_ms, d.frame_ms);
    let room = |class: usize| {
        let each = cost / there.max(1) as f32;
        let slots = crate::pools::free_slots().is_none_or(|n| n >= to_come + all[class].rig.part_count());
        slots && there < rules.most && (there == 0 || cost + each <= BUDGET_MS && frame <= SLOW_FRAME_MS)
    };
    let was = d.inv.stage;
    let orders = d.inv.tick(&seen, &rules, room);
    let waits = |s: Stage| matches!(s, Stage::Landing { waited, .. } if waited > 0.0);
    if waits(d.inv.stage) && !waits(was) {
        log::info(&format!("invasion: no room for another yet: {there} out, {cost:.1} ms a frame, the game's frames {frame:.0} ms, {:?} slots free", crate::pools::free_slots()));
    }
    d.banner = match d.inv.stage {
        Stage::Quiet { .. } => None,
        Stage::Warning { .. } => Some(Banner { text: "REAPER SIGNALS DETECTED", left_s: None }),
        Stage::Landing { .. } => Some(Banner { text: "REAPER INVASION", left_s: None }),
        Stage::Here { left } => Some(Banner { text: "REAPER INVASION", left_s: Some(left) }),
        Stage::Leaving { .. } => Some(Banner { text: "THE REAPERS ARE LEAVING", left_s: None }),
    };
    if orders.is_empty() {
        return;
    }
    let Some(ped_pos) = natives::get_entity_coords(host, ped) else { return };
    let hdg = natives::get_gameplay_cam_rot(host).map_or_else(|| natives::get_entity_heading(host, ped), |r| r[2]);
    for o in orders {
        match o {
            Order::Warn => {
                log::info(&format!("invasion: the first sign; {there} out already"));
                if cfg.storm_weather {
                    crate::weather::gather(host, WARNING_S);
                    STORM_ON.store(true, Ordering::Relaxed);
                    STORM_LANDING.fetch_or(INVASION_BIT, Ordering::Relaxed);
                    emit_haze(host, &cfg, None);
                }
                let at = [ped_pos[0] - hdg.sin() * WARNING_HORN_M, ped_pos[1] + hdg.cos() * WARNING_HORN_M, ped_pos[2] + 800.0];
                let s = CLASSES[crate::model::SOVEREIGN].scale();
                emit_audio(host, "horn", at, HORN_NEAR_320 * s, HORN_FAR_320 * s, cfg.audio_volume * HORN_GAIN);
                vise_abi::show_toast("ReaperVI", "Reaper signals detected. Something is coming.");
            }
            Order::Send { class, bearing, dist } => {
                let Some(spot) = landing_ground(host, &CLASSES[class], ped_pos, hdg, bearing, dist) else {
                    log::info(&format!("invasion: nowhere but deep water for {}, it doesn't come", CLASSES[class].tag));
                    continue;
                };
                let free = all.iter().position(|c| c.index >= CLASS_COUNT && c.phase == Phase::Inactive && std::ptr::eq(c.class, &CLASSES[class]));
                let i = free.unwrap_or_else(|| {
                    all.push(new_controller(host, &CLASSES[class], all.len()));
                    all.len() - 1
                });
                log::info(&format!(
                    "invasion: {} comes down {:.0} deg round and {:.0} m off ({there} out, {cost:.1} ms a frame, the game's frames {frame:.0} ms)",
                    all[i].tag, spot[0].to_degrees(), spot[1]
                ));
                all[i].others = others_of(all, i);
                all[i].slots_spoken_for = to_come;
                all[i].start_spawn(ped_pos, hdg, &cfg, false, Some(spot));
            }
            Order::AllSent => storm_landed(host, INVASION_BIT, "all sent, the last of them"),
            Order::Leave { id, now } => all[id].leave(now),
            Order::Remove { id } => {
                all[id].others = others_of(all, id);
                all[id].despawn_now();
            }
            Order::Over(why) => log::info(&format!("invasion: over, {why}; {:?}", d.inv.stage)),
        }
    }
}

/// What one missile of the military takes off a Reaper (share of all it can have). A full flight for one of the big
/// two fires about 15 a minute, for a Destroyer about 9: either way some 8% of its health.
const MISSILE_SHARE: [f32; 2] = [0.0054, 0.009];

/// The aircraft's share of a tick, the news' and the military's: what there is to film or to attack, and whether
/// they may.
fn film(host: HostPtr, all: &mut [Controller], dt: f32, player: [f32; 3]) {
    let landed: Vec<_> = all
        .iter()
        .filter(|c| matches!(c.phase, Phase::Patrol | Phase::Reeling | Phase::Wreck) && !c.leave_soon)
        .map(|c| crate::news::Landed { id: c.shape_id, tag: c.tag, sub: crate::flight::Subject { at: c.world_pos, s: c.s } })
        .collect();
    let on = |b: Option<bool>| b == Some(true);
    let away = DIRECTOR.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|d| on(d.scene.mission) || on(d.scene.cutscene) || on(d.scene.faded_out));
    if away {
        crate::craft::clear_wrecks(host);
    }
    crate::craft::tidy(host, dt, player);
    let cfg = config::current();
    crate::news::tick(host, dt, &landed, player, cfg.news_helicopters as usize, away);

    let subject = |c: &Controller| crate::flight::Subject { at: c.world_pos, s: c.s };
    let target = |c: &Controller| c.can_be_attacked(&cfg) && !c.leave_soon;
    let foes: Vec<_> = all
        .iter()
        .filter(|c| target(c))
        .map(|c| military::Foe {
            id: c.shape_id,
            tag: c.tag,
            hull: c.rig.hull_handle(),
            sub: subject(c),
            fought: c.hurt.in_fight(),
            invader: c.invader,
            force: c.hurt.health.part(MISSILE_SHARE[(c.s < 2.0) as usize]),
            ports: c.muzzles[..c.guns.len()].to_vec(),
            weak_r: c.class.weak_r_320 * c.s,
        })
        .collect();
    let others: Vec<_> = all.iter().filter(|c| c.phase != Phase::Inactive && !target(c)).map(subject).collect();
    for hit in military::tick(host, dt, &foes, &others, player, cfg.military_aircraft as usize, away) {
        if let Some(c) = all.iter_mut().find(|c| c.shape_id == hit.id) {
            c.take_help(hit.at, hit.force, player, &cfg);
        }
    }
}

pub unsafe extern "C" fn on_tick(_user: *mut std::ffi::c_void, dt_seconds: f64) {
    let Ok(mut guard) = slot().try_lock() else { return };
    let began = std::time::Instant::now();
    let frame = perf::begin_frame();
    crate::pools::tick();
    crate::maptypes::pump();
    // The steering probes are shared, so more Reapers out don't mean more probes a frame
    let walking = guard.iter().filter(|c| c.phase == Phase::Patrol).count().max(1);
    let to_come: Vec<usize> = guard.iter().map(|c| if c.phase == Phase::Inactive { 0 } else { c.rig.parts_to_come() }).collect();
    // (With none out, only until it has seen to what the last ones left)
    if let Some(c) = guard.first().filter(|_| harm::busy() || guard.iter().any(|c| c.phase != Phase::Inactive)) {
        if let Some(ped) = natives::player_ped_id(c.host) {
            if let Some(at) = natives::get_entity_coords(c.host, ped) {
                harm::tick(c.host, (dt_seconds as f32).clamp(0.001, 0.1), ped, at);
            }
        }
    }
    for i in 0..guard.len() {
        guard[i].others = others_of(&guard, i);
        guard[i].walkers = walkers_of(&guard, i);
        guard[i].slots_spoken_for = to_come.iter().sum::<usize>() - to_come[i];
        guard[i].probe_share = (buildings::PROBES_PER_TICK / walking).max(2);
        guard[i].tick(dt_seconds);
    }
    if let Some(d) = DIRECTOR.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        d.cost_ms += (began.elapsed().as_secs_f32() * 1000.0 - d.cost_ms) * 0.02;
    }
    direct(&mut guard, (dt_seconds as f32).clamp(0.001, 0.1));
    publish(&guard);
    if let Some(host) = guard.first().map(|c| c.host) {
        let wanted = config::current().fight && guard.iter().any(|r| !matches!(r.phase, Phase::Inactive | Phase::TakeOff | Phase::Wreck));
        let player = natives::player_ped_id(host).and_then(|p| natives::get_entity_coords(host, p)).unwrap_or([f32::NAN; 3]);
        crate::rockets::tick(host, wanted, player);
        if player[0].is_finite() {
            crate::sheets::tick(dt_seconds as f32);
            film(host, &mut guard, (dt_seconds as f32).clamp(0.001, 0.1), player);
        }
        crate::weather::tick(host, dt_seconds as f32);
        // Keep the cloud layer above the tallest Reaper out (0 when none is)
        let tallest = guard.iter().filter(|c| c.phase != Phase::Inactive).map(|c| c.class.model.height_m).fold(0.0f32, f32::max);
        if tallest.to_bits() != CLOUD_LIFT_FOR.swap(tallest.to_bits(), Ordering::Relaxed) {
            let cfg = config::current();
            let above = if cfg.cloud_lift && tallest > 0.0 { tallest + cfg.cloud_lift_margin_m } else { 0.0 };
            host.emit_event("reaper_vi:audio", &format!(r#"{{"cmd":"cloud_lift","above_m":{above:.0}}}"#));
            log::info(&format!("reaper: cloud base kept above {above:.0} m (tallest Reaper out {tallest:.0} m)"));
        }
    }
    if let Some(t) = frame.filter(|_| guard.iter().any(|c| c.phase != Phase::Inactive)) {
        perf::end_frame(t);
    }
}

/// The height of the tallest Reaper out when the cloud lift was last sent (f32 bits).
static CLOUD_LIFT_FOR: AtomicU32 = AtomicU32::new(0);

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
    let snaps = shown().reapers;
    let out = |class: usize| snaps.iter().any(|s| s.class == class);
    for (class, vk) in [
        (crate::model::SOVEREIGN, cfg.hotkey_sovereign),
        (crate::model::HARBINGER, cfg.hotkey_harbinger),
        (crate::model::DESTROYER, cfg.hotkey_destroyer),
    ] {
        if vk > 0 && vk_code == vk as u32 {
            let cmd = if out(class) { Command::Despawn } else { Command::SpawnPatrol };
            push_command(class, cmd);
        }
    }
}

/// Where a beam from `from` to `hit` is seen to land: at the sea's surface (z = 0) if it ends on the bed.
fn at_the_surface(from: [f32; 3], hit: [f32; 3]) -> [f32; 3] {
    if hit[2] >= 0.0 || from[2] <= 0.0 {
        return hit;
    }
    let t = from[2] / (from[2] - hit[2]);
    std::array::from_fn(|i| from[i] + (hit[i] - from[i]) * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_beam_into_the_sky_goes_on() {
        let (from, aim) = ([0.0, 0.0, 50.0], [300.0, 0.0, 200.0]);
        let end = beam_end(from, aim, 0.0, 430.0);
        assert!((dist3(from, end) - 430.0).abs() < 0.1, "{end:?}");
        assert!(seg_seg_dist(aim, aim, from, end) < 0.1);
        // From high up it goes down past an aircraft, and ends where the ground is
        let (from, aim) = ([0.0, 0.0, 400.0], [900.0, 0.0, 170.0]);
        let end = beam_end(from, aim, 10.0, 2800.0);
        assert!((end[2] - 10.0).abs() < 0.1 && end[0] > 1500.0, "{end:?}");
    }

    #[test]
    fn a_beam_that_finds_nothing_still_lands() {
        let from = [0.0, 0.0, 400.0];
        // The game has no ground loaded that far off: it ends at what it was aimed at, not under it
        let aim = [1500.0, 0.0, 4.0];
        assert_eq!(ends_at(None, aim, beam_end(from, aim, 3.0, 2800.0), 3.0), (aim, true));
        // Up in the sky it meets nothing
        let (from, aim) = ([0.0, 0.0, 50.0], [300.0, 0.0, 200.0]);
        let end = beam_end(from, aim, 3.0, 430.0);
        assert_eq!(ends_at(None, aim, end, 3.0), (end, false));
        // Unless something is there
        assert_eq!(ends_at(Some([350.0, 0.0, 225.0]), aim, end, 3.0), ([350.0, 0.0, 225.0], true));
        // And past an aircraft it comes down to the ground
        let (from, aim) = ([0.0, 0.0, 400.0], [900.0, 0.0, 170.0]);
        let end = beam_end(from, aim, 10.0, 2800.0);
        assert_eq!(ends_at(None, aim, end, 10.0), (end, true));
    }

    #[test]
    fn beams_at_the_ground_end_where_they_did() {
        for z in [3.0, 17.9] {
            let (from, aim) = ([10.0, 20.0, 400.0], [700.0, -300.0, z]);
            assert_eq!(beam_end(from, aim, 3.0, 2800.0), past(from, aim));
        }
    }

    #[test]
    fn beams_into_the_sea_land_on_it() {
        assert_eq!(at_the_surface([0.0, 0.0, 40.0], [100.0, 50.0, -10.0]), [80.0, 40.0, 0.0]);
        assert_eq!(at_the_surface([0.0, 0.0, 40.0], [100.0, 50.0, 3.0]), [100.0, 50.0, 3.0]);
    }

    #[test]
    fn lands_near_the_player_and_clear_of_the_others() {
        let (big, des) = (6.25f32, 0.5f32);
        let at = |off: f32, d: f32| [-off.sin() * d, off.cos() * d];
        let gap = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        let call = |s: f32, near: f32, run: f32, out: &[([f32; 2], f32)]| {
            let others: Vec<_> = out.iter().map(|&(p, o)| (p, clearance(s, o))).collect();
            let (off, d) = landing_spot([0.0; 2], 0.0, near, 300.0 * s, run, &others);
            for (p, clear) in &others {
                // Its spot, and the way in to it
                for i in 0..=20 {
                    assert!(gap(at(off, d + run * i as f32 / 20.0), *p) > clear - 2.0, "{off} {d} {out:?}");
                }
            }
            (off, d)
        };
        let destroyer = |out: &[([f32; 2], f32)]| call(des, 150.0, glide::DIST_320 * des, out);
        assert_eq!(destroyer(&[]), (0.0, 150.0));
        assert_eq!(call(big, 1100.0, 0.0, &[]), (0.0, 1100.0));
        // The second of the big two, with the first where it lands (2,015 m, 1.4 rad round, as in 0.8.0)
        let (off, d) = call(big, 1100.0, 0.0, &[([0.0, 1100.0], big)]);
        assert!(off == 1.4 && (d - 2015.0).abs() < 5.0, "{off} {d}");
        // A Destroyer lands by the player with a big one where that lands, and out from under one that has
        // come to the player
        assert_eq!(destroyer(&[([0.0, 1100.0], big)]).1, 150.0);
        for walk in 0..12 {
            for way in 0..12 {
                let one = (at(way as f32 * 0.52, walk as f32 * 100.0), big);
                let (_, d) = destroyer(&[one]);
                assert!(d < 800.0, "{d:.0} m off with a big one at {one:?}");
                // And with the other big one out as well
                let far = destroyer(&[one, (at(way as f32 * 0.52 + 1.4, 2015.0), big)]).1;
                assert!(far < 1000.0, "{far:.0} m off with two, one at {one:?}");
            }
        }
    }

    /// How often a walking Destroyer's own legs are in the way of a shot, by where in the walk it is and
    /// how far off the bow it fires (its clip's legs; the planned feet stand within a few metres of them).
    #[test]
    #[ignore]
    fn print_walking_shots() {
        let class = &CLASSES[crate::model::DESTROYER];
        let bank = anim::test_destroyer();
        let s = class.scale();
        let gun = class.model.guns[0];
        for deg in [-14.0f32, -10.0, -5.0, 0.0, 5.0, 10.0, 14.0] {
            let mut row = String::new();
            for i in 0..24 {
                let pose = bank.sample_walk(i as f32 / 24.0 * bank.walk_duration_s(), s);
                let from = ReaperRig::muzzle_local(&gun, &pose, [0.0, 0.0, 0.0, 1.0]);
                let hit = [50.0f32, 80.0, 150.0, 300.0].map(|d| {
                    let to = [from[0] - deg.to_radians().sin() * d, from[1] + deg.to_radians().cos() * d, 0.0];
                    let l = dist3(from, to);
                    let start: [f32; 3] = std::array::from_fn(|k| from[k] + (to[k] - from[k]) * class.beam_port_320 * s / l);
                    class.model.leg_capsules.iter().any(|c| {
                        let b = pose[c.pose_idx];
                        let at = |p: [f32; 3]| { let r = anim::quat_rot(b.quat, p); [b.pos[0] + r[0], b.pos[1] + r[1], b.pos[2] + r[2]] };
                        let r = c.r * 0.7;
                        seg_seg_dist(from, from, at(c.a), at(c.b)) >= r + 0.5 && seg_seg_dist(start, to, at(c.a), at(c.b)) < r
                    })
                });
                row.push_str(&format!("{}", hit.iter().filter(|h| **h).count()));
            }
            println!("{deg:5.0} deg: {row}  (of 4 ranges, over one walk cycle)");
        }
    }
}

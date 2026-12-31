//! What makes one Reaper different from another: the generated part tables (`parts_gen.rs` for
//! Sovereign, `parts_har.rs` for Harbinger, `parts_des.rs` for the Destroyer) and, in [`CLASSES`],
//! how each one behaves.

use crate::anim::{self, AnimBank};
use crate::{parts_des, parts_gen, parts_har};

#[derive(Clone, Copy)]
pub struct BodyPart {
    pub name: &'static str,
    pub model_hash: u64,
    pub pose_idx: usize,
    pub origin: [f32; 3],
}

/// A beam projector. `part` is the arm that turns to aim it (index into `body_parts`), or `None`
/// for a fixed muzzle. The vectors are in the frame of pose bone `pose_idx` (RAGE m).
#[derive(Clone, Copy)]
pub struct GunMount {
    pub part: Option<usize>,
    pub pose_idx: usize,
    pub pivot: [f32; 3],
    pub axis: [f32; 3],
    pub muzzle: [f32; 3],
}

/// A capsule `(a, b, radius)` fitted to a leg part's mesh, in the frame of pose bone `pose_idx`.
/// Used for beam/leg occlusion and firing tests.
#[derive(Clone, Copy)]
pub struct LegCapsule {
    pub pose_idx: usize,
    pub a: [f32; 3],
    pub b: [f32; 3],
    pub r: f32,
}

/// The rods of a class's charged shot: like its beam's, but thicker.
#[derive(Clone, Copy)]
pub struct ChargedBeam {
    pub name: &'static str,
    pub hash: u64,
    pub seg_len_m: f32,
    /// How many times as thick as its ordinary beam.
    pub width: f32,
}

/// One class's generated assets.
pub struct ReaperModel {
    pub height_m: f32,
    /// Self-lit ball shown at a muzzle while it charges and fires.
    pub core_name: &'static str,
    pub core_hash: u64,
    /// Self-lit beam rod, `beam_seg_len_m` long.
    pub beam_name: &'static str,
    pub beam_hash: u64,
    pub beam_seg_len_m: f32,
    pub charged_beam: Option<ChargedBeam>,
    pub body_parts: &'static [BodyPart],
    pub guns: &'static [GunMount],
    pub leg_capsules: &'static [LegCapsule],
    /// Always-lit eyes in Root's frame (m), for the overlay's lens streaks.
    pub eyes: &'static [[f32; 3]],
}

/// The radius of every Reaper's beam (m), as the builder makes the rods (`BEAM_R_M`) and as in ME3, where all
/// have the same beam. The overlay's glow and aura are sized from it.
pub const BEAM_R_M: f32 = 0.8;
/// Most projectors any class has.
pub const MAX_GUNS: usize = 3;
/// Most eyes any class has.
pub const MAX_EYES: usize = 6;

/// A stronger shot, for which it stops, plants its feet and charges for longer (the Destroyer). Its whole
/// body draws back at the end of the charge and lunges as it fires, as in ME3's `CB_Fire`. The beam is
/// the model's `charged_beam`.
pub struct ChargedShot {
    /// Ordinary shots between two of these (least and most).
    pub after: [u32; 2],
    pub charge_s: f32,
    pub fire_s: f32,
    /// Its blasts, against an ordinary shot's.
    pub blast: f32,
}

/// A class's audio clips, by their names in `scripts/reaper_vi_audio.luau` (a name there is one WAV or
/// a set the script picks from at random).
pub struct Sounds {
    /// Its call as it lands, its feet hitting the ground, and its engines as it takes off.
    pub land: &'static str,
    pub touchdown: &'static str,
    pub leave: Option<&'static str>,
    /// Its flight away, from the moment it gets ready to go until long after it is gone.
    pub fly_away: Option<&'static str>,
    /// One of these at random per hunting call.
    pub hunt: &'static [&'static str],
    /// A foot coming down as it walks.
    pub step: &'static str,
    /// Its joints as it walks, and the seconds between two of them (least and most).
    pub servo: &'static str,
    pub servo_s: [f32; 2],
    pub servo_gain: f32,
    /// Played together as a projector starts to charge, and as it fires.
    pub charge: &'static [&'static str],
    pub fire: &'static [&'static str],
    /// Seconds after which `fire` plays again while the beam still burns, for clips shorter than it.
    pub fire_again_s: Option<f32>,
    /// The ground tearing where a beam runs over it.
    pub rip: Option<&'static str>,
    /// The same for its charged shot (unused by a class without one).
    pub charged_charge: &'static [&'static str],
    pub charged_fire: &'static [&'static str],
    /// As it is hurt badly, and as it dies (only one with ME3's clips for that does).
    pub hurt: &'static str,
    pub death: &'static str,
    /// The blast that brings it down or finishes it, and it getting up again.
    pub boom: &'static str,
    pub rise: &'static str,
}

/// The big two share ME3's capital-ship sounds: London's horn as they come in and the Earth prologue's
/// landing as they touch down, Tuchanka's, London's and Earth's horns while hunting, the footfalls and
/// servos of Earth, Thessia and London, and Earth's laser.
const BIG_SOUNDS: Sounds = Sounds {
    land: "horn_land",
    touchdown: "big_land",
    leave: Some("big_leave"),
    // Mass Effect 1's, Sovereign leaving Eden Prime (left out if that game isn't there)
    fly_away: Some("big_flyaway"),
    hunt: &["horn", "sov_vox"],
    step: "big_step",
    servo: "big_servo",
    servo_s: [6.0, 12.0],
    // (Recorded about 12 dB quieter than the Destroyer's)
    servo_gain: 2.0,
    charge: &["beam_charge"],
    fire: &["sov_fire", "sov_laser_a", "sov_laser_b"],
    fire_again_s: None,
    rip: Some("big_rip"),
    charged_charge: &["beam_charge"],
    charged_fire: &["sov_fire", "sov_laser_a", "sov_laser_b"],
    hurt: "sov_vox",
    death: "sov_vox",
    boom: "big_land",
    rise: "big_servo",
};

/// How one class behaves. Distances named `_320` are for a 320 m Reaper and are multiplied by
/// [`ReaperClass::scale`].
pub struct ReaperClass {
    /// Name in the HUD and menu.
    pub label: &'static str,
    /// Its name in a sentence.
    pub name: &'static str,
    /// Short tag for log lines.
    pub tag: &'static str,
    pub model: &'static ReaperModel,
    /// Its skeleton's animations.
    pub anims: fn() -> &'static AnimBank,
    /// Legs it has: indices into its bank's leg chains (0 = front centre, FL, FR, BL, BR).
    pub legs: &'static [usize],
    /// Landing, a foot this low (m at 320 m, above the Reaper's ground) counts as planted and is pinned.
    pub planted_z_320: f32,
    /// How far (m at 320 m) a pinned foot may lag behind its animated spot before it is dragged.
    pub pin_slack_320: f32,
    /// How far (m at 320 m) the foot IK may hold a pinned foot away from its animated spot.
    pub ik_reach_320: f32,
    /// How it walks, choosing where each foot goes (`gait.rs`).
    pub gait: &'static crate::gait::Habit,
    /// It fires over its bow as it walks (the Destroyer), so it walks at what it is shooting.
    pub bow_gun: bool,
    /// Buildings up to this tall (m at 320 m) are walked on: feet plant on their roofs.
    pub step_on_320: f32,
    /// How far its feet reach round their middles (m at 320 m), from its meshes (`gait.rs` `print_foot_sizes`).
    pub foot_r_320: f32,
    /// How far its claws spread round that point near the ground (what they come down on is crushed), at
    /// 320 m tall (m). Measured with `print_foot_sizes`, 2026-12-24.
    pub claw_r_320: f32,
    /// Buildings taller than this (m at 320 m) are walked round. Between the two, legs smash in.
    pub tower_z_320: f32,
    /// Walk playback: `None` follows `patrol_speed_mps`; `Some(r)` plays the walk at `r` x its
    /// own (canon) speed, scaled by `patrol_speed_mps` against its 2.4 m/s default.
    pub walk_rate: Option<f32>,
    /// Multiplies how fast it may turn.
    pub turn_rate: f32,
    /// Seconds a projector charges, then fires.
    pub charge_s: f32,
    pub fire_s: f32,
    /// Ordinary shots are fired on the move.
    pub charged: Option<ChargedShot>,
    /// Each gun's name and the centre of its firing cone off the heading (rad, + = left).
    pub gun_names: &'static [&'static str],
    pub cone_bias: &'static [f32],
    /// How far off the bow it keeps its hunt target while closing in (rad).
    pub hunt_offset: f32,
    /// Shortest shot, and how close the hunt target may get before it swings aside.
    pub range_min_320: f32,
    pub range_max_320: f32,
    /// The first stretch of a beam (m at 320 m) that runs through the Reaper's own armour round its
    /// muzzle; leg tests start past it.
    pub beam_port_320: f32,
    pub swing_aside_320: f32,
    /// Sovereign's blue lights in its spine (Harbinger shares the look; the Destroyer has none).
    pub spine_lights: bool,
    /// Lands from a shallow gliding approach with forward speed, nose down with its legs folded, then
    /// flares nose-up as it brakes and unfolds its legs, so they meet the ground ahead of it (the
    /// Destroyer). Otherwise it comes straight down (Sovereign, Harbinger).
    pub glide_landing: bool,
    /// While a muzzle fires, the overlay draws ME3's orange bloom and lens streak over it instead of
    /// the small crimson glare (Harbinger: the flash where its beams start in ME3's finale).
    pub muzzle_flare: bool,
    /// What it takes to destroy it, or to drive off one of the big two (a rocket into the open core is 100).
    pub health: f32,
    /// How far round a muzzle its weak point reaches (m at 320 m).
    pub weak_r_320: f32,
    /// Shot at from within this far (m at 320 m), it stays where it is and fights until the player is out of
    /// it again (`reaper/hurt.rs`).
    pub zone_320: f32,
    pub sounds: Sounds,
}

impl ReaperClass {
    /// What its feet can stand on.
    pub fn sole(&self) -> crate::buildings::Sole {
        crate::buildings::Sole { step_on: self.step_on_320 * self.scale(), r: (self.foot_r_320 * self.scale()).min(9.0) }
    }

    /// Size relative to the 320 m build every hand-tuned constant was set at.
    pub fn scale(&self) -> f32 {
        self.model.height_m / 320.0
    }
}

pub const SOVEREIGN: usize = 0;
pub const HARBINGER: usize = 1;
pub const DESTROYER: usize = 2;
pub const CLASS_COUNT: usize = 3;

pub static CLASSES: [ReaperClass; CLASS_COUNT] = [
    ReaperClass {
        label: "SOVEREIGN",
        name: "Sovereign",
        tag: "sovereign",
        model: &parts_gen::MODEL,
        anims: anim::sovereign,
        legs: &[0, 1, 2, 3, 4],
        planted_z_320: 0.675,
        pin_slack_320: 14.0,
        ik_reach_320: 12.0,
        gait: &crate::gait::HEAVY,
        bow_gun: false,
        step_on_320: 18.0,
        foot_r_320: 10.0,
        claw_r_320: 13.0,
        tower_z_320: 66.0,
        walk_rate: None,
        turn_rate: 1.0,
        charge_s: 2.8,
        fire_s: 4.8,
        charged: None,
        gun_names: &["L", "R"],
        // From the arm ports (2026-12-22), each fires forward and to its own side (+-14 deg round its
        // bias). Ray tests of the skinned mesh over SOV_Idle and SOV_Walk (scratch `sovsock\arcs_disc.py`)
        // found each port clear on every frame from straight ahead to 20 deg out on its own side
        // (mid-stride frames block some long shots from 30 deg out). The leg capsules over 4 idle and
        // 12 walk poses (48 shots per heading): L clear from 10 deg across to 25 deg out, R from 15 deg
        // across to 20 deg out (3/48 at 25). So L is 12 deg out (2 across..26 out) and R 10 deg out
        // (4 across..24 out). (0.34 each for the old barrel tips; 0.21 / -0.14 for ME3's eye sockets.)
        cone_bias: &[0.21, -0.17],
        hunt_offset: 0.19,
        range_min_320: 130.0,
        range_max_320: 380.0,
        // The ports are on the arms' surface (16 for the eye sockets, behind the shoulder plating)
        beam_port_320: 4.0,
        swing_aside_320: 170.0,
        spine_lights: true,
        glide_landing: false,
        muzzle_flare: false,
        // 1800 and 8 at first, with ports that hardly ever faced the player: Harbinger took 114 rockets, none of
        // them into an open port (user, 2026-12-25)
        health: 500.0,
        weak_r_320: 12.0,
        zone_320: 240.0,
        sounds: BIG_SOUNDS,
    },
    // No front leg: its three muzzles sit on the front plate, ahead of its legs, so it can face
    // its target and shoot closer to its feet.
    ReaperClass {
        label: "HARBINGER",
        name: "Harbinger",
        tag: "harbinger",
        model: &parts_har::MODEL,
        anims: anim::sovereign,
        legs: &[1, 2, 3, 4],
        planted_z_320: 0.675,
        pin_slack_320: 14.0,
        ik_reach_320: 12.0,
        gait: &crate::gait::HEAVY,
        bow_gun: false,
        step_on_320: 18.0,
        foot_r_320: 10.0,
        claw_r_320: 13.0,
        tower_z_320: 66.0,
        walk_rate: None,
        turn_rate: 1.0,
        charge_s: 2.8,
        fire_s: 4.8,
        charged: None,
        gun_names: &["L", "M", "R"],
        cone_bias: &[0.34, 0.0, -0.34],
        hunt_offset: 0.0,
        range_min_320: 65.0,
        range_max_320: 380.0,
        beam_port_320: 4.0,
        swing_aside_320: 80.0,
        spine_lights: true,
        glide_landing: false,
        muzzle_flare: true,
        health: 700.0,
        weak_r_320: 12.0,
        zone_320: 240.0,
        // Its own calls, and the laser of ME3's finale (a start and two layers of beam)
        sounds: Sounds {
            hunt: &["horn", "har_vox"],
            fire: &["har_laser_attack", "har_laser_a", "har_laser_b"],
            charged_fire: &["har_laser_attack", "har_laser_a", "har_laser_b"],
            ..BIG_SOUNDS
        },
    },
    // ME3's destroyer without the back cannon, at its codex 160 m. Its own skeleton and animations
    // (CB_Idle, CB_Walk, CB_Fire). One projector, deep in the head, fires straight ahead through
    // the slit in the face, so it turns to face its target. It walks at its canon pace (about
    // 18 m/s), turns 4x as fast and charges in half the time.
    ReaperClass {
        label: "DESTROYER",
        name: "The Destroyer",
        tag: "destroyer",
        model: &parts_des::MODEL,
        anims: anim::destroyer,
        legs: &[1, 2, 3, 4],
        // 1.2 m: its walk is lowered so planted pincers sit at 0 +- 0.25 m
        planted_z_320: 2.4,
        // ME3's CB_Walk slips up to about 10 m per stance (its planted feet don't all move back at one
        // speed): 13 m of slack lets the pins and leg IK hold the feet still instead (2026-12-22)
        pin_slack_320: 26.0,
        // Holds a planted foot as far as its pin may lag (it was 12, so feet slid from 6 m on)
        ik_reach_320: 26.0,
        gait: &crate::gait::LIGHT,
        bow_gun: true,
        // 35 m: its hips stand 27-35 m up on 23 + 51 m legs, so it can plant a foot on an
        // 11-storey roof; anything taller it walks round
        step_on_320: 70.0,
        foot_r_320: 18.0,
        claw_r_320: 26.0,
        tower_z_320: 70.0,
        // 0.4 x its canon pace (17.65 m/s at 160 m; the user found it far too quick, 2026-12-22), about
        // 7 m/s, until its stride was cut from 80 to 75 m (2026-12-24): 0.425 kept its speed, with an
        // 11.8 s step cycle. Since then "just a bit quicker": 0.52 is 22% more, with a 9.6 s cycle
        walk_rate: Some(0.52),
        // 4.0 until 2026-12-22: up to 14 degrees/s (27 on detours) while walking 6 m/s spun it on the spot
        // with its planted feet dragged round; 1.25 is 4.3 degrees/s (8.6 on detours), which its legs
        // can follow with catch-up steps.
        turn_rate: 1.25,
        // 1.4 until 2026-12-22; the user wanted a longer charge-up
        charge_s: 3.0,
        fire_s: 3.4,
        // It fires on the move, and plants itself only for this one (user, 2026-12-23; from 2026-12-22 it
        // stopped for every shot)
        charged: Some(ChargedShot { after: [2, 3], charge_s: 6.0, fire_s: 5.0, blast: 1.8 }),
        gun_names: &["M"],
        cone_bias: &[0.0],
        hunt_offset: 0.0,
        range_min_320: 70.0,
        range_max_320: 720.0,
        beam_port_320: 4.0,
        swing_aside_320: 90.0,
        spine_lights: false,
        glide_landing: true,
        muzzle_flare: false,
        health: 900.0,
        weak_r_320: 18.0,
        zone_320: 800.0,
        // Its own sounds from ME3's Rannoch fight (2026-12-24): the roar it rises with for the landing,
        // Rannoch's horns and calls, footfalls and servos, and the laser cover opening as it charges.
        // The shot on the move is Tuchanka's Destroyer laser; the charged one is Rannoch's stationary
        // laser, which ME3 also gives Harbinger (hence the clips' names).
        sounds: Sounds {
            land: "des_land",
            touchdown: "stomp",
            leave: None,
            fly_away: None,
            hunt: &["des_horn", "des_call"],
            step: "des_step",
            servo: "des_servo",
            servo_s: [8.0, 14.0],
            servo_gain: 0.55,
            charge: &["des_open"],
            // These last 2.0-2.6 s and fade from 1.5 s on; the beam burns 3.4 s
            fire: &["des_laser"],
            fire_again_s: Some(1.6),
            rip: None,
            charged_charge: &["des_open", "beam_charge"],
            charged_fire: &["har_laser_attack", "har_laser_a", "har_laser_b"],
            // Rannoch's, under the fleet's fire, and London's last Destroyer going up
            hurt: "des_hit",
            death: "des_death",
            boom: "des_boom",
            rise: "des_rise",
        },
    },
];

/// Every add-on model of every class and of the military, for `maptypes.rs` to register.
pub fn all_models() -> Vec<&'static str> {
    let mut out = Vec::new();
    for c in &CLASSES {
        out.extend(c.model.body_parts.iter().map(|b| b.name));
        out.extend([c.model.core_name, c.model.beam_name]);
        out.extend(c.model.charged_beam.map(|b| b.name));
    }
    out.extend([crate::trail::MISSILE, crate::trail::ROCKET, crate::military::PODS_NAME]);
    out.extend(crate::lamp::NAMES);
    out
}

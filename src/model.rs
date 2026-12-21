//! What makes one Reaper different from another: the generated part tables (`parts_gen.rs` for
//! Sovereign, `parts_har.rs` for Harbinger) and, in [`CLASSES`], how each one behaves.

use crate::{parts_gen, parts_har};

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
    pub body_parts: &'static [BodyPart],
    pub guns: &'static [GunMount],
    pub leg_capsules: &'static [LegCapsule],
    /// Always-lit eyes in Root's frame (m), for the overlay's lens streaks.
    pub eyes: &'static [[f32; 3]],
}

/// Most projectors any class has.
pub const MAX_GUNS: usize = 3;
/// Most eyes any class has.
pub const MAX_EYES: usize = 6;

/// How one class behaves. Distances named `_320` are for a 320 m Reaper and are multiplied by
/// [`ReaperClass::scale`].
pub struct ReaperClass {
    /// Name in the HUD and menu.
    pub label: &'static str,
    /// Short tag for log lines.
    pub tag: &'static str,
    pub model: &'static ReaperModel,
    /// Legs it has: indices into `anim::LEG_IK_CHAINS` (0 = front centre, FL, FR, BL, BR).
    pub legs: &'static [usize],
    /// Each gun's name and the centre of its firing cone off the heading (rad, + = left).
    pub gun_names: &'static [&'static str],
    pub cone_bias: &'static [f32],
    /// How far off the bow it keeps its hunt target while closing in (rad).
    pub hunt_offset: f32,
    /// Shortest shot, and how close the hunt target may get before it swings aside.
    pub range_min_320: f32,
    pub swing_aside_320: f32,
    /// Audio clips (see `scripts/reaper_vi_audio.luau`): one of `hunt_clips` at random per call.
    pub hunt_clips: &'static [&'static str],
    /// Clips played together when a projector fires.
    pub fire_clips: &'static [&'static str],
}

impl ReaperClass {
    /// Size relative to the 320 m build every hand-tuned constant was set at.
    pub fn scale(&self) -> f32 {
        self.model.height_m / 320.0
    }
}

pub const SOVEREIGN: usize = 0;
pub const HARBINGER: usize = 1;
pub const CLASS_COUNT: usize = 2;

pub static CLASSES: [ReaperClass; CLASS_COUNT] = [
    ReaperClass {
        label: "SOVEREIGN",
        tag: "sovereign",
        model: &parts_gen::MODEL,
        legs: &[0, 1, 2, 3, 4],
        gun_names: &["L", "R"],
        // ~19.5 deg outward: clears the front-centre leg
        cone_bias: &[0.34, -0.34],
        hunt_offset: 0.34,
        range_min_320: 130.0,
        swing_aside_320: 170.0,
        hunt_clips: &["horn"],
        fire_clips: &["beam_sweep"],
    },
    // No front leg: its three muzzles sit on the front plate, ahead of its legs, so it can face
    // its target and shoot closer to its feet.
    ReaperClass {
        label: "HARBINGER",
        tag: "harbinger",
        model: &parts_har::MODEL,
        legs: &[1, 2, 3, 4],
        gun_names: &["L", "M", "R"],
        cone_bias: &[0.34, 0.0, -0.34],
        hunt_offset: 0.0,
        range_min_320: 65.0,
        swing_aside_320: 80.0,
        hunt_clips: &["horn", "har_vox"],
        fire_clips: &["har_laser_attack", "har_laser_a", "har_laser_b"],
    },
];

/// Every add-on model of every class, for `maptypes.rs` to register.
pub fn all_models() -> Vec<&'static str> {
    let mut out = Vec::new();
    for c in &CLASSES {
        out.extend(c.model.body_parts.iter().map(|b| b.name));
        out.extend([c.model.core_name, c.model.beam_name]);
    }
    out
}

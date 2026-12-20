#![allow(dead_code)]
//! BioWare-animated Sovereign-class Reaper rig: the body parts listed in `parts_gen.rs` (14
//! articulated bones; parts reaching past VISE's +-128 m cluster grid are split into sub-parts
//! with their own origins), TWIN underside front-leg beam projectors (anchored to FrontClav),
//! optional 12-segment 3D beam rods, and a direct async task spawner.
//!
//! Model hashes and part origins come from `parts_gen.rs`, written by `tools/build_reaper_props.py`
//! (RAGE +X right, +Y forward, +Z up). Hand-tuned geometry constants were tuned at 320 m and are
//! multiplied by [`SCALE`].

use crate::anim::{self, Pose14};
use crate::log;
use crate::natives::{self, Entity, handle_valid};
use crate::object_spawn::{self, PollResult};
use crate::parts_gen::{self, BODY_PARTS};
use crate::vise_abi::HostPtr;

/// Sovereign's size relative to the 320 m build every hand-tuned constant was set at.
pub const SCALE: f32 = parts_gen::HEIGHT_M / 320.0;

pub const IDX_HULL: usize = 0;
pub const BODY_ENTITY_COUNT: usize = parts_gen::BODY_PART_TOTAL;
pub const IDX_EYE_L: usize = BODY_ENTITY_COUNT;
pub const IDX_EYE_R: usize = BODY_ENTITY_COUNT + 1;
pub const IDX_BEAM_L0: usize = BODY_ENTITY_COUNT + 2; // 6 segments left projector
pub const BEAM_SEGS_PER_PROJ: usize = 6;
pub const IDX_BEAM_R0: usize = IDX_BEAM_L0 + BEAM_SEGS_PER_PROJ; // 6 segments right projector
pub const BEAM_SEG_TOTAL: usize = BEAM_SEGS_PER_PROJ * 2; // 12 beam segments
pub const PART_COUNT: usize = IDX_BEAM_L0 + BEAM_SEG_TOTAL;
pub const UNIQUE_MODEL_COUNT: usize = BODY_ENTITY_COUNT + 2; // body parts + eye + beam

pub const BEAM_SEG_LEN_M: f32 = parts_gen::BEAM_SEG_LEN_M;

/// Most the projector arms turn from rest (radians). The whole lower arm (about 23 m to the
/// muzzle at 640 m) swings about its collar, so this stays below where it would reach the head.
pub const PROJ_MAX_AIM_RAD: f32 = 0.79; // 45 deg

#[derive(Clone, Copy)]
pub struct PartSpec {
    pub name: &'static str,
    pub model_hash: u64,
}

/// All unique `.zdr`/`.ztyp` add-on models registered via `maptypes.rs`: the body parts, then eye and beam.
pub const UNIQUE_MODELS: [PartSpec; UNIQUE_MODEL_COUNT] = {
    let mut out = [PartSpec { name: "", model_hash: 0 }; UNIQUE_MODEL_COUNT];
    let mut i = 0;
    while i < BODY_ENTITY_COUNT {
        out[i] = PartSpec { name: BODY_PARTS[i].name, model_hash: BODY_PARTS[i].model_hash };
        i += 1;
    }
    out[BODY_ENTITY_COUNT] = PartSpec { name: "reaper_sov_eye", model_hash: parts_gen::EYE_MODEL_HASH };
    out[BODY_ENTITY_COUNT + 1] = PartSpec { name: "reaper_sov_beam", model_hash: parts_gen::BEAM_MODEL_HASH };
    out
};

/// Every spawned entity: one per body part, 2 projector cores, 2 × 6 beam rod segments.
pub const PARTS: [PartSpec; PART_COUNT] = {
    let mut out = [PartSpec { name: "", model_hash: 0 }; PART_COUNT];
    let mut i = 0;
    while i < PART_COUNT {
        out[i] = if i < BODY_ENTITY_COUNT {
            UNIQUE_MODELS[i]
        } else if i < IDX_BEAM_L0 {
            UNIQUE_MODELS[BODY_ENTITY_COUNT]
        } else {
            UNIQUE_MODELS[BODY_ENTITY_COUNT + 1]
        };
        i += 1;
    }
    out
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum SlotState {
    Empty,
    Requested,
    SpawnQueued,
    Ready,
}

#[derive(Clone, Copy)]
struct PartSlot {
    state: SlotState,
    handle: Entity,
    task_idx: Option<usize>,
    timer: f32,
    retries: u32,
}

impl Default for PartSlot {
    fn default() -> Self {
        Self { state: SlotState::Empty, handle: [0, 0], task_idx: None, timer: 0.0, retries: 0 }
    }
}

pub struct SovereignRig {
    slots: [PartSlot; PART_COUNT],
    logged_missing_models: bool,
    logged_models_ready: bool,
}

impl SovereignRig {
    pub fn new() -> Self {
        Self {
            slots: [PartSlot::default(); PART_COUNT],
            logged_missing_models: false,
            logged_models_ready: false,
        }
    }

    pub fn ready_count(&self) -> usize {
        self.slots.iter().filter(|s| s.state == SlotState::Ready && handle_valid(s.handle)).count()
    }

    pub fn hull_ready(&self) -> bool {
        self.slots[IDX_HULL].state == SlotState::Ready && handle_valid(self.slots[IDX_HULL].handle)
    }

    pub fn all_ready(&self) -> bool {
        self.ready_count() == PART_COUNT
    }

    pub fn hull_handle(&self) -> Entity {
        self.slots[IDX_HULL].handle
    }

    pub fn ensure_spawned(&mut self, host: HostPtr, anchor: [f32; 3], dt: f32) -> bool {
        object_spawn::collect_abandoned(host);

        if !natives::is_model_valid(host, PARTS[IDX_HULL].model_hash) {
            crate::maptypes::request_reaper_addons_once();
            crate::maptypes::poll_pending_addons(dt);
            if !self.logged_missing_models {
                self.logged_missing_models = true;
                let donor_ok = natives::is_model_valid(host, 0x450F_449E_3D93_F610);
                log::info(&format!(
                    "waiting for addon .ztyp stream for reaper_sov_hull ({:#018x}); stock donor valid={donor_ok}",
                    PARTS[IDX_HULL].model_hash
                ));
            }
            return false;
        }

        if !self.logged_models_ready {
            self.logged_models_ready = true;
            natives::request_model(host, 0x450F_449E_3D93_F610);
            log::info(&format!(
                "rig: IS_MODEL_VALID=true for reaper_sov_hull; starting {PART_COUNT}-part {:.0}m BioWare articulated spawn",
                parts_gen::HEIGHT_M
            ));
        }

        let mut queued_this_tick = false;
        for i in 0..PART_COUNT {
            let spec = PARTS[i];
            match self.slots[i].state {
                SlotState::Ready => {
                    if !natives::does_entity_exist(host, self.slots[i].handle) {
                        self.slots[i] = PartSlot::default();
                    }
                }
                SlotState::Empty => {
                    if natives::is_model_valid(host, spec.model_hash) {
                        natives::request_model(host, spec.model_hash);
                        self.slots[i].state = SlotState::Requested;
                        self.slots[i].timer = 0.0;
                    }
                }
                SlotState::Requested => {
                    self.slots[i].timer += dt;
                    if natives::has_model_loaded(host, spec.model_hash) || self.slots[i].timer > 1.5 {
                        if !queued_this_tick {
                            let stage = [anchor[0], anchor[1], anchor[2] + 150.0 * SCALE];
                            if let Some(tid) = object_spawn::submit_create_object(host, spec.model_hash, stage, false) {
                                self.slots[i].task_idx = Some(tid);
                                self.slots[i].state = SlotState::SpawnQueued;
                                self.slots[i].timer = 0.0;
                                queued_this_tick = true;
                                log::info(&format!("rig: submitted part[{i}] {} (task={tid})", spec.name));
                            }
                        }
                    } else {
                        natives::request_model(host, spec.model_hash);
                    }
                }
                SlotState::SpawnQueued => {
                    self.slots[i].timer += dt;
                    let Some(tid) = self.slots[i].task_idx else {
                        self.slots[i].state = SlotState::Requested;
                        continue;
                    };
                    match object_spawn::poll_create_object(tid) {
                        PollResult::Pending => {}
                        PollResult::Ready(h) => {
                            self.slots[i].task_idx = None;
                            natives::set_entity_as_mission_entity(host, h);
                            natives::freeze_entity_position(host, h, true);
                            natives::disable_entity_collision(host, h);
                            natives::set_entity_lod_dist(host, h, 8000);
                            if i >= IDX_EYE_L {
                                natives::set_entity_visible(host, h, false);
                            } else {
                                natives::set_entity_visible(host, h, true);
                            }
                            self.slots[i].handle = h;
                            self.slots[i].state = SlotState::Ready;
                            log::info(&format!("rig: spawned part[{i}] {} handle={:#x}:{:#x}", spec.name, h[0], h[1]));
                        }
                        PollResult::Failed { status, err } => {
                            self.slots[i].task_idx = None;
                            self.slots[i].retries += 1;
                            if self.slots[i].retries <= 2 {
                                self.slots[i].state = SlotState::Requested;
                                self.slots[i].timer = 0.0;
                                log::warn(&format!(
                                    "rig: task failed for part[{i}] {} (status={status} err={err:#x}); retrying",
                                    spec.name
                                ));
                            } else {
                                log::warn(&format!(
                                    "rig: giving up on part[{i}] {} after retries (status={status} err={err:#x})",
                                    spec.name
                                ));
                                self.slots[i].state = SlotState::Empty;
                            }
                        }
                    }
                }
            }
        }
        self.hull_ready()
    }

    pub fn despawn(&mut self, host: HostPtr) {
        for slot in &mut self.slots {
            if let Some(tid) = slot.task_idx.take() {
                object_spawn::abandon_task(tid);
            }
            if handle_valid(slot.handle) && natives::does_entity_exist(host, slot.handle) {
                natives::delete_object(host, slot.handle);
            }
            *slot = PartSlot::default();
        }
        object_spawn::collect_abandoned(host);
        self.logged_missing_models = false;
        self.logged_models_ready = false;
    }

    /// Computes Sovereign's TWIN underside front-leg beam projector world positions directly
    /// from the animated `FrontClav` (`pose[1]`) bone transform.
    pub fn projector_world_positions(
        ground_origin: [f32; 3],
        world_yaw: f32,
        world_pitch_roll: [f32; 2],
        pose: &Pose14,
        aim: &[[f32; 4]; 2],
    ) -> ([f32; 3], [f32; 3]) {
        let world_q = anim::quat_from_zxy(world_pitch_roll[0], world_pitch_roll[1], world_yaw);
        let make = |side: usize| -> [f32; 3] {
            let loc = Self::muzzle_local(pose, aim[side], side);
            let w = anim::quat_rot(world_q, loc);
            [ground_origin[0] + w[0], ground_origin[1] + w[1], ground_origin[2] + w[2]]
        };
        (make(0), make(1))
    }

    /// A projector arm's pivot and its barrel's rest axis in the Reaper-local frame (`side` 0 = L, 1 = R).
    pub fn barrel_pivot_axis_local(pose: &Pose14, side: usize) -> ([f32; 3], [f32; 3]) {
        let fc = pose[BODY_PARTS[parts_gen::PROJ_PART[side]].pose_idx];
        let p = anim::quat_rot(fc.quat, parts_gen::PROJ_PIVOT[side]);
        (
            [fc.pos[0] + p[0], fc.pos[1] + p[1], fc.pos[2] + p[2]],
            anim::quat_rot(fc.quat, parts_gen::PROJ_AXIS[side]),
        )
    }

    /// The muzzle (beam origin) of an arm turned by `aim` about its pivot, Reaper-local.
    pub fn muzzle_local(pose: &Pose14, aim: [f32; 4], side: usize) -> [f32; 3] {
        let fc = pose[BODY_PARTS[parts_gen::PROJ_PART[side]].pose_idx];
        let (pivot, _) = Self::barrel_pivot_axis_local(pose, side);
        let m = parts_gen::PROJ_MUZZLE[side];
        let q = parts_gen::PROJ_PIVOT[side];
        let arm = anim::quat_rot(aim, anim::quat_rot(fc.quat, [m[0] - q[0], m[1] - q[1], m[2] - q[2]]));
        [pivot[0] + arm[0], pivot[1] + arm[1], pivot[2] + arm[2]]
    }

    /// Computes a Reaper-local point (`+X` right, `+Y` fwd, `+Z` up) in world coordinates.
    pub fn reaper_local_to_world(
        ground_origin: [f32; 3],
        world_yaw: f32,
        world_pitch_roll: [f32; 2],
        local: [f32; 3],
    ) -> [f32; 3] {
        let world_q = anim::quat_from_zxy(world_pitch_roll[0], world_pitch_roll[1], world_yaw);
        let w = anim::quat_rot(world_q, local);
        [ground_origin[0] + w[0], ground_origin[1] + w[1], ground_origin[2] + w[2]]
    }

    /// Applies an animated 14-bone BioWare pose atomically to all 16 body entities + twin projectors.
    pub fn apply_anim_pose(
        &self,
        host: HostPtr,
        ground_origin: [f32; 3],
        world_yaw: f32,
        world_pitch_roll: [f32; 2],
        pose: &Pose14,
        clock_t: f32,
        eyes_visible: bool,
        aim: &[[f32; 4]; 2],
    ) {
        let world_q = anim::quat_from_zxy(world_pitch_roll[0], world_pitch_roll[1], world_yaw);

        let place = |slot_i: usize, local_pos: [f32; 3], local_quat: [f32; 4]| {
            if self.slots[slot_i].state != SlotState::Ready {
                return;
            }
            let h = self.slots[slot_i].handle;
            let p_rot = anim::quat_rot(world_q, local_pos);
            let p_world = [
                ground_origin[0] + p_rot[0],
                ground_origin[1] + p_rot[1],
                ground_origin[2] + p_rot[2],
            ];
            let q_world = anim::quat_mul(world_q, local_quat);
            let rot_rad = anim::quat_to_rage_zxy_rad(q_world);
            natives::set_entity_coords_no_offset(host, h, p_world);
            natives::set_entity_rotation_rad(host, h, rot_rad);
        };

        // Every body part rides one pose bone, its model origin offset in that bone's frame
        for (i, bp) in BODY_PARTS.iter().enumerate() {
            let bone = pose[bp.pose_idx];
            let off = anim::quat_rot(bone.quat, bp.origin);
            // The barrels turn about their pivot (their origin) by the aim rotation
            let quat = if i == parts_gen::PROJ_PART[0] {
                anim::quat_mul(aim[0], bone.quat)
            } else if i == parts_gen::PROJ_PART[1] {
                anim::quat_mul(aim[1], bone.quat)
            } else {
                bone.quat
            };
            place(i, [bone.pos[0] + off[0], bone.pos[1] + off[1], bone.pos[2] + off[2]], quat);
        }

        // Twin underside front-leg projector cores (left + right)
        let (proj_l, proj_r) = Self::projector_world_positions(ground_origin, world_yaw, world_pitch_roll, pose, aim);
        for (slot_i, pos, spin_dir) in [
            (IDX_EYE_L, proj_l, 1.0f32),
            (IDX_EYE_R, proj_r, -1.0f32),
        ] {
            if self.slots[slot_i].state != SlotState::Ready {
                continue;
            }
            let h = self.slots[slot_i].handle;
            if eyes_visible {
                natives::set_entity_visible(host, h, true);
                natives::set_entity_coords_no_offset(host, h, pos);
                natives::set_entity_rotation_rad(host, h, [world_pitch_roll[0], clock_t * 6.5 * spin_dir, world_yaw]);
            } else {
                natives::set_entity_visible(host, h, false);
                natives::set_entity_coords_no_offset(host, h, [pos[0], pos[1], pos[2] + 30.0 * SCALE]);
            }
        }
    }

    /// Lays one projector's self-lit rods end to end from `from` to `to` (`BEAM_SEG_LEN_M` each,
    /// up to `BEAM_SEGS_PER_PROJ`); the last rod is pulled back so it ends exactly at `to`.
    fn apply_single_stream(
        &self,
        host: HostPtr,
        base_slot: usize,
        active: bool,
        from: [f32; 3],
        to: [f32; 3],
        clock_t: f32,
        phase_seed: f32,
    ) {
        if !active {
            for k in 0..BEAM_SEGS_PER_PROJ {
                let idx = base_slot + k;
                if self.slots[idx].state == SlotState::Ready {
                    let h = self.slots[idx].handle;
                    natives::set_entity_visible(host, h, false);
                    natives::set_entity_coords_no_offset(host, h, [from[0], from[1], from[2] + 1200.0]);
                }
            }
            return;
        }
        let dx = to[0] - from[0];
        let dy = to[1] - from[1];
        let dz = to[2] - from[2];
        let dist = (dx * dx + dy * dy + dz * dz).sqrt().max(1.0);
        let dir = [dx / dist, dy / dist, dz / dist];

        let horiz = (dx * dx + dy * dy).sqrt().max(0.0001);
        let pitch = dz.atan2(horiz);
        let yaw = (-dx).atan2(dy);

        let needed = ((dist / BEAM_SEG_LEN_M).ceil() as usize).clamp(1, BEAM_SEGS_PER_PROJ);
        let half_len = BEAM_SEG_LEN_M * 0.5;

        for k in 0..BEAM_SEGS_PER_PROJ {
            let idx = base_slot + k;
            if self.slots[idx].state != SlotState::Ready {
                continue;
            }
            let h = self.slots[idx].handle;
            if k < needed {
                // Rod k covers [k·L, (k+1)·L]; the last is pulled back to end at `to` (an overlap of
                // two opaque self-lit rods doesn't show). A beam shorter than one rod starts behind
                // the projector, inside the hull, so its far end still lands on `to`.
                let center_d = ((k as f32) * BEAM_SEG_LEN_M + half_len).min(dist - half_len);
                let pos = [
                    from[0] + dir[0] * center_d,
                    from[1] + dir[1] * center_d,
                    from[2] + dir[2] * center_d,
                ];
                let roll = clock_t * 3.5 * phase_seed + (k as f32) * 0.65;
                natives::set_entity_visible(host, h, true);
                natives::set_entity_coords_no_offset(host, h, pos);
                natives::set_entity_rotation_rad(host, h, [pitch, roll, yaw]);
            } else {
                natives::set_entity_visible(host, h, false);
                natives::set_entity_coords_no_offset(host, h, [from[0], from[1], from[2] + 1200.0]);
            }
        }
    }

    /// Drives the two underside front-leg projector streams independently: each projector
    /// (`proj_l`, `proj_r`) fires into its own hit point (`hit_l`, `hit_r`) when its `active` flag is set.
    pub fn apply_dual_beams(
        &self,
        host: HostPtr,
        active: [bool; 2],
        proj_l: [f32; 3],
        proj_r: [f32; 3],
        hit_l: [f32; 3],
        hit_r: [f32; 3],
        clock_t: f32,
    ) {
        self.apply_single_stream(host, IDX_BEAM_L0, active[0], proj_l, hit_l, clock_t, 1.0);
        self.apply_single_stream(host, IDX_BEAM_R0, active[1], proj_r, hit_r, clock_t, -1.0);
    }
}

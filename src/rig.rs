#![allow(dead_code)]
//! BioWare-animated Reaper rig: one entity per body part of its [`ReaperModel`] (14 articulated
//! bones; parts reaching past VISE's +-128 m cluster grid are split into sub-parts with their own
//! origins), a self-lit core and a chain of beam rods per projector, and an async task spawner.
//!
//! Model hashes, part origins and projectors come from the generated part tables, written by
//! `tools/build_reaper_props.py` (RAGE +X right, +Y forward, +Z up).

use crate::anim::{self, Pose};
use crate::log;
use crate::model::{GunMount, MAX_GUNS, ReaperModel};
use crate::natives::{self, Entity, handle_valid};
use crate::object_spawn::{self, PollResult};
use crate::vise_abi::HostPtr;

pub const IDX_HULL: usize = 0;

/// Most the projector arms turn from rest (radians). The whole lower arm (about 23 m to the
/// muzzle at 640 m) swings about its collar, so this stays below where it would reach the head.
pub const PROJ_MAX_AIM_RAD: f32 = 0.79; // 45 deg

/// Each projector's turn about its pivot, Reaper-local (identity = rest).
pub type Aim = [[f32; 4]; MAX_GUNS];

#[derive(Clone, Copy)]
pub struct PartSpec {
    pub name: &'static str,
    pub model_hash: u64,
}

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

pub struct ReaperRig {
    model: &'static ReaperModel,
    scale: f32,
    /// Body parts, then one core per projector, then `beam_segs` rods per projector.
    slots: Vec<PartSlot>,
    beam_segs: usize,
    logged_missing_models: bool,
    logged_models_ready: bool,
    /// Body parts stay hidden until the whole rig is up (`reveal`), so it doesn't appear piece by
    /// piece (very visible at 2 km, 110-150 parts; 2026-12-22).
    revealed: bool,
}

impl ReaperRig {
    pub fn new(model: &'static ReaperModel, max_beam_m: f32) -> Self {
        let beam_segs = (max_beam_m / model.beam_seg_len_m).ceil() as usize;
        let n = model.body_parts.len() + model.guns.len() * (1 + beam_segs);
        Self {
            model,
            scale: model.height_m / 320.0,
            slots: vec![PartSlot::default(); n],
            beam_segs,
            logged_missing_models: false,
            logged_models_ready: false,
            revealed: false,
        }
    }

    pub fn part_count(&self) -> usize {
        self.slots.len()
    }

    fn idx_core(&self, gun: usize) -> usize {
        self.model.body_parts.len() + gun
    }

    fn idx_beam(&self, gun: usize) -> usize {
        self.model.body_parts.len() + self.model.guns.len() + gun * self.beam_segs
    }

    fn spec(&self, i: usize) -> PartSpec {
        let m = self.model;
        if let Some(b) = m.body_parts.get(i) {
            PartSpec { name: b.name, model_hash: b.model_hash }
        } else if i < self.idx_beam(0) {
            PartSpec { name: m.core_name, model_hash: m.core_hash }
        } else {
            PartSpec { name: m.beam_name, model_hash: m.beam_hash }
        }
    }

    pub fn ready_count(&self) -> usize {
        self.slots.iter().filter(|s| s.state == SlotState::Ready && handle_valid(s.handle)).count()
    }

    pub fn hull_ready(&self) -> bool {
        self.slots[IDX_HULL].state == SlotState::Ready && handle_valid(self.slots[IDX_HULL].handle)
    }

    pub fn all_ready(&self) -> bool {
        self.ready_count() == self.slots.len()
    }

    pub fn hull_handle(&self) -> Entity {
        self.slots[IDX_HULL].handle
    }

    pub fn ensure_spawned(&mut self, host: HostPtr, anchor: [f32; 3], dt: f32, solid: bool) -> bool {
        object_spawn::collect_abandoned(host);

        let hull = self.spec(IDX_HULL);
        let part_count = self.slots.len();
        if !natives::is_model_valid(host, hull.model_hash) {
            crate::maptypes::request_reaper_addons_once();
            crate::maptypes::poll_pending_addons(dt);
            if !self.logged_missing_models {
                self.logged_missing_models = true;
                let donor_ok = natives::is_model_valid(host, 0x450F_449E_3D93_F610);
                log::info(&format!(
                    "waiting for addon .ztyp stream for {} ({:#018x}); stock donor valid={donor_ok}",
                    hull.name, hull.model_hash
                ));
            }
            return false;
        }

        if !self.logged_models_ready {
            self.logged_models_ready = true;
            natives::request_model(host, 0x450F_449E_3D93_F610);
            log::info(&format!(
                "rig: IS_MODEL_VALID=true for {}; starting {part_count}-part {:.0}m BioWare articulated spawn",
                hull.name, self.model.height_m
            ));
        }

        let mut queued_this_tick = false;
        for i in 0..part_count {
            let spec = self.spec(i);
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
                            // Parts wait here until the hull is ready; solid ones must not wait on the player
                            let stage = [anchor[0], anchor[1], anchor[2] + (150.0 * self.scale).max(450.0)];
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
                            // Body parts carry boxes fitted to their mesh; glows (`_eyes`, `_glow`) and beams never collide
                            let glow = i >= self.model.body_parts.len() || spec.name.ends_with("_eyes") || spec.name.ends_with("_glow");
                            if glow || !solid {
                                natives::disable_entity_collision(host, h);
                            } else {
                                natives::add_own_part(h);
                                if spec.name.ends_with("_lo") {
                                    natives::set_entity_load_collision(host, h, true);
                                }
                            }
                            // Drawn from 8 km, or 5 heights for a Reaper over 1.6 km tall
                            natives::set_entity_lod_dist(host, h, (5.0 * self.model.height_m).max(8000.0) as i32);
                            let body = i < self.model.body_parts.len();
                            natives::set_entity_visible(host, h, body && self.revealed);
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
            natives::remove_own_part(slot.handle);
            *slot = PartSlot::default();
        }
        object_spawn::collect_abandoned(host);
        self.logged_missing_models = false;
        self.logged_models_ready = false;
        self.revealed = false;
    }

    /// Shows every body part at once, and any that spawn later as they come.
    pub fn reveal(&mut self, host: HostPtr) {
        self.revealed = true;
        for i in 0..self.model.body_parts.len() {
            let h = self.slots[i].handle;
            if self.slots[i].state == SlotState::Ready && handle_valid(h) {
                natives::set_entity_visible(host, h, true);
            }
        }
    }

    /// Every projector's muzzle (beam origin) in world coordinates, from the animated pose.
    pub fn projector_world_positions(
        &self,
        ground_origin: [f32; 3],
        world_yaw: f32,
        world_pitch_roll: [f32; 2],
        pose: &Pose,
        aim: &Aim,
    ) -> [[f32; 3]; MAX_GUNS] {
        let mut out = [ground_origin; MAX_GUNS];
        for (i, g) in self.model.guns.iter().enumerate() {
            let loc = Self::muzzle_local(g, pose, aim[i]);
            out[i] = Self::reaper_local_to_world(ground_origin, world_yaw, world_pitch_roll, loc);
        }
        out
    }

    /// A projector's pivot and its barrel's rest axis in the Reaper-local frame.
    pub fn barrel_pivot_axis_local(g: &GunMount, pose: &Pose) -> ([f32; 3], [f32; 3]) {
        let bone = pose[g.pose_idx];
        let p = anim::quat_rot(bone.quat, g.pivot);
        (
            [bone.pos[0] + p[0], bone.pos[1] + p[1], bone.pos[2] + p[2]],
            anim::quat_rot(bone.quat, g.axis),
        )
    }

    /// The muzzle (beam origin) of a projector turned by `aim` about its pivot, Reaper-local.
    pub fn muzzle_local(g: &GunMount, pose: &Pose, aim: [f32; 4]) -> [f32; 3] {
        let (pivot, _) = Self::barrel_pivot_axis_local(g, pose);
        let (m, q) = (g.muzzle, g.pivot);
        let arm = anim::quat_rot(aim, anim::quat_rot(pose[g.pose_idx].quat, [m[0] - q[0], m[1] - q[1], m[2] - q[2]]));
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

    /// Applies an animated 14-bone BioWare pose atomically to every body entity and projector core.
    pub fn apply_anim_pose(
        &self,
        host: HostPtr,
        ground_origin: [f32; 3],
        world_yaw: f32,
        world_pitch_roll: [f32; 2],
        pose: &Pose,
        clock_t: f32,
        eyes_visible: bool,
        aim: &Aim,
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
        for (i, bp) in self.model.body_parts.iter().enumerate() {
            let bone = pose[bp.pose_idx];
            let off = anim::quat_rot(bone.quat, bp.origin);
            // The barrels turn about their pivot (their origin) by the aim rotation
            let quat = match self.model.guns.iter().position(|g| g.part == Some(i)) {
                Some(k) => anim::quat_mul(aim[k], bone.quat),
                None => bone.quat,
            };
            place(i, [bone.pos[0] + off[0], bone.pos[1] + off[1], bone.pos[2] + off[2]], quat);
        }

        // Projector cores
        let muzzles = self.projector_world_positions(ground_origin, world_yaw, world_pitch_roll, pose, aim);
        for k in 0..self.model.guns.len() {
            let (slot_i, pos) = (self.idx_core(k), muzzles[k]);
            let spin_dir = if k % 2 == 0 { 1.0f32 } else { -1.0 };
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
                natives::set_entity_coords_no_offset(host, h, [pos[0], pos[1], pos[2] + 30.0 * self.scale]);
            }
        }
    }

    /// Lays one projector's self-lit rods end to end from `from` to `to` (`beam_seg_len_m` each,
    /// up to `beam_segs`); the last rod is pulled back so it ends exactly at `to`. Each rod is
    /// turned about its own axis so its texture's middle (u = 0, local +X) faces the camera: the
    /// texture is ME3's beam seen across its width, hot core in the middle, so it reads the same
    /// from any side. A small jitter in that turn makes the noise flicker.
    fn apply_single_stream(
        &self,
        host: HostPtr,
        gun: usize,
        active: bool,
        from: [f32; 3],
        to: [f32; 3],
        cam: [f32; 3],
        clock_t: f32,
        phase_seed: f32,
    ) {
        let base_slot = self.idx_beam(gun);
        let seg_len = self.model.beam_seg_len_m;
        if !active {
            for k in 0..self.beam_segs {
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

        let needed = ((dist / seg_len).ceil() as usize).clamp(1, self.beam_segs);
        let half_len = seg_len * 0.5;

        for k in 0..self.beam_segs {
            let idx = base_slot + k;
            if self.slots[idx].state != SlotState::Ready {
                continue;
            }
            let h = self.slots[idx].handle;
            if k < needed {
                // Rod k covers [k·L, (k+1)·L]; the last is pulled back to end at `to` (an overlap of
                // two opaque self-lit rods doesn't show). A beam shorter than one rod starts behind
                // the projector, inside the hull, so its far end still lands on `to`.
                let center_d = ((k as f32) * seg_len + half_len).min(dist - half_len);
                let pos = [
                    from[0] + dir[0] * center_d,
                    from[1] + dir[1] * center_d,
                    from[2] + dir[2] * center_d,
                ];
                let roll = face_camera_roll(pitch, yaw, pos, cam)
                    + 0.10 * (clock_t * 23.0 * phase_seed + (k as f32) * 1.7).sin()
                    + 0.05 * (clock_t * 61.0 + (k as f32) * 0.9).sin();
                natives::set_entity_visible(host, h, true);
                natives::set_entity_coords_no_offset(host, h, pos);
                natives::set_entity_rotation_rad(host, h, [pitch, roll, yaw]);
            } else {
                natives::set_entity_visible(host, h, false);
                natives::set_entity_coords_no_offset(host, h, [from[0], from[1], from[2] + 1200.0]);
            }
        }
    }

    /// Drives every projector's beam independently: projector `k` fires from `from[k]` into
    /// `to[k]` while `active[k]` is set.
    pub fn apply_beams(
        &self,
        host: HostPtr,
        active: [bool; MAX_GUNS],
        from: &[[f32; 3]; MAX_GUNS],
        to: &[[f32; 3]; MAX_GUNS],
        cam: [f32; 3],
        clock_t: f32,
    ) {
        for k in 0..self.model.guns.len() {
            let seed = if k % 2 == 0 { 1.0 } else { -1.0 };
            self.apply_single_stream(host, k, active[k], from[k], to[k], cam, clock_t, seed);
        }
    }
}

/// The roll (rad) that turns a rod placed at `pos` with `pitch` and `yaw` (rotation order 2,
/// R = Rz(yaw) Rx(pitch) Ry(roll), length along local +Y) so its local +X points at the camera.
/// The camera is taken into the rod's frame before the roll, then the roll is the angle of the
/// camera round the rod's axis, measured in its local XZ plane.
pub fn face_camera_roll(pitch: f32, yaw: f32, pos: [f32; 3], cam: [f32; 3]) -> f32 {
    let d = [cam[0] - pos[0], cam[1] - pos[1], cam[2] - pos[2]];
    // Undo the yaw (Rz^T)
    let (sy, cy) = yaw.sin_cos();
    let x1 = cy * d[0] + sy * d[1];
    let y1 = -sy * d[0] + cy * d[1];
    let z1 = d[2];
    // Undo the pitch (Rx^T)
    let (sp, cp) = pitch.sin_cos();
    let _y2 = cp * y1 + sp * z1;
    let z2 = -sp * y1 + cp * z1;
    // Ry(roll) * (1, 0, 0) = (cos roll, 0, -sin roll) must point along (x1, z2)
    (-z2).atan2(x1)
}

#![allow(dead_code)]
//! 16-part 320 m BioWare-animated Sovereign-class Reaper rig (14 articulated bones +
//! split upper dorsal crest & folded claws to stay inside RAGE9's +/-128 m cluster grid)
//! + TWIN underside front-leg beam projectors (anchored to FrontClav) + 12-segment
//! dual converging high-speed molten-metal streams + direct async task spawner.
//!
//! Geometry hashes and projector sockets match `reaper_rig_meta.json` emitted by
//! `tools/build_reaper_props.py` (320 m tall, RAGE +X right, +Y forward, +Z up).

use crate::anim::{self, Pose14};
use crate::log;
use crate::natives::{self, Entity, handle_valid};
use crate::object_spawn::{self, PollResult};
use crate::vise_abi::HostPtr;

pub const IDX_HULL: usize = 0;
pub const IDX_CREST: usize = 1;
pub const IDX_CLAWS: usize = 2;
pub const IDX_FC_CLAV: usize = 3; // pose[1] (FrontClav)
// 16 body entities: 0=hull, 1=crest, 2=claws, 3..15=pose[1..13]
pub const BODY_ENTITY_COUNT: usize = 16;
pub const IDX_EYE_L: usize = BODY_ENTITY_COUNT;     // 16
pub const IDX_EYE_R: usize = BODY_ENTITY_COUNT + 1; // 17
pub const IDX_BEAM_L0: usize = BODY_ENTITY_COUNT + 2; // 18..23 (6 segments left projector)
pub const BEAM_SEGS_PER_PROJ: usize = 6;
pub const IDX_BEAM_R0: usize = IDX_BEAM_L0 + BEAM_SEGS_PER_PROJ; // 24..29 (6 segments right projector)
pub const BEAM_SEG_TOTAL: usize = BEAM_SEGS_PER_PROJ * 2; // 12 beam segments
pub const PART_COUNT: usize = IDX_BEAM_L0 + BEAM_SEG_TOTAL; // 30 spawned entities
pub const UNIQUE_MODEL_COUNT: usize = 18; // 16 body + eye + beam

pub const BEAM_SEG_LEN_M: f32 = 80.0;
pub const CREST_ORIGIN_ON_ROOT_M: [f32; 3] = [0.0, 0.0, 120.0];

/// Exact twin underside front-leg projector sockets in `FrontClav` (`pose[1]`) local space (320 m),
/// seated cleanly inside the forward faces of the twin lower projector barrels.
pub const PROJ_L_ON_FCCLAV_M: [f32; 3] = [-7.355, -3.100, -17.883];
pub const PROJ_R_ON_FCCLAV_M: [f32; 3] = [7.355, -3.100, -17.883];

#[derive(Clone, Copy)]
pub struct PartSpec {
    pub name: &'static str,
    pub model_hash: u64,
}

/// All 18 unique `.zdr`/`.ztyp` add-on models registered via `maptypes.rs`.
pub const UNIQUE_MODELS: [PartSpec; UNIQUE_MODEL_COUNT] = [
    PartSpec { name: "reaper_sov_hull",    model_hash: 0x8634_2861_2D83_A869 },
    PartSpec { name: "reaper_sov_crest",   model_hash: 0x41CF_AF0B_F32B_C152 },
    PartSpec { name: "reaper_sov_claws",   model_hash: 0xCEF0_09A4_2169_6EA7 },
    PartSpec { name: "reaper_sov_fc_clav", model_hash: 0x00BF_76E7_EC4C_E738 },
    PartSpec { name: "reaper_sov_fc_up",   model_hash: 0x387B_E954_413A_7FAF },
    PartSpec { name: "reaper_sov_fc_lo",   model_hash: 0xB826_75F2_CC31_5B55 },
    PartSpec { name: "reaper_sov_fl_up",   model_hash: 0x1490_2106_6A41_BF37 },
    PartSpec { name: "reaper_sov_fl_lo",   model_hash: 0xC592_DAF7_EDFC_6A95 },
    PartSpec { name: "reaper_sov_fr_up",   model_hash: 0xE9A8_D10A_0009_BB87 },
    PartSpec { name: "reaper_sov_fr_lo",   model_hash: 0x4A59_EAC5_6E5D_D69B },
    PartSpec { name: "reaper_sov_bl_up",   model_hash: 0x83B8_6860_372D_A0A7 },
    PartSpec { name: "reaper_sov_bl_mid",  model_hash: 0x8422_E099_E41E_2045 },
    PartSpec { name: "reaper_sov_bl_lo",   model_hash: 0xD367_12B9_C053_8DD2 },
    PartSpec { name: "reaper_sov_br_up",   model_hash: 0x4D93_7972_2089_D3A3 },
    PartSpec { name: "reaper_sov_br_mid",  model_hash: 0x7862_B2C1_9DB3_3749 },
    PartSpec { name: "reaper_sov_br_lo",   model_hash: 0xA6E6_C2EC_A0E1_55A3 },
    PartSpec { name: "reaper_sov_eye",     model_hash: 0xA341_7AB8_9FD7_38D8 },
    PartSpec { name: "reaper_sov_beam",    model_hash: 0xBFCA_D593_E5FF_78B1 },
];

pub const PARTS: [PartSpec; PART_COUNT] = [
    // 16 body entities
    UNIQUE_MODELS[0],  // hull
    UNIQUE_MODELS[1],  // crest
    UNIQUE_MODELS[2],  // claws
    UNIQUE_MODELS[3],  // fc_clav
    UNIQUE_MODELS[4],  // fc_up
    UNIQUE_MODELS[5],  // fc_lo
    UNIQUE_MODELS[6],  // fl_up
    UNIQUE_MODELS[7],  // fl_lo
    UNIQUE_MODELS[8],  // fr_up
    UNIQUE_MODELS[9],  // fr_lo
    UNIQUE_MODELS[10], // bl_up
    UNIQUE_MODELS[11], // bl_mid
    UNIQUE_MODELS[12], // bl_lo
    UNIQUE_MODELS[13], // br_up
    UNIQUE_MODELS[14], // br_mid
    UNIQUE_MODELS[15], // br_lo
    // 2 underside front-leg projector cores (left + right)
    UNIQUE_MODELS[16], // eye L
    UNIQUE_MODELS[16], // eye R
    // 6 left molten-metal beam segments (480 m reach)
    UNIQUE_MODELS[17],
    UNIQUE_MODELS[17],
    UNIQUE_MODELS[17],
    UNIQUE_MODELS[17],
    UNIQUE_MODELS[17],
    UNIQUE_MODELS[17],
    // 6 right molten-metal beam segments (480 m reach)
    UNIQUE_MODELS[17],
    UNIQUE_MODELS[17],
    UNIQUE_MODELS[17],
    UNIQUE_MODELS[17],
    UNIQUE_MODELS[17],
    UNIQUE_MODELS[17],
];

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
                "rig: IS_MODEL_VALID=true for reaper_sov_hull; starting {PART_COUNT}-part 320m BioWare articulated spawn"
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
                            let stage = [anchor[0], anchor[1], anchor[2] + 150.0];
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
    ) -> ([f32; 3], [f32; 3]) {
        let world_q = anim::quat_from_zxy(world_pitch_roll[0], world_pitch_roll[1], world_yaw);
        let fc = pose[1]; // FrontClav
        let make = |off: [f32; 3]| -> [f32; 3] {
            let r = anim::quat_rot(fc.quat, off);
            let loc = [fc.pos[0] + r[0], fc.pos[1] + r[1], fc.pos[2] + r[2]];
            let w = anim::quat_rot(world_q, loc);
            [ground_origin[0] + w[0], ground_origin[1] + w[1], ground_origin[2] + w[2]]
        };
        (make(PROJ_L_ON_FCCLAV_M), make(PROJ_R_ON_FCCLAV_M))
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

        // 0: hull, 1: crest (+120 m along Root +Z), 2: claws (Root origin)
        let root = pose[0];
        place(IDX_HULL, root.pos, root.quat);
        let crest_off = anim::quat_rot(root.quat, CREST_ORIGIN_ON_ROOT_M);
        place(
            IDX_CREST,
            [root.pos[0] + crest_off[0], root.pos[1] + crest_off[1], root.pos[2] + crest_off[2]],
            root.quat,
        );
        place(IDX_CLAWS, root.pos, root.quat);

        // 3..15: FrontClav + 12 articulated leg segments (pose[1..13])
        for bone_i in 1..anim::BODY_PART_COUNT {
            place(bone_i + 2, pose[bone_i].pos, pose[bone_i].quat);
        }

        // Twin underside front-leg projector cores (left + right)
        let (proj_l, proj_r) = Self::projector_world_positions(ground_origin, world_yaw, world_pitch_roll, pose);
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
                natives::set_entity_coords_no_offset(host, h, [pos[0], pos[1], pos[2] + 30.0]);
            }
        }
    }

    /// Positions one projector's 6 high-speed streaming molten-metal segments (`80 m` each, 480 m reach)
    /// scrolling rapidly downward (`220 m/s`) from `from` into `to` for a liquid-metal flow effect.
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

        // Smooth high-speed axial pulse along the razor-straight emissive laser lance
        let scroll = (clock_t * 150.0 + phase_seed * 19.0).rem_euclid(BEAM_SEG_LEN_M);
        let needed = ((dist / BEAM_SEG_LEN_M).ceil() as usize + 1).clamp(1, BEAM_SEGS_PER_PROJ);
        let half_len = BEAM_SEG_LEN_M * 0.5;

        for k in 0..BEAM_SEGS_PER_PROJ {
            let idx = base_slot + k;
            if self.slots[idx].state != SlotState::Ready {
                continue;
            }
            let h = self.slots[idx].handle;
            if k < needed {
                let raw_d = (k as f32) * BEAM_SEG_LEN_M + scroll - half_len;
                let center_d = if dist <= BEAM_SEG_LEN_M {
                    dist * 0.5
                } else {
                    raw_d.clamp(half_len * 0.94, (dist - half_len * 0.88).max(half_len))
                };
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

    /// Fires TWIN converging high-speed molten-metal streams from both underside front-leg projectors
    /// (`proj_l` and `proj_r`) directly into `hit`.
    pub fn apply_dual_beams(
        &self,
        host: HostPtr,
        active: bool,
        proj_l: [f32; 3],
        proj_r: [f32; 3],
        hit: [f32; 3],
        clock_t: f32,
    ) {
        self.apply_single_stream(host, IDX_BEAM_L0, active, proj_l, hit, clock_t, 1.0);
        self.apply_single_stream(host, IDX_BEAM_R0, active, proj_r, hit, clock_t, -1.0);
    }
}

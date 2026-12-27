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
use crate::perf;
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
    /// Whether it was last told to show or hide (`None`: not told yet, or due a reminder).
    shown: Option<bool>,
    /// The part it is attached to, which carries it along.
    attached: Option<Entity>,
    /// Where it was last put, and how it was turned.
    placed: Option<([f32; 3], [f32; 4])>,
}

impl Default for PartSlot {
    fn default() -> Self {
        Self { state: SlotState::Empty, handle: [0, 0], task_idx: None, timer: 0.0, retries: 0, shown: None, attached: None, placed: None }
    }
}

pub struct ReaperRig {
    model: &'static ReaperModel,
    scale: f32,
    /// Body parts, then one core per projector, then `beam_segs` rods per projector, then
    /// `charged_segs` thicker ones per projector.
    slots: Vec<PartSlot>,
    beam_segs: usize,
    charged_segs: usize,
    logged_missing_models: bool,
    logged_models_ready: bool,
    /// Body parts stay hidden until the whole rig is up (`reveal`), so it doesn't appear piece by
    /// piece (very visible at 2 km, 110-150 parts; 2026-12-22).
    revealed: bool,
    /// How opaque the body is (255: solid), and the next part to be told that again.
    alpha: i32,
    fade_next: usize,
    /// The next core or rod to be told again whether it shows (one a frame, in case the game reset it).
    remind: usize,
    /// For each body part, the first one on the same bone (itself if it is that one), which the
    /// others are attached to.
    anchor: Vec<usize>,
    attach: bool,
    /// Whether body parts were spawned solid.
    solid: bool,
    /// For each part others are attached to, how far the outermost point of them all is from it (m).
    reach: Vec<f32>,
}

/// A part is left where it is until it would move this share of the view's height: a third of a pixel at
/// 1080 lines. Moving one costs the game about 20 us, and far off most move less than that a frame.
const UNSEEN_MOVE: f32 = 0.0003;

/// Whether anything within `reach` (m) of a part put at `was` would be seen to move, from `cam`, if the
/// part went to `now`: by its shift, and by its turn (each is a call of its own). `per_m`: the smallest
/// move that shows, per metre of distance.
fn seen_to_move(was: ([f32; 3], [f32; 4]), now: ([f32; 3], [f32; 4]), reach: f32, cam: [f32; 3], per_m: f32) -> [bool; 2] {
    let len = |v: [f32; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let gap = |a: [f32; 3], b: [f32; 3]| len([a[0] - b[0], a[1] - b[1], a[2] - b[2]]);
    // A small turn is twice the distance between its quaternions (q and -q are the same turn)
    let apart = |s: f32| (0..4).map(|k| (was.1[k] - s * now.1[k]).powi(2)).sum::<f32>().sqrt();
    let turn = 2.0 * apart(1.0).min(apart(-1.0));
    let least = per_m * (gap(now.0, cam) - reach).max(0.0);
    [gap(was.0, now.0) > least, turn * reach > least]
}

impl ReaperRig {
    pub fn new(model: &'static ReaperModel, max_beam_m: f32) -> Self {
        let beam_segs = (max_beam_m / model.beam_seg_len_m).ceil() as usize;
        let charged_segs = model.charged_beam.map_or(0, |b| (max_beam_m / b.seg_len_m).ceil() as usize);
        let n = model.body_parts.len() + model.guns.len() * (1 + beam_segs + charged_segs);
        Self {
            model,
            scale: model.height_m / 320.0,
            slots: vec![PartSlot::default(); n],
            beam_segs,
            charged_segs,
            logged_missing_models: false,
            logged_models_ready: false,
            revealed: false,
            alpha: 255,
            fade_next: 0,
            remind: 0,
            anchor: anchors(model),
            attach: false,
            solid: false,
            // (With no shapes to measure: further than any part reaches)
            reach: crate::shape::reaches(model, &anchors(model)).unwrap_or_else(|| vec![model.height_m * 0.25; model.body_parts.len()]),
        }
    }

    pub fn part_count(&self) -> usize {
        self.slots.len()
    }

    /// Parts the game hasn't made yet.
    pub fn parts_to_come(&self) -> usize {
        self.slots.iter().filter(|s| s.state != SlotState::Ready).count()
    }

    fn idx_core(&self, gun: usize) -> usize {
        self.model.body_parts.len() + gun
    }

    fn idx_beam(&self, gun: usize) -> usize {
        self.model.body_parts.len() + self.model.guns.len() + gun * self.beam_segs
    }

    fn idx_charged(&self, gun: usize) -> usize {
        self.idx_beam(self.model.guns.len()) + gun * self.charged_segs
    }

    fn spec(&self, i: usize) -> PartSpec {
        let m = self.model;
        if let Some(b) = m.body_parts.get(i) {
            PartSpec { name: b.name, model_hash: b.model_hash }
        } else if i < self.idx_beam(0) {
            PartSpec { name: m.core_name, model_hash: m.core_hash }
        } else if let Some(b) = m.charged_beam.filter(|_| i >= self.idx_charged(0)) {
            PartSpec { name: b.name, model_hash: b.hash }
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

        self.solid = solid;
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

        let _span = perf::span("parts");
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
                            let stage = [anchor[0], anchor[1], STOWED_Z];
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
                            let glow = i >= self.model.body_parts.len() || is_glow(spec.name);
                            if glow {
                                natives::cast_no_shadow(host, h);
                            }
                            if glow || !solid {
                                natives::disable_entity_collision(host, h);
                            } else {
                                natives::add_own_part(h);
                                if spec.name.ends_with("_lo") {
                                    natives::set_entity_load_collision(host, h, true);
                                }
                            }
                            // Drawn from 8 km, or 5 heights for a Reaper over 1.6 km tall. (More than 10 km
                            // does nothing: see `FADE_M` in reaper.rs)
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
        self.attach = false;
        // Backwards, so attached parts go before the one that carries them
        for slot in self.slots.iter_mut().rev() {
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
        self.alpha = 255;
    }

    /// Fades the body: `shows` is 1 for solid, 0 for nothing. The game misses some parts now and then, so
    /// those are told again in turn. (At 0 it goes on drawing some: take it away then.)
    pub fn fade(&mut self, host: HostPtr, shows: f32) {
        let a = (shows.clamp(0.0, 1.0) * 255.0) as i32;
        if a == 255 && self.alpha == 255 {
            return;
        }
        let n = self.model.body_parts.len();
        let moved = (a - self.alpha).abs() >= 8 || (a == 255 && self.alpha != 255);
        if moved {
            self.alpha = a;
        }
        for _ in 0..if moved { n } else { 12.min(n) } {
            let slot = &self.slots[self.fade_next % n];
            if slot.state == SlotState::Ready {
                natives::set_entity_alpha(host, slot.handle, self.alpha);
            }
            self.fade_next = (self.fade_next + 1) % n;
        }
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

    /// Attaches every body part to the first one on its bone from now on.
    pub fn attach_parts(&mut self) {
        self.attach = true;
    }

    /// Nothing hits its parts any more. For a Reaper taking off: at hundreds of metres a second, solid
    /// legs fling what they touch so hard that the game stretches people and cars across the sky.
    pub fn let_go(&mut self, host: HostPtr) {
        if !self.solid {
            return;
        }
        self.solid = false;
        for (i, bp) in self.model.body_parts.iter().enumerate() {
            if self.slots[i].state == SlotState::Ready && !is_glow(bp.name) {
                natives::disable_entity_collision(host, self.slots[i].handle);
                // Attached ones took their collision with them, so they are attached again without it
                self.slots[i].attached = None;
            }
        }
    }

    /// Attaches the parts that aren't yet (or whose carrier was replaced). Both must be spawned.
    fn update_attachments(&mut self, host: HostPtr) {
        for (i, bp) in self.model.body_parts.iter().enumerate() {
            let a = self.anchor[i];
            if a == i || self.slots[i].state != SlotState::Ready || self.slots[a].state != SlotState::Ready {
                continue;
            }
            let to = self.slots[a].handle;
            if self.slots[i].attached == Some(to) {
                continue;
            }
            let from = self.model.body_parts[a].origin;
            // Parts on one bone are always turned alike, so only the offset between them matters
            let offset = [bp.origin[0] - from[0], bp.origin[1] - from[1], bp.origin[2] - from[2]];
            natives::attach_entity(host, self.slots[i].handle, to, offset, self.solid && !is_glow(bp.name));
            self.slots[i].attached = Some(to);
            // Its carrier has to be put in place again to bring it along
            self.slots[a].placed = None;
        }
    }

    /// For the timing log: how many parts stand where the pose puts them, and how many solid ones a
    /// ray meets there.
    pub fn check_parts(&self, host: HostPtr, ground_origin: [f32; 3], world_yaw: f32, world_pitch_roll: [f32; 2], pose: &Pose, tag: &str) {
        let (mut worst, mut worst_name, mut solid, mut met) = (0.0f32, "", 0, 0);
        let mut missed = Vec::new();
        for (i, bp) in self.model.body_parts.iter().enumerate() {
            if self.slots[i].state != SlotState::Ready {
                continue;
            }
            let h = self.slots[i].handle;
            let bone = pose[bp.pose_idx];
            let world = |p: [f32; 3]| {
                let r = anim::quat_rot(bone.quat, p);
                Self::reaper_local_to_world(ground_origin, world_yaw, world_pitch_roll, [bone.pos[0] + r[0], bone.pos[1] + r[1], bone.pos[2] + r[2]])
            };
            let want = world(bp.origin);
            if let Some(at) = natives::get_entity_coords(host, h) {
                let off = ((at[0] - want[0]).powi(2) + (at[1] - want[1]).powi(2) + (at[2] - want[2]).powi(2)).sqrt();
                if off > worst {
                    (worst, worst_name) = (off, bp.name);
                }
            }
            if !self.solid || is_glow(bp.name) {
                continue;
            }
            solid += 1;
            // Along each axis through its origin, both ways
            let r = 0.4 * self.model.height_m;
            let hit = [[r, 0.0, 0.0], [0.0, r, 0.0], [0.0, 0.0, r]].iter().any(|d| {
                let o = bp.origin;
                let (a, b) = (world([o[0] + d[0], o[1] + d[1], o[2] + d[2]]), world([o[0] - d[0], o[1] - d[1], o[2] - d[2]]));
                natives::ray_meets(host, a, b, h) || natives::ray_meets(host, b, a, h)
            });
            if hit {
                met += 1;
            } else {
                missed.push(bp.name);
            }
        }
        missed.truncate(8);
        let attached = self.slots.iter().filter(|s| s.attached.is_some()).count();
        log::info(&format!(
            "rig: {tag} check: {attached} parts attached, worst {worst:.2} m out of place ({worst_name}), rays meet {met}/{solid} solid parts, missed {missed:?}"
        ));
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
        &mut self,
        host: HostPtr,
        ground_origin: [f32; 3],
        world_yaw: f32,
        world_pitch_roll: [f32; 2],
        pose: &Pose,
        clock_t: f32,
        eyes_visible: bool,
        aim: &Aim,
        cam: [f32; 3],
        fov: f32,
    ) {
        if self.attach {
            self.update_attachments(host);
        }
        let world_q = anim::quat_from_zxy(world_pitch_roll[0], world_pitch_roll[1], world_yaw);

        let reach = &self.reach;
        let parked = (!self.revealed).then_some(STOWED_Z);
        // Puts a part where its bone is; false if it was left where it is
        let place = |slot: &mut PartSlot, i: usize, local_pos: [f32; 3], local_quat: [f32; 4]| -> bool {
            if slot.state != SlotState::Ready {
                return false;
            }
            let h = slot.handle;
            let p_rot = anim::quat_rot(world_q, local_pos);
            let p_world = [
                ground_origin[0] + p_rot[0],
                ground_origin[1] + p_rot[1],
                parked.unwrap_or(ground_origin[2] + p_rot[2]),
            ];
            let q_world = anim::quat_mul(world_q, local_quat);
            let now = (p_world, q_world);
            let [shifts, turns] = slot.placed.map_or([true; 2], |was| seen_to_move(was, now, reach[i], cam, UNSEEN_MOVE * fov));
            let put = slot.placed.get_or_insert(now);
            if shifts {
                put.0 = p_world;
                natives::set_entity_coords_no_offset(host, h, p_world);
            }
            if turns {
                put.1 = q_world;
                natives::set_entity_rotation_rad(host, h, anim::quat_to_rage_zxy_rad(q_world));
            }
            shifts || turns
        };

        // Every body part rides one pose bone, its model origin offset in that bone's frame
        let mut carries = vec![false; self.model.body_parts.len()];
        let mut moved = vec![false; self.model.body_parts.len()];
        for (i, bp) in self.model.body_parts.iter().enumerate() {
            let a = self.anchor[i];
            if self.slots[i].attached.is_some_and(|to| self.slots[a].state == SlotState::Ready && self.slots[a].handle == to) {
                carries[a] = true;
                self.slots[i].placed = None;
                continue;
            }
            let bone = pose[bp.pose_idx];
            let off = anim::quat_rot(bone.quat, bp.origin);
            // The barrels turn about their pivot (their origin) by the aim rotation
            let quat = match self.model.guns.iter().position(|g| g.part == Some(i)) {
                Some(k) => anim::quat_mul(aim[k], bone.quat),
                None => bone.quat,
            };
            moved[i] = place(&mut self.slots[i], i, [bone.pos[0] + off[0], bone.pos[1] + off[1], bone.pos[2] + off[2]], quat);
        }

        // The attached parts follow now, not when the game next gets to them
        for (i, _) in carries.iter().enumerate().filter(|&(i, c)| *c && moved[i]) {
            natives::process_attachments(host, self.slots[i].handle);
        }

        // Projector cores
        let muzzles = self.projector_world_positions(ground_origin, world_yaw, world_pitch_roll, pose, aim);
        for k in 0..self.model.guns.len() {
            let (slot_i, pos) = (self.idx_core(k), muzzles[k]);
            let spin_dir = if k % 2 == 0 { 1.0f32 } else { -1.0 };
            // (Until the body shows they stay down where they came in)
            if self.slots[slot_i].state != SlotState::Ready || !self.revealed {
                continue;
            }
            let h = self.slots[slot_i].handle;
            if eyes_visible {
                self.show(host, slot_i, true);
                natives::set_entity_coords_no_offset(host, h, pos);
                natives::set_entity_rotation_rad(host, h, [world_pitch_roll[0], clock_t * 6.5 * spin_dir, world_yaw]);
            } else if self.show(host, slot_i, false) {
                natives::set_entity_coords_no_offset(host, h, [pos[0], pos[1], STOWED_Z]);
            }
        }
    }

    /// Shows or hides a core or rod if it isn't already; true if the game was told.
    fn show(&mut self, host: HostPtr, slot_i: usize, on: bool) -> bool {
        let slot = &mut self.slots[slot_i];
        if slot.shown == Some(on) {
            return false;
        }
        slot.shown = Some(on);
        natives::set_entity_visible(host, slot.handle, on);
        true
    }

    /// Lays one set of a projector's self-lit rods (its first slot, how many, and their length) end to end
    /// from `from` to `to`; the last rod is pulled back so it ends exactly at `to`. Each rod is
    /// turned about its own axis so its texture's middle (u = 0, local +X) faces the camera: the
    /// texture is ME3's beam seen across its width, hot core in the middle, so it reads the same
    /// from any side. A small jitter in that turn makes the noise flicker.
    #[allow(clippy::too_many_arguments)]
    fn apply_single_stream(
        &mut self,
        host: HostPtr,
        (base_slot, segs, seg_len): (usize, usize, f32),
        active: bool,
        from: [f32; 3],
        to: [f32; 3],
        cam: [f32; 3],
        clock_t: f32,
        phase_seed: f32,
    ) {
        if !active {
            for k in 0..segs {
                let idx = base_slot + k;
                if self.slots[idx].state == SlotState::Ready && self.show(host, idx, false) {
                    let h = self.slots[idx].handle;
                    natives::set_entity_coords_no_offset(host, h, [from[0], from[1], STOWED_Z]);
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

        let needed = ((dist / seg_len).ceil() as usize).clamp(1, segs);
        let half_len = seg_len * 0.5;

        for k in 0..segs {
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
                self.show(host, idx, true);
                natives::set_entity_coords_no_offset(host, h, pos);
                natives::set_entity_rotation_rad(host, h, [pitch, roll, yaw]);
            } else if self.show(host, idx, false) {
                natives::set_entity_coords_no_offset(host, h, [from[0], from[1], STOWED_Z]);
            }
        }
    }

    /// Drives every projector's beam independently: projector `k` fires from `from[k]` into
    /// `to[k]` while `active[k]` is set, with its thicker rods if `charged[k]`.
    pub fn apply_beams(
        &mut self,
        host: HostPtr,
        active: [bool; MAX_GUNS],
        charged: [bool; MAX_GUNS],
        from: &[[f32; 3]; MAX_GUNS],
        to: &[[f32; 3]; MAX_GUNS],
        cam: [f32; 3],
        clock_t: f32,
    ) {
        let body = self.model.body_parts.len();
        if self.slots.len() > body {
            self.remind = (self.remind + 1) % (self.slots.len() - body);
            self.slots[body + self.remind].shown = None;
        }
        for k in 0..self.model.guns.len() {
            let seed = if k % 2 == 0 { 1.0 } else { -1.0 };
            let rods = (self.idx_beam(k), self.beam_segs, self.model.beam_seg_len_m);
            self.apply_single_stream(host, rods, active[k] && !charged[k], from[k], to[k], cam, clock_t, seed);
            if let Some(b) = self.model.charged_beam {
                let rods = (self.idx_charged(k), self.charged_segs, b.seg_len_m);
                self.apply_single_stream(host, rods, active[k] && charged[k], from[k], to[k], cam, clock_t, seed);
            }
        }
    }
}

/// How deep what isn't in use waits, out of sight: cores, rods, and body parts until all of them are there.
/// The game goes on drawing some that were told to hide. And no deeper: what is put 200 m down or more it
/// brings back at once, to 20 m above whatever stands there, which may be the Reaper itself. Spare rods lay
/// about its hull like that (user, 2026-12-25: "beam objects spawning above the reapers in the sky").
const STOWED_Z: f32 = -180.0;

/// Parts that never collide.
fn is_glow(name: &str) -> bool {
    name.ends_with("_eyes") || name.ends_with("_glow")
}

/// For each body part, the first one on the same bone. Turning barrels (a gun's `part`) don't stay
/// aligned with their bone, so each of those is its own.
fn anchors(model: &ReaperModel) -> Vec<usize> {
    let turns = |i: usize| model.guns.iter().any(|g| g.part == Some(i));
    (0..model.body_parts.len())
        .map(|i| {
            let bone = model.body_parts[i].pose_idx;
            (0..i).find(|&k| !turns(i) && !turns(k) && model.body_parts[k].pose_idx == bone).unwrap_or(i)
        })
        .collect()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_are_moved_before_it_shows() {
        let still = ([1000.0, 0.0, 50.0], [0.0, 0.0, 0.0, 1.0]);
        let turned = |a: f32| [0.0, 0.0, (a / 2.0).sin(), (a / 2.0).cos()];
        let per_m = UNSEEN_MOVE * 0.87; // 50 degrees
        let cam = [0.0, 0.0, 2.0];
        let shows = |now, reach| seen_to_move(still, now, reach, cam, per_m);
        assert_eq!(shows(still, 100.0), [false, false]);
        // 0.26 mm for each metre away: 0.23 m at 900 m
        assert_eq!(shows(([1000.2, 0.0, 50.0], still.1), 100.0), [false, false]);
        assert_eq!(shows(([1000.3, 0.0, 50.0], still.1), 100.0), [true, false]);
        // Turning moves its far end: 0.002 rad at 100 m is 0.2 m
        assert_eq!(shows((still.0, turned(0.002)), 100.0), [false, false]);
        assert_eq!(shows((still.0, turned(0.003)), 100.0), [false, true]);
        // The same turn the other way round is no move at all
        assert_eq!(shows((still.0, turned(0.0).map(|c| -c)), 100.0), [false, false]);
        // Close by, every move shows
        assert_eq!(seen_to_move(([90.0, 0.0, 0.0], still.1), ([90.001, 0.0, 0.0], still.1), 100.0, cam, per_m), [true, false]);
    }
}

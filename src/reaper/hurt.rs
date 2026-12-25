//! What happens to a Reaper that is hit: who it was, where, and what it does about it (`fight.rs` finds the
//! blasts and keeps its health). A Destroyer flinches, staggers, goes down with its firing chamber hanging open,
//! gets up again, and dies, all with ME3's own animations from the end of Rannoch. ME3 has none for the big two:
//! they lose their shot, and leave once they have had enough.

use super::*;
use crate::anim::{PartTransform, Reel};
use crate::fight::{self, Blow, Health, Spot, Watch};

type V3 = [f32; 3];

/// It goes from what it was doing into a hurt clip over this long (s), and out of one into standing.
const BLEND_IN_S: f32 = 0.5;
const BLEND_OUT_S: f32 = 0.7;
/// A foot has been picked up by the clip once it is this far (m at 320 m) from where the clip had it at first;
/// from then on it goes over to the clip's own places, in this long (s).
const PICKED_UP_320: f32 = 3.0;
const GO_OVER_S: f32 = 0.8;

// ME3's knock-down (`CB_OrbitalHit`), in seconds of the clip: its body hits the ground, it lies there, starts to
// get up, and is too far up to simply sink back.
const DOWN_HITS_S: f32 = 8.2;
const DOWN_LIES_S: f32 = 10.0;
const DOWN_RISES_S: f32 = 12.6;
const DOWN_UP_S: f32 = 15.0;
/// Its chamber hangs open from here on, until it gets up.
const DOWN_OPEN_S: f32 = 6.0;
/// When its body hits the ground in the death clip (s).
const DEATH_HITS_S: f32 = 4.85;

/// A wreck stays this long (s), then fades away in this long.
const WRECK_S: f32 = 75.0;
const WRECK_FADE_S: f32 = 5.0;
/// Blasts along its hull as it dies: when (s), and where from the middle of its body (right, ahead, up; m at 320 m).
/// (Not in the last second of its fall: they would be left hanging in the air above it.)
const DEATH_BLASTS: [(f32, V3); 7] = [
    (0.05, [0.0, 40.0, -10.0]),
    (0.9, [30.0, -10.0, 20.0]),
    (1.7, [-30.0, 10.0, 20.0]),
    (2.6, [6.0, -40.0, 30.0]),
    (5.4, [-24.0, 30.0, 10.0]),
    (6.3, [26.0, -30.0, 24.0]),
    (8.0, [0.0, 20.0, 24.0]),
];
const BLAST_SIZE: f32 = 9.0;
/// Fires on it from its death on: from when (s), where from the middle of its body (m at 320 m) and how big.
const FIRES: [(f32, V3, f32); 3] = [(0.1, [0.0, 34.0, 8.0], 9.0), (1.0, [24.0, -24.0, 22.0], 7.0), (5.0, [-22.0, -60.0, 30.0], 12.0)];
/// The dust as a body hits the ground: where from its middle, how big, and how long it lasts (s).
const DUST_AT: [V3; 4] = [[30.0, 30.0, 0.0], [-30.0, 30.0, 0.0], [34.0, -40.0, 0.0], [-34.0, -40.0, 0.0]];
const DUST_SIZE: f32 = 3.2;
const DUST_S: f32 = 3.0;

/// A hit capital ship's port holds its fire this long (s), and all of them do after a heavy blow.
const PORT_OUT_S: f32 = 12.0;
/// A blast this close to its shape (m) hit it.
const TOUCH_M: f32 = 5.0;
/// Once hit, a Reaper goes after whoever did it for this long (s).
const GRUDGE_S: f32 = 25.0;

/// It is playing a hurt clip, or lying dead at the end of one.
pub(super) struct Reeling {
    pub what: Reel,
    /// How far the clip has played, and how long ago it began (s).
    t: f32,
    since: f32,
    /// How it stood as it began, upright, and where the clip has its feet then.
    from: Pose,
    first: [V3; 5],
    /// How far each foot stood from there, and how long ago the clip picked it up.
    by: [V3; 5],
    loose: [Option<f32>; 5],
    /// Its body has hit the ground, and it has begun to get up again.
    fell: bool,
    rises: bool,
}

/// What it has taken, and what is left of it.
pub(super) struct Hurt {
    pub health: Health,
    watch: Watch,
    pub reel: Option<Reeling>,
    /// Since it died (s).
    dead_t: f32,
    /// How many of `DEATH_BLASTS` have gone off.
    blasts: usize,
    dust: [i32; 4],
    dust_t: f32,
    fires: [i32; 3],
    hull: crate::crush::Crusher,
    /// Bullets into its weak point since the last log line.
    bullets: u32,
    log_t: f32,
}

impl Hurt {
    pub fn new(health: f32) -> Self {
        Self {
            health: Health::new(health),
            watch: Watch::default(),
            reel: None,
            dead_t: 0.0,
            blasts: 0,
            dust: [0; 4],
            dust_t: 0.0,
            fires: [0; 3],
            hull: Default::default(),
            bullets: 0,
            log_t: 0.0,
        }
    }

    /// Its fires and dust stop; what there is drifts off by itself.
    pub fn end(&mut self, host: HostPtr) {
        for h in self.dust.iter_mut().chain(&mut self.fires) {
            natives::stop_ptfx(host, std::mem::take(h));
        }
        self.reel = None;
    }

    /// Down, with its chamber hanging open.
    pub fn lying(&self) -> bool {
        self.reel.as_ref().is_some_and(|r| r.what == Reel::Down && (DOWN_OPEN_S..DOWN_UP_S).contains(&r.t))
    }

    /// What the banner says of it ("" when nothing).
    pub fn label(&self) -> &'static str {
        match &self.reel {
            _ if self.health.dead() => "",
            Some(r) if r.what == Reel::Down => if self.lying() { "Down, its core is open" } else { "Staggering" },
            Some(_) => "Staggering",
            None => "",
        }
    }
}

/// The player has been told where to hit one.
static TOLD: AtomicBool = AtomicBool::new(false);

impl Controller {
    /// Its health when it comes.
    pub(super) fn full_health(&self, cfg: &Config) -> f32 {
        self.class.health * cfg.reaper_toughness
    }

    /// It has ME3's hurt clips.
    fn can_reel(&self) -> bool {
        (self.class.anims)().reel_s(Reel::Death) > 0.0
    }

    /// Whether projector `idx` is open to a hit: from when it has begun to charge until it has fired, and while it
    /// lies there.
    fn open_to_hits(&self, idx: usize) -> bool {
        let g = &self.guns[idx];
        match g.state {
            GunState::Charging => g.t > 0.5,
            GunState::Firing => true,
            GunState::Ready => self.hurt.lying(),
        }
    }

    /// The blast's place is on or right beside its real shape.
    fn touched_at(&self, at: V3) -> bool {
        if !crate::shape::ready() {
            // Without shapes: near any of its bones
            let near = 25.0 * self.s;
            return self.shown_pose.iter().any(|p| p.pos != [0.0; 3] && dist3(self.on_it(p.pos), at) < near);
        }
        let r = TOUCH_M;
        let d = r * 0.577;
        let line = |v: V3| [std::array::from_fn(|i| at[i] - v[i]), std::array::from_fn(|i| at[i] + v[i])];
        crate::shape::touches(
            self.shape_id,
            &[line([r, 0.0, 0.0]), line([0.0, r, 0.0]), line([0.0, 0.0, r]), line([d, d, d]), line([d, d, -d]), line([d, -d, d]), line([-d, d, d])],
        )
    }

    /// From its own space to the world.
    fn on_it(&self, p: V3) -> V3 {
        ReaperRig::reaper_local_to_world(self.world_pos, self.world_yaw, self.world_pitch_roll, p)
    }

    /// A point given from the middle of its body (m at 320 m), in the world.
    fn on_body(&self, v: V3) -> V3 {
        self.on_it(self.shown_pose[0].point(v.map(|c| c * self.s)))
    }

    /// Looks for blasts and bullets that hit it this frame, and lets it feel them.
    pub(super) fn take_hits(&mut self, dt: f32, muzzles: &[V3; MAX_GUNS], ped: Entity, ped_pos: V3, cfg: &Config) {
        self.hurt.health.rest(dt);
        if !cfg.fight || self.hurt.health.dead() || !matches!(self.phase, Phase::LandedBrace | Phase::Patrol | Phase::Reeling) {
            return;
        }
        let tall = self.class.model.height_m;
        let (x, y, z) = (self.world_pos[0], self.world_pos[1], self.world_pos[2]);
        let (wide, deep) = (0.75 * tall, 0.15 * tall);
        let blasts = self.hurt.watch.look(self.host, dt, [x - wide, y - wide, z - deep], [x + wide, y + wide, z + 1.15 * tall]);
        let weak_r = self.class.weak_r_320 * self.s;
        let nearest = |at: V3| (0..self.guns.len()).map(|i| (i, dist3(muzzles[i], at))).min_by(|a, b| a.1.total_cmp(&b.1));
        let mut hits: Vec<(V3, f32, Spot, usize, i32)> = Vec::new();
        for b in blasts {
            let Some((idx, d)) = nearest(b.at) else { continue };
            let weak = d <= weak_r;
            if !(weak && d <= 0.5 * weak_r) && !self.touched_at(b.at) {
                if perf::enabled() {
                    log::info(&format!("fight: a blast of kind {} at ({:.0},{:.0},{:.0}) missed {}", b.tag, b.at[0], b.at[1], b.at[2], self.tag));
                }
                continue;
            }
            let spot = match weak {
                true if self.open_to_hits(idx) => Spot::Open,
                true => Spot::Shut,
                false => Spot::Hull,
            };
            hits.push((b.at, b.force, spot, idx, b.tag));
        }
        for (idx, &muzzle) in muzzles.iter().enumerate().take(self.guns.len()) {
            if self.open_to_hits(idx) && natives::bullet_hit_near(self.host, muzzle, weak_r) {
                self.hurt.bullets += 1;
                hits.push((muzzle, fight::BULLET, Spot::Open, idx, -1));
            }
        }
        for (at, force, spot, idx, tag) in hits {
            let lying = self.hurt.lying();
            let blow = self.hurt.health.take(force, spot, lying);
            if tag >= 0 || blow != Blow::Nothing {
                log::info(&format!(
                    "fight: {} hit at ({:.0},{:.0},{:.0}) by a blast of kind {tag}, {spot:?}{}: {:.0}% left, {blow:?}",
                    self.tag, at[0], at[1], at[2], if lying { ", lying" } else { "" }, self.hurt.health.share() * 100.0
                ));
            }
            if tag >= 0 {
                self.hold_a_grudge(ped, ped_pos, cfg);
                // (What its end takes, loaded by then)
                crate::takeoff::Show::get_ready(self.host);
                crate::takeoff::blasts_ready(self.host);
                if spot != Spot::Open && !TOLD.swap(true, Ordering::Relaxed) {
                    vise_abi::show_toast("ReaperVI", "Its armour takes most of that. Hit where its beam comes from while it charges or fires.");
                }
            }
            self.feel(blow, idx, ped_pos, cfg);
            if self.hurt.health.dead() {
                break;
            }
        }
        self.hurt.log_t -= dt;
        if self.hurt.bullets > 0 && self.hurt.log_t <= 0.0 {
            self.hurt.log_t = 5.0;
            log::info(&format!("fight: {} bullets into {}'s open core, {:.0}% left", std::mem::take(&mut self.hurt.bullets), self.tag, self.hurt.health.share() * 100.0));
        }
    }

    /// It goes after whoever hit it, if it goes after the player at all.
    fn hold_a_grudge(&mut self, ped: Entity, ped_pos: V3, cfg: &Config) {
        if !cfg.target_player || self.hunt_kind == TargetKind::Player && self.hunt_active || Self::horiz_dist(self.world_pos, ped_pos) > 900.0 * self.s {
            return;
        }
        self.hunt_active = true;
        self.hunt_kind = TargetKind::Player;
        self.hunt_target = ped;
        self.hunt_pos = ped_pos;
        self.hunt_t = 0.0;
        self.hunt_commit_s = GRUDGE_S;
    }

    fn feel(&mut self, blow: Blow, idx: usize, ped_pos: V3, cfg: &Config) {
        if blow == Blow::Nothing {
            return;
        }
        if self.can_reel() {
            match blow {
                Blow::Dead => self.die(ped_pos, cfg),
                Blow::Down => self.start_reel(Reel::Down, cfg),
                Blow::Stagger => self.start_reel(Reel::Stagger, cfg),
                _ if self.phase != Phase::Reeling => self.start_reel(Reel::Flinch, cfg),
                _ => {}
            }
            return;
        }
        // The big two: that port goes quiet, or after a heavy blow all of them, and the body gives
        let heavy = blow != Blow::Flinch;
        for i in 0..self.guns.len() {
            if i == idx || heavy {
                self.end_burst(i, cfg);
                self.guns[i].cooldown_t = PORT_OUT_S + 4.0 * self.next_rand();
            }
        }
        self.stomp_recoil = if heavy { -7.0 } else { -4.0 } * self.s.min(4.0);
        self.stomp_roll_kick = if self.next_rand() < 0.5 { 1.0 } else { -1.0 } * if heavy { 0.05 } else { 0.03 };
        if blow == Blow::Dead {
            log::info(&format!("fight: {} has had enough", self.tag));
            vise_abi::show_toast("ReaperVI", &format!("{} has been driven off.", self.class.name));
            self.take_off();
        }
        if Self::horns_quiet() || heavy {
            let clip = self.hunt_clip();
            self.sound_horn(clip, ped_pos, cfg, "hurt");
        }
    }

    /// Lets go of whatever it was doing and plays a hurt clip from how it stands now.
    fn start_reel(&mut self, what: Reel, cfg: &Config) {
        let bank = (self.class.anims)();
        let s = self.s;
        let Some(clip) = bank.sample_reel(what, 0.0, s) else { return };
        // The clips stand upright, so its lean is worked into the pose
        let lean = anim::quat_from_zxy(self.world_pitch_roll[0], self.world_pitch_roll[1], 0.0);
        let from = self.shown_pose.map(|p| PartTransform { pos: anim::quat_rot(lean, p.pos), quat: anim::quat_norm(anim::quat_mul(lean, p.quat)) });
        let (tips, first) = (bank.foot_tips_local(&from, s), bank.foot_tips_local(&clip, s));
        let mut loose = [Some(0.0); 5];
        for &k in self.class.legs {
            if self.gait.as_ref().is_none_or(|g| g.standing(k)) && self.hurt.reel.is_none() {
                loose[k] = None;
            }
        }
        let by = std::array::from_fn(|k| std::array::from_fn(|i| tips[k][i] - first[k][i]));
        self.hurt.reel = Some(Reeling { what, t: 0.0, since: 0.0, from, first, by, loose, fell: false, rises: false });
        self.world_pitch_roll = [0.0; 2];
        // (It may have been hit while still settling in from its landing)
        storm_landed(self.host, 1 << self.index, self.tag);
        if self.phase != Phase::Wreck {
            self.phase = Phase::Reeling;
        }
        self.phase_t = 0.0;
        self.gait = None;
        self.lunge_t = 0.0;
        self.pace = 0.0;
        for i in 0..self.guns.len() {
            if self.guns[i].state != GunState::Ready {
                self.end_burst(i, cfg);
            }
        }
        let at = self.on_body([0.0; 3]);
        let sounds = &self.class.sounds;
        let clip = if what == Reel::Death { sounds.death } else { sounds.hurt };
        self.say(clip, at, 300.0, 2600.0, cfg.audio_volume);
        if what == Reel::Down {
            self.say(sounds.boom, at, 300.0, 2600.0, cfg.audio_volume);
        }
        log::info(&format!("fight: {} {what:?}, {:.1} s", self.tag, bank.reel_s(what)));
    }

    /// One frame of its hurt clip: the pose, its feet on the ground they stood on until the clip picks them up.
    pub(super) fn reel(&mut self, dt: f32, cfg: &Config) -> Option<Pose> {
        let bank = (self.class.anims)();
        let s = self.s;
        let dead = self.hurt.health.dead();
        let mut r = self.hurt.reel.take()?;
        r.since += dt;
        // Dead while it was down, it stays down
        r.t = match r.what {
            Reel::Down if dead && r.t > DOWN_RISES_S => (r.t - 1.6 * dt).max(DOWN_RISES_S),
            Reel::Down if dead && r.t > DOWN_LIES_S => r.t,
            _ => r.t + dt,
        };
        let len = bank.reel_s(r.what);
        let clip = bank.sample_reel(r.what, r.t, s)?;
        let mut pose = anim::blend_pose(&r.from, &clip, smoothstep(r.since / BLEND_IN_S));
        if !dead {
            // Back to how it stands and walks on
            let out = smoothstep((r.t - (len - BLEND_OUT_S)) / BLEND_OUT_S);
            pose = anim::blend_pose(&pose, &bank.sample_idle(self.idle_t, s), out);
        }
        let tips = bank.foot_tips_local(&pose, s);
        let clip_tips = bank.foot_tips_local(&clip, s);
        for &k in self.class.legs {
            if r.loose[k].is_none() && dist3(clip_tips[k], r.first[k]) > PICKED_UP_320 * s {
                r.loose[k] = Some(0.0);
            }
            let w = r.loose[k].map_or(0.0, |t| smoothstep(t / GO_OVER_S));
            if let Some(t) = &mut r.loose[k] {
                *t += dt;
            }
            // The clip's own place, on whatever ground there is there
            let up = self.foot_ground_z[k] + cfg.hover_clearance_m - self.world_pos[2];
            let own = [tips[k][0], tips[k][1], tips[k][2].max(0.0) + up];
            let stood: V3 = std::array::from_fn(|i| r.first[k][i] + r.by[k][i]);
            let stood = if r.loose[k].is_none() { stood } else { std::array::from_fn(|i| clip_tips[k][i] + r.by[k][i]) };
            bank.place_foot(&mut pose, k, std::array::from_fn(|i| lerp(stood[i], own[i], w)), s);
        }
        let hits_at = if r.what == Reel::Death { DEATH_HITS_S } else { DOWN_HITS_S };
        let falls = matches!(r.what, Reel::Down | Reel::Death) && !r.fell && r.t >= hits_at;
        r.fell |= falls;
        let rises = r.what == Reel::Down && !dead && !r.rises && r.t >= DOWN_RISES_S;
        r.rises |= rises;
        let over = r.t >= len && !dead;
        self.hurt.reel = Some(r);
        if falls {
            self.hits_the_ground(cfg);
        }
        if rises {
            self.say(self.class.sounds.rise, self.on_body([0.0; 3]), 300.0, 2600.0, cfg.audio_volume);
        }
        if over {
            self.hurt.reel = None;
            self.phase = Phase::Patrol;
            self.phase_t = 0.0;
            self.walk_blend = 0.0;
            self.world_pitch_roll = [0.0; 2];
            for g in &mut self.guns {
                g.cooldown_t = g.cooldown_t.max(5.0);
            }
            log::info(&format!("fight: {} is back on its feet, {:.0}% left", self.tag, self.hurt.health.share() * 100.0));
        }
        Some(pose)
    }

    fn hits_the_ground(&mut self, cfg: &Config) {
        let at = self.on_body([0.0; 3]);
        let at = [at[0], at[1], self.ground_z];
        self.say(self.class.sounds.touchdown, at, 300.0, 2600.0, cfg.audio_volume * 1.2);
        self.say(self.class.sounds.step, at, 300.0, 2600.0, cfg.audio_volume);
        let far = natives::get_gameplay_cam_coord(self.host).map_or(f32::MAX, |c| dist3(c, at));
        natives::shake_gameplay_cam(self.host, 1.6 * (1.0 - far / (900.0 * self.s)).clamp(0.0, 1.0));
        self.hurt.dust_t = DUST_S;
        for (i, v) in DUST_AT.iter().enumerate() {
            let p = self.on_body(*v);
            natives::stop_ptfx(self.host, self.hurt.dust[i]);
            self.hurt.dust[i] = crate::takeoff::start(self.host, crate::takeoff::DUST, [p[0], p[1], self.ground_z], DUST_SIZE * self.s);
        }
        log::info(&format!("fight: {} hits the ground at ({:.0},{:.0}), {far:.0} m from the camera", self.tag, at[0], at[1]));
    }

    fn die(&mut self, ped_pos: V3, cfg: &Config) {
        log::info(&format!("fight: {} is destroyed, {:.0} m from the player", self.tag, dist3(self.world_pos, ped_pos)));
        vise_abi::show_toast("ReaperVI", &format!("{} has been destroyed.", self.class.name));
        self.hurt.dead_t = 0.0;
        self.hurt.blasts = 0;
        self.leave_soon = false;
        self.say(self.class.sounds.boom, self.on_body([0.0; 3]), 300.0, 2600.0, cfg.audio_volume);
        // Knocked down, it doesn't get up again; otherwise it rears up and keels over
        let stays_down = self.hurt.reel.as_ref().is_some_and(|r| r.what == Reel::Down && r.t < DOWN_UP_S);
        self.phase = Phase::Wreck;
        self.phase_t = 0.0;
        if stays_down {
            self.say(self.class.sounds.death, self.on_body([0.0; 3]), 300.0, 2600.0, cfg.audio_volume);
        } else {
            self.start_reel(Reel::Death, cfg);
        }
        self.hunt_active = false;
        self.hunt_target = [0, 0];
        if self.blip != 0 {
            natives::remove_blip(self.host, self.blip);
            self.blip = 0;
        }
    }

    /// The blasts, dust and smoke round it, and what its body falls on. Whether there is still something of it.
    pub(super) fn hurt_effects(&mut self, dt: f32, cfg: &Config) -> bool {
        self.hurt.dust_t -= dt;
        if self.hurt.dust_t <= 0.0 {
            for h in &mut self.hurt.dust {
                natives::stop_ptfx(self.host, std::mem::take(h));
            }
        }
        let falling = self.hurt.reel.as_ref().is_some_and(|r| matches!(r.what, Reel::Down | Reel::Death));
        if cfg.crush && falling && self.phase_t < 30.0 {
            // Its body: the middle, the head, the tail and both sides
            let points = [[0.0; 3], [0.0, 60.0, 0.0], [0.0, -110.0, 30.0], [60.0, 0.0, 0.0], [-60.0, 0.0, 0.0]].map(|v| Some(self.on_body(v)));
            let now = self.hurt.hull.update(self.host, dt, points, 80.0 * self.s, self.shape_id);
            if now.vehicles + now.people > 0 {
                log::info(&format!("fight: {} fell on {} vehicles and {} people", self.tag, now.vehicles, now.people));
            }
        }
        if self.phase != Phase::Wreck {
            return true;
        }
        self.hurt.dead_t += dt;
        let t = self.hurt.dead_t;
        while let Some((_, v)) = DEATH_BLASTS.get(self.hurt.blasts).filter(|(at, _)| t >= *at) {
            let p = self.on_body(*v);
            natives::add_explosion(self.host, p, 40, 2.5, 0.3);
            crate::takeoff::blast(self.host, self.hurt.blasts, p, BLAST_SIZE * self.s);
            self.hurt.blasts += 1;
        }
        if t < WRECK_S {
            for (i, (from, v, size)) in FIRES.iter().enumerate().filter(|(_, f)| t > f.0) {
                let p = self.on_body(*v);
                match self.hurt.fires[i] {
                    0 => self.hurt.fires[i] = crate::takeoff::start(self.host, crate::takeoff::FIRE, p, size * self.s),
                    // They go down with it
                    id if t < from + 10.0 => natives::move_ptfx(self.host, id, p),
                    _ => {}
                }
            }
        } else {
            for h in &mut self.hurt.fires {
                natives::stop_ptfx(self.host, std::mem::take(h));
            }
            let shows = 1.0 - (t - WRECK_S) / WRECK_FADE_S;
            self.rig.fade(self.host, shows);
            return shows > 0.03;
        }
        true
    }

    pub(super) fn wreck_fades(&self) -> bool {
        self.hurt.dead_t >= WRECK_S
    }

    /// A wreck goes now rather than later.
    pub(super) fn clear_wreck(&mut self) {
        self.hurt.dead_t = self.hurt.dead_t.max(WRECK_S);
    }

    /// How brightly its core glows, by fits and starts, while it lies there with it hanging open.
    pub(super) fn open_core_glow(&self) -> f32 {
        if !self.hurt.lying() || self.hurt.health.dead() {
            return 0.0;
        }
        0.6 + 0.3 * (self.clock_t * 17.0).sin() * (self.clock_t * 5.3).sin()
    }

    /// ... and the red light it throws.
    pub(super) fn open_core_light(&self, at: V3) {
        natives::draw_light(self.host, at, 255, 28, 36, 160.0, 1300.0 * self.open_core_glow());
    }
}

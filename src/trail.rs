//! What is seen of a missile: itself, and the flame and smoke behind it.
//!
//! Both are the game's own. The flame is that of a jet's engine at full throttle (`veh_plane_afterburner` in
//! `veh_core`), the size of a rocket's. That of the game's rockets (`proj_trail_missile` in `weap_core`) comes with smoke
//! of its own, which breaks up into tan dashes and takes the puffs the trail is made of (filmed 2026-12-29): only
//! aircraft that fall on fire have it, several times its size. The trail is the smoke skydivers leave
//! (`ped_parachute_smoke_trail` in `core`), which held under blasts that throw up a lot of dirt. The missile itself is
//! the mod's (`tools/build_military.py`): the game's model stays black unless the game fires it. A jet's missiles are
//! fired by the game, so they need neither prop nor flame. But the grey trail they bring can't be seen from the street
//! (filmed 2026-12-29), so they get the same smoke, only thinner.

use crate::natives::{self, handle_valid, joaat32, Entity};
use crate::object_spawn::{self, PollResult};
use crate::vise_abi::HostPtr;
use crate::{log, pools};

type V3 = [f32; 3];

/// The props' names, and as the game knows them.
pub const MISSILE: &str = "reaper_mil_missile";
pub const ROCKET: &str = "reaper_mil_rocket";
const MODELS: [u64; 2] = [0xF308_3736_AA73_4048, 0xF64A_8D32_907A_EC4F];

/// The game's effects, each with the dictionary it is in.
const FIRE: [&str; 2] = ["weap_core", "proj_trail_missile"];
const BURN: [&str; 2] = ["veh_core", "veh_plane_afterburner"];
const SMOKE: [&str; 2] = ["core", "ped_parachute_smoke_trail"];
/// How far `BURN` is turned up, of 1: without it there is only a faint glow. And its size behind a rocket and a missile:
/// at 0.35 the flame is some 1.4 m long (measured on film, from 14 m off).
const THROTTLE: (&str, f32) = ("throttle", 1.0);
const BURN_SIZE: [f32; 2] = [0.35, 0.6];
/// How many times its size it is from close by, how much is added for each metre between it and the camera when it
/// starts, and the most: from 2.5 km a trail of the first size can't be seen.
const SIZE: [f32; 3] = [6.0, 1.0 / 330.0, 14.0];
/// Of that, a rocket's, a missile's, a falling aircraft's and that of a missile of the game's own.
const SHARE: [f32; 4] = [0.6, 1.0, 1.5, 0.5];
/// The smoke's size for a flame of size 1: with it a trail is as wide as the flame's own smoke was, some 5 m.
const SMOKE_SIZE: f32 = 0.28;
/// In how many places at once an effect is started at the most, to cover the way flown in a frame.
const AT_ONCE: usize = 3;
/// How far behind the middle of each of them it begins (m).
const TAIL_M: [f32; 4] = [0.62, 1.26, 9.0, 1.26];

/// The most missiles from under a wing and from a pod that are seen.
const MISSILES: usize = 10;
const ROCKETS: usize = 4;
/// No more props are made once the game has room for only so many objects: the Reapers go first.
pub const LEAVE_FREE: usize = 250;
/// How deep what isn't in use waits (see `STOWED_Z` in rig.rs), and how far all of it is drawn (m).
const STOWED_Z: f32 = -180.0;
const SEEN_M: i32 = 8000;
/// The setup of an older version didn't build these: it stops waiting for them after so long (s).
const PATIENCE_S: f32 = 30.0;

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn len(v: V3) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn unit(v: V3) -> V3 {
    let l = len(v).max(1e-6);
    v.map(|c| c / l)
}

/// The turn that points a prop's +Y this way (radians, as the game takes them). The game's effect is turned the same
/// way: tried in the game 2026-12-29 with trails flying along +X, which came out right with a heading of -90 degrees.
fn along(way: V3) -> V3 {
    let w = unit(way);
    [w[2].clamp(-1.0, 1.0).asin(), 0.0, (-w[0]).atan2(w[1])]
}

/// Where the effect is started or moved to in a frame in which the tail went from `was` to `now`: there, and evenly
/// spread over the way behind it, in `of` places. However long the frame took, no part of the way is left out.
fn places(was: V3, now: V3, of: usize) -> [V3; AT_ONCE] {
    std::array::from_fn(|n| {
        let back = (n % of) as f32 / of as f32;
        std::array::from_fn(|i| now[i] - (now[i] - was[i]) * back)
    })
}

/// How many times its size the effect is for something `far` from the camera.
fn size(what: What, far: f32) -> f32 {
    (SIZE[0] + SIZE[1] * far).min(SIZE[2]) * SHARE[what as usize]
}

/// What leaves a trail.
#[derive(Clone, Copy, Debug, PartialEq)]
enum What {
    Rocket,
    Missile,
    Aircraft,
    /// A missile of the game's own, which has its flame already.
    Real,
}

/// In how many places it burns. A missile does at its tail only: with more, more flames fly along behind it.
fn fires_of(what: What) -> usize {
    match what {
        What::Aircraft => AT_ONCE,
        What::Real => 0,
        What::Rocket | What::Missile => 1,
    }
}

/// The effect it burns with, and that one's size if a trail's is `size`.
fn flame(what: What, size: f32) -> ([&'static str; 2], f32) {
    match what {
        What::Rocket => (BURN, BURN_SIZE[0]),
        What::Missile | What::Real => (BURN, BURN_SIZE[1]),
        What::Aircraft => (FIRE, size),
    }
}

/// In how many places it leaves the skydivers' smoke. The game has puffs for so many at once: with more, new ones only
/// come where old ones go, and all the trails there are break up into dashes (filmed 2026-12-29 at 340 m/s: four rockets
/// were whole with one place each, but not with two). One is enough if the puffs are wide: at size 1.0, not at 0.73.
/// From more than some 450 m off this smoke isn't seen at all, whatever its size or drawing distance.
fn smokes_of(what: What) -> usize {
    match what {
        What::Aircraft => 0,
        What::Rocket | What::Missile | What::Real => 1,
    }
}

/// The game's effects behind one of them.
struct Trail {
    id: u32,
    fire: [i32; AT_ONCE],
    smoke: [i32; AT_ONCE],
    /// Where its tail was a frame ago.
    was: V3,
    size: f32,
}

/// All the trails that are being laid. What has been laid is the game's: it drifts and fades by itself.
#[derive(Default)]
struct Smoke(Vec<Trail>);

impl Smoke {
    /// The one behind `id`, which is at `at` and flies this way, and the places its effect goes to now.
    fn follow(&mut self, id: u32, what: What, at: V3, vel: V3, eye: V3) -> (&mut Trail, [V3; AT_ONCE]) {
        let way = unit(vel);
        let tail = std::array::from_fn(|i| at[i] - way[i] * TAIL_M[what as usize]);
        let n = self.0.iter().position(|t| t.id == id).unwrap_or_else(|| {
            self.0.push(Trail { id, fire: [0; AT_ONCE], smoke: [0; AT_ONCE], was: tail, size: size(what, len(sub(tail, eye))) });
            self.0.len() - 1
        });
        let t = &mut self.0[n];
        let to = places(t.was, tail, fires_of(what).max(smokes_of(what)));
        t.was = tail;
        (t, to)
    }

    fn lay(&mut self, host: HostPtr, id: u32, what: What, at: V3, vel: V3) {
        let eye = natives::get_gameplay_cam_coord(host).unwrap_or(at);
        let turn = along(vel);
        let (trail, to) = self.follow(id, what, at, vel, eye);
        let size = trail.size;
        let (fire, burns) = flame(what, size);
        let fires = trail.fire.iter_mut().zip(to).take(fires_of(what)).map(|(fx, p)| (fx, p, fire, burns));
        let smokes = trail.smoke.iter_mut().zip(to).take(smokes_of(what)).map(|(fx, p)| (fx, p, SMOKE, size * SMOKE_SIZE));
        for (fx, p, [asset, effect], size) in fires.chain(smokes) {
            if *fx == 0 {
                *fx = natives::start_ptfx_turned(host, joaat32(asset), joaat32(effect), p, turn, size);
                if effect == BURN[1] {
                    natives::evolve_ptfx(host, *fx, joaat32(THROTTLE.0), THROTTLE.1);
                }
            } else {
                natives::move_ptfx_turned(host, *fx, p, turn);
            }
        }
    }

    /// Nothing more comes from that one.
    fn over(&mut self, host: HostPtr, id: u32) {
        if let Some(n) = self.0.iter().position(|t| t.id == id) {
            let t = self.0.swap_remove(n);
            for fx in t.fire.into_iter().chain(t.smoke) {
                natives::stop_ptfx(host, fx);
            }
        }
    }
}

/// One of the props. (Those that hang on an aircraft are made the same way: `craft.rs`.)
#[derive(Clone, Copy, Default)]
pub struct Prop {
    pub e: Entity,
    task: Option<usize>,
    failed: u8,
    seen: bool,
}

impl Prop {
    /// Makes it, step by step. True if it asked the game for it in this frame.
    pub fn make(&mut self, host: HostPtr, model: u64, anchor: V3, may: bool) -> bool {
        if let Some(task) = self.task {
            match object_spawn::poll_create_object(task) {
                PollResult::Pending => {}
                PollResult::Ready(e) => {
                    self.task = None;
                    self.e = e;
                    natives::set_entity_as_mission_entity(host, e);
                    natives::freeze_entity_position(host, e, true);
                    natives::cast_no_shadow(host, e);
                    natives::disable_entity_collision(host, e);
                    natives::set_entity_lod_dist(host, e, SEEN_M);
                    natives::set_entity_visible(host, e, false);
                    self.seen = false;
                }
                PollResult::Failed { .. } => (self.task, self.failed) = (None, self.failed + 1),
            }
            return false;
        }
        if handle_valid(self.e) || !may || self.failed > 2 {
            return false;
        }
        self.task = object_spawn::submit_create_object(host, model, [anchor[0], anchor[1], STOWED_Z], false);
        self.task.is_some()
    }

    /// Shows it there, pointing that way.
    pub fn show(&mut self, host: HostPtr, at: V3, way: V3) {
        if !handle_valid(self.e) {
            return;
        }
        natives::set_entity_coords_no_offset(host, self.e, at);
        natives::set_entity_rotation_rad(host, self.e, along(way));
        if !self.seen {
            natives::set_entity_visible(host, self.e, true);
            self.seen = true;
        }
    }

    fn hide(&mut self, host: HostPtr, by: V3) {
        if self.seen && handle_valid(self.e) {
            natives::set_entity_visible(host, self.e, false);
            natives::set_entity_coords_no_offset(host, self.e, [by[0], by[1], STOWED_Z]);
            self.seen = false;
        }
    }

    pub fn away(&mut self, host: HostPtr) {
        if let Some(task) = self.task {
            object_spawn::abandon_task(task);
        }
        if handle_valid(self.e) && natives::does_entity_exist(host, self.e) {
            natives::delete_object(host, self.e);
        }
        *self = Prop::default();
    }
}

/// What it looks like: one that hung under a wing, or one that comes out of a pod.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Looks {
    Missile,
    Rocket,
}

/// The place of the prop that shows missile `id`, or else a free one of its kind.
fn place(shows: &[Option<u32>], id: u32, looks: Looks) -> Option<usize> {
    let from = match looks {
        Looks::Missile => 0..MISSILES,
        Looks::Rocket => MISSILES..MISSILES + ROCKETS,
    };
    from.clone().find(|n| shows[*n] == Some(id)).or_else(|| from.clone().find(|n| shows[*n].is_none()))
}

/// The missiles that are seen, with the props for them, and their smoke.
#[derive(Default)]
pub struct Trails {
    smoke: Smoke,
    /// One for each missile, then one for each rocket.
    props: Vec<Prop>,
    /// Which missile each of them shows.
    shows: [Option<u32>; MISSILES + ROCKETS],
    wait_t: f32,
    /// They aren't there to be had.
    missing: bool,
    said: bool,
}

impl Trails {
    /// Has the effects loaded and makes the props, one a frame, out of sight below `anchor`. The aircraft are under way
    /// meanwhile.
    pub fn ready(&mut self, host: HostPtr, dt: f32, anchor: V3) {
        let mut smoke = true;
        for [asset, _] in [FIRE, BURN, SMOKE] {
            if !natives::ptfx_loaded(host, joaat32(asset)) {
                natives::request_ptfx(host, joaat32(asset));
                smoke = false;
            }
        }
        if self.missing {
            return;
        }
        if !MODELS.iter().all(|m| natives::is_model_valid(host, *m)) {
            self.wait_t += dt;
            if self.wait_t > PATIENCE_S {
                self.missing = true;
                log::warn("military: the missiles aren't there, so only their smoke will be seen. Run the ReaperVI setup again: it builds them");
            }
            return;
        }
        if self.props.is_empty() {
            self.props = vec![Prop::default(); MISSILES + ROCKETS];
        }
        let loaded = MODELS.map(|m| {
            natives::request_model(host, m);
            natives::has_model_loaded(host, m)
        });
        let mut may = loaded.iter().all(|l| *l) && pools::free_slots().is_none_or(|n| n > LEAVE_FREE);
        for (i, p) in self.props.iter_mut().enumerate() {
            if p.make(host, MODELS[(i >= MISSILES) as usize], anchor, may) {
                may = false;
            }
        }
        if !self.said && smoke && self.props.iter().all(|p| handle_valid(p.e)) {
            self.said = true;
            log::info(&format!("military: {MISSILES} missiles, {ROCKETS} rockets and the game's smoke for them are ready"));
        }
    }

    /// Missile `id` is at `at` and flies this way.
    pub fn missile(&mut self, host: HostPtr, id: u32, looks: Looks, at: V3, vel: V3) {
        self.smoke.lay(host, id, if looks == Looks::Missile { What::Missile } else { What::Rocket }, at, vel);
        let Some(n) = place(&self.shows, id, looks) else { return };
        self.shows[n] = Some(id);
        if let Some(p) = self.props.get_mut(n) {
            p.show(host, at, vel);
        }
    }

    /// The same for one of the game's own, which can be seen without the mod: only smoke.
    pub fn behind(&mut self, host: HostPtr, id: u32, at: V3, vel: V3) {
        self.smoke.lay(host, id, What::Real, at, vel);
    }

    /// An aircraft that was shot down is at `at` and falls this way: it smokes too. `id`: none a missile has.
    pub fn burns(&mut self, host: HostPtr, id: u32, at: V3, vel: V3) {
        self.smoke.lay(host, id, What::Aircraft, at, vel);
    }

    /// It is down.
    pub fn burnt_out(&mut self, host: HostPtr, id: u32) {
        self.smoke.over(host, id);
    }

    /// It is gone; its smoke isn't yet.
    pub fn over(&mut self, host: HostPtr, id: u32) {
        self.smoke.over(host, id);
        if let Some(n) = self.shows.iter().position(|s| *s == Some(id)) {
            self.shows[n] = None;
            if let Some(p) = self.props.get_mut(n) {
                p.hide(host, [0.0; 3]);
            }
        }
    }

    /// Whether there is nothing in the air any more.
    pub fn quiet(&self) -> bool {
        self.smoke.0.is_empty() && self.shows.iter().all(|s| s.is_none())
    }

    /// Takes all of it away.
    pub fn clear(&mut self, host: HostPtr) {
        while let Some(t) = self.smoke.0.last() {
            let id = t.id;
            self.smoke.over(host, id);
        }
        for p in &mut self.props {
            p.away(host);
        }
        *self = Trails { missing: self.missing, ..Default::default() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EYE: V3 = [0.0, -300.0, 400.0];

    #[test]
    fn rockets_and_missiles_have_places_of_their_own() {
        let mut shows = [None; MISSILES + ROCKETS];
        for id in 0..(MISSILES + 3) as u32 {
            match place(&shows, id, Looks::Missile) {
                Some(n) => shows[n] = Some(id),
                None => assert!(id as usize >= MISSILES, "missile {id} has none"),
            }
        }
        // With every missile's taken a rocket still has one, among its own, and keeps it
        let n = place(&shows, 100, Looks::Rocket).unwrap();
        assert!(n >= MISSILES);
        shows[n] = Some(100);
        assert_eq!(place(&shows, 100, Looks::Rocket), Some(n));
        assert_ne!(place(&shows, 101, Looks::Rocket), Some(n));
        assert_eq!(place(&shows, 4, Looks::Missile), Some(4));
    }

    #[test]
    fn the_smoke_covers_the_whole_way() {
        // At 340 m/s round a bend of 300 m, with a frame of a tenth of a second in between
        let mut s = Smoke::default();
        let (mut at, mut yaw, mut puffs, mut tails) = ([0.0f32, 0.0, 500.0], 0.0f32, Vec::new(), Vec::new());
        for i in 0..60 {
            let dt = if i % 13 == 12 { 0.1 } else { 1.0 / 30.0 };
            let go = 340.0 * dt;
            yaw += go / 300.0;
            let vel = [-yaw.sin() * 340.0, yaw.cos() * 340.0, 0.0];
            at = std::array::from_fn(|k| at[k] + vel[k] * dt);
            let (t, to) = s.follow(7, What::Missile, at, vel, EYE);
            tails.push((t.was, go));
            puffs.extend(to.into_iter().take(smokes_of(What::Missile)));
        }
        assert_eq!(s.0.len(), 1);
        for w in tails.windows(2) {
            let ((a, _), (b, go)) = (w[0], w[1]);
            for k in 0..20 {
                let p: V3 = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k as f32 / 20.0);
                let near = puffs.iter().map(|q| len(sub(*q, p))).fold(f32::MAX, f32::min);
                assert!(near <= go / smokes_of(What::Missile) as f32 / 2.0 + 0.3, "{near:.1} m without any at {p:?}, in a frame of {go:.0} m");
            }
        }
    }

    #[test]
    fn it_begins_at_the_tail() {
        for (what, tail) in [(What::Rocket, 0.62), (What::Missile, 1.26), (What::Aircraft, 9.0)] {
            let mut s = Smoke::default();
            let (_, to) = s.follow(1, what, [10.0, 20.0, 500.0], [0.0, 340.0, 0.0], EYE);
            // (All of it in one place at first: nothing goes through what fired)
            for p in to {
                assert!(len(sub(p, [10.0, 20.0 - tail, 500.0])) < 1e-3, "{what:?}: {p:?}");
            }
        }
    }

    #[test]
    fn the_games_own_brings_its_flame_and_gets_smoke() {
        // Its own trail is thin and grey, and can't be seen from the street
        assert_eq!((fires_of(What::Real), smokes_of(What::Real)), (0, 1));
        assert!(size(What::Real, 900.0) < size(What::Missile, 900.0));
    }

    #[test]
    fn a_missile_has_one_flame() {
        // The flame's effect in one place only, or two more flames fly behind the missile. An aircraft on fire may burn
        // along its whole length
        for (what, fires, smokes) in [(What::Rocket, 1, 1), (What::Missile, 1, 1), (What::Aircraft, AT_ONCE, 0)] {
            assert_eq!((fires_of(what), smokes_of(what)), (fires, smokes), "{what:?}");
        }
    }

    #[test]
    fn a_fights_smoke_stays_within_what_the_game_has_puffs_for() {
        // Two missiles of a jet and a helicopter's four rockets at once. Filmed in the game: four places held, eight
        // broke up into dashes. Six wasn't tried by itself
        assert!(2 * smokes_of(What::Real) + ROCKETS * smokes_of(What::Rocket) <= 6);
    }

    #[test]
    fn a_trail_from_one_place_is_wide_enough_to_be_whole() {
        // Filmed in the game at 340 m/s: whole at a size of 1.0 and 1.2, but beads on a string at 0.73
        for what in [What::Rocket, What::Missile, What::Real] {
            for far in [400.0, 900.0, 2000.0] {
                let wide = size(what, far) * SMOKE_SIZE;
                assert!(wide > 0.99, "{what:?} from {far} m: {wide:.2}");
            }
        }
    }

    #[test]
    fn a_missiles_flame_has_no_smoke_of_its_own() {
        // The smoke in the flame of the game's rockets takes the puffs the trail is made of. A burning aircraft is to have it
        for what in [What::Rocket, What::Missile] {
            let (fire, size) = flame(what, 5.0);
            assert_eq!(fire, BURN, "{what:?}");
            assert!((0.2..1.0).contains(&size), "{what:?}: {size}, the engine of a jet has 1");
        }
        assert_eq!(flame(What::Aircraft, 9.0), (FIRE, 9.0));
    }

    #[test]
    fn it_points_the_way_it_flies() {
        // As it was in the game: along +X with a heading of -90 degrees
        let [x, y, z] = along([220.0, 0.0, 0.0]);
        assert!(x.abs() < 1e-3 && y == 0.0 && (z + std::f32::consts::FRAC_PI_2).abs() < 1e-3, "{x} {y} {z}");
        // The front, +Y, first tips up by x and then turns by z
        for way in [[1.0f32, 0.0, 0.0], [0.0, 1.0, 0.0], [-0.6, 0.0, -0.8], [0.3, -0.5, 0.7]] {
            let [x, _, z] = along(way);
            let front = [-x.cos() * z.sin(), x.cos() * z.cos(), x.sin()];
            assert!(len(sub(front, unit(way))) < 1e-3, "{way:?}: {front:?}");
        }
    }

    #[test]
    fn from_far_off_it_is_bigger() {
        assert!((6.0..7.0).contains(&size(What::Missile, 150.0)));
        assert!((12.0..=14.0).contains(&size(What::Missile, 2500.0)));
        assert_eq!(size(What::Missile, 1.0e6), 14.0);
        assert!(size(What::Rocket, 300.0) < size(What::Missile, 300.0));
        assert!(size(What::Aircraft, 300.0) > size(What::Missile, 300.0));
    }
}

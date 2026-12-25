//! News helicopters: a while after a Reaper has landed they come in from afar, film it from a safe distance on the
//! player's side of it, and leave when it does. They can be shot down, and after a time another one comes.
//!
//! They are the game's own helicopters with a pilot in them. The game puts what is far from the player to sleep: at
//! 900 m one ignored any speed it was given, and the Reapers are filmed from about there. So they are held still and
//! put where they should be each frame, as the Reapers are; their rotors turn all the same, a rocket still wrecks
//! them, and they are drawn at 1,500 m (all tried 2026-12-25). How they fly is in `flight.rs`.

use std::sync::Mutex;

use crate::flight::{self, Fall, Flight, Side, Subject};
use crate::natives::{self, Entity};
use crate::vise_abi::HostPtr;
use crate::{clear, log, shape};

type V3 = [f32; 3];

/// The first is a Maverick, which comes in the stripes of a TV station; the second a rival's Super Volito.
const MODELS: [u64; 2] = [0x7261_F9EA_A39B_720E, 0x1B71_D290_1009_EB57];
const PILOT: u64 = 0x4C77_34F5_0820_B5A9;
/// The most there can be.
pub const MOST: usize = 3;
/// How long after the first landing each of them sets off (s), and how long after one was shot down the next does.
const FIRST_S: [f32; MOST] = [30.0, 50.0, 75.0];
const AGAIN_S: f32 = 90.0;
/// After it couldn't be made (s).
const RETRY_S: f32 = 30.0;
/// How long the game gets for each step of making one (s), and how often it is asked.
const PATIENCE_S: f32 = 12.0;
const ASK_S: f32 = 0.2;
/// Drawn this far (m).
const SEEN_M: i32 = 4000;
/// On its way out it is taken away this far from the player (m), or after this long (s).
const GONE_M: f32 = 1500.0;
const GONE_S: f32 = 80.0;
/// A wreck lies there for this long at least (s), and is taken away once the player is this far off (m).
const WRECK_S: f32 = 40.0;
const WRECK_M: f32 = 150.0;
/// A vehicle that goes up, as the game counts explosions.
const BLAST: i32 = 6;

/// A Reaper that is down on the ground.
#[derive(Clone, Copy, Debug)]
pub struct Landed {
    pub id: usize,
    pub tag: &'static str,
    pub sub: Subject,
}

#[derive(Clone, Copy, Debug)]
enum Stage {
    /// Its model is being loaded, then the game is asked for it; for so long.
    Making(f32),
    Pilot(f32),
    Films,
    Leaves(f32, V3),
    /// Shot down. `true` once it has struck something on its way.
    Falls(Fall, bool),
}

struct Craft {
    stage: Stage,
    /// Whether the game has been asked for what this stage waits for.
    asked: bool,
    ask_t: f32,
    heli: Entity,
    pilot: Entity,
    flight: Flight,
    side: Side,
    /// The Reaper it films, by its number, and for how long.
    films: usize,
    t: f32,
    care_t: f32,
}

/// One helicopter's place: how long until the next comes, or that one.
struct Place {
    wait: f32,
    craft: Option<Craft>,
}

/// One that came down. The game doesn't clear these away by itself (`clear.rs`).
struct Wreck {
    heli: Entity,
    pilot: Entity,
    at: V3,
    age: f32,
}

/// One the game was still making when it was no longer wanted. It turns up all the same, and is taken away then.
struct Late {
    model: u64,
    kind: i32,
    at: V3,
    age: f32,
}

static PLACES: Mutex<Vec<Place>> = Mutex::new(Vec::new());
static LATE: Mutex<Vec<Late>> = Mutex::new(Vec::new());
static WRECKS: Mutex<Vec<Wreck>> = Mutex::new(Vec::new());

fn gap(a: V3, b: V3) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Which Reaper the next one films: the one with the fewest on it, and of those the nearest to the player.
fn pick(all: &[Landed], taken: &[usize], player: V3) -> Option<Landed> {
    let on = |r: &Landed| taken.iter().filter(|&&id| id == r.id).count();
    all.iter().min_by(|a, b| on(a).cmp(&on(b)).then(gap(a.sub.at, player).total_cmp(&gap(b.sub.at, player)))).copied()
}

/// Every frame. `all`: the Reapers that are down; `most`: how many helicopters there may be; `away`: something is
/// going on they have no part in (a mission, a cutscene, a black screen), so they are gone at once.
pub fn tick(host: HostPtr, dt: f32, all: &[Landed], player: V3, most: usize, away: bool) {
    let mut places = PLACES.lock().unwrap_or_else(|e| e.into_inner());
    LATE.lock().unwrap_or_else(|e| e.into_inner()).retain_mut(|l| {
        l.age += dt;
        let Some(e) = find(host, l.at, l.model, l.kind, &[]) else { return l.age < PATIENCE_S };
        log::info("news: took away one that was no longer wanted when it was made");
        if l.kind == natives::NEAR_PEDS { take(host, [0, 0], e) } else { take(host, e, [0, 0]) }
        false
    });
    if away {
        all_gone(host, &mut places);
        return;
    }
    WRECKS.lock().unwrap_or_else(|e| e.into_inner()).retain_mut(|w| {
        w.age += dt;
        let stays = w.age < WRECK_S || gap(w.at, player) < WRECK_M;
        if !stays {
            take(host, w.heli, w.pilot);
        }
        stays
    });
    if places.is_empty() {
        if all.is_empty() || most == 0 || !clear::works() {
            return;
        }
        places.extend(FIRST_S.map(|wait| Place { wait, craft: None }));
    }
    for nth in 0..places.len() {
        let taken: Vec<usize> = places.iter().filter_map(|p| p.craft.as_ref().map(|c| c.films)).collect();
        let others: Vec<Entity> = places.iter().filter_map(|p| p.craft.as_ref().map(|c| c.heli)).collect();
        let place = &mut places[nth];
        if let Some(c) = &mut place.craft {
            if let Some(wait) = c.tick(host, dt, nth, all, player, nth < most, &taken, &others) {
                *place = Place { wait, craft: None };
            }
        } else if nth < most && !all.is_empty() && player[0].is_finite() {
            place.wait -= dt;
            if place.wait <= 0.0 {
                place.craft = pick(all, &taken, player).map(|r| Craft::new(host, nth, r, all, player));
            }
        }
    }
    // All quiet again: the next Reaper starts from the beginning
    if all.is_empty() && places.iter().all(|p| p.craft.is_none()) {
        places.clear();
    }
}

pub fn shutdown(host: HostPtr) {
    all_gone(host, &mut PLACES.lock().unwrap_or_else(|e| e.into_inner()));
}

fn all_gone(host: HostPtr, places: &mut Vec<Place>) {
    for (nth, c) in places.drain(..).enumerate().filter_map(|(nth, p)| p.craft.map(|c| (nth, c))) {
        c.still_coming(nth);
        take(host, c.heli, c.pilot);
    }
    for w in WRECKS.lock().unwrap_or_else(|e| e.into_inner()).drain(..) {
        take(host, w.heli, w.pilot);
    }
}

/// Takes a helicopter away, whoever is in it first.
fn take(host: HostPtr, heli: Entity, pilot: Entity) {
    if natives::handle_valid(pilot) && natives::does_entity_exist(host, pilot) {
        natives::delete_ped(host, pilot);
    }
    if natives::handle_valid(heli) && natives::does_entity_exist(host, heli) {
        clear::vehicle(heli);
    }
}

/// One of `model` that was made to order, near `at`.
fn find(host: HostPtr, at: V3, model: u64, kind: i32, not: &[Entity]) -> Option<Entity> {
    natives::entities_near(host, at, 60.0, kind)
        .into_iter()
        .find(|e| !not.contains(e) && natives::get_entity_model(host, *e) == model && natives::made_to_order(host, *e))
}

fn top_of(host: HostPtr) -> impl FnMut(f32, f32) -> f32 {
    move |x, y| natives::known_cell(host, x, y).map_or(0.0, |c| c[0])
}

impl Craft {
    fn new(host: HostPtr, nth: usize, r: Landed, all: &[Landed], player: V3) -> Craft {
        let subs: Vec<Subject> = all.iter().map(|r| r.sub).collect();
        let mut side = Side::default();
        let to = flight::film_from(&r.sub, side.follow(0.0, &r.sub, player), nth, 0.0);
        let at = flight::come_from(to, player, &subs, &mut top_of(host));
        log::info(&format!("news: helicopter {} sets off for {} from {:.0} m away ({:.0} m up)", nth + 1, r.tag, gap(at, player), at[2]));
        Craft {
            stage: Stage::Making(0.0),
            asked: false,
            ask_t: 0.0,
            heli: [0, 0],
            pilot: [0, 0],
            flight: Flight::towards(at, to),
            side,
            films: r.id,
            t: 0.0,
            care_t: 0.0,
        }
    }

    /// One frame. How long until the next one comes, once this one is gone.
    #[allow(clippy::too_many_arguments)]
    fn tick(&mut self, host: HostPtr, dt: f32, nth: usize, all: &[Landed], player: V3, wanted: bool, taken: &[usize], others: &[Entity]) -> Option<f32> {
        if natives::handle_valid(self.heli) && !natives::does_entity_exist(host, self.heli) {
            log::info(&format!("news: helicopter {} is gone, the game took it away", nth + 1));
            take(host, [0, 0], self.pilot);
            return Some(AGAIN_S);
        }
        match self.stage {
            Stage::Making(t) => {
                if t > PATIENCE_S || !wanted || all.is_empty() {
                    if t > PATIENCE_S {
                        log::info(&format!("news: the game had no helicopter {} for us", nth + 1));
                    }
                    self.still_coming(nth);
                    natives::done_with_model(host, self.model(nth));
                    return Some(RETRY_S);
                }
                self.stage = Stage::Making(t + dt);
                if let Some(e) = self.make(host, dt, self.model(nth), natives::NEAR_VEHICLES, others) {
                    self.heli = e;
                    natives::set_entity_as_mission_entity(host, e);
                    natives::freeze_entity_position(host, e, true);
                    natives::set_entity_lod_dist(host, e, SEEN_M);
                    natives::done_with_model(host, self.model(nth));
                    self.asked = false;
                    self.stage = Stage::Pilot(0.0);
                }
                return None;
            }
            Stage::Pilot(t) => {
                self.stage = Stage::Pilot(t + dt);
                if let Some(e) = self.make(host, dt, PILOT, natives::NEAR_PEDS, &[]) {
                    self.pilot = e;
                    natives::set_entity_as_mission_entity(host, e);
                    natives::seat_pilot(host, e, self.heli);
                } else if t < PATIENCE_S {
                    self.put(host);
                    return None;
                }
                natives::done_with_model(host, PILOT);
                if !natives::handle_valid(self.pilot) {
                    self.still_coming(nth);
                }
                self.asked = false;
                let (h, manned) = (self.heli, natives::handle_valid(self.pilot));
                log::info(&format!("news: helicopter {} is in the air, handle={:#x}:{:#x}{}", nth + 1, h[0], h[1], if manned { "" } else { ", with nobody in it" }));
                self.stage = Stage::Films;
            }
            Stage::Films => {
                if !wanted || all.is_empty() {
                    let from = all.iter().map(|r| r.sub.at).min_by(|a, b| gap(*a, self.flight.at).total_cmp(&gap(*b, self.flight.at))).unwrap_or(player);
                    let off = gap(self.flight.at, from).max(1.0);
                    let out = [0, 1].map(|k| self.flight.at[k] + (self.flight.at[k] - from[k]) / off * 4000.0);
                    self.stage = Stage::Leaves(0.0, [out[0], out[1], self.flight.at[2] + 60.0]);
                    log::info(&format!("news: helicopter {} leaves", nth + 1));
                } else if !all.iter().any(|r| r.id == self.films) {
                    // Its own has gone: on to the next
                    if let Some(r) = pick(all, taken, player) {
                        log::info(&format!("news: helicopter {} goes on to {}", nth + 1, r.tag));
                        (self.films, self.side) = (r.id, Side::default());
                    }
                }
            }
            Stage::Leaves(t, to) => {
                self.stage = Stage::Leaves(t + dt, to);
                if t > GONE_S || gap(self.flight.at, player) > GONE_M {
                    take(host, self.heli, self.pilot);
                    return Some(RETRY_S);
                }
            }
            Stage::Falls(mut f, struck) => {
                let was = f.at;
                f.step(dt);
                let hits = !struck && shape::blocks(was, f.at, 0.0);
                if hits {
                    // Against a Reaper: it bounces off and goes on down
                    natives::add_explosion(host, was, BLAST, 1.0, 0.2);
                    f.bounce(was);
                }
                self.stage = Stage::Falls(f, struck || hits);
                natives::set_entity_coords_no_offset(host, self.heli, f.at);
                natives::set_entity_rotation_rad(host, self.heli, [f.pitch, f.roll, f.yaw]);
                if self.lands(host, f.at) {
                    self.crash(host, nth, f, player);
                    return Some(AGAIN_S);
                }
                return None;
            }
        }

        let hurt = natives::is_entity_dead(host, self.heli) || !natives::is_vehicle_driveable(host, self.heli);
        if hurt || natives::handle_valid(self.pilot) && natives::is_entity_dead(host, self.pilot) {
            log::info(&format!("news: helicopter {} is shot down, {:.0} m from the player", nth + 1, gap(self.flight.at, player)));
            crate::fight::ours_aircraft(self.flight.at);
            self.stage = Stage::Falls(Fall::from(&self.flight, nth % 2 == 0), false);
            return None;
        }

        let subs: Vec<Subject> = all.iter().map(|r| r.sub).collect();
        self.t += dt;
        let mut top = top_of(host);
        match self.stage {
            Stage::Leaves(_, to) => self.flight.fly(dt, &|_| to, &subs, None, &mut top),
            _ => {
                let Some(r) = all.iter().find(|r| r.id == self.films) else { return None };
                let side = self.side.follow(dt, &r.sub, player);
                let t = self.t;
                self.flight.fly(dt, &|on| flight::film_from(&r.sub, side, nth, t + on), &subs, Some(r.sub.face()), &mut top);
            }
        }
        self.put(host);
        self.care_t -= dt;
        if self.care_t <= 0.0 {
            self.care_t = 2.0;
            natives::rotors_on(host, self.heli);
        }
        None
    }

    fn model(&self, nth: usize) -> u64 {
        MODELS[nth % MODELS.len()]
    }

    /// Asks the game for one of `model` where it is to fly, and then looks for it there.
    fn make(&mut self, host: HostPtr, dt: f32, model: u64, kind: i32, not: &[Entity]) -> Option<Entity> {
        self.ask_t -= dt;
        if self.ask_t > 0.0 {
            return None;
        }
        self.ask_t = ASK_S;
        let person = kind == natives::NEAR_PEDS;
        let mut at = self.flight.at;
        if person {
            at[2] += 6.0; // Not in its rotor
        }
        if !self.asked {
            natives::request_model(host, model);
            self.asked = natives::has_model_loaded(host, model) && natives::vise_create(host, person, model, at, self.flight.yaw);
            return None;
        }
        find(host, at, model, kind, not)
    }

    /// It is given up on: if the game has been asked for something it hasn't made yet, that is to be taken away.
    fn still_coming(&self, nth: usize) {
        let (model, kind) = match self.stage {
            Stage::Making(_) => (self.model(nth), natives::NEAR_VEHICLES),
            Stage::Pilot(_) => (PILOT, natives::NEAR_PEDS),
            _ => return,
        };
        if self.asked {
            LATE.lock().unwrap_or_else(|e| e.into_inner()).push(Late { model, kind, at: self.flight.at, age: 0.0 });
        }
    }

    fn put(&self, host: HostPtr) {
        let f = &self.flight;
        natives::set_entity_coords_no_offset(host, self.heli, f.at);
        natives::set_entity_rotation_rad(host, self.heli, [f.pitch, f.roll, f.yaw]);
    }

    /// Whether a falling one at `at` has reached a roof, the ground or the sea.
    fn lands(&self, host: HostPtr, at: V3) -> bool {
        let high = natives::known_cell(host, at[0], at[1]).map_or(0.0, |c| c[0]);
        at[2] < 1.0 || at[2] < high + 1.5 && at[2] < natives::surface(host, at[0], at[1], at[2]).top + 1.5
    }

    /// Down it is.
    fn crash(&self, host: HostPtr, nth: usize, f: Fall, player: V3) {
        log::info(&format!("news: helicopter {} hits the ground at ({:.0}, {:.0}, {:.0}), {:.0} m from the player", nth + 1, f.at[0], f.at[1], f.at[2], gap(f.at, player)));
        if natives::is_entity_dead(host, self.heli) {
            natives::add_explosion(host, f.at, BLAST, 1.0, 0.3);
        } else {
            natives::explode_vehicle(host, self.heli);
        }
        natives::freeze_entity_position(host, self.heli, false);
        WRECKS.lock().unwrap_or_else(|e| e.into_inner()).push(Wreck { heli: self.heli, pilot: self.pilot, at: f.at, age: 0.0 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_spread_over_the_reapers() {
        let at = |id, x| Landed { id, tag: "", sub: Subject { at: [x, 0.0, 0.0], s: 1.0 } };
        let all = [at(7, 900.0), at(8, 300.0), at(9, 2000.0)];
        let next = |taken: &[usize]| pick(&all, taken, [0.0; 3]).map(|r| r.id);
        assert_eq!(next(&[]), Some(8));
        assert_eq!(next(&[8]), Some(7));
        assert_eq!(next(&[8, 7]), Some(9));
        assert_eq!(next(&[8, 7, 9]), Some(8));
        assert_eq!(pick(&[], &[], [0.0; 3]).map(|r| r.id), None);
    }
}

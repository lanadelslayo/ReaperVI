//! An aircraft that the mod flies: how it is made, how it is lost, and how it is taken away again.
//!
//! They are the game's own, with a pilot in them. The game puts what is far from the player to sleep: at 900 m a
//! helicopter ignored any speed it was given, and the Reapers are filmed from about there. So they are held still
//! and put where they should be each frame, as the Reapers are; their rotors turn all the same, a rocket still wrecks
//! them, and they are drawn at 1,500 m (all tried 2026-12-25). Whose they are and where they fly is for `news.rs`
//! and `military.rs` to say.

use std::sync::Mutex;

use crate::flight::{Fall, Kind, Lies};
use crate::natives::{self, Entity};
use crate::vise_abi::HostPtr;
use crate::{clear, log, pools, shape, trail};

type V3 = [f32; 3];

/// Who can sit in one: `s_m_x_aa_airplanepilot_00` and, in a flight suit, `s_m_x_aa_navypilot_00`. The first is at the
/// controls, the second beside them.
pub const PILOTS: &[u64] = &[0x4C77_34F5_0820_B5A9; 2];
pub const NAVY_PILOTS: &[u64] = &[0x6CDD_53B4_F85A_54FC; 2];
/// How long the game gets for each step of making one (s), and how often it is asked.
const PATIENCE_S: f32 = 12.0;
const ASK_S: f32 = 0.2;
/// Drawn this far (m).
const SEEN_M: i32 = 4000;
/// A wreck lies there for this long at least (s), and is taken away once the player is this far off (m).
const WRECK_S: f32 = 40.0;
const WRECK_M: f32 = 150.0;
/// How long it burns there (s), and how big its fire is (by the effect's scale).
const BURNS_S: f32 = 25.0;
const FIRE: f32 = 1.2;
/// How long the game gets to take one away before it is asked once more, and then given up on (s).
const GOING_S: f32 = 10.0;
/// A vehicle that goes up, as the game counts explosions.
const BLAST: i32 = 6;

/// How it is with one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Now {
    /// The game is still making it, or its crew.
    Coming,
    Flies,
    /// Shot down, on its way to the ground.
    Falls,
    Gone(Why),
}

/// Why there is none (any more).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    NotMade,
    NotWanted,
    ShotDown,
    TakenByTheGame,
}

#[derive(Clone, Copy, Debug)]
enum Stage {
    /// Its model is being loaded, then the game is asked for it; for so long.
    Making(f32),
    /// The game is asked for one of the crew after the other; for so long, and who is next.
    Crew(f32, usize),
    Flies,
    /// Shot down. `true` once it has struck something on its way.
    Falls(Fall, bool),
}

pub struct Craft {
    /// What the log calls it.
    who: String,
    model: u64,
    kind: Kind,
    stage: Stage,
    /// Whether the game has been asked for what this stage waits for.
    asked: bool,
    ask_t: f32,
    craft: Entity,
    /// Who is to sit in it, and who does.
    crew: &'static [u64],
    people: Vec<Entity>,
    lies: Lies,
    care_t: f32,
    /// How often it has been told to take its wheels in.
    wheels: u32,
    struck: bool,
    /// The effect of it burning as it falls, 0 while it isn't.
    fire: i32,
    hung: Option<Hung>,
}

/// A prop of the mod's own that hangs on it, made once it flies.
struct Hung {
    model: u64,
    prop: trail::Prop,
    on: bool,
}

impl Hung {
    /// Makes it and hangs it on `craft`, step by step.
    fn tick(&mut self, host: HostPtr, craft: Entity, player: V3) {
        // (A setup of an older version didn't build it: `trail.rs` says so)
        if self.on || !natives::is_model_valid(host, self.model) {
            return;
        }
        natives::request_model(host, self.model);
        let may = natives::has_model_loaded(host, self.model) && pools::free_slots().is_none_or(|n| n > trail::LEAVE_FREE);
        self.prop.make(host, self.model, player, may);
        if natives::handle_valid(self.prop.e) {
            natives::attach_entity(host, self.prop.e, craft, [0.0; 3], false);
            natives::set_entity_visible(host, self.prop.e, true);
            self.on = true;
        }
    }
}

/// One that came down. The game doesn't clear these away by itself (`clear.rs`).
struct Wreck {
    craft: Entity,
    people: Vec<Entity>,
    at: V3,
    age: f32,
    /// The effect of it burning, 0 once it is out.
    fire: i32,
}

/// One the game was still making when it was no longer wanted. It turns up all the same, and is taken away then.
struct Late {
    model: u64,
    kind: i32,
    at: V3,
    age: f32,
}

/// One the game has been asked to take away.
struct Going {
    craft: Entity,
    age: f32,
    again: bool,
}

impl Going {
    /// One frame in which it is still there.
    fn tick(&mut self, dt: f32) -> Still {
        self.age += dt;
        match (self.age < GOING_S, self.again) {
            (true, _) => Still::Wait,
            (false, false) => {
                (self.age, self.again) = (0.0, true);
                Still::AskAgain
            }
            (false, true) => Still::GiveUp,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Still {
    Wait,
    AskAgain,
    GiveUp,
}

static LATE: Mutex<Vec<Late>> = Mutex::new(Vec::new());
static WRECKS: Mutex<Vec<Wreck>> = Mutex::new(Vec::new());
static GOING: Mutex<Vec<Going>> = Mutex::new(Vec::new());
/// Every aircraft and pilot the mod has, so that none is taken for one that has just been made.
static OURS: Mutex<Vec<Entity>> = Mutex::new(Vec::new());

fn gap(a: V3, b: V3) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// How high what stands at (x, y) is.
pub fn top_of(host: HostPtr) -> impl FnMut(f32, f32) -> f32 {
    move |x, y| natives::known_cell(host, x, y).map_or(0.0, |c| c[0])
}

/// Every frame: takes away what came too late, and wrecks the player has left behind.
pub fn tidy(host: HostPtr, dt: f32, player: V3) {
    GOING.lock().unwrap_or_else(|e| e.into_inner()).retain_mut(|g| {
        if !natives::does_entity_exist(host, g.craft) {
            return false;
        }
        match g.tick(dt) {
            Still::Wait => true,
            Still::AskAgain => clear::vehicle(g.craft),
            Still::GiveUp => {
                clear::failed();
                false
            }
        }
    });
    LATE.lock().unwrap_or_else(|e| e.into_inner()).retain_mut(|l| {
        l.age += dt;
        let Some(e) = find(host, l.at, l.model, l.kind) else { return l.age < PATIENCE_S };
        log::info("craft: took away one that was no longer wanted when it was made");
        if l.kind == natives::NEAR_PEDS { take(host, [0, 0], &[e]) } else { take(host, e, &[]) }
        false
    });
    WRECKS.lock().unwrap_or_else(|e| e.into_inner()).retain_mut(|w| {
        w.age += dt;
        if w.fire != 0 && natives::does_entity_exist(host, w.craft) {
            // (It may slide down a slope)
            w.at = natives::get_entity_coords(host, w.craft).unwrap_or(w.at);
            natives::move_ptfx(host, w.fire, w.at);
        }
        let stays = w.age < WRECK_S || gap(w.at, player) < WRECK_M;
        if !stays || w.age > BURNS_S {
            natives::stop_ptfx(host, std::mem::take(&mut w.fire));
        }
        if !stays {
            take(host, w.craft, &w.people);
        }
        stays
    });
}

pub fn clear_wrecks(host: HostPtr) {
    for w in WRECKS.lock().unwrap_or_else(|e| e.into_inner()).drain(..) {
        natives::stop_ptfx(host, w.fire);
        take(host, w.craft, &w.people);
    }
}

/// Takes an aircraft away, whoever is in it first.
fn take(host: HostPtr, craft: Entity, people: &[Entity]) {
    for p in people.iter().filter(|p| natives::handle_valid(**p) && natives::does_entity_exist(host, **p)) {
        natives::delete_ped(host, *p);
    }
    if natives::handle_valid(craft) && natives::does_entity_exist(host, craft) {
        clear::vehicle(craft);
        GOING.lock().unwrap_or_else(|e| e.into_inner()).push(Going { craft, age: 0.0, again: false });
    }
    OURS.lock().unwrap_or_else(|e| e.into_inner()).retain(|e| *e != craft && !people.contains(e));
}

/// One of `model` that was made to order, near `at`, and isn't anybody's yet.
fn find(host: HostPtr, at: V3, model: u64, kind: i32) -> Option<Entity> {
    let ours = OURS.lock().unwrap_or_else(|e| e.into_inner());
    natives::entities_near(host, at, 60.0, kind)
        .into_iter()
        .find(|e| !ours.contains(e) && natives::get_entity_model(host, *e) == model && natives::made_to_order(host, *e))
}

impl Craft {
    /// `crew`: the models of those who sit in it, the pilot first.
    pub fn new(who: String, model: u64, kind: Kind, crew: &'static [u64]) -> Craft {
        Craft {
            who,
            model,
            kind,
            stage: Stage::Making(0.0),
            asked: false,
            ask_t: 0.0,
            craft: [0, 0],
            crew,
            people: Vec::new(),
            lies: Lies::default(),
            care_t: 0.0,
            wheels: 0,
            struck: false,
            fire: 0,
            hung: None,
        }
    }

    /// With this prop of the mod's own on it, whose middle is the aircraft's.
    pub fn with(mut self, model: u64) -> Craft {
        self.hung = Some(Hung { model, prop: trail::Prop::default(), on: false });
        self
    }

    /// What it was to have on it is there.
    pub fn complete(&self) -> bool {
        self.hung.as_ref().is_none_or(|h| h.on)
    }

    fn strip(&mut self, host: HostPtr) {
        if let Some(h) = &mut self.hung {
            h.prop.away(host);
            h.on = false;
        }
    }

    /// It is made and manned, and goes where it is told.
    pub fn flies(&self) -> bool {
        matches!(self.stage, Stage::Flies)
    }

    /// It was shot down and isn't on the ground yet.
    pub fn falls(&self) -> bool {
        matches!(self.stage, Stage::Falls(..))
    }

    /// `[0, 0]` while it is being made.
    pub fn handle(&self) -> Entity {
        self.craft
    }

    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// Whoever flies it.
    pub fn pilot(&self) -> Option<Entity> {
        self.people.first().copied().filter(|_| self.flies())
    }

    /// Where it is and how it lies, also as it falls.
    pub fn lies(&self) -> Lies {
        self.lies
    }

    /// Something of the mod's own hit it: it falls from the next frame on.
    pub fn shoot_down(&mut self, host: HostPtr) {
        if self.flies() && !self.struck {
            self.struck = true;
            natives::explode_vehicle(host, self.craft);
            crate::takeoff::fireball(host, self.lies.at, FIREBALL);
        }
    }

    /// Gone at once, or as soon as the game has made it.
    pub fn away(&mut self, host: HostPtr) {
        self.still_coming();
        self.strip(host);
        natives::stop_ptfx(host, std::mem::take(&mut self.fire));
        take(host, self.craft, &std::mem::take(&mut self.people));
        (self.craft, self.asked) = ([0, 0], false);
    }

    /// One frame. `lies`: where it is to be, unless it is falling. Once it says `Gone`, there is nothing left to
    /// take away.
    pub fn tick(&mut self, host: HostPtr, dt: f32, lies: &Lies, wanted: bool, player: V3) -> Now {
        if natives::handle_valid(self.craft) && !natives::does_entity_exist(host, self.craft) {
            log::info(&format!("{} is gone, the game took it away", self.who));
            self.away(host);
            return Now::Gone(Why::TakenByTheGame);
        }
        if !matches!(self.stage, Stage::Falls(..)) {
            self.lies = *lies;
        }
        match self.stage {
            Stage::Making(t) => {
                if t > PATIENCE_S || !wanted {
                    let why = if wanted { Why::NotMade } else { Why::NotWanted };
                    if wanted {
                        log::info(&format!("{}: the game had none for us", self.who));
                    }
                    self.away(host);
                    natives::done_with_model(host, self.model);
                    return Now::Gone(why);
                }
                self.stage = Stage::Making(t + dt);
                if let Some(e) = self.make(host, dt, self.model, natives::NEAR_VEHICLES) {
                    self.craft = e;
                    natives::set_entity_as_mission_entity(host, e);
                    natives::freeze_entity_position(host, e, true);
                    natives::set_entity_lod_dist(host, e, SEEN_M);
                    natives::done_with_model(host, self.model);
                    crate::takeoff::Show::get_ready(host); // Its fire, should it be shot down
                    self.asked = false;
                    self.stage = Stage::Crew(0.0, 0);
                }
                Now::Coming
            }
            Stage::Crew(t, nth) => {
                self.stage = Stage::Crew(t + dt, nth);
                let made = self.make(host, dt, self.crew[nth], natives::NEAR_PEDS);
                if let Some(e) = made {
                    self.people.push(e);
                    natives::set_entity_as_mission_entity(host, e);
                    natives::seat_pilot(host, e, self.craft, nth as i32 - 1);
                    // (VISE makes them unseen: until 2026-12-31 every seat looked empty)
                    natives::set_entity_visible(host, e, true);
                    if self.kind == Kind::Jet {
                        natives::arm_pilot(host, e);
                    }
                    if nth + 1 < self.crew.len() {
                        (self.stage, self.asked) = (Stage::Crew(0.0, nth + 1), false);
                    }
                }
                if t < PATIENCE_S && self.people.len() < self.crew.len() {
                    self.put(host);
                    return Now::Coming;
                }
                for model in self.crew {
                    natives::done_with_model(host, *model);
                }
                if made.is_none() {
                    self.still_coming();
                }
                self.asked = false;
                let (h, manned) = (self.craft, self.people.len());
                log::info(&format!("{} is in the air, handle={:#x}:{:#x}, {manned} of {} in it", self.who, h[0], h[1], self.crew.len()));
                self.stage = Stage::Flies;
                self.put(host);
                Now::Flies
            }
            Stage::Flies => {
                let hurt = self.struck || natives::is_entity_dead(host, self.craft) || !natives::is_vehicle_driveable(host, self.craft);
                if hurt || self.people.first().is_some_and(|p| natives::is_entity_dead(host, *p)) {
                    log::info(&format!("{} is shot down, {:.0} m from the player", self.who, gap(self.lies.at, player)));
                    crate::fight::ours_aircraft(self.lies.at);
                    self.strip(host); // Blown off, and it would look new on a wreck
                    let left = self.craft[0] % 2 == 0;
                    self.stage = Stage::Falls(Fall::from(&self.lies, self.kind, left), false);
                    return Now::Falls;
                }
                self.put(host);
                if let Some(h) = &mut self.hung {
                    h.tick(host, self.craft, player);
                }
                self.care_t -= dt;
                if self.care_t <= 0.0 {
                    self.care_t = 2.0;
                    natives::rotors_on(host, self.craft);
                    // The game forgets this at first (its wheels hung out all the time until 2026-12-29)
                    if self.kind == Kind::Jet && !natives::is_gear_up(host, self.craft) {
                        self.care_t = 0.25;
                        self.wheels += 1;
                        natives::gear_up(host, self.craft);
                    } else if self.kind == Kind::Jet && self.wheels > 0 {
                        log::info(&format!("{}: wheels in, told {} times", self.who, std::mem::take(&mut self.wheels)));
                    }
                }
                Now::Flies
            }
            Stage::Falls(mut f, struck) => {
                let was = f.lies().at;
                f.step(dt);
                let hits = !struck && shape::blocks(was, f.lies().at, 0.0);
                if hits {
                    // Against a Reaper: it bounces off and goes on down
                    natives::add_explosion(host, was, BLAST, 1.0, 0.2);
                    f.bounce(was);
                }
                self.stage = Stage::Falls(f, struck || hits);
                self.lies = f.lies();
                self.put(host);
                match self.fire {
                    0 => self.fire = crate::takeoff::start(host, crate::takeoff::FIRE, self.lies.at, FIRE),
                    id => natives::move_ptfx(host, id, self.lies.at),
                }
                if lands(host, self.lies.at) {
                    self.crash(host, player);
                    return Now::Gone(Why::ShotDown);
                }
                Now::Falls
            }
        }
    }

    /// Asks the game for one of `model` where it is to fly, and then looks for it there.
    fn make(&mut self, host: HostPtr, dt: f32, model: u64, kind: i32) -> Option<Entity> {
        self.ask_t -= dt;
        if self.ask_t > 0.0 {
            return None;
        }
        self.ask_t = ASK_S;
        let person = kind == natives::NEAR_PEDS;
        let mut at = self.lies.at;
        if person {
            at[2] += 6.0; // Not in its rotor
        }
        if !self.asked {
            natives::request_model(host, model);
            self.asked = natives::has_model_loaded(host, model) && natives::vise_create(host, person, model, at, self.lies.yaw);
            return None;
        }
        let e = find(host, at, model, kind)?;
        OURS.lock().unwrap_or_else(|e| e.into_inner()).push(e);
        Some(e)
    }

    /// It is given up on: if the game has been asked for something it hasn't made yet, that is to be taken away.
    fn still_coming(&self) {
        let (model, kind) = match self.stage {
            Stage::Making(_) => (self.model, natives::NEAR_VEHICLES),
            Stage::Crew(_, nth) => (self.crew[nth], natives::NEAR_PEDS),
            _ => return,
        };
        if self.asked {
            LATE.lock().unwrap_or_else(|e| e.into_inner()).push(Late { model, kind, at: self.lies.at, age: 0.0 });
        }
    }

    fn put(&self, host: HostPtr) {
        let l = &self.lies;
        natives::set_entity_coords_no_offset(host, self.craft, l.at);
        natives::set_entity_rotation_rad(host, self.craft, [l.pitch, l.roll, l.yaw]);
    }

    /// Down it is.
    fn crash(&mut self, host: HostPtr, player: V3) {
        let at = self.lies.at;
        log::info(&format!("{} hits the ground at ({:.0}, {:.0}, {:.0}), {:.0} m from the player", self.who, at[0], at[1], at[2], gap(at, player)));
        if natives::is_entity_dead(host, self.craft) {
            natives::add_explosion(host, at, BLAST, 1.0, 0.3);
        } else {
            natives::explode_vehicle(host, self.craft);
        }
        crate::takeoff::fireball(host, at, FIREBALL);
        natives::freeze_entity_position(host, self.craft, false);
        WRECKS.lock().unwrap_or_else(|e| e.into_inner()).push(Wreck { craft: self.craft, people: std::mem::take(&mut self.people), at, age: 0.0, fire: self.fire });
    }
}

/// How big the sight of one that blows up is: it is mostly seen from far off.
const FIREBALL: f32 = 3.0;

/// Whether what comes down at `at` has reached a roof, the ground or the sea.
pub fn lands(host: HostPtr, at: V3) -> bool {
    let high = natives::known_cell(host, at[0], at[1]).map_or(0.0, |c| c[0]);
    at[2] < 1.0 || at[2] < high + 1.5 && at[2] < natives::surface(host, at[0], at[1], at[2]).top + 1.5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_that_wont_go_is_asked_for_once_more_and_then_given_up_on() {
        let mut g = Going { craft: [1, 1], age: 0.0, again: false };
        let mut seen = Vec::new();
        for frame in 0..1000 {
            match g.tick(0.05) {
                Still::Wait => {}
                other => seen.push((frame as f32 * 0.05, other)),
            }
            if seen.len() == 2 {
                break;
            }
        }
        assert_eq!([seen[0].1, seen[1].1], [Still::AskAgain, Still::GiveUp]);
        assert!((seen[0].0 - GOING_S).abs() < 0.2 && (seen[1].0 - 2.0 * GOING_S).abs() < 0.4, "{seen:?}");
    }
}

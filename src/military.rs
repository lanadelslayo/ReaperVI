//! The military: jets and helicopters that attack a Reaper's armour while the player fights it, or while there is an
//! invasion. They wear it down to a third of its health at the most; the rest is up to the player. They come by
//! themselves, and can be sent away and brought in from the pause menu.
//!
//! The aircraft themselves are in `craft.rs`, how they fly in `jet.rs` and `flight.rs`, their missiles in
//! `missile.rs`. A jet's are the game's own, let go by its pilot; what is seen of a helicopter's is in `trail.rs`.

use std::sync::Mutex;

use crate::craft::{self, Craft, Now, Why};
use crate::flight::{self, Flight, Kind, Lies, Side, Subject};
use crate::jet::{self, Jet};
use crate::lamp::Lamp;
use crate::missile::{Flown, Salvo, PAIR_S, REACH_M};
use crate::natives::{self, Entity};
use crate::shape::{self, Mark};
use crate::trail::{Looks, Trails};
use crate::vise_abi::{self, HostPtr};
use crate::{clear, config, log, perf, reaper};

type V3 = [f32; 3];

/// The most aircraft there can be.
pub const MOST: usize = 6;
/// The LAZER and the Valkyrie.
const JET: u64 = 0x6C00_88BE_0B14_40A1;
const HELI: u64 = 0x8BE7_2B31_90F3_264E;
/// The Valkyrie carries nothing to fire: the mod hangs rocket pods on it (`pods_mesh` in
/// tools/build_military.py).
pub const PODS_NAME: &str = "reaper_mil_pods";
const PODS: u64 = 0xFF0C_4DCC_3F46_1BE6;
/// Where its searchlight hangs, on the front strut of the right skid (m to the right, ahead and up of its middle).
const LAMP_AT: V3 = [1.2, 2.85, -0.9];
/// How long after a fight or an invasion began the first sets off (s), and how long after it each of the others.
const FIRST_S: f32 = 20.0;
const EACH_S: f32 = 4.0;
/// How long after one was lost another sets off, and after one couldn't be made (s).
const AGAIN_S: f32 = 60.0;
const RETRY_S: f32 = 30.0;
/// On its way out one is taken away this far from the player (m), or after so long (s): jets, helicopters.
const GONE_M: [f32; 2] = [2600.0, 1500.0];
const GONE_S: [f32; 2] = [45.0, 80.0];
/// A helicopter fires every so often (s), once it is this near to where it attacks from (m).
const RELOAD_S: f32 = 20.0;
const IN_PLACE_M: f32 = 160.0;
/// None is aimed at a spot this near to the player, nor goes off this near (m).
const PLAYER_M: f32 = 60.0;
const SPARE_M: f32 = 45.0;
/// Nor at the ports, which are for the player to hit: this much more room than they need (m).
const PORT_M: f32 = 8.0;
/// A rocket, as the game counts explosions. How big the sight of it is, against a Destroyer and one of the big two:
/// those are fought from a kilometre away, where the game's own size can't be seen. It goes by how far off the player is,
/// from the first to the second, and is at its biggest from the last on (m): one that fills a tenth of the picture from
/// there would swallow a player who stands under it. (6 at the most until 2026-12-31: specks, on a Reaper 2 km tall.)
const ROCKET: i32 = crate::fight::ROCKET;
const FIREBALL: [(f32, f32, f32); 2] = [(3.0, 7.0, 350.0), (9.0, 45.0, 1500.0)];
/// Where one of the game's own may go off next, and how far ahead of it the player is told of that (s of its way).
const NEXT_S: f32 = 0.08;
const SOON_S: f32 = 0.2;
/// Its blast is no further than this from where it stopped, and it has hit a Reaper that is this near (m).
const BLAST_M: f32 = 12.0;
/// Where one is kept until it has gone off that is done with (see `STOWED_Z` in rig.rs).
const STOWED_Z: f32 = -180.0;
/// How often a spot is looked for that they can get to.
const SPOTS: usize = 10;
/// The sounds of a jet and of a helicopter: the game's own recordings, put together by the setup, 11 s long. The game
/// itself can't be heard doing it: not at all for a jet flown by the mod, and its rotor not beyond some 150 m.
const SOUNDS: [&str; 2] = ["mil_jet", "mil_heli"];
/// They are as loud as they get up to this far off (m), and are heard up to the second distance. A jet never comes nearer
/// than a few hundred metres and spends most of its time 1 to 2 km away: with 130 m, until 2026-12-29, its roar was in
/// the recordings but 10 to 30 dB below everything else. A sound starts anew `ROAR_S` after it began, and is moved along
/// with its aircraft every `MOVE_S`.
const LOUD_M: [f32; 2] = [800.0, 160.0];
const HEARD_M: [f32; 2] = [4000.0, 2500.0];
/// The same for a missile let go, and for one that hits: the game's own explosions can't be heard a kilometre away.
const LAUNCH_M: [f32; 2] = [300.0, 3000.0];
const BOOM_M: [f32; 2] = [1000.0, 5000.0];
/// A jet that comes past, once each time: this near (m), with the sound begun this long before it is nearest (s), which
/// is where its recording is at its loudest. And no other within this time (s).
const PAST_M: f32 = 1300.0;
const PAST_S: f32 = 3.9;
const PAST_AGAIN_S: f32 = 14.0;
const FLYBY_M: [f32; 2] = [700.0, 3000.0];
const ROAR_S: f32 = 9.4;
const MOVE_S: f32 = 0.1;

/// A Reaper that can be attacked.
#[derive(Clone, Debug)]
pub struct Foe {
    /// Its number, as `shape.rs` knows it.
    pub id: usize,
    pub tag: &'static str,
    /// The prop that is its body.
    pub hull: Entity,
    pub sub: Subject,
    /// The player fights it.
    pub fought: bool,
    /// It came with an invasion.
    pub invader: bool,
    /// What one missile does to it (health).
    pub force: f32,
    /// Where its beams come from, and how far round that it is open to a hit (m).
    pub ports: Vec<V3>,
    pub weak_r: f32,
}

/// A missile that got there.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub id: usize,
    pub at: V3,
    pub force: f32,
}

/// How it is with them, for the menu and the banner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Support {
    #[default]
    Nobody,
    Coming,
    Here,
    SentAway,
}

/// Whether they are wanted, and how many.
#[derive(Default)]
struct Muster {
    /// How long there has been something for them to do (s).
    on_t: Option<f32>,
    sent_away: bool,
    /// The Reapers they were brought in for though nobody fought them.
    brought: Vec<usize>,
}

impl Muster {
    /// The player sends them away, or brings them in.
    fn ask(&mut self, bring: bool, foes: &[Foe]) {
        self.sent_away = !bring;
        self.brought.clear();
        if !bring {
            return;
        }
        if foes.iter().any(|f| f.fought || f.invader) {
            self.on_t = Some(FIRST_S);
        } else {
            self.brought.extend(foes.iter().map(|f| f.id));
        }
    }

    /// Whether they attack that one.
    fn calls(&self, f: &Foe) -> bool {
        f.fought || f.invader || self.brought.contains(&f.id)
    }

    fn on(&self) -> bool {
        self.on_t.is_some()
    }

    /// One frame: how many there should be now.
    fn tick(&mut self, dt: f32, foes: &[Foe], most: usize) -> usize {
        let mut called = foes.iter().filter(|f| self.calls(f));
        let (Some(first), more) = (called.next(), called.next().is_some()) else {
            *self = Muster::default();
            return 0;
        };
        let lone = !more && small(&first.sub);
        let t = if self.brought.is_empty() { self.on_t.unwrap_or(0.0) + dt } else { FIRST_S };
        self.on_t = Some(t);
        match t >= FIRST_S && !self.sent_away {
            false => 0,
            true if lone => most.min(MOST).div_ceil(2),
            true => most.min(MOST),
        }
    }
}

fn small(sub: &Subject) -> bool {
    sub.s < 2.0
}

/// What comes in place `nth`. `lone`: there is only a Destroyer, for which only half as many come.
fn kind(nth: usize, lone: bool) -> Kind {
    if nth % 3 == 2 || lone && nth == 1 { Kind::Heli } else { Kind::Jet }
}

fn gap(a: V3, b: V3) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn far(a: V3, b: V3) -> f32 {
    gap(a, b).hypot(a[2] - b[2])
}

/// Which one the next attacks: the one with the fewest on it, and of those the nearest to the player.
fn pick<'a>(all: &[&'a Foe], taken: &[usize], player: V3) -> Option<&'a Foe> {
    let on = |f: &Foe| taken.iter().filter(|&&id| id == f.id).count();
    all.iter().copied().min_by(|a, b| on(a).cmp(&on(b)).then(gap(a.sub.at, player).total_cmp(&gap(b.sub.at, player))))
}

enum Flies {
    Jet(Jet),
    /// `t`: how far it is into its round; `reload`: until it fires again (s).
    Heli { flight: Flight, side: Side, t: f32, reload: f32 },
}

/// The sound of an aircraft: two players that take turns, so that it never stops.
#[derive(Default)]
struct Roar {
    t: Option<f32>,
    second: bool,
    move_t: f32,
    /// Until it may be heard coming past again (s).
    past_t: f32,
}

/// How long until something that flies like this is nearest to the player (s), and how near that is (m).
fn passes(at: V3, vel: V3, player: V3) -> (f32, f32) {
    let to: V3 = std::array::from_fn(|k| player[k] - at[k]);
    let speed2 = vel.iter().map(|v| v * v).sum::<f32>().max(1.0);
    let t = (0..3).map(|k| to[k] * vel[k]).sum::<f32>() / speed2;
    (t, far(std::array::from_fn(|k| at[k] + vel[k] * t), player))
}

/// How big the blast of a missile looks to a player this far off.
fn fireball(big: bool, off: f32) -> f32 {
    let (least, most, from) = FIREBALL[big as usize];
    (most * off / from).clamp(least, most)
}

struct Plane {
    who: String,
    nth: usize,
    craft: Craft,
    lamp: Lamp,
    flies: Flies,
    /// The Reaper it attacks, and where that was last.
    foe: usize,
    sub: Subject,
    /// On its way out: for how long, and where a helicopter goes.
    leaves: Option<(f32, V3)>,
    /// Missiles still to be let go: in how long, and from which side.
    rounds: Vec<(f32, f32)>,
    /// Those its pilot is letting go, and the last one that left.
    salvo: Option<Salvo>,
    fired: Entity,
    roar: Roar,
}

/// One aircraft's place: how long until the next comes, or that one.
struct Place {
    wait: f32,
    plane: Option<Plane>,
}

/// What a missile is made of.
enum Body {
    /// A prop of the mod's, which looks like this.
    Prop(Looks),
    /// The game's own. `true` once the player has been told of its blast.
    Real(Entity, bool),
    /// One of those that has done its part, out of sight: it can't be taken away, and goes off by itself.
    Spent(Entity),
}

struct Missile {
    body: Body,
    id: u32,
    flown: Flown,
    mark: Mark,
    /// Where that was last.
    aim: V3,
    /// That Reaper has gone.
    lost: bool,
    force: f32,
    /// The Reaper it is for is one of the big two.
    big: bool,
}

struct Force {
    muster: Muster,
    places: Vec<Place>,
    missiles: Vec<Missile>,
    trails: Trails,
    seed: u32,
    count: u32,
}

static FORCE: Mutex<Option<Force>> = Mutex::new(None);
static ASKED: Mutex<Option<bool>> = Mutex::new(None);
/// The player has been told what they do, once in a session.
static TOLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The player sends them away, or brings them in. Done in the next tick.
pub fn ask(bring: bool) {
    *ASKED.lock().unwrap_or_else(|e| e.into_inner()) = Some(bring);
}

pub fn support() -> Support {
    FORCE.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map_or(Support::Nobody, |f| match &f.muster {
        m if !m.on() => Support::Nobody,
        m if m.sent_away => Support::SentAway,
        _ if f.places.iter().any(|p| p.plane.as_ref().is_some_and(|p| p.craft.flies())) => Support::Here,
        _ => Support::Coming,
    })
}

/// Those that fly, and how: something for the Reapers to fire at.
pub fn in_the_air() -> Vec<(Entity, Lies)> {
    let slot = FORCE.lock().unwrap_or_else(|e| e.into_inner());
    let planes = slot.iter().flat_map(|f| f.places.iter().filter_map(|p| p.plane.as_ref()));
    planes.filter(|p| p.craft.flies()).map(|p| (p.craft.handle(), p.craft.lies())).collect()
}

/// A beam met that one.
pub fn struck(host: HostPtr, e: Entity) {
    if let Some(f) = FORCE.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        if let Some(p) = f.places.iter_mut().filter_map(|p| p.plane.as_mut()).find(|p| p.craft.handle() == e) {
            p.craft.shoot_down(host);
        }
    }
}

pub fn shutdown(host: HostPtr) {
    if let Some(mut f) = FORCE.lock().unwrap_or_else(|e| e.into_inner()).take() {
        f.gone(host);
    }
}

/// Every frame. `foes`: the Reapers that can be attacked; `others`: all else of theirs that is out, to keep clear of;
/// `most`: how many aircraft there may be; `away`: something is going on they have no part in (a mission, a cutscene,
/// a black screen), so they are gone at once. What of theirs hit a Reaper.
pub fn tick(host: HostPtr, dt: f32, foes: &[Foe], others: &[Subject], player: V3, most: usize, away: bool) -> Vec<Hit> {
    let asked = ASKED.lock().unwrap_or_else(|e| e.into_inner()).take();
    let mut slot = FORCE.lock().unwrap_or_else(|e| e.into_inner());
    if away {
        if let Some(mut f) = slot.take() {
            f.gone(host);
        }
        return Vec::new();
    }
    if slot.is_none() && foes.is_empty() {
        return Vec::new();
    }
    let _span = perf::span("military");
    let f = slot.get_or_insert_with(Force::new);
    if let Some(bring) = asked {
        log::info(if bring { "military: brought in by the player" } else { "military: sent away by the player" });
        f.muster.ask(bring, foes);
    }
    let want = f.muster.tick(dt, foes, if clear::works() { most } else { 0 });
    let hits = f.tick(host, dt, want, foes, others, player);
    // All quiet again: the next fight starts from the beginning
    if !f.muster.on() && f.places.iter().all(|p| p.plane.is_none()) && f.missiles.is_empty() && f.trails.quiet() {
        f.gone(host);
        *slot = None;
    }
    hits
}

impl Force {
    fn new() -> Force {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |t| t.subsec_nanos()) | 1;
        let places = (0..MOST).map(|n| Place { wait: EACH_S * n as f32, plane: None }).collect();
        Force { muster: Muster::default(), places, missiles: Vec::new(), trails: Trails::default(), seed, count: 0 }
    }

    fn gone(&mut self, host: HostPtr) {
        for mut p in self.places.iter_mut().filter_map(|p| p.plane.take()) {
            p.roar.stop(host, matches!(p.flies, Flies::Heli { .. }) as usize, p.nth);
            p.lamp.away(host);
            p.craft.away(host);
        }
        self.missiles.clear();
        crate::fight::in_flight(Vec::new());
        self.trails.clear(host);
    }

    fn tick(&mut self, host: HostPtr, dt: f32, want: usize, foes: &[Foe], others: &[Subject], player: V3) -> Vec<Hit> {
        let called: Vec<&Foe> = foes.iter().filter(|f| self.muster.calls(f)).collect();
        let all: Vec<Subject> = foes.iter().map(|f| f.sub).chain(others.iter().copied()).collect();
        let lone = called.len() == 1 && small(&called[0].sub);
        if want > 0 {
            self.trails.ready(host, dt, player);
        }
        for nth in 0..self.places.len() {
            let taken: Vec<usize> = self.places.iter().filter_map(|p| p.plane.as_ref().map(|p| p.foe)).collect();
            let place = &mut self.places[nth];
            if let Some(p) = &mut place.plane {
                let gone = p.tick(host, dt, nth < want, &called, &taken, &all, player);
                let (sides, lies, kind, foe) = (p.lets_go(dt), p.craft.lies(), p.craft.kind(), p.foe);
                // (Counted from the other end than the missiles)
                let smoke = u32::MAX - nth as u32;
                if p.craft.falls() && gone.is_none() {
                    self.trails.burns(host, smoke, lies.at, lies.vel);
                } else {
                    self.trails.burnt_out(host, smoke);
                }
                if let Some(wait) = gone {
                    *place = Place { wait, plane: None };
                }
                if let Some(f) = called.iter().find(|f| f.id == foe) {
                    self.pilot_fires(host, dt, nth, &lies, f, player);
                    for side in sides {
                        self.fire(host, &lies, kind, side, f, player);
                    }
                }
            } else if nth < want {
                place.wait -= dt;
                if place.wait <= 0.0 {
                    place.plane = pick(&called, &taken, player).map(|f| Plane::new(host, nth, kind(nth, lone), f, &all, player));
                }
            } else if want == 0 {
                place.wait = EACH_S * nth as f32;
            }
        }
        self.fly_missiles(host, dt, player)
    }

    /// A spot of that Reaper's armour that can be seen from `from`, well away from the player and no further than
    /// `reach`, and where that is now.
    fn spot(&mut self, foe: &Foe, from: V3, player: V3, reach: f32) -> Option<(Mark, V3)> {
        let mut clear: Vec<(V3, f32)> = foe.ports.iter().map(|p| (*p, foe.weak_r + PORT_M)).collect();
        clear.push((player, PLAYER_M));
        let seed = &mut self.seed;
        let mut rand = || {
            *seed ^= *seed << 13;
            *seed ^= *seed >> 17;
            *seed ^= *seed << 5;
            (*seed >> 8) as f32 / (1u32 << 24) as f32
        };
        (0..SPOTS).find_map(|_| {
            let mark = shape::mark(foe.id, from, &clear, &mut rand)?;
            shape::whereis(&mark).filter(|at| far(*at, from) < reach).map(|at| (mark, at))
        })
    }

    /// The pilot in place `nth` lets the game's own missiles go, if they are to. Those they don't, the mod does.
    fn pilot_fires(&mut self, host: HostPtr, dt: f32, nth: usize, lies: &Lies, foe: &Foe, player: V3) {
        let Some(p) = self.places[nth].plane.as_mut() else { return };
        let Some(mut salvo) = p.salvo.take() else { return };
        let (pilot, fired) = (p.craft.pilot(), p.fired);
        // Without a spot to send it to none is let go: it would find its way to the ports, or to the player
        let to = pilot.filter(|_| salvo.pulls()).and_then(|p| Some((p, self.spot(foe, lies.at, player, REACH_M)?)));
        if let Some((pilot, (mark, aim))) = to {
            natives::pilot_fires(host, pilot, foe.hull, aim);
            if let Some(e) = natives::just_fired_by(host, pilot).filter(|e| *e != fired) {
                salvo.off();
                let at = natives::get_entity_coords(host, e).filter(|at| *at != [0.0; 3]).unwrap_or(lies.at);
                self.launch(host, Body::Real(e, false), Flown::off(at, lies), mark, aim, foe);
                if let Some(p) = self.places[nth].plane.as_mut() {
                    p.fired = e;
                }
            }
        }
        salvo.step(dt);
        let over = salvo.over();
        let Some(p) = self.places[nth].plane.as_mut() else { return };
        if !over {
            p.salvo = Some(salvo);
        } else if salvo.left() > 0 {
            log::info(&format!("{}: its pilot let {} of 2 go, the mod does the rest", p.who, 2 - salvo.left()));
            p.rounds = [(0.0, -1.0), (PAIR_S, 1.0)][2 - salvo.left() as usize..].to_vec();
        }
    }

    /// Lets one of the mod's go at a spot of that Reaper's armour.
    fn fire(&mut self, host: HostPtr, lies: &Lies, kind: Kind, side: f32, foe: &Foe, player: V3) {
        let flown = Flown::from(lies, kind, side);
        let Some((mark, aim)) = self.spot(foe, flown.at, player, f32::MAX) else {
            log::info(&format!("military: nothing of {} to aim at from ({:.0}, {:.0}, {:.0})", foe.tag, lies.at[0], lies.at[1], lies.at[2]));
            return;
        };
        let looks = if kind == Kind::Jet { Looks::Missile } else { Looks::Rocket };
        self.launch(host, Body::Prop(looks), flown, mark, aim, foe);
    }

    /// One is on its way. The first of two is heard.
    fn launch(&mut self, host: HostPtr, body: Body, flown: Flown, mark: Mark, aim: V3, foe: &Foe) {
        if self.missiles.iter().all(|m| m.flown.age() > PAIR_S + 0.3 || far(m.flown.at, flown.at) > 200.0) {
            reaper::emit_audio(host, "mil_launch", flown.at, LAUNCH_M[0], LAUNCH_M[1], config::current().audio_volume);
        }
        self.count += 1;
        self.missiles.push(Missile { id: self.count, body, flown, mark, aim, lost: false, force: foe.force, big: !small(&foe.sub) });
    }

    fn fly_missiles(&mut self, host: HostPtr, dt: f32, player: V3) -> Vec<Hit> {
        let (mut hits, mut ways) = (Vec::new(), Vec::new());
        let trails = &mut self.trails;
        self.missiles.retain_mut(|m| {
            match shape::whereis(&m.mark) {
                Some(at) => m.aim = at,
                None => m.lost = true,
            }
            let looks = match &mut m.body {
                Body::Prop(looks) => *looks,
                Body::Spent(e) => {
                    let is = natives::does_entity_exist(host, *e);
                    if is {
                        natives::set_entity_coords_no_offset(host, *e, [m.flown.at[0], m.flown.at[1], STOWED_Z]);
                        natives::set_entity_velocity(host, *e, [0.0; 3]);
                    }
                    return is;
                }
                Body::Real(e, told) => {
                    let e = *e;
                    let there = Some(e).filter(|e| natives::does_entity_exist(host, *e)).and_then(|e| natives::get_entity_coords(host, e)).filter(|at| *at != [0.0; 3]);
                    let blast = |at: V3| natives::is_explosion_in_area(host, ROCKET, at.map(|c| c - BLAST_M), at.map(|c| c + BLAST_M));
                    let at = there.filter(|at| !(m.flown.stopped(*at) && blast(*at)));
                    if let Some(at) = at {
                        if m.flown.slipped(at) {
                            // Nothing there was solid. Its blast is the mod's then, and the game's is out of sight. That
                            // may still go off before it is stowed, and is no rocket of the player's
                            let soon: V3 = std::array::from_fn(|k| at[k] + m.flown.vel[k] * NEXT_S);
                            crate::fight::went_through(at, soon, ROCKET);
                            trails.over(host, m.id);
                            if far(m.aim, player) > SPARE_M {
                                natives::add_explosion(host, m.aim, ROCKET, 1.0, 0.15);
                                goes_off(host, m.aim, m.big, player);
                            }
                            if !m.lost {
                                hits.push(Hit { id: m.mark.id, at: m.aim, force: m.force });
                            }
                            natives::set_entity_visible(host, e, false);
                            (m.flown.at, m.body) = (m.aim, Body::Spent(e));
                            return true;
                        }
                        // On it goes the way the mod wants it to; the game moves it, and lets it hit what is in its way
                        m.flown.at = at;
                        m.flown.step(dt, m.aim);
                        m.flown.at = at;
                        natives::set_entity_velocity(host, e, m.flown.vel);
                        let ahead = |s: f32| -> V3 { std::array::from_fn(|k| at[k] + m.flown.vel[k] * s) };
                        if !*told && shape::blocks(at, ahead(SOON_S), 0.0) {
                            *told = true;
                            crate::harm::blast(host, ahead(SOON_S), "a missile went off");
                        }
                        ways.push([at, ahead(NEXT_S)]);
                        trails.behind(host, m.id, at, m.flown.vel);
                        return true;
                    }
                    let at = m.flown.at;
                    trails.over(host, m.id);
                    crate::fight::went_off(at, ROCKET);
                    goes_off(host, at, m.big, player);
                    if !m.lost && shape::near(m.mark.id, at, BLAST_M) {
                        hits.push(Hit { id: m.mark.id, at, force: m.force });
                    } else {
                        log::info(&format!("military: a missile went off after {:.1} s, {:.0} m from its spot", m.flown.age(), far(at, m.aim)));
                    }
                    return false;
                }
            };
            let was = m.flown.at;
            let there = m.flown.step(dt, m.aim);
            let now = m.flown.at;
            // Another Reaper in the way, its own (a leg may have come between), or a building
            let (mut at, mut hit) = (None, false);
            if let Some(p) = shape::first_other(m.mark.id, was, now) {
                at = Some(p);
            } else if !m.lost && (there || shape::touches(m.mark.id, &[[was, now]])) {
                (at, hit) = (Some(now), true);
            } else if there || m.flown.spent() || craft::lands(host, now) {
                at = Some(now);
            }
            let Some(at) = at else {
                trails.missile(host, m.id, looks, now, m.flown.vel);
                return true;
            };
            trails.over(host, m.id);
            if far(at, player) > SPARE_M {
                natives::add_explosion(host, at, ROCKET, 1.0, 0.15);
                goes_off(host, at, m.big, player);
            }
            if hit {
                hits.push(Hit { id: m.mark.id, at, force: m.force });
            }
            false
        });
        crate::fight::in_flight(ways);
        hits
    }
}

/// What is seen and heard of a missile that went off.
fn goes_off(host: HostPtr, at: V3, big: bool, player: V3) {
    crate::takeoff::hit(host, at, fireball(big, far(at, player)));
    reaper::emit_audio(host, "mil_boom", at, BOOM_M[0], BOOM_M[1], config::current().audio_volume);
}

impl Plane {
    fn new(host: HostPtr, nth: usize, kind: Kind, foe: &Foe, all: &[Subject], player: V3) -> Plane {
        crate::takeoff::blasts_ready(host);
        let mut top = craft::top_of(host);
        let (flies, at) = match kind {
            Kind::Jet => {
                // (The one it attacks first)
                let mut of = vec![foe.sub];
                of.extend(all.iter().filter(|s| s.at != foe.sub.at));
                let at = jet::come_from(&of, player, nth);
                (Flies::Jet(Jet::towards(at, &foe.sub, nth)), at)
            }
            Kind::Heli => {
                let mut side = Side::default();
                let to = flight::attack_from(&foe.sub, side.follow(0.0, &foe.sub, player), nth / 2, 0.0);
                let at = flight::come_from(to, player, all, &mut top);
                (Flies::Heli { flight: Flight::towards(at, to), side, t: 0.0, reload: 2.0 }, at)
            }
        };
        let (name, model) = if kind == Kind::Jet { ("jet", JET) } else { ("helicopter", HELI) };
        let who = format!("military: {name} {}", nth + 1);
        log::info(&format!("{who} sets off for {} from {:.0} m away ({:.0} m up)", foe.tag, gap(at, player), at[2]));
        // (There is one seat in a LAZER)
        let crew = if kind == Kind::Heli { craft::NAVY_PILOTS } else { &craft::NAVY_PILOTS[..1] };
        let craft = Craft::new(who.clone(), model, kind, crew);
        Plane {
            craft: if kind == Kind::Heli { craft.with(PODS) } else { craft },
            lamp: Lamp::new(nth + 3),
            who,
            nth,
            flies,
            foe: foe.id,
            sub: foe.sub,
            leaves: None,
            rounds: Vec::new(),
            salvo: None,
            fired: [0, 0],
            roar: Roar::default(),
        }
    }

    fn lies(&self) -> Lies {
        match &self.flies {
            Flies::Jet(j) => j.lies,
            Flies::Heli { flight, .. } => flight.lies(),
        }
    }

    /// One frame. How long until the next one comes, once this one is gone.
    #[allow(clippy::too_many_arguments)]
    fn tick(&mut self, host: HostPtr, dt: f32, wanted: bool, called: &[&Foe], taken: &[usize], all: &[Subject], player: V3) -> Option<f32> {
        let wanted = wanted && !called.is_empty();
        if self.craft.flies() {
            self.fly(host, dt, wanted, called, taken, all, player);
        }
        let heli = matches!(self.flies, Flies::Heli { .. }) as usize;
        let mut gone = None;
        let mut fades = false;
        if self.craft.flies() && self.leaves.is_some_and(|(t, _)| t > GONE_S[heli] || gap(self.lies().at, player) > GONE_M[heli]) {
            self.craft.away(host);
            gone = Some(EACH_S * self.nth as f32);
            fades = true;
        } else {
            let was = self.craft.flies();
            match self.craft.tick(host, dt, &self.lies(), wanted, player) {
                Now::Gone(Why::ShotDown | Why::TakenByTheGame) => gone = Some(AGAIN_S),
                Now::Gone(Why::NotMade) => gone = Some(RETRY_S),
                Now::Gone(Why::NotWanted) => gone = Some(EACH_S * self.nth as f32),
                Now::Falls => {
                    self.rounds.clear();
                    self.salvo = None;
                }
                Now::Flies if !was && !TOLD.swap(true, std::sync::atomic::Ordering::Relaxed) => {
                    vise_abi::show_toast("ReaperVI", "Military aircraft are here. They can wear a Reaper down to a third; finishing it is up to you.");
                }
                Now::Coming | Now::Flies => {}
            }
        }
        if heli == 1 {
            let sub = Some(self.sub).filter(|_| gone.is_none() && self.leaves.is_none() && self.craft.flies());
            self.lamp.tick(host, dt, &self.craft.lies(), LAMP_AT, sub.as_ref(), player);
        } else if gone.is_none() && self.craft.flies() {
            self.roar.past(host, dt, &self.craft.lies(), player);
        }
        match gone {
            None => self.roar.tick(host, dt, heli, self.nth, self.craft.lies().at, player),
            // Flown off, but still to be heard: what is left of its sound dies away where it went
            Some(_) if fades => {}
            Some(_) => self.roar.stop(host, heli, self.nth),
        }
        gone
    }

    #[allow(clippy::too_many_arguments)]
    fn fly(&mut self, host: HostPtr, dt: f32, wanted: bool, called: &[&Foe], taken: &[usize], all: &[Subject], player: V3) {
        let mut anew = false;
        if let Some((t, _)) = &mut self.leaves {
            *t += dt;
        } else if !wanted {
            self.leaves = Some((0.0, flight::way_out(self.lies().at, self.sub.at)));
            self.rounds.clear();
            self.salvo = None;
            log::info(&format!("{} leaves", self.who));
        } else if !called.iter().any(|f| f.id == self.foe) {
            // Its own has gone: on to the next
            if let Some(f) = pick(called, taken, player) {
                log::info(&format!("{} goes on to {}", self.who, f.tag));
                (self.foe, anew) = (f.id, true);
                self.rounds.clear();
                self.salvo = None;
            }
        }
        if let Some(f) = called.iter().find(|f| f.id == self.foe) {
            self.sub = f.sub;
        }
        let mut top = craft::top_of(host);
        let (sub, nth, armed) = (self.sub, self.nth, self.craft.complete());
        let fires = match &mut self.flies {
            Flies::Jet(j) => j.fly(dt, &sub, all, self.leaves.is_some(), &mut top),
            Flies::Heli { flight, side, t, reload } => {
                if anew {
                    *side = Side::default();
                }
                *t += dt;
                if let Some((_, to)) = self.leaves {
                    flight.fly(dt, &|_| to, all, None, &mut top);
                    false
                } else {
                    let (at, now) = (side.follow(dt, &sub, player), *t);
                    flight.fly(dt, &|on| flight::attack_from(&sub, at, nth / 2, now + on), all, Some(sub.face()), &mut top);
                    let there = far(flight.at, flight::attack_from(&sub, at, nth / 2, now)) < IN_PLACE_M;
                    *reload -= dt * there as u32 as f32;
                    let fires = *reload <= 0.0 && armed;
                    if fires {
                        *reload = RELOAD_S;
                    }
                    fires
                }
            }
        };
        if let (true, Some(pilot), Flies::Jet(_)) = (fires, self.craft.pilot(), &self.flies) {
            natives::arm_pilot(host, pilot);
            self.salvo = Some(Salvo::new());
        } else if fires {
            self.rounds = vec![(0.0, -1.0), (PAIR_S, 1.0)];
        }
    }

    /// The sides it lets a missile go from in this frame.
    fn lets_go(&mut self, dt: f32) -> Vec<f32> {
        if self.rounds.is_empty() || !self.craft.flies() {
            return Vec::new();
        }
        let mut now = Vec::new();
        self.rounds.retain_mut(|(t, side)| {
            *t -= dt;
            if *t <= 0.0 {
                now.push(*side);
            }
            *t > 0.0
        });
        now
    }
}

impl Roar {
    fn key(heli: usize, nth: usize, second: bool) -> String {
        format!("{}_{nth}{}", SOUNDS[heli], if second { "b" } else { "a" })
    }

    fn tick(&mut self, host: HostPtr, dt: f32, heli: usize, nth: usize, at: V3, player: V3) {
        if let Some(t) = &mut self.t {
            *t += dt;
        }
        if self.t.is_none_or(|t| t > ROAR_S) && far(at, player) < HEARD_M[heli] {
            self.second = !self.second;
            self.t = Some(0.0);
            let key = Self::key(heli, nth, self.second);
            reaper::emit_audio_as(host, Some(&key), SOUNDS[heli], at, LOUD_M[heli], HEARD_M[heli], config::current().audio_volume);
        }
        self.move_t -= dt;
        if self.move_t <= 0.0 && self.t.is_some_and(|t| t < ROAR_S + 2.0) {
            self.move_t = MOVE_S;
            for second in [false, true] {
                reaper::move_audio(host, &Self::key(heli, nth, second), at);
            }
        }
    }

    /// A jet that is about to come past the player is heard doing it.
    fn past(&mut self, host: HostPtr, dt: f32, lies: &Lies, player: V3) {
        self.past_t -= dt;
        let (t, near) = passes(lies.at, lies.vel, player);
        if self.past_t > 0.0 || near > PAST_M || !(PAST_S - 0.4..=PAST_S).contains(&t) {
            return;
        }
        self.past_t = PAST_AGAIN_S;
        let there: V3 = std::array::from_fn(|k| lies.at[k] + lies.vel[k] * t);
        reaper::emit_audio(host, "mil_flyby", there, FLYBY_M[0], FLYBY_M[1], config::current().audio_volume);
    }

    fn stop(&mut self, host: HostPtr, heli: usize, nth: usize) {
        if self.t.take().is_some() {
            for second in [false, true] {
                reaper::stop_audio(host, &Self::key(heli, nth, second));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn foe(id: usize, s: f32) -> Foe {
        Foe { id, tag: "", hull: [0, 0], sub: Subject { at: [0.0; 3], s }, fought: false, invader: false, force: 1.0, ports: Vec::new(), weak_r: 9.0 }
    }

    const SOV: f32 = 6.25;
    const DES: f32 = 0.5;

    /// How many are wanted after `s` more seconds of this.
    fn after(m: &mut Muster, s: f32, foes: &[Foe], most: usize) -> usize {
        let mut want = 0;
        for _ in 0..(s * 10.0).round() as usize {
            want = m.tick(0.1, foes, most);
        }
        want
    }

    /// How much of a sound is left this far off, as VISE works it out (`spatial_mix`).
    fn left(near: f32, far: f32, d: f32) -> f32 {
        let fades = far - 0.25 * (far - near);
        (near / d).min(1.0) * ((far - d) / (far - fades)).clamp(0.0, 1.0)
    }

    #[test]
    fn a_jet_is_heard_all_the_way() {
        // The sounds of a fight are at a half to the full; a jet on its run must not drown in them
        assert!(left(LOUD_M[0], HEARD_M[0], 1000.0) > 0.7);
        assert!(left(LOUD_M[0], HEARD_M[0], 2000.0) > 0.35);
        // From setting off to being taken away, without the fading at the end of its reach
        let fades = HEARD_M[0] - 0.25 * (HEARD_M[0] - LOUD_M[0]);
        assert!(fades > 2722.0 && fades > GONE_M[0]);
        // Let go 700 to 1500 m from the Reaper
        assert!(left(LAUNCH_M[0], LAUNCH_M[1], 700.0) > 0.4);
    }

    #[test]
    fn a_helicopter_is_heard_too_but_less_far() {
        // The game's own rotor couldn't be told from the street beyond some 150 m; this one carries to where it fights,
        // some 270 m from the player, but there it stays well below a jet that comes past at 500 m
        let there = left(LOUD_M[1], HEARD_M[1], 270.0);
        assert!(there > 0.5 && there < 0.65 * left(LOUD_M[0], HEARD_M[0], 500.0));
        assert!(left(LOUD_M[1], HEARD_M[1], 600.0) > 0.25);
        let fades = HEARD_M[1] - 0.25 * (HEARD_M[1] - LOUD_M[1]);
        assert!(fades > GONE_M[1]);
        for d in [500.0, 1000.0, 1500.0, 2000.0] {
            assert!(left(LOUD_M[1], HEARD_M[1], d) < left(LOUD_M[0], HEARD_M[0], d));
        }
    }

    #[test]
    fn a_hit_is_seen_and_heard_from_where_it_is_fought() {
        // A Reaper 2 km tall is fought from some 900 m away, up to 1600 m
        assert!(left(BOOM_M[0], BOOM_M[1], 900.0) == 1.0 && left(BOOM_M[0], BOOM_M[1], 1600.0) > 0.6);
        assert_eq!((fireball(true, 900.0), fireball(true, 1600.0)), (27.0, 45.0));
        // Nearer by, it takes up no more of the picture than from there, down to the least
        assert_eq!((fireball(true, 450.0), fireball(true, 60.0)), (13.5, 9.0));
        assert_eq!((fireball(false, 100.0), fireball(false, 350.0), fireball(false, 2000.0)), (3.0, 7.0, 7.0));
    }

    #[test]
    fn a_jet_is_heard_coming_past() {
        // Straight at the player's side, 300 m off, from 1700 m away at 170 m/s
        let (t, near) = passes([300.0, -1700.0, 0.0], [0.0, 170.0, 0.0], [0.0; 3]);
        assert!((t - 10.0).abs() < 1e-3 && (near - 300.0).abs() < 1e-2);
        // One that has been past isn't coming any more
        assert!(passes([300.0, 100.0, 0.0], [0.0, 170.0, 0.0], [0.0; 3]).0 < 0.0);
        assert!(left(FLYBY_M[0], FLYBY_M[1], PAST_M) > 0.5);
    }

    #[test]
    fn each_has_its_own_sound() {
        assert_eq!(Roar::key(0, 2, false), "mil_jet_2a");
        assert_eq!(Roar::key(1, 2, true), "mil_heli_2b");
    }

    #[test]
    fn they_come_by_themselves() {
        for (s, all, some) in [(DES, 4, 2), (SOV, 4, 4), (DES, 1, 1), (DES, 5, 3), (SOV, 6, 6)] {
            let mut m = Muster::default();
            let foes = [Foe { fought: true, ..foe(1, s) }];
            assert_eq!(after(&mut m, 19.5, &foes, all), 0);
            assert_eq!(after(&mut m, 1.0, &foes, all), some);
        }
        // An invasion is reason enough, and two Destroyers get all of them
        let mut m = Muster::default();
        let foes = [Foe { invader: true, ..foe(1, DES) }, Foe { invader: true, ..foe(2, DES) }];
        assert_eq!(after(&mut m, 21.0, &foes, 4), 4);
        assert_eq!(after(&mut m, 0.1, &[], 4), 0);
        assert!(!m.on());
    }

    #[test]
    fn nobody_comes_for_one_left_alone() {
        let mut m = Muster::default();
        assert_eq!(after(&mut m, 60.0, &[foe(1, SOV)], 4), 0);
        // Nor is it attacked while another is fought: that one alone is worth half of them
        let foes = [foe(1, SOV), Foe { fought: true, ..foe(2, DES) }];
        assert_eq!(after(&mut m, 21.0, &foes, 4), 2);
        assert!(!m.calls(&foes[0]) && m.calls(&foes[1]));
    }

    #[test]
    fn sent_away_until_the_next_fight() {
        let mut m = Muster::default();
        let one = [Foe { invader: true, ..foe(1, SOV) }];
        assert_eq!(after(&mut m, 21.0, &one, 4), 4);
        m.ask(false, &one);
        assert_eq!(after(&mut m, 30.0, &one, 4), 0);
        let two = [Foe { invader: true, ..foe(1, SOV) }, Foe { invader: true, fought: true, ..foe(2, DES) }];
        assert_eq!(after(&mut m, 30.0, &two, 4), 0);
        // Back in at once if they are asked to
        m.ask(true, &two);
        assert_eq!(after(&mut m, 0.1, &two, 4), 4);
        m.ask(false, &two);
        assert_eq!(after(&mut m, 1.0, &two, 4), 0);
        after(&mut m, 0.1, &[foe(1, SOV)], 4);
        assert_eq!(after(&mut m, 21.0, &[Foe { fought: true, ..foe(1, SOV) }], 4), 4);
    }

    #[test]
    fn brought_in_unasked() {
        let mut m = Muster::default();
        m.ask(true, &[foe(1, SOV)]);
        assert_eq!(after(&mut m, 0.1, &[foe(1, SOV)], 4), 4);
        // One that comes later isn't what they were brought in for
        let two = [foe(1, SOV), foe(2, SOV)];
        assert_eq!(after(&mut m, 60.0, &two, 4), 4);
        assert!(m.calls(&two[0]) && !m.calls(&two[1]));
        assert_eq!(after(&mut m, 0.1, &two[1..], 4), 0);
        // In a fight that is over, they go with it
        let mut m = Muster::default();
        let fought = [Foe { fought: true, ..foe(1, SOV) }];
        after(&mut m, 1.0, &fought, 4);
        m.ask(true, &fought);
        assert_eq!(after(&mut m, 0.1, &fought, 4), 4);
        assert_eq!(after(&mut m, 0.1, &[foe(1, SOV)], 4), 0);
        // Nobody there: nothing to bring them in for
        m.ask(true, &[]);
        assert_eq!(after(&mut m, 60.0, &[], 4), 0);
    }

    #[test]
    fn none_means_none() {
        let mut m = Muster::default();
        let foes = [Foe { fought: true, ..foe(1, SOV) }];
        assert_eq!(after(&mut m, 21.0, &foes, 4), 4);
        assert_eq!(after(&mut m, 0.1, &foes, 0), 0);
        assert_eq!(after(&mut m, 0.1, &foes, 3), 3);
    }

    #[test]
    fn jets_and_helicopters_mix() {
        let kinds = |lone| std::array::from_fn::<_, MOST, _>(|n| if kind(n, lone) == Kind::Jet { 'J' } else { 'H' }).iter().collect::<String>();
        assert_eq!((kinds(false).as_str(), &kinds(true)[..3]), ("JJHJJH", "JHH"));
    }

    #[test]
    fn they_spread_over_what_they_are_called_to() {
        let far = |id, x: f32| Foe { fought: true, sub: Subject { at: [x, 0.0, 0.0], s: SOV }, ..foe(id, SOV) };
        let all = [far(7, 900.0), far(8, 300.0)];
        let all: Vec<&Foe> = all.iter().collect();
        assert_eq!(pick(&all, &[], [0.0; 3]).map(|f| f.id), Some(8));
        assert_eq!(pick(&all, &[8], [0.0; 3]).map(|f| f.id), Some(7));
        assert_eq!(pick(&all, &[8, 7], [0.0; 3]).map(|f| f.id), Some(8));
    }
}

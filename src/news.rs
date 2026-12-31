//! News helicopters: a while after a Reaper has landed they come in from afar, film it from a safe distance on the
//! player's side of it, and leave when it does. They can be shot down, and after a time another one comes.
//!
//! The helicopters themselves are in `craft.rs`, how they fly in `flight.rs`, their searchlights in `lamp.rs`.

use std::sync::Mutex;

use crate::craft::{self, Craft, Now, Why};
use crate::flight::{self, Flight, Kind, Side, Subject};
use crate::lamp::Lamp;
use crate::vise_abi::HostPtr;
use crate::{clear, log};

type V3 = [f32; 3];

/// The first is a Maverick, which comes in the stripes of a TV station; the second a rival's Super Volito.
const MODELS: [u64; 2] = [0x7261_F9EA_A39B_720E, 0x1B71_D290_1009_EB57];
/// Where their searchlights hang: on the front strut of the right skid (m to the right, ahead and up of the
/// middle; from pictures taken in the game 2026-12-31).
const LAMP_AT: [V3; 2] = [[1.15, 1.15, -0.6], [1.1, 1.3, -1.0]];
/// The most there can be.
pub const MOST: usize = 3;
/// How long after the first landing each of them sets off (s), and how long after one was shot down the next does.
const FIRST_S: [f32; MOST] = [30.0, 50.0, 75.0];
const AGAIN_S: f32 = 90.0;
/// After it couldn't be made (s).
const RETRY_S: f32 = 30.0;
/// On its way out it is taken away this far from the player (m), or after this long (s).
const GONE_M: f32 = 1500.0;
const GONE_S: f32 = 80.0;

/// A Reaper that is down on the ground.
#[derive(Clone, Copy, Debug)]
pub struct Landed {
    pub id: usize,
    pub tag: &'static str,
    pub sub: Subject,
}

struct Heli {
    craft: Craft,
    lamp: Lamp,
    flight: Flight,
    side: Side,
    /// The Reaper it films, by its number, and for how long.
    films: usize,
    t: f32,
    /// On its way out: for how long, and where to.
    leaves: Option<(f32, V3)>,
}

/// One helicopter's place: how long until the next comes, or that one.
struct Place {
    wait: f32,
    heli: Option<Heli>,
}

static PLACES: Mutex<Vec<Place>> = Mutex::new(Vec::new());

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
    if away {
        all_gone(host, &mut places);
        return;
    }
    if places.is_empty() {
        if all.is_empty() || most == 0 || !clear::works() {
            return;
        }
        places.extend(FIRST_S.map(|wait| Place { wait, heli: None }));
    }
    for nth in 0..places.len() {
        let taken: Vec<usize> = places.iter().filter_map(|p| p.heli.as_ref().map(|h| h.films)).collect();
        let place = &mut places[nth];
        if let Some(h) = &mut place.heli {
            if let Some(wait) = h.tick(host, dt, nth, all, player, nth < most, &taken) {
                *place = Place { wait, heli: None };
            }
        } else if nth < most && !all.is_empty() && player[0].is_finite() {
            place.wait -= dt;
            if place.wait <= 0.0 {
                place.heli = pick(all, &taken, player).map(|r| Heli::new(host, nth, r, all, player));
            }
        }
    }
    // All quiet again: the next Reaper starts from the beginning
    if all.is_empty() && places.iter().all(|p| p.heli.is_none()) {
        places.clear();
    }
}

pub fn shutdown(host: HostPtr) {
    all_gone(host, &mut PLACES.lock().unwrap_or_else(|e| e.into_inner()));
}

fn all_gone(host: HostPtr, places: &mut Vec<Place>) {
    for mut h in places.drain(..).filter_map(|p| p.heli) {
        h.lamp.away(host);
        h.craft.away(host);
    }
}

impl Heli {
    fn new(host: HostPtr, nth: usize, r: Landed, all: &[Landed], player: V3) -> Heli {
        let subs: Vec<Subject> = all.iter().map(|r| r.sub).collect();
        let mut side = Side::default();
        let to = flight::film_from(&r.sub, side.follow(0.0, &r.sub, player), nth, 0.0);
        let at = flight::come_from(to, player, &subs, &mut craft::top_of(host));
        log::info(&format!("news: helicopter {} sets off for {} from {:.0} m away ({:.0} m up)", nth + 1, r.tag, gap(at, player), at[2]));
        Heli {
            craft: Craft::new(format!("news: helicopter {}", nth + 1), MODELS[nth % MODELS.len()], Kind::Heli, craft::PILOTS),
            lamp: Lamp::new(nth),
            flight: Flight::towards(at, to),
            side,
            films: r.id,
            t: 0.0,
            leaves: None,
        }
    }

    /// One frame. How long until the next one comes, once this one is gone.
    #[allow(clippy::too_many_arguments)]
    fn tick(&mut self, host: HostPtr, dt: f32, nth: usize, all: &[Landed], player: V3, wanted: bool, taken: &[usize]) -> Option<f32> {
        let wanted = wanted && !all.is_empty();
        if self.craft.flies() {
            self.fly(host, dt, nth, all, player, wanted, taken);
        }
        if self.leaves.is_some_and(|(t, _)| t > GONE_S || gap(self.flight.at, player) > GONE_M) {
            self.lamp.away(host);
            self.craft.away(host);
            return Some(RETRY_S);
        }
        let now = self.craft.tick(host, dt, &self.flight.lies(), wanted, player);
        let films = all.iter().find(|r| r.id == self.films && self.leaves.is_none() && self.craft.flies());
        self.lamp.tick(host, dt, &self.craft.lies(), LAMP_AT[nth % MODELS.len()], films.map(|r| &r.sub), player);
        match now {
            Now::Gone(Why::ShotDown | Why::TakenByTheGame) => Some(AGAIN_S),
            Now::Gone(Why::NotMade | Why::NotWanted) => Some(RETRY_S),
            Now::Coming | Now::Flies | Now::Falls => None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn fly(&mut self, host: HostPtr, dt: f32, nth: usize, all: &[Landed], player: V3, wanted: bool, taken: &[usize]) {
        if let Some((t, _)) = &mut self.leaves {
            *t += dt;
        } else if !wanted {
            let from = all.iter().map(|r| r.sub.at).min_by(|a, b| gap(*a, self.flight.at).total_cmp(&gap(*b, self.flight.at))).unwrap_or(player);
            self.leaves = Some((0.0, flight::way_out(self.flight.at, from)));
            log::info(&format!("news: helicopter {} leaves", nth + 1));
        } else if !all.iter().any(|r| r.id == self.films) {
            // Its own has gone: on to the next
            if let Some(r) = pick(all, taken, player) {
                log::info(&format!("news: helicopter {} goes on to {}", nth + 1, r.tag));
                (self.films, self.side) = (r.id, Side::default());
            }
        }
        let subs: Vec<Subject> = all.iter().map(|r| r.sub).collect();
        self.t += dt;
        let mut top = craft::top_of(host);
        if let Some((_, to)) = self.leaves {
            self.flight.fly(dt, &|_| to, &subs, None, &mut top);
        } else if let Some(r) = all.iter().find(|r| r.id == self.films) {
            let side = self.side.follow(dt, &r.sub, player);
            let t = self.t;
            self.flight.fly(dt, &|on| flight::film_from(&r.sub, side, nth, t + on), &subs, Some(r.sub.face()), &mut top);
        }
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

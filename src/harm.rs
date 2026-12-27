//! What the Reapers do to the player: a hit kills, a near miss hurts.
//!
//! Until v0.11.2 it was left to the game. A beam sets off nine blasts a second and a leg that goes into a
//! building one more, each strong enough to wreck cars, and every one of them killed a player on foot or on a
//! bike many metres away (reported 2026-12-27). Now the plugin's own blasts don't touch a player who is out in
//! the open, and what a beam does to them goes by how near it came. Whoever it hits dies, as does whoever is under
//! a foot (`crush.rs`). In a car or an aircraft it is still up to the game.

use std::sync::Mutex;

use crate::log;
use crate::natives::{self, Entity};
use crate::vise_abi::HostPtr;

type V3 = [f32; 3];

/// Fire and explosion, in the game's set of what somebody is proof against.
const PROOF: u32 = 0x02 | 0x04;
/// How far a blast is kept from the player (m) and for how long after it (s): what it sets off goes up too.
const REACH_M: f32 = 60.0;
const FOR_S: f32 = 1.2;

/// A beam this near (m) has hit, with an ordinary beam's width: its body is 1.6 m across.
const HIT_M: f32 = 1.6;
/// How near it has to pass to hurt at all (m).
const NEAR_M: f32 = 7.0;
/// What the nearest and the farthest near miss cost, of full health.
const COSTS: [f32; 2] = [0.50, 0.08];
/// What a near miss leaves at least, of full health.
const LEAVES: f32 = 0.10;
/// It has passed once it is this much farther away than it was (m).
const PASSED_M: f32 = 0.5;
/// Those it passes nearer than this are knocked over (m).
const KNOCK_M: f32 = 4.5;

/// How one burst of a beam has gone for the player so far.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pass {
    closest: Option<f32>,
    over: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    Hit,
    /// Missed by this much (m), for this much of full health.
    Near(f32, f32),
}

impl Pass {
    /// `d`: how far from the player the beam is now (m). `width`: against an ordinary beam's. `ends`: this is the
    /// last of the burst. Says once what it did: at once if it hit, else when it has gone by.
    pub fn see(&mut self, d: f32, width: f32, ends: bool) -> Option<Outcome> {
        if self.over {
            return None;
        }
        let hit = HIT_M * (1.0 + width) / 2.0;
        if d <= hit {
            self.over = true;
            return Some(Outcome::Hit);
        }
        let closest = self.closest.map_or(d, |c| c.min(d));
        self.closest = Some(closest);
        let near = NEAR_M * width.sqrt();
        if closest >= near || !(ends || d > closest + PASSED_M) {
            return None;
        }
        self.over = true;
        let t = (closest - hit) / (near - hit);
        Some(Outcome::Near(closest, COSTS[0] + (COSTS[1] - COSTS[0]) * t))
    }
}

/// What a near miss takes (health): not all there is.
fn cost(share: f32, health: i32, full: i32) -> i32 {
    let leave = (full as f32 * LEAVES) as i32;
    ((full as f32 * share) as i32).min(health - leave).max(0)
}

#[derive(Default)]
struct Player {
    ped: Entity,
    /// Out in the open: on foot or on a bike.
    open: bool,
    at: V3,
    dead: bool,
    /// How long the blasts are still kept from them (s), and what they are proof against for that.
    left: f32,
    added: u32,
    /// What did something to them last, and how long ago (s).
    last: Option<(String, f32)>,
}

/// Only what is known of the player is behind the lock. Nothing in the game is called while it is held: a native
/// can lead back here (`add_explosion` does), and waiting for one's own lock stops the game for good
/// (it did, 2026-12-27, at the first beam that hit).
static PLAYER: Mutex<Option<Player>> = Mutex::new(None);

fn player<T>(f: impl FnOnce(&mut Player) -> T) -> T {
    f(PLAYER.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Player::default))
}

impl Player {
    fn note(&mut self, what: String) {
        self.last = Some((what, 0.0));
    }

    /// Ends the shield: whom to take what from.
    fn unshield(&mut self) -> Option<(Entity, u32)> {
        self.left = 0.0;
        let added = std::mem::take(&mut self.added);
        (added != 0).then_some((self.ped, added))
    }
}

/// Makes somebody as easy to hurt again as they were.
fn bare(host: HostPtr, what: Option<(Entity, u32)>) {
    if let Some((ped, added)) = what.filter(|(ped, _)| natives::does_entity_exist(host, *ped)) {
        natives::set_entity_proofs(host, ped, natives::entity_proofs(host, ped) & !added);
    }
}

/// Something is still kept from the player.
pub fn busy() -> bool {
    player(|p| p.left > 0.0)
}

/// Once a frame, before the Reapers act.
pub fn tick(host: HostPtr, dt: f32, ped: Entity, at: V3) {
    let open = !natives::in_vehicle(host, ped) || natives::on_bike(host, ped);
    let dead = natives::is_entity_dead(host, ped);
    let (over, died) = player(|p| {
        let mut over = None;
        if p.ped != ped {
            over = p.unshield();
            *p = Player { ped, ..Player::default() };
        }
        (p.at, p.open) = (at, open);
        if p.left > 0.0 {
            p.left -= dt;
            if p.left <= 0.0 {
                over = p.unshield();
            }
        }
        if let Some(l) = &mut p.last {
            l.1 += dt;
        }
        let died = (dead && !p.dead).then(|| p.last.clone().filter(|l| l.1 < 4.0));
        p.dead = dead;
        (over, died)
    });
    bare(host, over);
    match died {
        Some(Some((what, ago))) => log::info(&format!("harm: the player died {ago:.1} s after {what}")),
        // (The beams leave fires. Standing in one kills in about 9 s, standing beside one does nothing)
        Some(None) if natives::is_on_fire(host, ped) => log::info("harm: the player burned to death"),
        Some(None) => log::info(&format!("harm: the player died, and not of a Reaper (cause {:#010x})", natives::cause_of_death(host, ped))),
        None => {}
    }
}

/// The plugin is about to set off a blast here, or to blow up a car.
pub fn blast(host: HostPtr, at: V3, what: &str) {
    let shield = player(|p| {
        let d = crate::reaper::dist3(at, p.at);
        if !natives::handle_valid(p.ped) || p.dead || d > REACH_M {
            return None;
        }
        // (A blast can't have killed whoever is shielded from it. One was blamed for a fall on 2026-12-27)
        if !p.open {
            p.note(format!("{what} {d:.0} m from them, in a vehicle"));
        }
        let begins = p.open && p.left <= 0.0;
        if p.open {
            p.left = FOR_S;
        }
        begins.then_some(p.ped)
    });
    if let Some(ped) = shield {
        let has = natives::entity_proofs(host, ped);
        let added = PROOF & !has;
        if added != 0 {
            natives::set_entity_proofs(host, ped, has | added);
        }
        player(|p| p.added = added);
    }
}

/// Where a beam is in this frame, from its muzzle to what it hits.
pub fn beam(host: HostPtr, pass: &mut Pass, whose: &str, from: V3, hit: V3, width: f32, ends: bool) {
    let Some((ped, at)) = player(|p| (p.open && !p.dead && natives::handle_valid(p.ped)).then_some((p.ped, p.at))) else { return };
    let Some(outcome) = pass.see(crate::reaper::seg_seg_dist(at, at, from, hit), width, ends) else { return };
    match outcome {
        Outcome::Hit => {
            log::info(&format!("harm: {whose}'s beam hit the player"));
            bare(host, player(|p| {
                p.note(format!("{whose}'s beam hit them"));
                p.unshield()
            }));
            natives::kill_ped(host, ped);
        }
        // (Behind a wall they are safe from all but the beam itself)
        Outcome::Near(by, share) if natives::no_wall_between(host, [hit[0], hit[1], hit[2] + 1.5], at) => {
            let (health, full) = (natives::health(host, ped), natives::max_health(host, ped));
            let takes = cost(share, health, full);
            log::info(&format!("harm: {whose}'s beam missed the player by {by:.1} m: {takes} of {health} health"));
            player(|p| p.note(format!("{whose}'s beam missed them by {by:.1} m")));
            if takes > 0 {
                natives::hurt_ped(host, ped, takes);
            }
            if by < KNOCK_M * width.sqrt() && !natives::knock_over(host, ped) {
                log::info("harm: and the game didn't let them be knocked over");
            }
        }
        Outcome::Near(by, _) => log::info(&format!("harm: {whose}'s beam missed the player by {by:.1} m, with something in between")),
    }
}

/// Somebody was crushed; the log says so if it was the player.
pub fn crushed(e: Entity) {
    player(|p| {
        if e == p.ped {
            p.note("a Reaper's foot came down on them".into());
        }
    });
}

pub fn shutdown(host: HostPtr) {
    bare(host, player(|p| p.unshield()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walk(ds: impl IntoIterator<Item = f32>, width: f32) -> Option<Outcome> {
        let mut p = Pass::default();
        let ds: Vec<f32> = ds.into_iter().collect();
        let n = ds.len();
        let all: Vec<_> = ds.into_iter().enumerate().filter_map(|(i, d)| p.see(d, width, i + 1 == n)).collect();
        assert!(all.len() <= 1, "{all:?}");
        all.first().copied()
    }

    /// By and back away again, `by` m at the nearest.
    fn past(by: f32) -> impl Iterator<Item = f32> {
        (-60..=60).map(move |k| (k as f32 * 0.2).hypot(by))
    }

    #[test]
    fn a_hit_kills_and_a_near_miss_hurts() {
        assert_eq!(walk(past(0.0), 1.0), Some(Outcome::Hit));
        assert_eq!(walk(past(1.5), 1.0), Some(Outcome::Hit));
        let shares: Vec<f32> = [1.8, 3.0, 5.0, 6.5].map(|by| match walk(past(by), 1.0) {
            Some(Outcome::Near(d, share)) => {
                assert!((d - by).abs() < 0.01);
                share
            }
            o => panic!("{by}: {o:?}"),
        }).to_vec();
        assert!(shares.windows(2).all(|w| w[0] > w[1]) && shares[0] <= 0.50 && shares[3] >= 0.08, "{shares:?}");
        assert_eq!(walk(past(7.5), 1.0), None);
        // The charged beam is twice as thick
        assert_eq!(walk(past(2.2), 2.0), Some(Outcome::Hit));
        assert!(matches!(walk(past(9.0), 2.0), Some(Outcome::Near(..))));
    }

    #[test]
    fn nothing_until_it_has_gone_by() {
        let mut p = Pass::default();
        for d in [12.0, 8.0, 6.0, 4.0, 3.0] {
            assert_eq!(p.see(d, 1.0, false), None);
        }
        assert_eq!(p.see(3.2, 1.0, false), None);
        assert!(matches!(p.see(3.6, 1.0, false), Some(Outcome::Near(d, _)) if d == 3.0));
        assert_eq!(p.see(2.0, 1.0, true), None);
        // Or until it ends on its way
        assert!(matches!(walk([12.0, 8.0, 5.0], 1.0), Some(Outcome::Near(d, _)) if d == 5.0));
    }

    /// In this file, what runs with the lock held calls nothing in the game but `handle_valid`, which only looks
    /// at the number.
    #[test]
    fn nothing_in_the_game_is_called_under_the_lock() {
        let src = include_str!("harm.rs");
        let src = &src[..src.find("#[cfg(test)]").unwrap()];
        let mut seen = 0;
        for (i, _) in src.match_indices("player(|p|") {
            let mut depth = 0;
            let end = src[i..].char_indices().find(|(_, c)| {
                depth += match c { '(' => 1, ')' => -1, _ => 0 };
                depth == 0 && *c == ')'
            }).unwrap().0;
            let inside = src[i..i + end].replace("natives::handle_valid(", "");
            assert!(!inside.contains("natives::") && !inside.contains("host"), "{inside}");
            seen += 1;
        }
        assert!(seen >= 7, "{seen}");
    }

    #[test]
    fn near_misses_alone_kill_nobody() {
        let mut health = 200;
        for _ in 0..20 {
            health -= cost(0.55, health, 200);
        }
        assert_eq!(health, 20);
        assert_eq!(cost(0.3, 5, 200), 0);
    }
}

//! Fighting back: what explosions and bullets do to a Reaper.
//!
//! The game tells nobody that a prop was hit, and no native gives an explosion's position. But it does say
//! whether there is one in a box, so each Reaper asks about the box it stands in, and if there is one, halves
//! the box until it knows where (checked in game 2026-12-25: within 0.3 m of a rocket's blast, which is there for
//! 0.36 s). Rockets go off on the Reapers' own solid parts, so a blast on or beside its real shape (`shape.rs`)
//! is a hit. Its weak point is where its beam comes from, while that is open.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::vise_abi::HostPtr;
use crate::natives;

type V3 = [f32; 3];

/// The explosions that count, and what each does (health). Not among them: cars and what else goes off by the
/// dozen as a Reaper walks and fires, fire, gas and water.
const BLASTS: [(i32, f32); 15] = [
    (0, 45.0),   // grenade
    (1, 90.0),   // sticky bomb
    (6, 250.0),  // plane
    (22, 120.0), // torpedoes
    (23, 120.0),
    (25, 100.0), // dynamite: a stick, a stack, old, laid, on an arrow
    (26, 250.0),
    (27, 100.0),
    (29, 100.0),
    (31, 80.0),
    (ROCKET, 100.0),
    (40, 120.0), // tank shell
    (54, 90.0),  // proximity mine
    (56, 250.0), // helicopter
    (58, 90.0),  // breaching charge
];
/// A rocket's, also that of a plane's missile.
pub const ROCKET: i32 = 38;
/// Any explosion at all.
const ANY: i32 = -1;
/// What a bullet into the open weak point does.
pub const BULLET: f32 = 3.0;

/// What a hit counts for: into the open weak point, on it while it is shut, or anywhere else.
const OPEN: f32 = 1.0;
const SHUT: f32 = 0.35;
const HULL: f32 = 0.2;
/// While it lies there, everything counts for more.
const LYING: f32 = 1.5;

/// How often a Reaper looks for blasts (s).
const LOOK_S: f32 = 0.05;
/// How close a blast is told apart (m), and how near to each other two are the same.
const CELL_M: f32 = 1.0;
const SAME_M: f32 = 4.0;
/// One that hasn't been there for this long is over (s): the next one there is another.
const OVER_S: f32 = 0.2;
/// The most questions put to the game per look, and blasts found of one kind.
const MOST_ASKED: u32 = 500;
const MOST_FOUND: usize = 6;

/// The plugin's own blasts, so they don't count: where, which kind and how far round, and until when.
static OURS: Mutex<VecDeque<(V3, i32, f32, Instant)>> = Mutex::new(VecDeque::new());
const OURS_FOR: Duration = Duration::from_secs(4);
/// The next bit of the way of each of the military's missiles that are the game's own. Where one of those goes off is
/// only known once it has: this near to its way (m), and for so long after it.
static IN_FLIGHT: Mutex<Vec<[V3; 2]>> = Mutex::new(Vec::new());
const ON_ITS_WAY_M: f32 = 12.0;
const WENT_OFF_FOR: Duration = Duration::from_millis(1000);

fn dist(a: V3, b: V3) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The plugin sets off a blast of this kind here.
pub fn ours(at: V3, tag: i32) {
    remember(at, tag, 6.0);
}

/// A Reaper crushed a vehicle here: if it was an aircraft, its going up is no attack.
pub fn ours_aircraft(at: V3) {
    for tag in [6, 56] {
        remember(at, tag, 25.0);
    }
}

/// Where the military's missiles that are the game's own are about to fly, all of them, every frame.
pub fn in_flight(ways: Vec<[V3; 2]>) {
    *IN_FLIGHT.lock().unwrap_or_else(|e| e.into_inner()) = ways;
}

/// One of those has gone off about here.
pub fn went_off(at: V3, tag: i32) {
    remember_for(at, tag, ON_ITS_WAY_M, WENT_OFF_FOR);
}

/// One went through the spot it was meant for, which wasn't solid. It is at `now`, and goes off by `soon` if it does.
pub fn went_through(now: V3, soon: V3, tag: i32) {
    let steps = (dist(now, soon) / ON_ITS_WAY_M).ceil().max(1.0) as usize;
    for k in 0..=steps {
        let t = k as f32 / steps as f32;
        went_off(std::array::from_fn(|i| now[i] + (soon[i] - now[i]) * t), tag);
    }
}

fn remember(at: V3, tag: i32, reach: f32) {
    remember_for(at, tag, reach, OURS_FOR);
}

fn remember_for(at: V3, tag: i32, reach: f32, long: Duration) {
    let mut all = OURS.lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    all.retain(|o| o.3 > now);
    all.push_back((at, tag, reach, now + long));
    while all.len() > 256 {
        all.pop_front();
    }
}

fn is_ours(at: V3, tag: i32) -> bool {
    let now = Instant::now();
    let all = OURS.lock().unwrap_or_else(|e| e.into_inner());
    if all.iter().any(|o| o.1 == tag && dist(o.0, at) < o.2 && o.3 > now) {
        return true;
    }
    let ways = IN_FLIGHT.lock().unwrap_or_else(|e| e.into_inner());
    tag == ROCKET && ways.iter().any(|[a, b]| crate::reaper::seg_seg_dist(at, at, *a, *b) < ON_ITS_WAY_M)
}

/// Halves the box `lo`..`hi` until each blast in it is in one of `CELL_M`. `ask` says whether there is one in a box.
fn find(ask: &mut impl FnMut(V3, V3) -> bool, lo: V3, hi: V3, asked: &mut u32) -> Vec<V3> {
    let mut found: Vec<V3> = Vec::new();
    let mut todo = vec![(lo, hi)];
    while let Some((lo, hi)) = todo.pop() {
        let long = (0..3).max_by(|&a, &b| (hi[a] - lo[a]).total_cmp(&(hi[b] - lo[b]))).unwrap_or(0);
        if hi[long] - lo[long] <= CELL_M {
            let at: V3 = std::array::from_fn(|i| (lo[i] + hi[i]) / 2.0);
            if !found.iter().any(|f| dist(*f, at) < SAME_M) {
                found.push(at);
            }
            if found.len() >= MOST_FOUND {
                break;
            }
            continue;
        }
        if *asked >= MOST_ASKED {
            break;
        }
        let mid = (lo[long] + hi[long]) / 2.0;
        let (mut low_hi, mut high_lo) = (hi, lo);
        low_hi[long] = mid;
        high_lo[long] = mid;
        *asked += 2;
        for (a, b) in [(lo, low_hi), (high_lo, hi)] {
            if ask(a, b) {
                todo.push((a, b));
            }
        }
    }
    found
}

/// A blast seen lately, and how long ago it was last there.
struct Seen {
    at: V3,
    tag: i32,
    gone: f32,
}

/// An explosion that has just gone off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blast {
    pub at: V3,
    pub tag: i32,
    /// What it does before where it hit is taken into account.
    pub force: f32,
}

/// One Reaper's look-out for blasts.
#[derive(Default)]
pub struct Watch {
    seen: Vec<Seen>,
    look_t: f32,
}

impl Watch {
    /// The blasts that have gone off in the box `lo`..`hi` since the last look, the plugin's own left out.
    pub fn look(&mut self, host: HostPtr, dt: f32, lo: V3, hi: V3) -> Vec<Blast> {
        self.look_with(dt, lo, hi, &mut |tag, lo, hi| natives::is_explosion_in_area(host, tag, lo, hi), &is_ours)
    }

    fn look_with(&mut self, dt: f32, lo: V3, hi: V3, there: &mut impl FnMut(i32, V3, V3) -> bool, ours: &impl Fn(V3, i32) -> bool) -> Vec<Blast> {
        for s in &mut self.seen {
            s.gone += dt;
        }
        self.look_t -= dt;
        if self.look_t > 0.0 {
            return Vec::new();
        }
        self.look_t = LOOK_S;
        self.seen.retain(|s| s.gone < OVER_S + LOOK_S);
        if !there(ANY, lo, hi) {
            return Vec::new();
        }
        let (mut new, mut asked) = (Vec::new(), 0);
        for (tag, force) in BLASTS {
            if !there(tag, lo, hi) {
                continue;
            }
            for at in find(&mut |a, b| there(tag, a, b), lo, hi, &mut asked) {
                if let Some(s) = self.seen.iter_mut().find(|s| s.tag == tag && dist(s.at, at) < SAME_M) {
                    s.gone = 0.0;
                    continue;
                }
                self.seen.push(Seen { at, tag, gone: 0.0 });
                if !ours(at, tag) {
                    new.push(Blast { at, tag, force });
                }
            }
        }
        new
    }
}

/// Where a hit landed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// Into its open weak point.
    Open,
    /// On the weak point, but it is shut.
    Shut,
    Hull,
}

/// What a hit leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blow {
    /// It shrugs it off.
    Nothing,
    /// It flinches and loses its shot.
    Flinch,
    /// Down to two thirds.
    Stagger,
    /// Down to one third.
    Down,
    /// None left.
    Dead,
}

/// Health at which it staggers and goes down.
const STAGGER_AT: f32 = 2.0 / 3.0;
pub const DOWN_AT: f32 = 1.0 / 3.0;
/// It flinches at a hit of at least this much, and not again for this long (s).
const FLINCH_AT: f32 = 40.0;
const FLINCH_EVERY_S: f32 = 7.0;

#[derive(Clone, Copy, Debug)]
pub struct Health {
    most: f32,
    left: f32,
    flinch_t: f32,
    staggered: bool,
    downed: bool,
}

impl Health {
    pub fn new(most: f32) -> Self {
        let most = most.max(1.0);
        Self { most, left: most, flinch_t: 0.0, staggered: false, downed: false }
    }

    /// 1 unhurt, 0 dead.
    pub fn share(&self) -> f32 {
        self.left / self.most
    }

    /// This share of all it can have.
    pub fn part(&self, share: f32) -> f32 {
        self.most * share
    }

    pub fn dead(&self) -> bool {
        self.left <= 0.0
    }

    pub fn rest(&mut self, dt: f32) {
        self.flinch_t = (self.flinch_t - dt).max(0.0);
    }

    /// Takes this much from the military. That can stagger it, but never brings it down to a third: the rest is up to
    /// the player.
    pub fn take_help(&mut self, force: f32) -> Blow {
        let least = DOWN_AT * self.most + 0.5;
        if self.left <= least {
            return Blow::Nothing;
        }
        self.left = (self.left - force).max(least);
        if self.staggered || self.share() > STAGGER_AT {
            return Blow::Nothing;
        }
        self.staggered = true;
        self.flinch_t = FLINCH_EVERY_S;
        Blow::Stagger
    }

    /// Takes a hit of this force there. `lying`: it is down.
    pub fn take(&mut self, force: f32, spot: Spot, lying: bool) -> Blow {
        if self.dead() {
            return Blow::Nothing;
        }
        let share = match spot {
            Spot::Open => OPEN,
            Spot::Shut => SHUT,
            Spot::Hull => HULL,
        };
        let hurt = force * share * if lying { LYING } else { 1.0 };
        self.left = (self.left - hurt).max(0.0);
        let blow = if self.dead() {
            Blow::Dead
        } else if !self.downed && self.share() <= DOWN_AT {
            (self.staggered, self.downed) = (true, true);
            Blow::Down
        } else if !self.staggered && self.share() <= STAGGER_AT {
            self.staggered = true;
            Blow::Stagger
        } else if spot == Spot::Open && !lying && hurt >= FLINCH_AT && self.flinch_t <= 0.0 {
            Blow::Flinch
        } else {
            Blow::Nothing
        };
        if blow != Blow::Nothing {
            self.flinch_t = FLINCH_EVERY_S;
        }
        blow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inside(p: V3, lo: V3, hi: V3) -> bool {
        (0..3).all(|i| lo[i] <= p[i] && p[i] <= hi[i])
    }

    #[test]
    fn blasts_are_found_where_they_are() {
        let blasts = [(38, [120.0, -340.5, 87.25]), (38, [-600.0, 44.0, 3.0]), (0, [10.0, 10.0, 1990.0])];
        let mut w = Watch::default();
        let (lo, hi) = ([-900.0, -900.0, -60.0], [900.0, 900.0, 2100.0]);
        let mut calls = 0;
        let mut there = |tag: i32, lo: V3, hi: V3| {
            calls += 1;
            blasts.iter().any(|(t, p)| (tag == ANY || tag == *t) && inside(*p, lo, hi))
        };
        let new = w.look_with(0.1, lo, hi, &mut there, &|_, _| false);
        assert_eq!(new.len(), 3, "{new:?}");
        for (tag, p) in blasts {
            assert!(new.iter().any(|b| b.tag == tag && dist(b.at, p) <= CELL_M), "{tag} at {p:?}: {new:?}");
        }
        // The same ones a moment later are not new
        assert!(w.look_with(0.1, lo, hi, &mut there, &|_, _| false).is_empty());
        println!("{calls} questions for two looks");
        assert!(calls < 500, "{calls}");
    }

    #[test]
    fn a_second_blast_in_the_same_place_counts_once_the_first_is_over() {
        let mut w = Watch::default();
        let (lo, hi) = ([-50.0; 3], [50.0; 3]);
        let mut hits = 0;
        // One of 0.36 s every second, looked for 60 times a second
        for i in 0..300 {
            let t = i as f32 / 60.0;
            let on = t.fract() < 0.36;
            hits += w.look_with(1.0 / 60.0, lo, hi, &mut |tag, lo, hi| on && (tag == ANY || tag == 38) && inside([3.0, 4.0, 5.0], lo, hi), &|_, _| false).len();
        }
        assert_eq!(hits, 5);
    }

    #[test]
    fn help_stops_at_a_third() {
        let mut h = Health::new(500.0);
        let blows: Vec<Blow> = (0..200).map(|_| h.take_help(20.0)).filter(|b| *b != Blow::Nothing).collect();
        assert_eq!(blows, [Blow::Stagger]);
        assert!(h.share() > DOWN_AT && h.share() < DOWN_AT + 0.01, "{}", h.share());
        // From there it takes the player
        assert_eq!(h.take(1.0, Spot::Open, false), Blow::Down);
        let left = h.share();
        assert_eq!(h.take_help(20.0), Blow::Nothing);
        assert_eq!(h.share(), left);
    }

    #[test]
    fn one_that_went_through_its_spot_is_the_militarys_wherever_it_goes_off() {
        // Sovereign, 2026-12-30: 3 of 42 went through a spot that wasn't solid and off 27 to 36 m behind it, where they
        // took 4% as rockets of the player's
        let (spot, now, soon) = ([-4423.0, 5582.0, 742.0], [-4450.0, 5582.0, 742.0], [-4477.0, 5582.0, 742.0]);
        went_through(now, soon, 38);
        for x in [-4450.0, -4459.0, -4463.5, -4470.0, -4480.0] {
            assert!(is_ours([x, 5585.0, 745.0], 38), "{x}");
        }
        assert!(!is_ours([-4459.0, 5582.0, 742.0], 0), "a grenade there is somebody else's");
        assert!(!is_ours([-4459.0, 5600.0, 742.0], 38) && !is_ours(spot, 38), "a rocket beside its way still counts");
        std::thread::sleep(Duration::from_millis(1100));
        assert!(!is_ours([-4459.0, 5582.0, 742.0], 38), "nor for longer than it takes");
    }

    #[test]
    fn a_missile_of_the_military_is_its_own_too() {
        // While it flies, whatever goes off on the next bit of its way is it: the game doesn't say so beforehand
        let on = [[-700.0, 50.0, 80.0], [-700.0, 90.0, 80.0]];
        in_flight(vec![on]);
        assert!(is_ours([-697.0, 70.0, 82.0], 38));
        assert!(!is_ours([-697.0, 70.0, 82.0], 0), "a grenade there is somebody else's");
        assert!(!is_ours([-660.0, 70.0, 80.0], 38) && !is_ours([-700.0, 30.0, 80.0], 38), "a rocket beside its way still counts");
        in_flight(Vec::new());
        assert!(!is_ours([-697.0, 70.0, 82.0], 38));
        // Gone off: it was there, but not for long
        went_off([-700.0, 88.0, 80.0], 38);
        assert!(is_ours([-702.0, 95.0, 78.0], 38) && !is_ours([-700.0, 60.0, 80.0], 38));
        std::thread::sleep(Duration::from_millis(1100));
        assert!(!is_ours([-700.0, 88.0, 80.0], 38), "a rocket in the same place a second later counts");
    }

    #[test]
    fn its_own_blasts_do_not_count() {
        let at = [812.0, -77.0, 31.0];
        ours(at, 40);
        assert!(is_ours([813.0, -76.0, 30.0], 40));
        assert!(!is_ours(at, 38), "a rocket there is somebody else's");
        assert!(!is_ours([850.0, -77.0, 31.0], 40));
        let car = [2000.0, 5.0, 3.0];
        ours_aircraft(car);
        assert!(is_ours([2010.0, 5.0, 3.0], 56));
        assert!(!is_ours([2010.0, 5.0, 3.0], 38), "a rocket beside a crushed car still counts");
    }

    #[test]
    fn a_destroyer_goes_down_and_dies_on_the_way() {
        // Rockets into its open chamber: it flinches, staggers, goes down and dies there
        let mut h = Health::new(900.0);
        let mut blows = Vec::new();
        let mut lying = false;
        while !h.dead() {
            h.rest(10.0);
            let b = h.take(100.0, Spot::Open, lying);
            lying |= b == Blow::Down;
            blows.push(b);
        }
        use Blow::*;
        assert_eq!(blows, [Flinch, Flinch, Stagger, Flinch, Flinch, Down, Nothing, Dead]);
        // On its hull they count for a fifth, and it never flinches
        let mut h = Health::new(900.0);
        let n = (1..).find(|_| h.take(100.0, Spot::Hull, false) == Dead).unwrap();
        assert_eq!(n, 45);
        assert_eq!(h.take(100.0, Spot::Open, false), Nothing);
    }

    #[test]
    fn one_huge_hit_does_not_skip_its_death() {
        let mut h = Health::new(100.0);
        assert_eq!(h.take(250.0, Spot::Open, false), Blow::Dead);
        let mut h = Health::new(300.0);
        assert_eq!(h.take(250.0, Spot::Open, false), Blow::Down);
        assert_eq!(h.take(10.0, Spot::Hull, false), Blow::Nothing);
    }
}

//! Invasions: in free roam, now and then, several Reapers come down round the player, fight for a few
//! minutes and leave.
//!
//! This decides when one starts, who comes, where and in what order, and when they go. It knows
//! nothing of the game: each tick it is told what it needs ([`Seen`]) and answers with [`Order`]s,
//! which `reaper.rs` carries out. So the tests can run thousands of them.
//!
//! - One only starts by itself in free roam: no mission, no cutscene, the player alive, outdoors and
//!   the picture up, all of that for a minute. If the game can't say whether a mission runs, none starts.
//! - A mission or cutscene that begins during one ends it at once.
//! - The storm gathers and a horn sounds far off before the first one lands.
//! - How many come is chance, up to the setting; another only comes while there is room for it
//!   (`Seen::room`: the plugin's time per frame, the frame rate and the game's lists).
//! - One that is left far behind goes, and another comes down near the player in its place.

use crate::model::{DESTROYER, HARBINGER, SOVEREIGN};

/// Free roam this long (s) before one may start: missions leave things to tidy up.
const CALM_S: f32 = 60.0;
/// From the first sign to the first Reaper (s): the storm gathers meanwhile.
pub const WARNING_S: f32 = 40.0;
/// Between two landings (s), least and most.
const NEXT_S: [f32; 2] = [9.0, 22.0];
/// A Reaper that there is no room for is waited for this long (s) before the rest come without it.
const ROOM_WAIT_S: f32 = 45.0;
/// Between two leaving at the end (s), least and most.
const LEAVE_S: [f32; 2] = [3.0, 9.0];
/// Left behind this long (s), a Reaper goes.
const BEHIND_S: f32 = 15.0;
/// Nobody new comes in the last seconds of an invasion.
const LAST_CALL_S: f32 = 75.0;
/// After an invasion was broken off or none could come, the next is at least this far off (s).
const RETRY_S: f32 = 300.0;

/// Where a class comes down from the player (m), least and most, and how far off it is left behind.
fn reach(class: usize) -> ([f32; 2], f32) {
    if class == DESTROYER { ([320.0, 750.0], 2200.0) } else { ([1100.0, 2100.0], 6000.0) }
}

/// One of the invasion's Reapers as it stands.
#[derive(Clone, Copy, Debug)]
pub struct Out {
    /// Which slot it is (`reaper.rs`).
    pub id: usize,
    pub class: usize,
    pub dist_m: f32,
    /// On its way out already.
    pub leaving: bool,
}

/// What the invasion knows this tick.
#[derive(Clone, Copy, Debug)]
pub struct Seen<'a> {
    pub dt: f32,
    /// Free roam with the player alive, outdoors and in the picture. `None`: the game couldn't say.
    pub free_roam: Option<bool>,
    /// A mission or a cutscene runs.
    pub mission: bool,
    /// The picture is black: whatever goes now goes unseen.
    pub dark: bool,
    pub out: &'a [Out],
    /// Harbinger is out, whoever called him. There is only one.
    pub harbinger_out: bool,
}

/// The settings it goes by.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    /// They start by themselves.
    pub on: bool,
    /// Between two invasions (s), least and most.
    pub gap_s: [f32; 2],
    /// From the last landing to the first one leaving (s).
    pub length_s: f32,
    /// The most Reapers at once.
    pub most: usize,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Order {
    /// The first sign: the storm gathers, a horn far off.
    Warn,
    /// One comes down this far round from where the player looks (rad) and this far off (m).
    Send { class: usize, bearing: f32, dist: f32 },
    /// Nobody else is to come: the storm may clear once those on their way are down.
    AllSent,
    /// It takes off: as soon as its shot is over, or `now`.
    Leave { id: usize, now: bool },
    /// It is taken away on the spot.
    Remove { id: usize },
    /// Over, and why.
    Over(&'static str),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    /// Nothing until the next one, in `left` s of free roam.
    Quiet { left: f32 },
    Warning { left: f32 },
    /// They are coming down one by one: the next in `next` s. `waited`: how long for want of room.
    Landing { next: f32, waited: f32 },
    Here { left: f32 },
    Leaving { next: f32 },
}

pub struct Invasion {
    pub stage: Stage,
    /// Who is still to come, the next one last.
    to_come: Vec<usize>,
    /// How long it has been free roam without a break (s).
    calm: f32,
    /// How long each of them has been left behind (s), by slot.
    behind: Vec<(usize, f32)>,
    /// Asked for from the menu.
    asked: Option<bool>,
    /// The first of an invasion comes down where the player looks.
    first: bool,
    rand: u32,
}

impl Invasion {
    pub fn new(seed: u32, rules: &Rules) -> Self {
        let mut me = Self {
            stage: Stage::Quiet { left: 0.0 },
            to_come: Vec::new(),
            calm: 0.0,
            behind: Vec::new(),
            asked: None,
            first: true,
            rand: seed | 1,
        };
        me.stage = Stage::Quiet { left: me.between(rules.gap_s) };
        me
    }

    /// Starts one now (it still waits for free roam), or ends the one there is.
    pub fn ask(&mut self, start: bool) {
        self.asked = Some(start);
    }

    /// Whether one is on, from the first sign until the last Reaper has gone.
    pub fn on(&self) -> bool {
        !matches!(self.stage, Stage::Quiet { .. })
    }

    fn chance(&mut self) -> f32 {
        self.rand ^= self.rand << 13;
        self.rand ^= self.rand >> 17;
        self.rand ^= self.rand << 5;
        (self.rand >> 8) as f32 / (1u32 << 24) as f32
    }

    fn between(&mut self, r: [f32; 2]) -> f32 {
        r[0] + (r[1] - r[0]).max(0.0) * self.chance()
    }

    /// Who comes: Destroyers alone, or with Sovereign, or with both capital ships (who come first).
    fn muster(&mut self, most: usize) -> Vec<usize> {
        let roll = self.chance();
        let mut who = if roll < 0.45 {
            vec![]
        } else if roll < 0.8 {
            vec![SOVEREIGN]
        } else {
            vec![HARBINGER, SOVEREIGN]
        };
        let small = if who.is_empty() { 2.0 } else { 1.0 } + (self.chance() * 3.0).floor();
        who.resize(who.len() + small as usize, DESTROYER);
        who.truncate(most.max(1));
        who
    }

    fn over(&mut self, rules: &Rules, why: &'static str, least: f32, orders: &mut Vec<Order>) {
        self.stage = Stage::Quiet { left: self.between(rules.gap_s).max(least) };
        self.to_come.clear();
        self.behind.clear();
        self.calm = 0.0;
        orders.push(Order::Over(why));
    }

    /// `room(class)`: whether another of that class fits now.
    pub fn tick(&mut self, seen: &Seen, rules: &Rules, mut room: impl FnMut(usize) -> bool) -> Vec<Order> {
        let mut orders = Vec::new();
        let dt = seen.dt;
        self.calm = if seen.free_roam == Some(true) { self.calm + dt } else { 0.0 };
        let asked = self.asked.take();

        if self.on() {
            // A mission begins, or the player died and the picture has gone black: over at once
            let why = if seen.mission {
                Some("a mission or cutscene began")
            } else if seen.dark {
                Some("the picture went black")
            } else {
                None
            };
            if let Some(why) = why {
                if matches!(self.stage, Stage::Landing { .. } | Stage::Warning { .. }) {
                    orders.push(Order::AllSent);
                }
                for o in seen.out {
                    if seen.dark {
                        orders.push(Order::Remove { id: o.id });
                    } else if !o.leaving {
                        orders.push(Order::Leave { id: o.id, now: true });
                    }
                }
                self.over(rules, why, RETRY_S, &mut orders);
                return orders;
            }
        }

        match self.stage {
            Stage::Quiet { left } => {
                // Any still on their way out from one that was broken off go on doing so
                let left = if rules.on && seen.free_roam == Some(true) { (left - dt).max(0.0) } else { left };
                self.stage = Stage::Quiet { left };
                let due = rules.on && left <= 0.0 && self.calm >= CALM_S;
                if asked == Some(true) && seen.free_roam == Some(true) || due && seen.out.is_empty() {
                    self.to_come = self.muster(rules.most);
                    self.to_come.reverse();
                    self.first = true;
                    self.stage = Stage::Warning { left: WARNING_S };
                    orders.push(Order::Warn);
                }
            }
            Stage::Warning { left } => {
                self.stage = if left > dt { Stage::Warning { left: left - dt } } else { Stage::Landing { next: 0.0, waited: 0.0 } };
            }
            Stage::Landing { next, waited } => {
                if next > dt {
                    self.stage = Stage::Landing { next: next - dt, waited };
                } else if let Some(&class) = self.to_come.last() {
                    if class == HARBINGER && seen.harbinger_out {
                        self.to_come.pop();
                    } else if room(class) {
                        self.to_come.pop();
                        let order = self.send(class);
                        orders.push(order);
                        self.stage = Stage::Landing { next: self.between(NEXT_S), waited: 0.0 };
                    } else if waited >= ROOM_WAIT_S {
                        // As full as it gets
                        self.to_come.clear();
                    } else {
                        self.stage = Stage::Landing { next: 0.0, waited: waited + dt };
                    }
                } else {
                    orders.push(Order::AllSent);
                    self.stage = Stage::Here { left: rules.length_s };
                }
            }
            Stage::Here { left } => {
                self.stage = Stage::Here { left: left - dt };
                self.fetch(seen, left, &mut room, &mut orders);
                if seen.out.is_empty() && self.to_come.is_empty() {
                    self.over(rules, "all of them are gone", 0.0, &mut orders);
                } else if left <= dt {
                    self.to_come.clear();
                    self.stage = Stage::Leaving { next: 0.0 };
                }
            }
            Stage::Leaving { next } => {
                if seen.out.is_empty() {
                    self.over(rules, "they have left", 0.0, &mut orders);
                } else if next > dt {
                    self.stage = Stage::Leaving { next: next - dt };
                } else if let Some(o) = seen.out.iter().find(|o| !o.leaving) {
                    orders.push(Order::Leave { id: o.id, now: false });
                    self.stage = Stage::Leaving { next: self.between(LEAVE_S) };
                }
            }
        }
        if asked == Some(false) && self.on() && !matches!(self.stage, Stage::Leaving { .. }) {
            if matches!(self.stage, Stage::Landing { .. } | Stage::Warning { .. }) {
                orders.push(Order::AllSent);
            }
            self.to_come.clear();
            self.stage = Stage::Leaving { next: 0.0 };
        }
        orders
    }

    /// Where the next one comes down: the first where the player looks, the others all round.
    fn send(&mut self, class: usize) -> Order {
        let half = if self.first { 0.6 } else { std::f32::consts::PI };
        self.first = false;
        let bearing = self.between([-half, half]);
        let dist = self.between(reach(class).0);
        Order::Send { class, bearing, dist }
    }

    /// The player moves on: those left far behind go, and others come down near them instead.
    fn fetch(&mut self, seen: &Seen, left: f32, room: &mut impl FnMut(usize) -> bool, orders: &mut Vec<Order>) {
        self.behind.retain(|b| seen.out.iter().any(|o| o.id == b.0 && !o.leaving));
        for o in seen.out.iter().filter(|o| !o.leaving) {
            let i = self.behind.iter().position(|b| b.0 == o.id).unwrap_or_else(|| {
                self.behind.push((o.id, 0.0));
                self.behind.len() - 1
            });
            self.behind[i].1 = if o.dist_m > reach(o.class).1 { self.behind[i].1 + seen.dt } else { 0.0 };
            if self.behind[i].1 > BEHIND_S {
                self.behind[i].1 = 0.0;
                orders.push(Order::Leave { id: o.id, now: false });
                self.to_come.push(o.class);
            }
        }
        if left < LAST_CALL_S {
            self.to_come.clear();
        }
        // One at a time, once whoever it stands in for has gone
        if let Some(&class) = self.to_come.last() {
            let clear = !seen.out.iter().any(|o| o.leaving) && !(class == HARBINGER && seen.harbinger_out);
            if clear && seen.free_roam != Some(false) && room(class) {
                self.to_come.pop();
                let order = self.send(class);
                orders.push(order);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 0.25;
    const RULES: Rules = Rules { on: true, gap_s: [900.0, 2400.0], length_s: 360.0, most: 5 };

    /// A made-up game: Reapers land, stand and leave on order, and the player goes about.
    struct World {
        inv: Invasion,
        rules: Rules,
        t: f32,
        out: Vec<(Out, f32)>,
        next_id: usize,
        mission: bool,
        dark: bool,
        known: bool,
        full_at: usize,
        /// The player drives off at this pace (m/s).
        drive: f32,
        log: Vec<(f32, Order)>,
    }

    impl World {
        fn new(seed: u32, rules: Rules) -> Self {
            World {
                inv: Invasion::new(seed, &rules),
                rules,
                t: 0.0,
                out: Vec::new(),
                next_id: 3,
                mission: false,
                dark: false,
                known: true,
                full_at: 99,
                drive: 0.0,
                log: Vec::new(),
            }
        }

        fn run(&mut self, s: f32) {
            for _ in 0..(s / DT) as usize {
                self.step();
            }
        }

        fn step(&mut self) {
            self.t += DT;
            for (o, gone) in &mut self.out {
                o.dist_m += self.drive * DT;
                *gone = if o.leaving { *gone + DT } else { 0.0 };
            }
            self.out.retain(|(o, gone)| !(o.leaving && *gone > 20.0));
            let list: Vec<Out> = self.out.iter().map(|o| o.0).collect();
            let seen = Seen {
                dt: DT,
                free_roam: self.known.then_some(!self.mission && !self.dark),
                mission: self.mission,
                dark: self.dark,
                out: &list,
                harbinger_out: list.iter().any(|o| o.class == HARBINGER),
            };
            let (n, full) = (list.len(), self.full_at);
            let orders = self.inv.tick(&seen, &self.rules, |_| n < full);
            for o in orders {
                match o {
                    Order::Send { class, dist, bearing } => {
                        assert!(bearing.abs() <= std::f32::consts::PI);
                        assert!(!self.mission && !self.dark, "one came during a mission");
                        self.out.push((Out { id: self.next_id, class, dist_m: dist, leaving: false }, 0.0));
                        self.next_id += 1;
                    }
                    Order::Leave { id, .. } => {
                        let who = self.out.iter_mut().find(|o| o.0.id == id).expect("sent away one that isn't there");
                        assert!(!who.0.leaving, "sent away twice");
                        who.0.leaving = true;
                    }
                    Order::Remove { id } => self.out.retain(|o| o.0.id != id),
                    Order::Warn | Order::AllSent | Order::Over(_) => {}
                }
                self.log.push((self.t, o));
            }
            let staying = self.out.iter().filter(|o| !o.0.leaving).count();
            assert!(staying <= self.rules.most, "{staying} out, {} allowed", self.rules.most);
            assert!(self.out.iter().filter(|o| o.0.class == HARBINGER).count() <= 1, "two Harbingers");
        }

        fn count(&self, f: impl Fn(&Order) -> bool) -> usize {
            self.log.iter().filter(|(_, o)| f(o)).count()
        }
    }

    /// Each storm that gathers is let go once, and each invasion ends once, whatever happens.
    fn tidy(w: &World) {
        let warned = w.count(|o| *o == Order::Warn);
        let on = w.inv.on() as usize;
        assert_eq!(w.count(|o| matches!(o, Order::Over(_))), warned - on);
        let sent = w.count(|o| *o == Order::AllSent);
        assert!(sent == warned || on == 1 && sent + 1 == warned, "{sent} storms let go of {warned}");
    }

    #[test]
    fn they_come_and_go() {
        let mut sizes = [0usize; 9];
        let (mut harbingers, mut first_at) = (0, Vec::new());
        for seed in 1..=300 {
            let mut w = World::new(seed * 7919, RULES);
            w.run(4.0 * 3600.0);
            tidy(&w);
            let starts: Vec<f32> = w.log.iter().filter(|(_, o)| *o == Order::Warn).map(|(t, _)| *t).collect();
            let ends: Vec<f32> = w.log.iter().filter(|(_, o)| matches!(o, Order::Over(_))).map(|(t, _)| *t).collect();
            assert!((3..=11).contains(&starts.len()), "{} invasions in four hours", starts.len());
            first_at.push(starts[0]);
            for (i, &s) in starts.iter().enumerate() {
                let gap = s - if i == 0 { 0.0 } else { ends[i - 1] };
                assert!((899.0..2402.0).contains(&gap), "{gap} s between invasions");
                if let Some(&e) = ends.get(i) {
                    assert!((400.0..620.0).contains(&(e - s)), "an invasion of {} s", e - s);
                    let n = w.log.iter().filter(|(t, o)| *t >= s && *t <= e && matches!(o, Order::Send { .. })).count();
                    sizes[n] += 1;
                }
            }
            harbingers += w.count(|o| matches!(o, Order::Send { class, .. } if *class == HARBINGER));
        }
        let all: usize = sizes.iter().sum();
        println!("{all} invasions, by size {sizes:?}, Harbinger in {harbingers}; the first after {:.0}-{:.0} s", first_at.iter().cloned().fold(f32::MAX, f32::min), first_at.iter().cloned().fold(0.0, f32::max));
        assert!(sizes[0] == 0 && sizes[1] == 0 && sizes[2..=5].iter().all(|&n| n * 50 > all));
        assert!((0.12..0.28).contains(&(harbingers as f32 / all as f32)));
    }

    #[test]
    fn never_in_a_mission() {
        for seed in 1..=300 {
            let mut w = World::new(seed * 104729, Rules { gap_s: [60.0, 200.0], ..RULES });
            // Missions of ten minutes, at any point of an invasion
            for _ in 0..12 {
                w.run(100.0 + (seed % 40) as f32 * 17.0);
                w.mission = true;
                let before = w.log.len();
                w.step();
                assert!(w.out.iter().all(|o| o.0.leaving), "one stays into the mission");
                w.run(600.0);
                assert!(!w.inv.on() && w.out.is_empty());
                assert_eq!(w.log[before..].iter().filter(|(_, o)| matches!(o, Order::Send { .. } | Order::Warn)).count(), 0);
                w.mission = false;
                let ended = w.t;
                w.run(1.0);
                assert!(!w.inv.on());
                w.run(CALM_S - 2.0);
                assert!(!w.inv.on(), "one started {:.0} s after a mission", w.t - ended);
            }
            tidy(&w);
        }
    }

    #[test]
    fn gone_when_the_picture_is_black() {
        let mut w = World::new(5, RULES);
        w.inv.ask(true);
        w.run(150.0);
        assert!(w.inv.on() && !w.out.is_empty());
        w.dark = true;
        w.step();
        assert!(!w.inv.on() && w.out.is_empty());
        w.dark = false;
        w.run(200.0);
        assert!(!w.inv.on());
        tidy(&w);
    }

    #[test]
    fn none_when_the_game_cannot_say_or_they_are_off() {
        let mut w = World::new(9, RULES);
        w.known = false;
        w.run(3.0 * 3600.0);
        w.inv.ask(true);
        w.run(300.0);
        assert!(w.log.is_empty());
        let mut w = World::new(9, Rules { on: false, ..RULES });
        w.run(3.0 * 3600.0);
        assert!(w.log.is_empty());
        // The menu's button still works
        w.inv.ask(true);
        w.run(700.0);
        assert_eq!(w.count(|o| *o == Order::Warn), 1);
        tidy(&w);
    }

    #[test]
    fn asked_to_stop() {
        for at in [1.0, 20.0, 45.0, 60.0, 200.0] {
            let mut w = World::new(77, RULES);
            w.inv.ask(true);
            w.run(at);
            assert!(w.inv.on());
            w.inv.ask(false);
            w.run(90.0);
            assert!(!w.inv.on() && w.out.is_empty(), "still on {at} s in");
            tidy(&w);
        }
    }

    #[test]
    fn no_more_than_there_is_room_for() {
        for seed in 1..=200 {
            let mut w = World::new(seed * 31, RULES);
            w.full_at = (seed % 4) as usize;
            w.inv.ask(true);
            w.run(300.0);
            assert!(w.out.len() <= w.full_at);
            w.run(500.0);
            assert!(!w.inv.on());
            tidy(&w);
        }
        let mut w = World::new(3, Rules { most: 1, ..RULES });
        w.run(4.0 * 3600.0);
        assert_eq!(w.count(|o| *o == Order::Warn), w.count(|o| matches!(o, Order::Send { .. })) + (matches!(w.inv.stage, Stage::Warning { .. })) as usize);
    }

    #[test]
    fn they_keep_up_with_the_player() {
        for seed in 1..=100 {
            let mut w = World::new(seed * 13, RULES);
            w.inv.ask(true);
            while !matches!(w.inv.stage, Stage::Here { .. }) {
                w.step();
            }
            w.drive = 40.0;
            let mut nobody = 0.0f32;
            while matches!(w.inv.stage, Stage::Here { left } if left > LAST_CALL_S) {
                w.step();
                if !w.out.iter().any(|o| o.0.dist_m < 3000.0) {
                    nobody += DT;
                }
            }
            assert!(nobody < 120.0, "nobody near for {nobody} s");
            w.run(200.0);
            assert!(!w.inv.on() && w.out.is_empty());
            tidy(&w);
        }
    }

    #[test]
    fn sent_away_by_the_player() {
        let mut w = World::new(21, RULES);
        w.inv.ask(true);
        w.run(140.0);
        w.out.clear();
        w.run(30.0);
        // (Those still to land come all the same)
        w.out.clear();
        w.run(30.0);
        w.out.clear();
        w.run(60.0);
        assert!(!w.inv.on(), "{:?}", w.inv.stage);
        tidy(&w);
    }
}

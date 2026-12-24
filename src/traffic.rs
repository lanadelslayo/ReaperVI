//! Keeps Reapers out of each other's way as they walk.
//!
//! Each one foresees where every other is going, tries walking on along a fan of headings, on full strides
//! and on short ones, and standing still, and takes what costs it least: leaving its course, towers in the
//! way, coming near another, waiting. They choose one after another, each knowing what those before it chose,
//! so two that meet don't both give way, and a small dislike of turning left has them pass on the same side.
//! Whatever they chose, `room_ahead` shortens the strides of one that has come too near.

use crate::gait::TIGHT_TURN;
use std::f32::consts::{PI, TAU};

/// How far a Reaper's legs reach out from its middle at 320 m, for one like itself and for one much smaller:
/// a big one's hull is over that one's head, so only its feet count. (`gait.rs`, `print_reach`: a Destroyer
/// 158, Sovereign's feet 74.)
const REACH_320: f32 = 160.0;
const FEET_320: f32 = 80.0;
/// Two of the big ones: their hulls and arms.
const HULL_320: f32 = 110.0;
/// Headings tried either side of where it wants to go, and how far apart.
const FAN: i32 = 7;
const FAN_STEP: f32 = 0.35;
/// Near enough to a heading to go on at full stride (rad).
const TURNED: f32 = 0.15;
/// Moments looked at along each way, over so long (s) at most.
const STEPS: usize = 24;
const LOOK_S: [f32; 2] = [20.0, 90.0];
/// Seconds between two choices, and the shortest wait.
const CHOOSE_S: f32 = 0.2;
const WAIT_S: f32 = 3.0;

// What each thing costs, against a radian off its course
const LEFT: f32 = 0.12;
const SWITCH: f32 = 0.35;
const SHORT_STRIDES: f32 = 0.35;
const WAIT: f32 = 1.3;
/// For each second it has waited: another one that stays where it is has to be walked round.
const WAIT_ON: f32 = 0.4;
const TOWER: f32 = 3.0;
const NEAR: f32 = 10.0;
const TOUCHING: f32 = 25.0;

/// A Reaper as the others see it.
#[derive(Clone, Copy, Debug)]
pub struct Walker {
    pub at: [f32; 2],
    pub yaw: f32,
    /// The heading it is turning to.
    pub want: f32,
    /// Its pace at full stride (m/s); 0 while it stands or lands.
    pub speed: f32,
    /// The most it turns per metre at full stride (rad), and its shortest strides (see `gait::Habit`).
    pub turn_per_m: f32,
    pub tight: f32,
    /// Whether it walks on those now.
    pub short: bool,
    /// Its scale (1 = 320 m).
    pub s: f32,
}

/// What to do about the others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// Nobody is in the way.
    Free,
    /// This heading, on short strides or full ones.
    Turn { yaw: f32, short: bool },
    /// Stand until they have gone by.
    Wait,
}

impl Way {
    /// For the log.
    pub fn what(self) -> &'static str {
        match self {
            Way::Free => "goes its own way",
            Way::Turn { .. } => "walks round",
            Way::Wait => "waits",
        }
    }
}

/// One Reaper's choices.
#[derive(Clone, Debug, Default)]
pub struct Traffic {
    chosen: Option<Way>,
    next_t: f32,
    waited: f32,
}

fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

/// How near two of these scales may come, middle to middle, before their legs can touch (m).
pub fn touching(a: f32, b: f32) -> f32 {
    let (big, small) = (a.max(b), a.min(b));
    if big > 4.0 * small {
        FEET_320 * big + REACH_320 * small
    } else if small > 2.0 {
        HULL_320 * (big + small)
    } else {
        REACH_320 * (big + small)
    }
}

/// The distance they like to keep.
fn easy(a: f32, b: f32) -> f32 {
    touching(a, b) * 1.2
}

/// Where a walker is at each of `STEPS` moments `dt` apart, turning to `want` first.
fn path(w: &Walker, want: f32, short: bool, dt: f32) -> [[f32; 2]; STEPS] {
    let (mut at, mut yaw) = (w.at, w.yaw);
    std::array::from_fn(|_| {
        let most = w.speed * w.turn_per_m * dt * if short { TIGHT_TURN } else { 1.0 };
        let left = wrap(want - yaw);
        let turned = left.clamp(-most, most);
        // On short strides until it has turned
        let stride = if short { 1.0 + (w.tight - 1.0) * (left.abs() / most.max(1e-4)).min(1.0) } else { 1.0 };
        let (mid, on) = (yaw + 0.5 * turned, w.speed * stride * dt);
        at = [at[0] - mid.sin() * on, at[1] + mid.cos() * on];
        yaw += turned;
        at
    })
}

/// How much of a full stride there is room for on its present heading (1: all of it).
pub fn room_ahead(me: &Walker, others: &[Walker]) -> f32 {
    let mut room = 1.0f32;
    for o in others {
        let to = [o.at[0] - me.at[0], o.at[1] - me.at[1]];
        let d = to[0].hypot(to[1]);
        let ahead = (to[1] * me.yaw.cos() - to[0] * me.yaw.sin()) / d.max(1.0);
        if ahead < 0.1 {
            continue;
        }
        // Room for two seconds' walk and for turning away on short strides
        let turn = 2.0 * me.speed + me.tight / me.turn_per_m.max(1e-6);
        room = room.min((d - touching(me.s, o.s)) / turn / ahead.max(0.4));
    }
    room.clamp(0.0, 1.0)
}

impl Traffic {
    /// Standing to let another by.
    pub fn waiting(&self) -> bool {
        self.chosen == Some(Way::Wait)
    }

    pub fn way(&self) -> Way {
        self.chosen.unwrap_or(Way::Free)
    }

    /// It means to turn on short strides.
    pub fn short(&self) -> bool {
        matches!(self.chosen, Some(Way::Turn { short: true, .. }))
    }

    /// ... and has yet to.
    pub fn turning_short(&self, heading: f32) -> bool {
        matches!(self.chosen, Some(Way::Turn { yaw, short: true }) if wrap(yaw - heading).abs() > TURNED)
    }

    /// Which way to walk. `goal`: the heading it would take on its own; `open(yaw)`: how far it can see that
    /// way before a tower, as a share of how far it looks.
    pub fn choose(&mut self, dt: f32, me: &Walker, others: &[Walker], goal: f32, open: &dyn Fn(f32) -> f32) -> Way {
        self.next_t -= dt;
        self.waited = if self.waiting() { self.waited + dt } else { (self.waited - dt).max(0.0) };
        if let (Some(way), true) = (self.chosen, self.next_t > 0.0) {
            return way;
        }
        self.next_t = CHOOSE_S;
        let look = others.iter().map(|o| (easy(me.s, o.s) + 2.0 / me.turn_per_m.max(1e-6)) / me.speed.max(0.1)).fold(0.0, f32::max).clamp(LOOK_S[0], LOOK_S[1]);
        let step = look / STEPS as f32;
        // Only those that could come near in that time
        let theirs: Vec<([[f32; 2]; STEPS], f32, f32)> = others
            .iter()
            .filter(|o| (o.at[0] - me.at[0]).hypot(o.at[1] - me.at[1]) < easy(me.s, o.s) + (me.speed + o.speed) * look)
            .map(|o| (path(o, o.want, o.short, step), easy(me.s, o.s), touching(me.s, o.s)))
            .collect();
        if theirs.is_empty() {
            self.chosen = Some(Way::Free);
            return Way::Free;
        }
        // How bad it is to be on this path among theirs: the worst of it, sooner being worse, and all of it
        let crowded = |mine: &[[f32; 2]; STEPS]| {
            let mut cost = 0.0;
            for (path, easy, touching) in &theirs {
                let (mut worst, mut sum, mut hit) = (0.0f32, 0.0, 0.0f32);
                for i in 0..STEPS {
                    let d = (mine[i][0] - path[i][0]).hypot(mine[i][1] - path[i][1]);
                    let soon = 1.0 - 0.7 * i as f32 / STEPS as f32;
                    worst = worst.max((1.0 - d / easy) * soon);
                    sum += (1.0 - d / easy).max(0.0) * soon / STEPS as f32;
                    hit = hit.max((1.0 - d / touching) * soon);
                }
                cost += NEAR * (worst + sum) + TOUCHING * hit + if hit > 0.0 { 1.0 } else { 0.0 };
            }
            cost
        };
        let last = match self.chosen {
            Some(Way::Turn { yaw, .. }) => Some(yaw),
            _ => None,
        };
        let stood = Walker { speed: 0.0, ..*me };
        let mut best = (WAIT + WAIT_ON * self.waited + crowded(&path(&stood, me.yaw, false, step)) + if self.waiting() { -SWITCH } else { SWITCH }, Way::Wait);
        let fan = (-FAN..=FAN).map(|i| wrap(goal + i as f32 * FAN_STEP)).chain([wrap(goal + PI)]).chain(last);
        for yaw in fan {
            let off = wrap(yaw - goal);
            let clear = open(yaw).clamp(0.0, 1.0);
            let base = off.abs()
                + LEFT * off.max(0.0).min(1.0)
                + SWITCH * last.map_or(0.0, |l| wrap(yaw - l).abs().min(1.0))
                + if clear < 1.0 { TOWER * (2.0 - clear) } else { 0.0 };
            for short in [false, true] {
                let base = base + if short { SHORT_STRIDES } else { 0.0 };
                if base >= best.0 {
                    continue;
                }
                let cost = base + crowded(&path(me, yaw, short, step));
                if cost < best.0 {
                    best = (cost, if off == 0.0 && !short && clear >= 1.0 { Way::Free } else { Way::Turn { yaw, short } });
                }
            }
        }
        if best.1 == Way::Wait && !self.waiting() {
            self.next_t = WAIT_S;
        }
        self.chosen = Some(best.1);
        best.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 0.05;

    struct Rand(u32);

    impl Rand {
        fn next(&mut self) -> f32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 17;
            self.0 ^= self.0 << 5;
            (self.0 % 100_000) as f32 / 100_000.0
        }

        fn within(&mut self, r: f32) -> [f32; 2] {
            [(self.next() * 2.0 - 1.0) * r, (self.next() * 2.0 - 1.0) * r]
        }
    }

    /// How it keeps clear of the others.
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Rule {
        /// As until 2026-12-24: away from the nearest one inside its clearance unless it points away already.
        Old,
        New,
    }

    struct One {
        w: Walker,
        traffic: Traffic,
        stride: f32,
        hunt: Option<([f32; 2], f32)>,
        hunt_in: f32,
        stands: f32,
        walked: f32,
        waited: f32,
    }

    fn one(s: f32, at: [f32; 2], yaw: f32) -> One {
        // Paces and turns as `model.rs` and `gait.rs` have them
        let (speed, turn_per_m, tight) = if s < 1.0 { (8.6, 0.0055 / s, 0.2) } else { (15.0, 0.012 / s, 0.4) };
        One { w: Walker { at, yaw, want: yaw, speed, turn_per_m, tight, short: false, s }, traffic: Traffic::default(), stride: 0.0, hunt: None, hunt_in: 5.0, stands: 0.0, walked: 0.0, waited: 0.0 }
    }

    /// The heading `reaper.rs` would give it with nobody about: after its hunt target, or round the player.
    fn goal(o: &One) -> f32 {
        let s = o.w.s;
        let to = |p: [f32; 2]| { let d = [p[0] - o.w.at[0], p[1] - o.w.at[1]]; ((-d[0]).atan2(d[1]), d[0].hypot(d[1]).max(1.0)) };
        if let Some((p, _)) = o.hunt {
            let (bearing, d) = to(p);
            let aside = if s < 1.0 { 90.0 } else { 170.0 } * s;
            return wrap(bearing + if d < aside { 1.25 } else { 0.0 });
        }
        let (bearing, d) = to([0.0; 2]);
        let bias = ((320.0 * s - d) / (140.0 * s)).clamp(-0.65, 0.75);
        wrap(bearing + 0.95 + bias * 0.55)
    }

    fn old_rule(me: &Walker, others: &[Walker]) -> Option<f32> {
        let clear = |s: f32| { let (big, small) = (me.s.max(s), me.s.min(s)); 170.0 * small + if big > 4.0 * small { 90.0 } else { 170.0 } * big };
        let (share, op) = others.iter().map(|o| ((o.at[0] - me.at[0]).hypot(o.at[1] - me.at[1]) / clear(o.s), o.at)).min_by(|a, b| a.0.total_cmp(&b.0))?;
        let bearing = (me.at[0] - op[0]).atan2(op[1] - me.at[1]);
        let off = wrap(me.yaw - bearing);
        (share <= 1.0 && off.abs() <= 1.4).then(|| wrap(bearing + if off >= 0.0 { 1.6 } else { -1.6 }))
    }

    /// Open share of the way `yaw` among round towers.
    fn open(at: [f32; 2], s: f32, towers: &[([f32; 2], f32)], yaw: f32) -> f32 {
        let look = 300.0 * s;
        towers.iter().fold(1.0f32, |far, &(p, r)| {
            let d = [p[0] - at[0], p[1] - at[1]];
            let (on, side) = (d[1] * yaw.cos() - d[0] * yaw.sin(), (d[0] * yaw.cos() + d[1] * yaw.sin()).abs());
            if on > 0.0 && side < r + 60.0 * s { far.min(((on - r) / look).max(0.0)) } else { far }
        })
    }

    #[derive(Default, Debug)]
    struct Tally {
        /// Nearest any two came against where their legs can touch, and the share of the time below that.
        least: f32,
        under: f32,
        /// Times two walked right through each other (under half of it).
        through: u32,
        /// The mean pace against full, and the share of the time spent waiting; the longest anyone stood still.
        pace: f32,
        waiting: f32,
        longest: f32,
        /// Waits, and those over in 2 s.
        waits: u32,
        brief: u32,
    }

    fn run(rule: Rule, seed: u32, sizes: &[f32], towers: usize, secs: f32, print: bool) -> Tally {
        let mut r = Rand(seed.wrapping_mul(2_654_435_761) | 1);
        for _ in 0..8 {
            r.next();
        }
        let mut all: Vec<One> = Vec::new();
        for &s in sizes {
            for _ in 0..500 {
                let at = r.within(if s < 1.0 { 330.0 } else { 1900.0 });
                if at[0].hypot(at[1]) > 200.0 * s && all.iter().all(|o| (o.w.at[0] - at[0]).hypot(o.w.at[1] - at[1]) > 1.25 * touching(o.w.s, s)) {
                    all.push(one(s, at, r.next() * TAU));
                    break;
                }
            }
        }
        let towers: Vec<_> = (0..towers).map(|_| (r.within(500.0), 20.0 + 25.0 * r.next())).filter(|(p, q)| all.iter().all(|o| (o.w.at[0] - p[0]).hypot(o.w.at[1] - p[1]) > q + 90.0)).collect();
        let mut t = Tally { least: f32::MAX, ..Default::default() };
        let (mut n, mut idle, mut near, mut since) = (0.0, vec![0.0f32; all.len()], vec![false; all.len() * all.len()], vec![0.0f32; all.len()]);
        let mut clock = 0.0;
        while clock < secs {
            for i in 0..all.len() {
                let others: Vec<Walker> = all.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, o)| Walker { speed: if o.stands > 0.0 || o.traffic.waiting() { 0.0 } else { o.w.speed }, ..o.w }).collect();
                let (roll, spot) = (r.next(), r.within(250.0));
                let o = &mut all[i];
                // Hunts and charged shots come and go
                o.hunt_in -= DT;
                o.hunt = o.hunt.map(|(p, left)| (p, left - DT)).filter(|h| h.1 > 0.0);
                if o.hunt_in <= 0.0 {
                    o.hunt_in = 25.0 + 30.0 * roll;
                    o.hunt = Some((if roll < 0.6 { [0.0; 2] } else { spot }, 20.0 + 14.0 * roll));
                    if o.w.s < 1.0 && roll < 0.25 {
                        o.stands = 12.0;
                    }
                }
                o.stands -= DT;
                let want = goal(o);
                let (at, s) = (o.w.at, o.w.s);
                let see = |yaw: f32| open(at, s, &towers, yaw);
                // (`buildings.rs`: the clear heading nearest the one it wants)
                let round = |want: f32| (0..15).map(|k| want + 0.35 * ((k + 1) / 2) as f32 * if k % 2 == 0 { 1.0 } else { -1.0 }).find(|y| see(*y) >= 1.0).unwrap_or(want);
                let (mut halt, mut room) = (o.stands > 0.0, 1.0);
                let turn_to = match rule {
                    Rule::Old => round(old_rule(&o.w, &others).unwrap_or(want)),
                    Rule::New => {
                        let space = room_ahead(&o.w, &others);
                        room = space;
                        let way = o.traffic.choose(DT, &o.w, &others, want, &see);
                        o.w.short = o.traffic.short();
                        match way {
                            Way::Free => round(want),
                            Way::Turn { yaw, .. } => {
                                if o.traffic.turning_short(o.w.yaw) {
                                    room = 0.0;
                                }
                                yaw
                            }
                            Way::Wait => {
                                halt = true;
                                want
                            }
                        }
                    }
                };
                o.w.want = turn_to;
                let aim = if halt { 0.0 } else { room.max(o.w.tight) };
                o.stride += (aim - o.stride) * (DT * if halt { 3.6 } else { 1.2 }).min(1.0);
                let on = o.w.speed * o.stride * DT;
                let most = if halt { 0.0 } else { o.w.speed * o.w.turn_per_m * DT * (o.stride / aim.max(0.1)).min(1.0) * 0.8 };
                o.w.yaw = wrap(o.w.yaw + wrap(turn_to - o.w.yaw).clamp(-most, most));
                o.w.at = [o.w.at[0] - o.w.yaw.sin() * on, o.w.at[1] + o.w.yaw.cos() * on];
                o.walked += on;
                if o.traffic.waiting() {
                    o.waited += DT;
                    since[i] += DT;
                } else if since[i] > 0.0 {
                    (t.waits, t.brief) = (t.waits + 1, t.brief + (since[i] < 2.0) as u32);
                    since[i] = 0.0;
                }
                idle[i] = if on < 0.1 * o.w.speed * DT { idle[i] + DT } else { 0.0 };
                t.longest = t.longest.max(idle[i]);
            }
            for i in 0..all.len() {
                for j in 0..i {
                    let (a, b) = (&all[i].w, &all[j].w);
                    let share = (a.at[0] - b.at[0]).hypot(a.at[1] - b.at[1]) / touching(a.s, b.s);
                    t.least = t.least.min(share);
                    t.under += (share < 1.0) as u32 as f32;
                    n += 1.0;
                    let k = i * all.len() + j;
                    t.through += (share < 0.5 && !near[k]) as u32;
                    near[k] = if share < 0.5 { true } else { near[k] && share < 0.8 };
                }
            }
            if print && ((clock / DT) as u32) % 40 == 0 {
                println!("{clock:.0} {}", all.iter().map(|o| format!("({:.0},{:.0} yaw {:.1} want {:.1} stride {:.1} {:?})", o.w.at[0], o.w.at[1], o.w.yaw, o.w.want, o.stride, o.traffic.chosen)).collect::<Vec<_>>().join(" "));
            }
            clock += DT;
        }
        t.under /= n;
        let full: f32 = all.iter().map(|o| o.w.speed * secs).sum();
        t.pace = all.iter().map(|o| o.walked).sum::<f32>() / full;
        t.waiting = all.iter().map(|o| o.waited).sum::<f32>() / (secs * all.len() as f32);
        t
    }

    const D: f32 = 0.5;
    const BIG: f32 = 6.25;

    fn sum_up(rule: Rule, sizes: &[f32], towers: usize, runs: u32) -> (f32, f32, u32, f32, f32, f32, u32) {
        let mut all: Vec<(Tally, u32)> = (1..=runs).map(|seed| (run(rule, seed, sizes, towers, 300.0, false), seed)).collect();
        all.sort_by(|a, b| a.0.least.total_cmp(&b.0.least));
        let n = all.len() as f32;
        let mean = |f: &dyn Fn(&Tally) -> f32| all.iter().map(|x| f(&x.0)).sum::<f32>() / n;
        let r = (mean(&|t| t.under), mean(&|t| t.pace), all.iter().map(|x| x.0.through).sum::<u32>(), mean(&|t| t.waiting), all.iter().map(|x| x.0.longest).fold(0.0, f32::max));
        println!("{rule:?} {sizes:?} {towers} towers: least {:.2} (seed {}), a tenth under {:.2}; {:.2}% of the time under, {} walked through; pace {:.2}, waiting {:.1}%, longest stand {:.0} s; {:.1} waits a run, {:.1} brief",
            all[0].0.least, all[0].1, all[all.len() / 10].0.least, r.0 * 100.0, r.2, r.1, r.3 * 100.0, r.4, mean(&|t| t.waits as f32), mean(&|t| t.brief as f32));
        (all[0].0.least, r.0, r.2, r.1, r.3, r.4, all[0].1)
    }

    /// Two to four of them for five minutes round the player, many times over.
    #[test]
    fn they_dont_walk_through_each_other() {
        std::thread::scope(|on| {
            for (sizes, towers) in [(&[D, D][..], 0), (&[D, D], 14), (&[D, D, D], 0), (&[D, D, D], 14), (&[D, D, D, D], 8), (&[BIG, D, D], 0), (&[BIG, BIG, D, D], 0)] {
                on.spawn(move || {
                    let (least, under, through, _, _, stand, seed) = sum_up(Rule::New, sizes, towers, 60);
                    assert!(through == 0 && least > 0.92 && under < 0.001, "{sizes:?}, {towers} towers: legs could touch, seed {seed}");
                    assert!(stand < 40.0, "{sizes:?}, {towers} towers: one stood for {stand:.0} s");
                });
            }
        });
        // The rule until then did let them
        assert!(sum_up(Rule::Old, &[D, D], 0, 20).2 > 5);
    }

    #[test]
    #[ignore]
    fn print_one() {
        let n = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let t = run(Rule::New, n("SEED", 1) as u32, &vec![D; n("MANY", 2)], n("TOWERS", 0), 300.0, true);
        println!("{t:?}");
    }
}

//! How a Reaper meets buildings. It walks by script, not physics, so the world can't stop it:
//! - a leg that goes into a building sets off an impact (blast, crash sound, shake) at the wall;
//! - its feet land on roofs up to its class's `step_on_320` instead of sinking through them, and a
//!   swinging foot is lifted before it reaches the wall;
//! - it sees towers coming and walks round them: every heading within 140 deg of where it wants to
//!   go is scanned at tower height out to its centre line and both leg lines, and it takes the clear
//!   heading nearest its goal (or the most open one when boxed in), so it doesn't wade into them.
//!
//! Every probe here tests the map only; `natives::probe_mask` looks through the Reapers' own parts.

use crate::gait::Stand;
use crate::log;
use crate::natives::{self, MASK_WORLD, TALLEST_M};
use crate::vise_abi::HostPtr;

/// A leg's hit this far above street level is a building, not the ground.
const WALL_MIN_M: f32 = 7.0;
/// Leg capsules tested per tick (each is one probe while clear of buildings).
const CAPS_PER_TICK: usize = 2;
/// Steering scan: headings either side of the goal (rad), rays per heading, probes per tick.
const SCAN_STEP: f32 = 0.35;
const SCAN_HALF: usize = 7; // 7 x 0.35 = 2.45 rad (140 deg) either side
const SCAN_N: usize = 2 * SCAN_HALF + 1;
const RAYS: usize = 5;
pub const PROBES_PER_TICK: usize = 8;
/// How far ahead it looks, and half its width at the legs (x scale).
const LOOK_320: f32 = 300.0;
const HALF_WIDTH_320: f32 = 110.0;
/// Seconds a chosen detour is kept before it may switch sides.
const HOLD_S: f32 = 1.5;
/// Seconds between impacts of the same leg piece, and of the whole Reaper.
const CAP_GAP_S: f32 = 2.2;
const ANY_GAP_S: f32 = 0.35;

pub struct Impact {
    pub pos: [f32; 3],
    /// The leg has just broken in (as opposed to grinding on through).
    pub first: bool,
}

#[derive(Clone, Copy, Default)]
struct CapState {
    inside: bool,
    gap_t: f32,
}

pub struct Buildings {
    caps: Vec<CapState>,
    next_cap: usize,
    any_gap_t: f32,
    /// Clearance (m) along each scanned heading and ray, filled a few probes per tick.
    clear: [[f32; RAYS]; SCAN_N],
    next_probe: usize,
    /// The goal heading and origin the current scan was started for.
    scan_goal: f32,
    scan_pos: [f32; 3],
    scan_ready: bool,
    detour: Option<f32>,
    /// How open each heading was in the last whole scan (share of how far it looks), and the one it was for.
    seen: Option<([f32; SCAN_N], f32)>,
    hold_t: f32,
    /// No heading in the scan was clear.
    boxed: bool,
    log_t: f32,
    report_t: f32,
}

impl Buildings {
    pub fn new(cap_count: usize) -> Self {
        Self {
            caps: vec![CapState::default(); cap_count],
            next_cap: 0,
            any_gap_t: 0.0,
            clear: [[f32::MAX; RAYS]; SCAN_N],
            next_probe: 0,
            scan_goal: 0.0,
            scan_pos: [0.0; 3],
            scan_ready: false,
            detour: None,
            seen: None,
            hold_t: 0.0,
            boxed: false,
            log_t: 0.0,
            report_t: 0.0,
        }
    }

    /// The game keeps map collision only near the player (about 150-250 m on 1.0.2.1), so a far leg
    /// finds no building to hit. `rig.rs` flags the lower legs to have it loaded around them; this
    /// logs now and then how many feet do. (REQUEST_COLLISION_AT_COORD had no effect at 280 m+.)
    pub fn report_collision(&mut self, host: HostPtr, dt: f32, tag: &str, feet: &[[f32; 3]]) {
        self.report_t += dt;
        if self.report_t >= 20.0 {
            self.report_t = 0.0;
            let n = feet.iter().filter(|&&f| natives::has_collision_loaded_around(host, f)).count();
            log::info(&format!("reaper: {tag} has map collision around {n}/{} feet", feet.len()));
        }
    }

    /// Tests the next few leg pieces against the map; returns a new impact, if any. `caps` are the
    /// leg capsules in the world.
    /// `step_on`: roofs up to this height (m) are walked on, so a leg meeting one at its top is
    /// standing on it, not breaking in.
    pub fn leg_impact(&mut self, host: HostPtr, dt: f32, caps: &[([f32; 3], [f32; 3], f32)], ground_z: f32, step_on: f32) -> Option<Impact> {
        self.any_gap_t -= dt;
        for c in &mut self.caps {
            c.gap_t -= dt;
        }
        if self.caps.is_empty() {
            return None;
        }
        for _ in 0..CAPS_PER_TICK {
            let i = self.next_cap;
            self.next_cap = (i + 1) % self.caps.len();
            let (a, b, _) = caps[i];
            let (hi, lo) = if a[2] >= b[2] { (a, b) } else { (b, a) };
            let hit = natives::probe_mask(host, hi, lo, MASK_WORLD, [0, 0]).filter(|h| {
                let s = natives::surface(host, h[0], h[1], ground_z);
                let up = h[2] - s.street;
                // On (or just over) a roof it may walk on: no impact
                up > WALL_MIN_M && !(up <= step_on + 3.0 && h[2] > s.top - 4.0)
            });
            let c = &mut self.caps[i];
            let first = !c.inside;
            c.inside = hit.is_some();
            if let Some(pos) = hit {
                if self.any_gap_t <= 0.0 && (first || c.gap_t <= 0.0) {
                    c.gap_t = CAP_GAP_S;
                    self.any_gap_t = ANY_GAP_S;
                    return Some(Impact { pos, first });
                }
            }
        }
        None
    }

    /// A heading that keeps the Reaper out of towers, or `None` when the way to `goal_yaw` is clear.
    /// `target_dist`: how far off the hunt target is (towers beyond it don't matter).
    ///
    /// `tower_z`: buildings reaching this far (m) above the street are walked round.
    ///
    /// Each heading is tested with five level rays at tower height from the body's centre: one down
    /// the heading, two that reach the leg lines `look` metres ahead and two that reach them 40% of
    /// the way out. The rays are spread over ticks (`probes` a tick, this Reaper's share of
    /// `PROBES_PER_TICK`); a scan takes about `SCAN_N * RAYS / probes` ticks and is restarted from where the Reaper stands.
    pub fn steer(&mut self, host: HostPtr, dt: f32, pos: [f32; 3], goal_yaw: f32, scale: f32, ground_z: f32, tower_z: f32, target_dist: f32, probes: usize) -> Option<f32> {
        self.hold_t -= dt;
        self.log_t -= dt;
        // The full distance even when the target is near: towers between it and the target are
        // walked into otherwise (seen in game 2026-12-22 hunting a car 19 m away).
        let _ = target_dist;
        let look = LOOK_320 * scale;
        let half_w = HALF_WIDTH_320 * scale;
        if self.next_probe == 0 {
            self.scan_goal = goal_yaw;
            self.scan_pos = pos;
            // Street level, not its feet's: standing on roofs must not lift the scan over towers
            self.scan_pos[2] = natives::surface(host, pos[0], pos[1], ground_z).street.min(ground_z);
        }
        let z = self.scan_pos[2] + tower_z;
        for _ in 0..probes {
            let i = self.next_probe;
            let (hi, ray) = (i / RAYS, i % RAYS);
            // From the body's centre: down the heading, and out to either leg line at the far end. (Rays
            // started at the leg lines were blinded when a leg already stood against a building:
            // every heading then looked blocked ~10 m out, seen in game 2026-12-22.)
            let h = self.scan_goal + (hi as f32 - SCAN_HALF as f32) * SCAN_STEP;
            let (fx, fy) = (-h.sin(), h.cos());
            // Centre, the leg lines at the far end, and the leg lines 40% of the way out (the legs'
            // own flanks, which the far rays barely cover)
            let (side, reach) = [(0.0, look), (half_w, look), (-half_w, look), (half_w, 0.4 * look), (-half_w, 0.4 * look)][ray];
            let from = [self.scan_pos[0], self.scan_pos[1], z];
            let to = [from[0] + fx * reach + fy * side, from[1] + fy * reach - fx * side, z];
            // Clearance along the heading (a side ray's hit, projected onto it)
            // Rays go through buildings whose collision isn't loaded: those are in the map's table of heights
            let hit = natives::probe_mask(host, from, to, MASK_WORLD, [0, 0]).map(|p| [p[0] - from[0], p[1] - from[1]]);
            let far = (z < TALLEST_M).then(|| natives::tall_ahead(host, from, to, natives::HEIGHT_CELL_M.max(4.0 * scale))).flatten();
            let far = far.map(|t| {
                let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
                [dx * t / dx.hypot(dy), dy * t / dx.hypot(dy)]
            });
            self.clear[hi][ray] = hit.iter().chain(&far).map(|p| p[0] * fx + p[1] * fy).fold(f32::MAX, f32::min);
            self.next_probe = (i + 1) % (SCAN_N * RAYS);
            if self.next_probe == 0 {
                self.scan_ready = true;
                self.decide(look);
                break;
            }
        }
        if !self.scan_ready {
            return None;
        }
        self.detour
    }

    /// How far it can see that way before a tower, as a share of how far it looks (1: nothing there).
    pub fn open(&self, yaw: f32) -> f32 {
        let Some((seen, goal)) = &self.seen else { return 1.0 };
        let off = (yaw - goal + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let hi = (off / SCAN_STEP).round() as i32 + SCAN_HALF as i32;
        // (It hasn't looked right behind it)
        usize::try_from(hi).ok().and_then(|hi| seen.get(hi)).copied().unwrap_or(0.7)
    }

    /// No heading in the last scan was clear of towers.
    pub fn boxed_in(&self) -> bool {
        self.boxed && self.scan_ready
    }

    /// Picks the detour from a finished scan.
    fn decide(&mut self, look: f32) {
        let free = |row: &[f32; RAYS]| row.iter().cloned().fold(f32::MAX, f32::min);
        let off = |hi: usize| (hi as f32 - SCAN_HALF as f32) * SCAN_STEP;
        self.seen = Some((std::array::from_fn(|hi| (free(&self.clear[hi]) / look).clamp(0.0, 1.0)), self.scan_goal));
        // The goal heading is clear: no detour
        if free(&self.clear[SCAN_HALF]) >= look {
            self.boxed = false;
            if self.hold_t <= 0.0 {
                self.detour = None;
            }
            return;
        }
        // The clear heading nearest the goal; while holding a detour, stay on its side
        let mut best: Option<usize> = None;
        for hi in 0..SCAN_N {
            if free(&self.clear[hi]) < look {
                continue;
            }
            let o = off(hi);
            if let Some(d) = self.detour {
                if self.hold_t > 0.0 && (o * (d - self.scan_goal).sin()) < 0.0 {
                    continue;
                }
            }
            if best.map_or(true, |b| o.abs() < off(b).abs()) {
                best = Some(hi);
            }
        }
        // Boxed in: the most open heading
        let hi = best.unwrap_or_else(|| (0..SCAN_N).max_by(|&a, &b| free(&self.clear[a]).total_cmp(&free(&self.clear[b]))).unwrap_or(SCAN_HALF));
        let yaw = self.scan_goal + off(hi);
        self.boxed = best.is_none();
        if self.detour.is_none() || self.log_t <= 0.0 {
            self.log_t = 2.0;
            log::info(&format!("reaper: tower ahead ({:.0} m), detouring {:+.0} deg{}", free(&self.clear[SCAN_HALF]),
                off(hi).to_degrees(), if self.boxed { format!(", hemmed in (most open {:.0} m)", free(&self.clear[hi])) } else { String::new() }));
        }
        self.detour = Some(yaw);
        self.hold_t = HOLD_S;
    }
}

/// What a foot can stand on: things up to `step_on` tall. It reaches `r` from its middle.
#[derive(Clone, Copy)]
pub struct Sole {
    pub step_on: f32,
    pub r: f32,
}

/// Where a foot at (x, y) stands: the roof of a building up to `step_on` tall, else the ground.
pub fn foothold_z(host: HostPtr, x: f32, y: f32, hint_z: f32, sole: Sole) -> f32 {
    stand_at(host, x, y, hint_z, sole).z
}

/// Like `foothold_z`, but says if something too tall to step onto stands there. With a bridge under any of the
/// foot it stands on that: beside its middle it would go through the deck to the bottom of the bay.
pub fn stand_at(host: HostPtr, x: f32, y: f32, hint_z: f32, sole: Sole) -> Stand {
    stand_on(natives::surface(host, x, y, hint_z), natives::deck_under(host, x, y, sole.r), sole)
}

/// The same from what stands there and the deck of the bridge under the foot.
pub fn stand_on(s: natives::Surface, deck: Option<f32>, sole: Sole) -> Stand {
    let tall = s.top - s.street > sole.step_on;
    let z = if tall { s.street } else { s.top };
    match deck {
        Some(d) if d - s.street > sole.step_on => Stand { z, tall: true, deck: false },
        // (The map's own collision knows the deck better, where it is loaded)
        Some(d) if !tall && (z - d).abs() < 4.0 => Stand { z, tall, deck: true },
        Some(d) if !tall => Stand { z: d.max(z), tall, deck: d > z },
        _ => Stand { z, tall, deck: false },
    }
}

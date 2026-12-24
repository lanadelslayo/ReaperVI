//! The Destroyer's gliding landing (`ReaperClass::glide_landing`): the path it comes in on, how it takes
//! the ground, and which way in is clear of buildings. Lengths are m and m/s for a 320 m Reaper (`_320`).
//!
//! Its body centre comes down one steady slope that steepens to the end, so it drops onto its feet: it dives
//! in with its legs folded, flares nose-up as it brakes, unfolds its legs late, and touches down on its hind
//! feet first, like an airliner's main gear, still sinking at some 20 m/s. Its legs take that. (Until
//! 2026-12-24 the body was held up as its legs unfolded, to keep its hind feet out of the ground: it hung
//! level for three seconds and touched down at 1.7 m/s, and looked as if it glided on before landing.)

/// How far out it starts, and how high.
pub const DIST_320: f32 = 1400.0;
const ALT_320: f32 = 520.0;
/// The slope as it touches down, against the mean slope of the path (20 degrees): 29 degrees. It starts at
/// 11 degrees.
const END_SLOPE: f32 = 1.5;
pub const V_CRUISE_320: f32 = 200.0;
const V_TOUCH_320: f32 = 40.0;
/// It brakes over this last share of the run.
const BRAKE_FRAC: f32 = 0.30;
/// Its legs unfold over this last share: the last tenth of the way in.
const UNFOLD_FRAC: f32 = 0.10;
/// It pitches from the dive up to the flare between these shares of the run left...
const FLARE_FROM: f32 = 0.56;
const FLARE_TO: f32 = 0.16;
/// ...and eases from the flare to the touchdown pitch over this last share.
const SETTLE_FRAC: f32 = 0.10;
/// Nose this much further down than the flight path while folded.
const DIVE_RAD: f32 = 0.30;
/// Nose-up at the flare, so the unfolding legs swing forward into the direction of travel.
const FLARE_RAD: f32 = 0.34;
/// Nose-up when its hind feet touch down.
const TOUCH_RAD: f32 = 0.16;
/// Then its nose comes down under its weight, pitch = TOUCH_RAD x (1 - (t / DEROT_S)^2), while its body
/// carries on over its planted hind feet, until its front feet touch down.
pub const DEROT_S: f32 = 0.75;
// The brace, as functions of the time t since its hind feet touched down. Its hind legs give, taking up
// the speed it came down with (deepest at HIND_CROUCH_T); when its front feet come down (t = DEROT_S) its
// legs take the load in a crouch of depth CROUCH x (u/T)^2 e^(2(1 - u/T)) (u = time since then; deepest at
// T, back up by about 2.5 s), the nose dips past level once on a damped spring (its downward swing carried
// on), and a small roll wobble dies away. All along, the body slides on over its pinned feet by
// v0 / SLIDE_DECAY.
const HIND_CROUCH_T: f32 = 0.5;
const CROUCH_320: f32 = 16.0;
const CROUCH_T: f32 = 0.6;
const PITCH_W: f32 = 3.2;
const PITCH_ZETA: f32 = 0.45;
const ROLL_RAD: f32 = 0.025;
const SLIDE_DECAY: f32 = 2.8;
/// How long the brace lasts after its front feet are down.
const AFTER_S: f32 = 2.6;
pub const BRACE_S: f32 = DEROT_S + AFTER_S;

use crate::anim::AnimBank;

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Where its body centre is and how it is turned.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// Ahead of where the centre is as its hind feet touch down (negative on the way in, m).
    pub on: f32,
    /// Above where the centre is when it stands (m).
    pub up: f32,
    pub pitch: f32,
    pub roll: f32,
    /// How far its legs are unfolded (0..1).
    pub unfold: f32,
}

pub struct Glide {
    s: f32,
    /// Body centre, and the feet it lands on, in its own frame as it stands.
    pivot: [f32; 3],
    tips: [[f32; 3]; 5],
    legs: &'static [usize],
    /// How much steeper than usual it comes in.
    steep: f32,
}

impl Glide {
    /// For one that stands as in `bank`'s idle.
    pub fn new(bank: &AnimBank, legs: &'static [usize], s: f32) -> Self {
        let stand = bank.sample_idle(0.0, s);
        Self { s, pivot: stand[0].pos, tips: bank.foot_tips_local(&stand, s), legs, steep: 1.0 }
    }

    pub fn pivot(&self) -> [f32; 3] {
        self.pivot
    }

    pub fn is_hind(&self, k: usize) -> bool {
        self.tips[k][1] < self.pivot[1]
    }

    /// Where foot `k` comes down, from the touchdown spot (right, ahead).
    pub fn foothold(&self, k: usize) -> [f32; 2] {
        let slid = if self.is_hind(k) { 0.0 } else { self.brace(DEROT_S, 1.0).on };
        [self.tips[k][0], self.tips[k][1] + slid]
    }

    /// Nose-up, its hind feet hang lower than they stand: by how much (m), at this pitch about its centre.
    fn hang(&self, pitch: f32) -> f32 {
        let (sp, cp) = pitch.sin_cos();
        self.legs
            .iter()
            .map(|&k| {
                let t = self.tips[k];
                let (y, z) = (t[1] - self.pivot[1], t[2] - self.pivot[2]);
                z - (y * sp + z * cp)
            })
            .fold(0.0, f32::max)
    }

    fn frac(&self, d: f32) -> f32 {
        (d / (DIST_320 * self.s)).clamp(0.0, 1.0)
    }

    /// Its speed over the ground `d` metres short of touchdown.
    pub fn speed(&self, d: f32) -> f32 {
        lerp(V_TOUCH_320, V_CRUISE_320, smoothstep(self.frac(d) / BRAKE_FRAC)) * self.s
    }

    /// How high the path is `d` metres short of touchdown, over where it ends.
    pub fn height(&self, d: f32) -> f32 {
        let f = self.frac(d);
        ALT_320 * self.s * self.steep * (END_SLOPE * f + (1.0 - END_SLOPE) * f * f)
    }

    /// The path's slope there (down, m per m).
    fn slope(&self, d: f32) -> f32 {
        self.steep * ALT_320 / DIST_320 * (END_SLOPE + 2.0 * (1.0 - END_SLOPE) * self.frac(d))
    }

    /// On the way in, `d` metres short of touchdown.
    pub fn way_in(&self, d: f32) -> Place {
        let f = self.frac(d);
        let flare = smoothstep((FLARE_FROM - f) / (FLARE_FROM - FLARE_TO));
        let settle = smoothstep((SETTLE_FRAC - f) / SETTLE_FRAC);
        let dive = -(self.slope(d).atan() + DIVE_RAD);
        let pitch = lerp(lerp(dive, FLARE_RAD, flare), TOUCH_RAD, settle);
        Place { on: -d, up: self.height(d) + self.hang(TOUCH_RAD), pitch, roll: 0.0, unfold: smoothstep(1.0 - f / UNFOLD_FRAC) }
    }

    /// `t` seconds after its hind feet touched down. `side`: which way it wobbles (1 or -1).
    pub fn brace(&self, t: f32, side: f32) -> Place {
        // Rises from 0 to 1 at x = 1 and dies away: x^2 e^(2(1 - x))
        let bump = |x: f32| if x > 0.0 { x * x * (2.0 * (1.0 - x)).exp() } else { 0.0 };
        let v0 = self.speed(0.0);
        let x = t / HIND_CROUCH_T;
        let mut crouch = v0 * self.slope(0.0) * t * (-x).exp();
        let u = t - DEROT_S;
        let (pitch, roll);
        if u < 0.0 {
            pitch = TOUCH_RAD * (1.0 - (t / DEROT_S).powi(2));
            roll = 0.0;
        } else {
            // The nose comes down at 2 x TOUCH_RAD / DEROT_S and springs back from below level
            let (w, z) = (PITCH_W, PITCH_ZETA);
            let wd = w * (1.0 - z * z).sqrt();
            let w0 = -2.0 * TOUCH_RAD / DEROT_S;
            pitch = w0 / wd * (-z * w * u).exp() * (wd * u).sin();
            roll = side * ROLL_RAD * (-u / 0.9).exp() * (4.5 * u).sin();
            crouch += CROUCH_320 * self.s * bump(u / CROUCH_T);
        }
        let slide = v0 / SLIDE_DECAY * (1.0 - (-SLIDE_DECAY * t).exp());
        Place { on: slide, up: self.hang(pitch) - crouch, pitch, roll, unfold: 1.0 }
    }
}

/// Half as wide as it is with its legs out, and how far under its path its folded legs hang.
const HALF_WIDE_320: f32 = 100.0;
const UNDER_320: f32 = 16.0;
/// Its feet stand within this of its landing spot.
const STAND_320: f32 = 110.0;
/// Buildings are looked for this often along the way in.
const LOOK_320: f32 = 32.0;
/// Other landing spots tried: this much further round the player (rad), and so many times as far off.
const SPOTS: [(f32, f32); 12] =
    [(0.0, 1.0), (0.3, 1.0), (-0.3, 1.0), (0.0, 1.25), (0.6, 1.0), (-0.6, 1.0), (0.4, 1.25), (-0.4, 1.25), (0.9, 1.1), (-0.9, 1.1), (0.0, 1.5), (0.0, 0.85)];
/// Other headings it comes in on: off the one that lands it facing the player, a little askew (rad).
const HEADINGS: [f32; 10] = [0.0, -0.35, 0.35, 0.7, -0.7, 1.1, -1.1, 1.6, -1.6, 2.2];
const ASKEW: f32 = 0.16;
/// Among towers it comes in this much steeper (38 and 47 degrees as it lands).
const STEEPER: [f32; 3] = [1.0, 1.4, 1.9];

/// A place to land and the way in to it.
#[derive(Clone, Copy, Debug)]
pub struct Landing {
    pub spot: [f32; 2],
    pub yaw: f32,
    steep: f32,
    /// What is in its way (see `Glide::in_the_way`).
    pub cost: f32,
}

impl Glide {
    /// What is in its way if it lands at `spot` flying along `yaw`, where the ground is at `ground`: m of
    /// building it would fly through, or that stands taller than `step_on` where it comes down, summed; and
    /// a little for low roofs under its feet. Stops counting past `enough`. `top`: the highest thing at a
    /// point, if known.
    fn in_the_way(&self, spot: [f32; 2], yaw: f32, ground: f32, step_on: f32, enough: f32, top: &mut dyn FnMut(f32, f32) -> Option<f32>) -> f32 {
        let (s, fwd) = (self.s, [-yaw.sin(), yaw.cos()]);
        let side = [fwd[1], -fwd[0]];
        let (mut sum, mut d) = (0.0, -STAND_320 * s);
        while d < DIST_320 * s && sum < enough {
            let landing = d < STAND_320 * s;
            let clear = if landing { step_on } else { (self.height(d) - UNDER_320 * s).max(step_on) };
            for i in -3..=3 {
                let a = i as f32 / 3.0 * HALF_WIDE_320 * s;
                let (x, y) = (spot[0] - fwd[0] * d + side[0] * a, spot[1] - fwd[1] * d + side[1] * a);
                if let Some(z) = top(x, y) {
                    sum += (z - ground - clear).max(0.0) + if landing { 0.05 * (z - ground - 16.0 * s).clamp(0.0, step_on) } else { 0.0 };
                }
            }
            d += LOOK_320 * s;
        }
        sum
    }

    /// The best place to land near the player at `ped` and way in to it: straight in at the spot `round`
    /// (rad, from north) and `off` (m) from them, facing them, or the nearest to that with nothing in the way.
    /// `fits`: whether a spot and heading will do otherwise (clear of the others, not too deep under
    /// water), and the ground there. It will come in that way.
    pub fn find_landing(&mut self, ped: [f32; 2], round: f32, off: f32, step_on: f32, fits: &mut dyn FnMut([f32; 2], f32) -> Option<f32>, top: &mut dyn FnMut(f32, f32) -> Option<f32>) -> Option<Landing> {
        let mut tries: Vec<(f32, [f32; 2], f32, f32)> = Vec::new();
        for (r, far) in SPOTS {
            let (a, d) = (round + r, off * far);
            let spot = [ped[0] - a.sin() * d, ped[1] + a.cos() * d];
            for h in HEADINGS {
                // (A step round or a turn away is worth a few metres of wall)
                let cost = 6.0 * r.abs() + 8.0 * (far - 1.0).abs() + 4.0 * h.abs();
                for steep in STEEPER {
                    tries.push((cost + 12.0 * (steep - 1.0), spot, a + std::f32::consts::PI + ASKEW + h, steep));
                }
            }
        }
        tries.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut best: Option<Landing> = None;
        for (cost, spot, yaw, steep) in tries {
            let enough = best.map_or(f32::MAX, |b| b.cost);
            if cost >= enough {
                break;
            }
            let Some(ground) = fits(spot, yaw) else { continue };
            self.steep = steep;
            let cost = cost + self.in_the_way(spot, yaw, ground, step_on, enough - cost, top);
            if cost < enough {
                best = Some(Landing { spot, yaw, steep, cost });
            }
        }
        self.steep = best.map_or(1.0, |b| b.steep);
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim;

    const S: f32 = 0.5;

    fn destroyer() -> (anim::AnimBank, Glide) {
        let bank = anim::test_destroyer();
        let g = Glide::new(&bank, &[1, 2, 3, 4], S);
        (bank, g)
    }

    /// The feet over where they stand (front pair, hind pair: the lower of each) with the body at `p`.
    fn feet(bank: &anim::AnimBank, g: &Glide, p: &Place) -> [f32; 2] {
        let stand = bank.sample_idle(0.0, S);
        let pose = bank.sample_unfold_on(p.unfold, S, &stand).unwrap();
        let (tips, rest) = (bank.foot_tips_local(&pose, S), bank.foot_tips_local(&stand, S));
        let (sp, cp) = p.pitch.sin_cos();
        let mut out = [f32::MAX; 2];
        for k in 1..5 {
            let (y, z) = (tips[k][1] - g.pivot[1], tips[k][2] - g.pivot[2]);
            let i = (k >= 3) as usize;
            out[i] = out[i].min(g.pivot[2] + p.up + y * sp + z * cp - rest[k][2]);
        }
        out
    }

    #[test]
    fn comes_down_onto_its_feet() {
        for steep in STEEPER {
            let (bank, mut g) = destroyer();
            g.steep = steep;
            lands_well(&bank, &g);
        }
    }

    fn lands_well(bank: &anim::AnimBank, g: &Glide) {
        let (mut d, dt) = (DIST_320 * S, 1.0 / 60.0);
        let mut rows = Vec::new();
        while d > 0.0 {
            let v = g.speed(d);
            d = (d - v * dt).max(0.0);
            rows.push((d, v, g.way_in(d)));
        }
        let n = rows.len();
        let mut slowest = f32::MAX;
        let mut turn = 0.0f32;
        for (i, (d, v, p)) in rows.iter().enumerate() {
            let left = (n - 1 - i) as f32 * dt;
            let f = feet(bank, g, p);
            let sink = if i > 0 { (rows[i - 1].2.up - p.up) / dt } else { 0.0 };
            if i > 0 {
                turn = turn.max((p.pitch - rows[i - 1].2.pitch).abs() / dt);
            }
            if left < 5.0 && i > 0 {
                slowest = slowest.min(sink);
                assert!(f[0] > -0.5 && f[1] > -0.5, "a foot is {:.1} m into the ground {left:.2} s before it lands", f[0].min(f[1]));
            }
            if (n - 1 - i) % 15 == 0 && left < 6.0 {
                println!("-{left:4.2} s: {d:5.1} m out at {v:4.1} m/s, body {:5.1} m up, sinking {sink:4.1}, pitch {:5.1}, unfolded {:.2}, front feet {:5.1}, hind {:5.1}", p.up, p.pitch.to_degrees(), p.unfold, f[0], f[1]);
            }
        }
        println!("{:.1} s in all, turning at most {:.0} degrees/s", n as f32 * dt, turn.to_degrees());
        // It never hangs in the air on the way down, and its hind feet meet the ground as it lands
        assert!(slowest > 5.0, "sinks at only {slowest:.1} m/s");
        let last = feet(bank, g, &rows[n - 1].2);
        assert!(last[1].abs() < 0.6 && last[0] > 6.0, "{last:?}");
        assert!(turn < 0.7, "{turn}");
        // ...and goes on down smoothly from there
        let mut was = rows[n - 1].2;
        for i in 1..=(BRACE_S / dt) as usize {
            let t = i as f32 * dt;
            let p = g.brace(t, 1.0);
            let f = feet(bank, g, &p);
            if i % 12 == 0 {
                println!("+{t:4.2} s: slid {:4.1} m, body {:5.1} m up, pitch {:5.1}, front feet {:5.1}, hind {:5.1} (before they are held)", p.on, p.up, p.pitch.to_degrees(), f[0], f[1]);
            }
            assert!((p.up - was.up).abs() < 30.0 * dt && (p.pitch - was.pitch).abs() < 0.6 * dt, "a jump at {t:.2} s: {was:?} {p:?}");
            was = p;
        }
        assert!(was.up.abs() < 0.8 && was.pitch.abs() < 0.02, "{was:?}");
    }

    #[test]
    fn sees_what_is_in_its_way() {
        let (_, g) = destroyer();
        let look = |yaw: f32, building: [f32; 5]| {
            g.in_the_way([0.0; 2], yaw, 0.0, 35.0, f32::MAX, &mut |x, y| {
                Some(if x > building[0] && x < building[1] && y > building[2] && y < building[3] { building[4] } else { 5.0 })
            })
        };
        // Flying north, it comes in from the south, over this one
        let near = [-20.0, 20.0, -160.0, -120.0];
        let tower = |h: f32| [near[0], near[1], near[2], near[3], h];
        assert!(look(0.0, tower(90.0)) > 0.0);
        assert_eq!(look(0.0, tower(40.0)), 0.0);
        assert_eq!(look(1.57, tower(90.0)), 0.0);
        // Further out it is higher
        assert_eq!(look(0.0, [-20.0, 20.0, -400.0, -360.0, 90.0]), 0.0);
        // Where it stands, nothing taller than it steps on
        assert!(look(2.0, [10.0, 40.0, 10.0, 40.0, 60.0]) > 0.0);
    }

    /// Down among tower blocks, wherever the player stands: it finds a way in through none of them.
    #[test]
    fn finds_a_way_in() {
        let (_, mut g) = destroyer();
        // Blocks of 60 m with towers of up to 150 m on every third or so, and a park
        let top = |x: f32, y: f32| {
            let (i, j) = ((x / 80.0).floor() as i32, (y / 80.0).floor() as i32);
            let park = (0..4).contains(&i.rem_euclid(9)) && (0..4).contains(&j.rem_euclid(9));
            let street = x.rem_euclid(80.0) < 24.0 || y.rem_euclid(80.0) < 24.0;
            let h = [8.0, 14.0, 120.0, 20.0, 60.0, 10.0, 28.0, 150.0, 12.0][((i * 5 + j * 7).rem_euclid(9)) as usize];
            if park || street { 0.0 } else { h }
        };
        let (mut worst, mut mean, mut straight) = (0.0f32, 0.0f32, 0.0f32);
        for n in 0..60 {
            let ped = [n as f32 * 47.0, n as f32 * 91.0];
            let at = g.find_landing(ped, n as f32, 150.0, 35.0, &mut |_, _| Some(0.0), &mut |x, y| Some(top(x, y))).unwrap();
            let through = |spot: [f32; 2], yaw: f32| g.in_the_way(spot, yaw, 0.0, 35.0, f32::MAX, &mut |x, y| Some(top(x, y)));
            worst = worst.max(through(at.spot, at.yaw));
            mean += through(at.spot, at.yaw) / 60.0;
            let r = n as f32;
            straight += through([ped[0] - r.sin() * 150.0, ped[1] + r.cos() * 150.0], r + std::f32::consts::PI + ASKEW) / 60.0;
            let far = (at.spot[0] - ped[0]).hypot(at.spot[1] - ped[1]);
            assert!((120.0..=230.0).contains(&far), "{far:.0} m off");
        }
        println!("m of building in the way: {straight:.0} on average straight in, {mean:.0} as found, {worst:.0} at worst");
        assert!(mean < 0.1 * straight && worst < 0.3 * straight, "{mean} {worst} {straight}");
        // In the open, straight ahead and facing the player
        let at = g.find_landing([0.0; 2], 0.0, 150.0, 35.0, &mut |_, _| Some(0.0), &mut |_, _| Some(3.0)).unwrap();
        assert!(at.spot[1] == 150.0 && at.cost == 0.0 && (at.yaw - std::f32::consts::PI - ASKEW).abs() < 1e-5, "{at:?}");
    }
}

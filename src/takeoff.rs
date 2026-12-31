//! What goes with a big Reaper's take-off, after Sovereign leaving Eden Prime in Mass Effect 1
//! (`BIOA_PRO10_08_DSG`, `Sovereign_Taking_Off`): dust boiling up from the ground it stands on until it is
//! well clear, lightning crackling over it as it rises, and four jets of vapour from its flanks once it is
//! off the ground. All of it is GTA VI's own: two of its long-range smokes, blown up to size (most of its
//! effects aren't drawn past a few hundred metres), and its storm lightning, which can be aimed.
//! Positions are world metres; `s` is the Reaper's scale (1 = 320 m tall).

use crate::anim::Pose;
use crate::natives;
use crate::vise_abi::HostPtr;

type V3 = [f32; 3];

const ASSET: &str = "ent_core_amb";
/// A bank of dust that spreads along the ground, and how big it is made (by its scale).
pub const DUST: &str = "ent_amb_fire_landfill_LOD";
const DUST_SIZE: f32 = 4.8;
/// An oil well's fire under a column of black smoke, for a wreck (`reaper/hurt.rs`).
pub const FIRE: &str = "ent_amb_fire_refinery_stack";
/// The game's explosions, of which these two look best blown up.
const BLASTS: &str = "exp_core";
const BLAST: [&str; 2] = ["exp_air_veh_plane", "exp_grd_petrol_pump"];
const HIT: &str = "exp_air_veh_heli_lod";
/// A dense, fast plume, for the vents.
const VENT: &str = "ent_amb_smoke_factory_stack_thick_lrg";
const VENT_SIZE: f32 = 2.4;
/// Where ME1's four vents sit, from the middle of the body (right, ahead, up; m at 320 m).
const VENTS: [V3; 4] = [[14.0, -5.5, -14.0], [-20.8, -11.7, -21.0], [23.0, -12.2, 3.5], [-19.2, -12.5, 3.2]];
/// Where on the hull lightning strikes, from the middle of the body (m at 320 m).
const HULL: [V3; 6] = [[12.0, 0.0, 20.0], [-12.0, 0.0, 20.0], [0.0, -22.0, 60.0], [8.0, -30.0, 90.0], [-8.0, -36.0, 120.0], [0.0, -45.0, 160.0]];
/// The pose slots it strikes besides: the hips and knees of the legs.
const LIMBS: [usize; 8] = [2, 3, 4, 5, 6, 7, 9, 12];
/// Least and most seconds between two strikes.
const STRIKE_S: [f32; 2] = [0.25, 0.8];
/// How long after the feet have left the ground the dust and the lightning stop (s of the clip).
const DUST_AFTER_S: f32 = 2.5;
const STRIKES_AFTER_S: f32 = 7.5;

#[derive(Default)]
pub struct Show {
    dust: [i32; 5],
    vents: [i32; 4],
    started: bool,
    strike_t: f32,
    seed: u32,
}

/// Joaat, the game's hash of names.
const fn joaat(name: &str) -> u32 {
    let (b, mut h, mut i) = (name.as_bytes(), 0u32, 0);
    while i < b.len() {
        h = h.wrapping_add(b[i].to_ascii_lowercase() as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
        i += 1;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

/// Starts one of the effects here, `size` times as big as the game has it, if they are loaded. Its number, or 0.
pub fn start(host: HostPtr, effect: &str, at: V3, size: f32) -> i32 {
    if !natives::ptfx_loaded(host, joaat(ASSET)) {
        Show::get_ready(host);
        return 0;
    }
    natives::start_ptfx(host, joaat(ASSET), joaat(effect), at, size)
}

/// Has the explosions loaded.
pub fn blasts_ready(host: HostPtr) {
    natives::request_ptfx(host, joaat(BLASTS));
}

/// The sight of an aircraft that blows up, `size` times as big as the game has it.
pub fn fireball(host: HostPtr, at: V3, size: f32) {
    blast(host, 0, at, size);
}

/// The sight of a missile that hits, `size` times as big as the game has it: fire and black smoke and nothing else. The
/// one of an aircraft throws bits of it about, and those grow with it: at 30 there were plates as big as a house in the
/// sky around Sovereign.
pub fn hit(host: HostPtr, at: V3, size: f32) {
    if natives::ptfx_loaded(host, joaat(BLASTS)) {
        natives::trigger_ptfx(host, joaat(BLASTS), joaat(HIT), at, size);
    }
}

/// The sight of an explosion `size` times as big as the game has it; the `i`th of a row.
pub fn blast(host: HostPtr, i: usize, at: V3, size: f32) {
    if natives::ptfx_loaded(host, joaat(BLASTS)) {
        natives::trigger_ptfx(host, joaat(BLASTS), joaat(BLAST[i % BLAST.len()]), at, size);
    }
}

impl Show {
    /// Has the effects loaded, so they are there once it takes off.
    pub fn get_ready(host: HostPtr) {
        natives::request_ptfx(host, joaat(ASSET));
    }

    fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    /// One frame. `t` and `lift_s`: how far the clip has played, and when the feet leave the ground;
    /// `feet`: where they stand (`None`: that foot was in the air); `at`: from the Reaper's space to the world.
    #[allow(clippy::too_many_arguments)]
    pub fn update(&mut self, host: HostPtr, dt: f32, t: f32, lift_s: f32, feet: &[Option<V3>; 5], pose: &Pose, s: f32, at: impl Fn(V3) -> V3) {
        let ready = natives::ptfx_loaded(host, joaat(ASSET));
        if !ready {
            Self::get_ready(host);
        }
        if ready && !self.started && t < lift_s + DUST_AFTER_S {
            self.started = true;
            for (h, foot) in self.dust.iter_mut().zip(feet) {
                if let Some(p) = foot {
                    *h = natives::start_ptfx(host, joaat(ASSET), joaat(DUST), *p, DUST_SIZE * s);
                }
            }
        }
        if t > lift_s + DUST_AFTER_S {
            for h in &mut self.dust {
                natives::stop_ptfx(host, std::mem::take(h));
            }
        }
        let on_body = |v: V3| at(pose[0].point([v[0] * s, v[1] * s, v[2] * s]));
        if ready && t > lift_s {
            for (h, v) in self.vents.iter_mut().zip(VENTS) {
                let p = on_body(v);
                if *h == 0 {
                    *h = natives::start_ptfx(host, joaat(ASSET), joaat(VENT), p, VENT_SIZE * s);
                } else {
                    natives::move_ptfx(host, *h, p);
                }
            }
        }
        self.strike_t -= dt;
        if self.strike_t <= 0.0 && t < lift_s + STRIKES_AFTER_S {
            self.strike_t = STRIKE_S[0] + (STRIKE_S[1] - STRIKE_S[0]) * self.rand();
            let i = (self.rand() * (HULL.len() + LIMBS.len()) as f32) as usize;
            let p = if i < HULL.len() { on_body(HULL[i]) } else { at(pose[LIMBS[(i - HULL.len()).min(LIMBS.len() - 1)]].pos) };
            natives::force_lightning_strike_at_coords(host, p);
        }
    }

    /// Stops the effects; what smoke there is drifts off by itself.
    pub fn end(&mut self, host: HostPtr) {
        for h in self.dust.iter_mut().chain(&mut self.vents) {
            natives::stop_ptfx(host, std::mem::take(h));
        }
        *self = Self { seed: self.seed.wrapping_add(1), ..Self::default() };
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn names_hash_as_the_game_does() {
        assert_eq!(super::joaat("adder"), 0xB779_A091);
    }
}

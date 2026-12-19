//! VISE Insert-menu tab (`register_ui`), Destroyer-style smooth Gaussian crimson/white-pink
//! laser bloom & crackling red lightning renderer, and compact Reaper threat HUD (`register_hud`).

use std::ffi::{CString, c_void};

use crate::config;
use crate::reaper::{self, BeamStream2D, Command, LIGHTNING_VERTS, LightningArc2D, Phase, VisualFxData};
use crate::vise_abi::{self, VISE_TEXT_ALIGN_CENTER, ViseDrawApiV1, ViseStrView};

fn cstr(s: &str) -> CString {
    CString::new(s).unwrap_or_else(|_| CString::new("").unwrap())
}

pub unsafe extern "C" fn on_ui(_user: *mut c_void) {
    let Some(b) = vise_abi::ui_bridge() else { return };
    let ctx = b.ctx;
    let snap = reaper::snapshot();
    let mut cfg = config::current();
    let mut changed = false;

    if let Some(f) = b.text {
        let header = cstr(&format!(
            "Sovereign-Class Reaper Hazard (320 m)  |  State: {}  |  Rig: {}/{}",
            snap.phase.label(),
            snap.ready_parts,
            crate::rig::PART_COUNT
        ));
        unsafe { f(ctx, header.as_ptr()) };
        if snap.phase != Phase::Inactive {
            let stats = cstr(&format!(
                "Distance: {:.0} m   |   Ground Clearance: {:.0} m (Crest Top: {:.0} m)",
                snap.dist_m, snap.altitude_m, snap.altitude_m + 320.0
            ));
            unsafe { f(ctx, stats.as_ptr()) };
        }
    }
    if let Some(f) = b.separator { unsafe { f(ctx) }; }

    if let Some(btn) = b.button {
        if unsafe { btn(ctx, cstr("Spawn Patrolling Reaper (Drop)").as_ptr()) } != 0 {
            reaper::push_command(Command::SpawnPatrol);
        }
        if let Some(sl) = b.same_line { unsafe { sl(ctx) }; }
        if unsafe { btn(ctx, cstr("Spawn Static Preview").as_ptr()) } != 0 {
            reaper::push_command(Command::SpawnStatic);
        }
        if unsafe { btn(ctx, cstr("Blast Reaper Horn").as_ptr()) } != 0 {
            reaper::push_command(Command::PlayHorn);
        }
        if let Some(sl) = b.same_line { unsafe { sl(ctx) }; }
        if unsafe { btn(ctx, cstr("Force Beam Sweep").as_ptr()) } != 0 {
            reaper::push_command(Command::TriggerBeam);
        }
        if let Some(sl) = b.same_line { unsafe { sl(ctx) }; }
        if unsafe { btn(ctx, cstr("Despawn & Restore").as_ptr()) } != 0 {
            reaper::push_command(Command::Despawn);
        }
    }

    if let Some(f) = b.separator { unsafe { f(ctx) }; }

    if let Some(cb) = b.checkbox {
        let mut v = if cfg.beam_enabled { 1 } else { 0 };
        if unsafe { cb(ctx, cstr("Autonomous Beam Sweeps").as_ptr(), &mut v) } != 0 {
            cfg.beam_enabled = v != 0; changed = true;
        }
        let mut tp = if cfg.target_player { 1 } else { 0 };
        if unsafe { cb(ctx, cstr("Sweep Near Player").as_ptr(), &mut tp) } != 0 {
            cfg.target_player = tp != 0; changed = true;
        }
        let mut sw = if cfg.storm_weather { 1 } else { 0 };
        if unsafe { cb(ctx, cstr("Invasion Storm Weather").as_ptr(), &mut sw) } != 0 {
            cfg.storm_weather = sw != 0; changed = true;
        }
        let mut fp = if cfg.follow_player_district { 1 } else { 0 };
        if unsafe { cb(ctx, cstr("Patrol Player District").as_ptr(), &mut fp) } != 0 {
            cfg.follow_player_district = fp != 0; changed = true;
        }
        let mut sh = if cfg.show_hud { 1 } else { 0 };
        if unsafe { cb(ctx, cstr("Show Threat Banner HUD").as_ptr(), &mut sh) } != 0 {
            cfg.show_hud = sh != 0; changed = true;
        }
    }

    if let Some(sf) = b.slider_float {
        if unsafe { sf(ctx, cstr("Hover Clearance (m)").as_ptr(), &mut cfg.hover_clearance_m, -15.0, 140.0) } != 0 {
            changed = true;
        }
        if unsafe { sf(ctx, cstr("Patrol Radius (m)").as_ptr(), &mut cfg.patrol_radius_m, 180.0, 800.0) } != 0 {
            changed = true;
        }
        if unsafe { sf(ctx, cstr("Patrol Speed (m/s)").as_ptr(), &mut cfg.patrol_speed_mps, 0.8, 8.0) } != 0 {
            changed = true;
        }
        if unsafe { sf(ctx, cstr("Beam Cooldown (s)").as_ptr(), &mut cfg.beam_interval_s, 6.0, 45.0) } != 0 {
            changed = true;
        }
        if unsafe { sf(ctx, cstr("Audio Volume").as_ptr(), &mut cfg.audio_volume, 0.0, 2.0) } != 0 {
            changed = true;
        }
    }

    if changed {
        config::update(|c| *c = cfg.clone());
    }

    if let Some(btn) = b.button {
        if unsafe { btn(ctx, cstr("Save ReaperVI.ini").as_ptr()) } != 0 {
            config::save();
        }
    }
}

/// Returns true if normalized screen coordinate `(sx, sy)` falls inside the bottom-left minimap.
#[inline]
fn in_minimap(sx: f32, sy: f32) -> bool {
    sx < 0.21 && sy > 0.72
}

/// Smooth 14-pass Gaussian radial bloom (ZERO hard concentric bullseye rings!).
/// Matches the Destroyer Reaper's blinding white-pink core + silky crimson aura + subtle ME3 anamorphic flare.
unsafe fn draw_gaussian_orb(
    d: &ViseDrawApiV1,
    cx: f32,
    cy: f32,
    core_r_px: f32,
    intensity: f32,
    with_anamorphic: bool,
) {
    let Some(rect) = d.draw_rect else { return };
    let inten = intensity.clamp(0.0, 1.0);
    if inten <= 0.01 || core_r_px < 1.0 { return; }

    // 14 overlapping ultra-soft feathered discs from outer crimson mist (7.2x) to pure white-pink core (0.45x)
    const STEPS: usize = 14;
    for i in 0..STEPS {
        let t = (i as f32) / ((STEPS - 1) as f32); // 0 = widest outer haze, 1 = tightest blinding core
        let mult = 7.2 * (1.0 - t).powf(1.85) + 0.42;
        let rad = (core_r_px * mult).clamp(2.0, 320.0);
        // Smooth Gaussian color transition: deep crimson -> hot rose-red -> blinding white-pink
        let r = 1.0f32;
        let g = (0.04 + 0.93 * t.powf(2.4)).clamp(0.0, 1.0);
        let b = (0.08 + 0.90 * t.powf(2.2)).clamp(0.0, 1.0);
        let a = (0.028 + 0.095 * t.powf(1.6) + if i == STEPS - 1 { 0.85 } else { 0.0 }).min(0.96) * inten;
        unsafe { rect(d.ctx, cx - rad, cy - rad, rad * 2.0, rad * 2.0, r, g, b, a, rad) };
    }

    // Subtle Mass Effect 3 horizontal cool blue-violet / crimson anamorphic lens flare (matching Destroyer reference!)
    if with_anamorphic {
        if let Some(line) = d.draw_line {
            let full_w = (core_r_px * 18.0).clamp(60.0, d.viewport_width * 0.48);
            // Soft cool blue-violet outer horizontal streak (iconic ME3 camera lens flare)
            for pass in 0..5usize {
                let f = (pass as f32) / 4.0;
                let hw = full_w * (1.0 - 0.55 * f);
                let th = ((1.0 - 0.72 * f) * core_r_px * 0.75).clamp(1.2, 24.0);
                let a = (0.045 + 0.055 * f) * inten;
                unsafe { line(d.ctx, cx - hw, cy, cx + hw, cy, 0.42 + 0.40 * f, 0.36 + 0.34 * f, 0.98, a, th) };
            }
            // Inner rose-white horizontal core glint
            let ihw = full_w * 0.32;
            unsafe {
                line(d.ctx, cx - ihw, cy, cx + ihw, cy, 1.0, 0.65, 0.72, 0.35 * inten, (core_r_px * 0.22).clamp(1.2, 6.0));
                line(d.ctx, cx - ihw * 0.48, cy, cx + ihw * 0.48, cy, 1.0, 0.96, 0.97, 0.75 * inten, (core_r_px * 0.10).clamp(1.0, 3.0));
            }
        }
    }
}

/// Draws ONE continuous razor-straight Destroyer-style beam with 14 silky Gaussian passes
/// (ZERO stair-step joints, ZERO hard edges): wide atmospheric crimson aura -> rose-red -> blinding white-pink core.
unsafe fn draw_destroyer_beam(
    d: &ViseDrawApiV1,
    s: &BeamStream2D,
    w: f32,
    h: f32,
    shimmer: f32,
    prelock: f32,
    firing: bool,
) {
    if !s.beam_visible { return; }
    let Some(line) = d.draw_line else { return };

    // Avoid drawing across the bottom-left minimap box
    if in_minimap(s.start_sx, s.start_sy) && in_minimap(s.end_sx, s.end_sy) {
        return;
    }
    let (x0, y0) = (s.start_sx * w, s.start_sy * h);
    let (x1, y1) = (s.end_sx * w, s.end_sy * h);

    if !firing && prelock > 0.01 {
        let a = prelock * 0.48;
        unsafe {
            line(d.ctx, x0, y0, x1, y1, 1.0, 0.10, 0.16, a * 0.22, 10.0);
            line(d.ctx, x0, y0, x1, y1, 1.0, 0.30, 0.38, a * 0.45, 4.0);
            line(d.ctx, x0, y0, x1, y1, 1.0, 0.92, 0.94, a, 1.4);
        }
        return;
    }
    if !firing { return; }

    // Perspective-scaled core width based on average distance to camera
    let base_core_px = ((1.35 / s.avg_dist_m.max(12.0)) * h * 0.95 * shimmer).clamp(2.2, 28.0);

    // 14 overlapping continuous passes from wide feathered crimson aura (9.0x) down to blinding white-pink core (0.85x)
    const PASSES: usize = 14;
    for i in 0..PASSES {
        let t = (i as f32) / ((PASSES - 1) as f32);
        let width_mult = 9.0 * (1.0 - t).powf(1.95) + 0.85;
        let px_w = (base_core_px * width_mult).clamp(1.5, 130.0);
        let r = 1.0f32;
        let g = (0.04 + 0.94 * t.powf(2.5)).clamp(0.0, 1.0);
        let b = (0.09 + 0.89 * t.powf(2.3)).clamp(0.0, 1.0);
        let a = if i == PASSES - 1 {
            0.96
        } else {
            (0.030 + 0.088 * t.powf(1.65)).min(0.45)
        };
        unsafe { line(d.ctx, x0, y0, x1, y1, r, g, b, a, px_w) };
    }
}

/// Draws a 3-pass glowing crimson-white jagged lightning arc (for both atmospheric entry/landing
/// and Destroyer-style crackling muzzle plasma tendrils).
unsafe fn draw_red_lightning_arc(d: &ViseDrawApiV1, arc: &LightningArc2D, w: f32, h: f32) {
    if !arc.active || arc.intensity <= 0.02 { return; }
    let Some(line) = d.draw_line else { return };
    let inten = arc.intensity;
    let bw = arc.width_px;

    // 3 glow passes: wide soft crimson aura -> vivid scarlet -> crisp white-pink electric core
    let passes: [(f32, f32, f32, f32, f32); 3] = [
        (5.2, 0.98, 0.06, 0.12, 0.14 * inten),
        (2.4, 1.00, 0.22, 0.28, 0.42 * inten),
        (0.9, 1.00, 0.92, 0.95, 0.92 * inten),
    ];
    for &(wmult, r, g, b, a) in &passes {
        let th = (bw * wmult).clamp(1.0, 26.0);
        for k in 0..(LIGHTNING_VERTS - 1) {
            if !arc.valid[k] || !arc.valid[k + 1] { continue; }
            if in_minimap(arc.pts[k][0], arc.pts[k][1]) || in_minimap(arc.pts[k + 1][0], arc.pts[k + 1][1]) {
                continue;
            }
            unsafe {
                line(
                    d.ctx,
                    arc.pts[k][0] * w, arc.pts[k][1] * h,
                    arc.pts[k + 1][0] * w, arc.pts[k + 1][1] * h,
                    r, g, b, a, th,
                );
            }
        }
        if arc.has_fork && arc.valid[arc.fork_start_idx] {
            let p0 = arc.pts[arc.fork_start_idx];
            if !in_minimap(p0[0], p0[1]) && !in_minimap(arc.fork_end[0], arc.fork_end[1]) {
                let fth = (th * 0.65).clamp(0.8, 16.0);
                unsafe {
                    line(d.ctx, p0[0] * w, p0[1] * h, arc.fork_mid[0] * w, arc.fork_mid[1] * h, r, g, b, a * 0.85, fth);
                    line(d.ctx, arc.fork_mid[0] * w, arc.fork_mid[1] * h, arc.fork_end[0] * w, arc.fork_end[1] * h, r, g, b, a * 0.65, fth * 0.7);
                }
            }
        }
    }
}

unsafe fn draw_visual_fx(d: &ViseDrawApiV1, fx: &VisualFxData) {
    let w = d.viewport_width;
    let h = d.viewport_height;
    if w <= 1.0 || h <= 1.0 { return; }

    // 1. Crackling red atmospheric-entry / landing lightning & firing muzzle tendrils
    for arc in &fx.arcs {
        if arc.active {
            unsafe { draw_red_lightning_arc(d, arc, w, h) };
        }
    }

    let shimmer = 1.0 + 0.08 * (fx.clock_t * 41.0).sin() + 0.05 * (fx.clock_t * 79.0).cos();

    // 2. Twin Destroyer-style continuous Gaussian crimson/white-pink laser beams (LOS-tested!)
    if fx.beam_firing || fx.beam_prelock > 0.01 {
        unsafe {
            draw_destroyer_beam(d, &fx.left, w, h, shimmer, fx.beam_prelock, fx.beam_firing);
            draw_destroyer_beam(d, &fx.right, w, h, shimmer, fx.beam_prelock, fx.beam_firing);
        }
        if fx.beam_firing && fx.hit_visible && !in_minimap(fx.hit_sx, fx.hit_sy) {
            let hit_r = ((3.2 / fx.hit_dist_m.max(12.0)) * h * 0.95 * shimmer).clamp(5.0, 56.0);
            unsafe { draw_gaussian_orb(d, fx.hit_sx * w, fx.hit_sy * h, hit_r, 0.95, false) };
        }
    }

    // 3. Twin projector blinding white-pink orbs + iconic ME3 horizontal anamorphic lens flare
    if fx.eye_glow > 0.01 {
        for (idx, s) in [&fx.left, &fx.right].iter().enumerate() {
            if !s.proj_visible || in_minimap(s.proj_sx, s.proj_sy) { continue; }
            let world_r = if fx.beam_firing { 3.2 } else { 1.2 + 2.2 * fx.eye_glow };
            let r_px = ((world_r / s.proj_dist_m.max(12.0)) * h * 0.95 * shimmer).clamp(4.0, 52.0);
            // Draw the wide horizontal anamorphic flare once across the brightest visible projector
            let draw_flare = idx == 0 || !fx.left.proj_visible;
            unsafe { draw_gaussian_orb(d, s.proj_sx * w, s.proj_sy * h, r_px, fx.eye_glow, draw_flare) };
        }
    }
}

pub unsafe extern "C" fn on_hud(_user: *mut c_void, draw: *const ViseDrawApiV1) {
    if draw.is_null() { return; }
    let snap = reaper::snapshot();
    if snap.phase == Phase::Inactive { return; }
    let d = unsafe { &*draw };

    // Render red entry lightning + Destroyer-style Gaussian crimson/white-pink beam underneath HUD banner
    unsafe { draw_visual_fx(d, &snap.fx) };

    let cfg = config::current();
    if !cfg.show_hud { return; }

    let w = 380.0f32;
    let h = if matches!(snap.phase, Phase::BeamCharge | Phase::BeamSweep) { 52.0 } else { 36.0 };
    let x = (d.viewport_width - w) * 0.5;
    let y = 22.0f32;

    if let Some(rect) = d.draw_rect {
        unsafe { rect(d.ctx, x, y, w, h, 0.06, 0.02, 0.02, 0.78, 4.0) };
    }
    if let Some(outline) = d.draw_rect_outline {
        let (r, g, b) = if matches!(snap.phase, Phase::BeamCharge | Phase::BeamSweep) {
            (1.0, 0.22, 0.28)
        } else {
            (0.65, 0.14, 0.14)
        };
        unsafe { outline(d.ctx, x, y, w, h, r, g, b, 0.9, 4.0, 1.5) };
    }
    if let Some(text) = d.draw_text {
        let label = format!("SOVEREIGN  |  {}  ({:.0} m)", snap.phase.label(), snap.dist_m);
        unsafe { text(d.ctx, x + w * 0.5, y + 9.0, ViseStrView::from_str(&label), 1.0, 0.96, 0.85, 0.85, 1.0, VISE_TEXT_ALIGN_CENTER) };
    }
    if matches!(snap.phase, Phase::BeamCharge | Phase::BeamSweep) {
        if let Some(rect) = d.draw_rect {
            let bw = (w - 24.0) * snap.beam_progress.clamp(0.0, 1.0);
            unsafe { rect(d.ctx, x + 12.0, y + 34.0, w - 24.0, 8.0, 0.20, 0.05, 0.06, 0.85, 2.0) };
            unsafe { rect(d.ctx, x + 12.0, y + 34.0, bw, 8.0, 1.0, 0.28, 0.34, 0.95, 2.0) };
        }
    }
}

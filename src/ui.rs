//! VISE Insert-menu tab (`register_ui`), Destroyer-style smooth Gaussian crimson/white-pink
//! laser bloom & crackling red lightning renderer, and compact Reaper threat HUD (`register_hud`).

use std::ffi::{CString, c_void};

use crate::config;
use crate::model::CLASSES;
use crate::pause_page;
use crate::reaper::{self, BeamStream2D, Command, EyeGlow2D, HudSnapshot, LIGHTNING_VERTS, LightningArc2D, Phase, VisualFxData};
use crate::vise_abi::{self, VISE_TEXT_ALIGN_CENTER, ViseDrawApiV1, ViseStrView};

fn cstr(s: &str) -> CString {
    CString::new(s).unwrap_or_else(|_| CString::new("").unwrap())
}

pub unsafe extern "C" fn on_ui(_user: *mut c_void) {
    let Some(b) = vise_abi::ui_bridge() else { return };
    let ctx = b.ctx;
    let shown = reaper::shown();
    let snaps = shown.reapers;
    let mut cfg = config::current();
    let mut changed = false;

    // The invasions
    if let Some(f) = b.text {
        unsafe { f(ctx, cstr(&format!("INVASION  |  {}", reaper::invasion_state(shown.invasion))).as_ptr()) };
    }
    if let Some(btn) = b.button {
        if unsafe { btn(ctx, cstr("Start Invasion").as_ptr()) } != 0 {
            reaper::ask_invasion(true);
        }
        if let Some(sl) = b.same_line { unsafe { sl(ctx) }; }
        if unsafe { btn(ctx, cstr("End Invasion").as_ptr()) } != 0 {
            reaper::ask_invasion(false);
        }
    }
    if let Some(cb) = b.checkbox {
        let mut v = if cfg.invasions { 1 } else { 0 };
        if unsafe { cb(ctx, cstr("Random Invasions In Free Roam").as_ptr(), &mut v) } != 0 {
            cfg.invasions = v != 0; changed = true;
        }
    }
    if let Some(sf) = b.slider_float {
        for (name, v, lo, hi) in [
            ("Shortest Gap (min)", &mut cfg.invasion_gap_min, 5.0, 120.0),
            ("Longest Gap (min)", &mut cfg.invasion_gap_max, 5.0, 180.0),
            ("Invasion Length (min)", &mut cfg.invasion_length, 2.0, 30.0),
            ("Most Reapers At Once", &mut cfg.invasion_most, 1.0, 8.0),
        ] {
            changed |= unsafe { sf(ctx, cstr(name).as_ptr(), v, lo, hi) } != 0;
        }
    }
    if let Some(f) = b.separator { unsafe { f(ctx) }; }

    for (i, c) in CLASSES.iter().enumerate() {
        // The nearest of its class that is out
        let near = snaps.iter().filter(|s| s.class == i).min_by(|a, b| a.dist_m.total_cmp(&b.dist_m));
        let snap = near.copied().unwrap_or_default();
        if let Some(f) = b.text {
            let mut line = format!("{} ({:.0} m)  |  {}", c.label, c.model.height_m, snap.phase.label());
            if snap.phase != Phase::Inactive {
                line += &format!(
                    "  |  Parts {}/{}  |  {:.0} m away, {:.0} m up",
                    snap.ready_parts, snap.total_parts, snap.dist_m, snap.altitude_m
                );
                let n = snaps.iter().filter(|s| s.class == i).count();
                if n > 1 {
                    line += &format!("  |  {n} out");
                }
            }
            unsafe { f(ctx, cstr(&line).as_ptr()) };
        }
        if let Some(btn) = b.button {
            // "##" keeps the two Reapers' buttons apart; ImGui doesn't show what follows it
            for (n, (text, cmd)) in [
                ("Spawn", Command::SpawnPatrol),
                ("Static Preview", Command::SpawnStatic),
                ("Horn", Command::PlayHorn),
                ("Fire", Command::TriggerBeam),
                ("Charged Shot", Command::TriggerCharged),
                ("Send away", Command::Despawn),
            ]
            .into_iter()
            .filter(|(_, cmd)| c.charged.is_some() || !matches!(cmd, Command::TriggerCharged))
            .enumerate()
            {
                if n > 0 {
                    if let Some(sl) = b.same_line { unsafe { sl(ctx) }; }
                }
                if unsafe { btn(ctx, cstr(&format!("{text}##{}", c.tag)).as_ptr()) } != 0 {
                    reaper::push_command(i, cmd);
                }
            }
        }
        if let Some(f) = b.separator { unsafe { f(ctx) }; }
    }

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
        let mut bd = if cfg.buildings { 1 } else { 0 };
        if unsafe { cb(ctx, cstr("Smash And Avoid Buildings").as_ptr(), &mut bd) } != 0 {
            cfg.buildings = bd != 0; changed = true;
        }
        let mut fi = if cfg.fight { 1 } else { 0 };
        if unsafe { cb(ctx, cstr("They Can Be Hurt").as_ptr(), &mut fi) } != 0 {
            cfg.fight = fi != 0; changed = true;
        }
        let mut cr = if cfg.crush { 1 } else { 0 };
        if unsafe { cb(ctx, cstr("Crush What They Step On").as_ptr(), &mut cr) } != 0 {
            cfg.crush = cr != 0; changed = true;
        }
        let mut sb = if cfg.solid_body { 1 } else { 0 };
        if unsafe { cb(ctx, cstr("Solid Body (next spawn)").as_ptr(), &mut sb) } != 0 {
            cfg.solid_body = sb != 0; changed = true;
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
        if unsafe { sf(ctx, cstr("Toughness (next Reaper)").as_ptr(), &mut cfg.reaper_toughness, 0.25, 4.0) } != 0 {
            changed = true;
        }
        if unsafe { sf(ctx, cstr("News Helicopters").as_ptr(), &mut cfg.news_helicopters, 0.0, 3.0) } != 0 {
            cfg.news_helicopters = cfg.news_helicopters.round();
            changed = true;
        }
        if unsafe { sf(ctx, cstr("Military Aircraft").as_ptr(), &mut cfg.military_aircraft, 0.0, 6.0) } != 0 {
            cfg.military_aircraft = cfg.military_aircraft.round();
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
        // Outer haze 3.4x (was 7.2x): the wide flat red disc swamped the projectors
        let mult = 3.4 * (1.0 - t).powf(1.85) + 0.42;
        let rad = (core_r_px * mult).clamp(2.0, 160.0);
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
            // Shorter, fainter streak (was 18x core, up to 48% of the screen)
            let full_w = (core_r_px * 8.0).clamp(30.0, d.viewport_width * 0.22);
            // Soft cool blue-violet outer horizontal streak (iconic ME3 camera lens flare)
            for pass in 0..5usize {
                let f = (pass as f32) / 4.0;
                let hw = full_w * (1.0 - 0.55 * f);
                let th = ((1.0 - 0.72 * f) * core_r_px * 0.75).clamp(1.2, 24.0);
                let a = (0.022 + 0.028 * f) * inten;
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

/// The glow outside the self-lit rods, after ME3's beam (Reaper_Beam_Attack): a wispy deep red glow
/// about 1.9x the rod's width (BeamMAT02, 300 vs the body's 160, HDR (2, 0.05, 0.02)) and a faint
/// aura about 5x its width (ReaperBeam_Secondary, 800 wide) that swells outward and fades in, over
/// and over, as ME3's staggered secondary emitters do (lives 1, 0.7, 0.5 s, growing 1.5x).
unsafe fn draw_beam_glow_me3(d: &ViseDrawApiV1, ax: f32, ay: f32, bx: f32, by: f32, rod_px: f32, clock_t: f32, seed: f32) {
    let Some(line) = d.draw_line else { return };
    // Close to the camera the rod is wide on screen: keep the glow from becoming a red slab. It still reaches past
    // the rod's edges, which would look like a pipe's without it.
    let near = ((rod_px - 10.0) / 40.0).clamp(0.0, 1.0);
    let fade = 1.0 - 0.6 * near;

    // Aura: two staggered swells
    for (period, offset) in [(0.7f32, 0.0f32), (1.0, 0.37)] {
        let t = ((clock_t + offset + seed * 0.21) / period).fract();
        let grow = 1.0 + 0.5 * t;
        let ramp = t * t * (3.0 - 2.0 * t) * (1.0 - t * t * t * t);
        let w = (rod_px * 5.0 * grow).clamp(6.0, 260.0f32.max(rod_px * 3.0));
        for i in 0..3usize {
            let f = (i + 1) as f32 / 3.0;
            unsafe { line(d.ctx, ax, ay, bx, by, 1.0, 0.03, 0.02, 0.022 * ramp * fade, w * f) };
        }
    }
    // Wispy glow
    const GLOW: usize = 5;
    for i in 0..GLOW {
        let f = i as f32 / (GLOW - 1) as f32; // 0 = widest
        let w = (rod_px * (1.9 - 0.8 * f)).max(3.0);
        unsafe { line(d.ctx, ax, ay, bx, by, 1.0, 0.035 + 0.05 * f, 0.02 + 0.03 * f, (0.045 + 0.03 * f) * fade, w) };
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
    rods_3d: bool,
    scale: f32,
    beam_r_m: f32,
    clock_t: f32,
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

    // Drawn in pieces so the width follows perspective along the beam: thick where it passes near
    // the camera, thin far away. 1/distance is interpolated linearly in screen space (exact for
    // depth under perspective). Falls back to the average distance if the ends weren't filled in.
    let (inv0, inv1) = if s.start_inv_d > 0.0 && s.end_inv_d > 0.0 {
        (s.start_inv_d, s.end_inv_d)
    } else {
        let v = 1.0 / s.avg_dist_m.max(12.0);
        (v, v)
    };
    let len_px = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
    let pieces = ((len_px / 40.0).ceil() as usize).clamp(1, 24);

    // 14 overlapping passes from a feathered crimson aura down to a white-pink core. The aura
    // narrows (relative to the core) as the core widens, so a beam passing the camera stays a
    // beam instead of a wide red slab.
    const PASSES: usize = 14;
    for p in 0..pieces {
        let u0 = p as f32 / pieces as f32;
        let u1 = (p + 1) as f32 / pieces as f32;
        // Pieces abut exactly: they're collinear, so butt ends leave no seam. (Overlapping them
        // drew the translucent aura twice there, which showed as red bars along the beam.)
        let (ua, ub) = (u0, u1);
        let (ax, ay) = (x0 + (x1 - x0) * ua, y0 + (y1 - y0) * ua);
        let (bx, by) = (x0 + (x1 - x0) * ub, y0 + (y1 - y0) * ub);
        let inv = inv0 + (inv1 - inv0) * (u0 + u1) * 0.5;
        if rods_3d {
            // The rods draw the body and core (ME3's texture); the overlay adds its glow and aura
            let rod_px = (2.0 * beam_r_m * s.width * inv * h * 0.95).clamp(1.5, 0.28 * h);
            unsafe { draw_beam_glow_me3(d, ax, ay, bx, by, rod_px, clock_t, scale) };
            continue;
        }
        // With the 3D rods (r 0.7 m x S) the glow is sized to the rod and kept tighter
        let core_m = if rods_3d { 1.0 } else { 1.35 };
        let core_px = (core_m * scale * inv * h * 0.95 * shimmer).clamp(2.2, 44.0);
        let near = ((core_px - 6.0) / 30.0).clamp(0.0, 1.0);
        let aura = if rods_3d { 6.0 } else { 9.0 } * (1.0 - 0.72 * near);
        let aura_alpha = 1.0 - 0.55 * near;
        // With the 3D rods drawing the core, the overlay keeps only the outer glow: no white core
        // passes, which would sit on top of foliage the rods are hidden by.
        let last_pass = if rods_3d { 8 } else { PASSES };
        let glow_alpha = if rods_3d { 0.7 } else { 1.0 };
        for i in 0..last_pass {
            let t = (i as f32) / ((PASSES - 1) as f32);
            let width_mult = aura * (1.0 - t).powf(1.95) + 0.85;
            let px_w = (core_px * width_mult).clamp(1.5, 150.0);
            let r = 1.0f32;
            let g = (0.04 + 0.94 * t.powf(2.5)).clamp(0.0, 1.0);
            let b = (0.09 + 0.89 * t.powf(2.3)).clamp(0.0, 1.0);
            let a = if i == PASSES - 1 {
                0.96
            } else {
                (0.030 + 0.088 * t.powf(1.65)).min(0.45) * aura_alpha * glow_alpha
            };
            unsafe { line(d.ctx, ax, ay, bx, by, r, g, b, a, px_w) };
        }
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

/// Harbinger's lens flare at one eye, as in Mass Effect 3: a soft amber halo round the white-hot eye
/// and a thin horizontal streak that tapers away. Like real flare, the streak keeps a minimum width
/// on screen and dims with distance instead of shrinking to nothing.
unsafe fn draw_eye_flare(d: &ViseDrawApiV1, e: &EyeGlow2D, w: f32, h: f32, scale: f32) {
    let (Some(line), Some(rect)) = (d.draw_line, d.draw_rect) else { return };
    let (cx, cy) = (e.sx * w, e.sy * h);
    let px_per_m = h * 0.95 / e.dist_m.max(60.0);
    let ui = h / 1440.0;
    let far = 1.0 / (1.0 + e.dist_m / (1500.0 * scale));

    let r = (1.0 * scale * px_per_m).clamp(1.5 * ui, 60.0 * ui);
    const DISCS: usize = 9;
    for i in 0..DISCS {
        let t = i as f32 / (DISCS - 1) as f32; // 0 = widest, faintest
        let rad = r * (0.7 + 2.3 * (1.0 - t).powf(1.5));
        let a = (0.03 + 0.30 * t * t) * e.glow;
        unsafe { rect(d.ctx, cx - rad, cy - rad, rad * 2.0, rad * 2.0, 1.0, 0.50 + 0.44 * t, 0.20 + 0.62 * t, a, rad) };
    }

    let half = (50.0 * scale * px_per_m).clamp(w * 0.07, w * 0.30);
    let thick = (0.45 * scale * px_per_m).clamp(1.6 * ui, 5.0 * ui);
    // Many faint passes, each shorter, thicker and whiter than the last, add up to a tapering streak
    const PASSES: usize = 16;
    for i in 0..PASSES {
        let t = i as f32 / PASSES as f32;
        let hw = half * (1.0 - t.sqrt());
        let a = (0.02 + 0.10 * t) * e.glow * (0.35 + 0.65 * far);
        let th = thick * (0.45 + 0.75 * t);
        unsafe { line(d.ctx, cx - hw, cy, cx + hw, cy, 1.0, 0.58 + 0.34 * t, 0.30 + 0.50 * t, a, th) };
    }
}

/// The flash where a beam leaves the muzzle, as in ME3's finale (Harbinger firing at the beam to
/// the Citadel): a wide orange bloom round a white-hot centre, a long tapering horizontal streak and
/// a faint four-point star. Sizes follow the muzzle's distance but keep a minimum on screen, so the
/// flash still reads from far off; the streak dims with distance like the eyes' flare.
unsafe fn draw_muzzle_flare(d: &ViseDrawApiV1, cx: f32, cy: f32, dist_m: f32, scale: f32, inten: f32) {
    let (Some(line), Some(rect)) = (d.draw_line, d.draw_rect) else { return };
    let (w, h) = (d.viewport_width, d.viewport_height);
    let inten = inten.clamp(0.0, 1.0);
    if inten <= 0.01 { return; }
    let ppm = h * 0.95 / dist_m.max(30.0);
    let ui = h / 1440.0;
    let far = 1.0 / (1.0 + dist_m / (1500.0 * scale));

    let r_out = (11.0 * scale * ppm).clamp(22.0 * ui, 300.0 * ui);
    let r_hot = (3.6 * scale * ppm).clamp(7.0 * ui, 110.0 * ui);
    let r_core = (1.3 * scale * ppm).clamp(3.0 * ui, 40.0 * ui);

    // Wide orange haze, densest near the middle
    const HAZE: usize = 10;
    for i in 0..HAZE {
        let t = i as f32 / (HAZE - 1) as f32;
        let rad = r_hot + (r_out - r_hot) * (1.0 - t).powf(1.6);
        let a = (0.025 + 0.06 * t) * inten;
        unsafe { rect(d.ctx, cx - rad, cy - rad, rad * 2.0, rad * 2.0, 1.0, 0.36 + 0.14 * t, 0.16 + 0.06 * t, a, rad) };
    }
    // Hot orange body fading to white
    const HOT: usize = 8;
    for i in 0..HOT {
        let t = i as f32 / (HOT - 1) as f32;
        let rad = r_core + (r_hot - r_core) * (1.0 - t).powf(1.4);
        let a = (0.06 + 0.22 * t * t) * inten;
        unsafe { rect(d.ctx, cx - rad, cy - rad, rad * 2.0, rad * 2.0, 1.0, 0.50 + 0.30 * t, 0.22 + 0.40 * t, a, rad) };
    }
    let rc = r_core * 0.8;
    unsafe { rect(d.ctx, cx - rc, cy - rc, rc * 2.0, rc * 2.0, 1.0, 0.95, 0.86, 0.95 * inten, rc) };

    // Long horizontal streak: many faint passes, each shorter, thicker and whiter than the last
    let half = (31.0 * scale * ppm).clamp(w * 0.09, w * 0.26);
    let thick = (0.9 * scale * ppm).clamp(2.0 * ui, 8.0 * ui);
    const PASSES: usize = 16;
    for i in 0..PASSES {
        let t = i as f32 / PASSES as f32;
        let hw = half * (1.0 - t.sqrt());
        let a = (0.03 + 0.12 * t) * inten * (0.4 + 0.6 * far);
        let th = thick * (0.45 + 0.75 * t);
        unsafe { line(d.ctx, cx - hw, cy, cx + hw, cy, 1.0, 0.60 + 0.30 * t, 0.32 + 0.45 * t, a, th) };
    }

    // Faint four-point star on the diagonals
    let arm = (4.8 * scale * ppm).clamp(10.0 * ui, 90.0 * ui);
    for (dx, dy) in [(1.0f32, 1.0f32), (1.0, -1.0)] {
        let (ex, ey) = (arm * dx * 0.7071, arm * dy * 0.7071);
        unsafe {
            line(d.ctx, cx - ex, cy - ey, cx + ex, cy + ey, 1.0, 0.55, 0.30, 0.10 * inten, 2.5 * ui);
            line(d.ctx, cx - ex * 0.6, cy - ey * 0.6, cx + ex * 0.6, cy + ey * 0.6, 1.0, 0.80, 0.60, 0.25 * inten, 1.2 * ui);
        }
    }
}

fn hash01(x: u32) -> f32 {
    let mut h = x.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h & 0x00FF_FFFF) as f32 / 16_777_215.0
}

/// A projector charging, after ME3's `Reaper_Beam_Attack_Charge`: the `Dot_Math` glow (a deep red
/// bloom that pulses, no white disc) and `Reaper_Electric` sprites (red electric crackle around the
/// muzzle, more and longer as the charge builds, fading in late). `glow` sizes the bloom (also the
/// afterburn once a beam stops); `crackle` (0..1 through the charge) drives the electricity.
/// Replaces the self-lit white-pink core balls, 2026-12-22.
unsafe fn draw_charge_me3(d: &ViseDrawApiV1, cx: f32, cy: f32, dist_m: f32, scale: f32, glow: f32, crackle: f32, clock_t: f32, seed: u32) {
    let (Some(line), Some(rect)) = (d.draw_line, d.draw_rect) else { return };
    let h = d.viewport_height;
    let glow = glow.clamp(0.0, 1.0);
    let crackle = crackle.clamp(0.0, 1.0);
    if glow <= 0.01 && crackle <= 0.01 { return; }
    let ppm = h * 0.95 / dist_m.max(30.0);
    let ui = h / 1440.0;
    let phase = hash01(seed.wrapping_mul(7919)) * 6.283;

    // Dot_Math: a red bloom that swells with the charge and pulses about 1.6 times a second
    let pulse = 0.78 + 0.22 * (clock_t * 10.0 + phase).sin();
    let r_out = (5.5 * scale * ppm * (0.55 + 0.45 * glow)).clamp(9.0 * ui, 220.0 * ui);
    const RINGS: usize = 9;
    for i in 0..RINGS {
        let t = i as f32 / (RINGS - 1) as f32;
        let rad = r_out * (1.0 - 0.86 * t);
        let a = (0.018 + 0.05 * t) * glow * pulse;
        unsafe { rect(d.ctx, cx - rad, cy - rad, rad * 2.0, rad * 2.0, 1.0, 0.08 + 0.30 * t * t, 0.05 + 0.14 * t * t, a, rad) };
    }
    let rc = r_out * 0.11;
    unsafe { rect(d.ctx, cx - rc, cy - rc, rc * 2.0, rc * 2.0, 1.0, 0.55, 0.38, 0.55 * glow * glow * pulse, rc) };

    // Reaper_Electric: jagged red arcs out from the muzzle, re-rolled 14 times a second
    if crackle <= 0.05 { return; }
    let fade = crackle.powf(1.5);
    let frame = (clock_t * 14.0) as u32;
    let n = 2 + (6.0 * crackle) as u32;
    for i in 0..n {
        let k = seed.wrapping_mul(1_000_003) ^ frame.wrapping_mul(131) ^ i.wrapping_mul(7_919);
        if hash01(k ^ 0xA5A5) < 0.3 { continue; } // flicker
        let ang = hash01(k) * 6.283;
        let (dx, dy) = (ang.cos(), ang.sin());
        let (px, py) = (-dy, dx);
        let len = ((4.5 + 3.5 * hash01(k ^ 0x51)) * scale * ppm * (0.6 + 0.8 * crackle)).clamp(8.0 * ui, 240.0 * ui);
        let r0 = len * 0.12;
        const SEGS: u32 = 5;
        let mut prev = (cx + dx * r0, cy + dy * r0);
        for j in 1..=SEGS {
            let f = j as f32 / SEGS as f32;
            let jit = if j == SEGS { 0.0 } else { (hash01(k ^ (j * 0x1F3)) - 0.5) * 0.36 * len };
            let along = r0 + (len - r0) * f;
            let p = (cx + dx * along + px * jit, cy + dy * along + py * jit);
            let a = fade * (1.0 - 0.6 * f);
            unsafe {
                line(d.ctx, prev.0, prev.1, p.0, p.1, 1.0, 0.07, 0.04, 0.28 * a, 3.2 * ui);
                line(d.ctx, prev.0, prev.1, p.0, p.1, 1.0, 0.45, 0.32, 0.60 * a, 1.2 * ui);
            }
            prev = p;
        }
    }
}

/// Where a beam lands: a red bloom about ten times as wide as the beam (`beam_r`, m) that gets hotter
/// towards the middle and has no edge anywhere. (A white-hot ball until 2026-12-24.)
unsafe fn draw_impact_bloom(d: &ViseDrawApiV1, cx: f32, cy: f32, dist_m: f32, beam_r: f32, clock_t: f32) {
    let Some(rect) = d.draw_rect else { return };
    let h = d.viewport_height;
    let ui = h / 1440.0;
    let pulse = 0.78 + 0.22 * (clock_t * 10.0).sin();
    let r_out = (9.8 * beam_r * h * 0.95 / dist_m.max(30.0)).clamp(9.0 * ui, 220.0 * ui);
    let disc = |rad: f32, g: f32, b: f32, a: f32| unsafe { rect(d.ctx, cx - rad, cy - rad, rad * 2.0, rad * 2.0, 1.0, g, b, a * pulse, rad) };
    const HAZE: usize = 9;
    for i in 0..HAZE {
        let t = i as f32 / (HAZE - 1) as f32;
        disc(r_out * (1.0 - 0.86 * t), 0.08 + 0.30 * t * t, 0.05 + 0.14 * t * t, 0.018 + 0.05 * t);
    }
    // Many faint discs, each a little smaller: together a hot middle
    const HOT: usize = 14;
    for i in 0..HOT {
        let t = i as f32 / (HOT - 1) as f32;
        disc(r_out * (0.34 * (1.0 - t).powf(1.3) + 0.015), 0.22 + 0.38 * t, 0.14 + 0.30 * t, 0.05 + 0.05 * t);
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

    for e in &fx.eyes {
        if e.glow > 0.01 && !in_minimap(e.sx, e.sy) {
            unsafe { draw_eye_flare(d, e, w, h, fx.scale) };
        }
    }

    let shimmer = 1.0 + 0.08 * (fx.clock_t * 41.0).sin() + 0.05 * (fx.clock_t * 79.0).cos();

    // 2. Each projector's Destroyer-style Gaussian crimson/white-pink beam + impact (LOS-tested!)
    for (k, s) in fx.beams.iter().enumerate() {
        if s.firing || s.prelock > 0.01 {
            if fx.rods_3d && !fx.glow_2d && s.firing { continue; }
            unsafe { draw_destroyer_beam(d, s, w, h, shimmer, s.prelock, s.firing, fx.rods_3d, fx.scale, fx.beam_r_m, fx.clock_t) };
            // Further visible stretches of the same beam (e.g. after it passes behind a leg)
            for seg in s.extra.iter().take(s.extra_count) {
                let mut part = *s;
                part.start_sx = seg.a[0];
                part.start_sy = seg.a[1];
                part.end_sx = seg.b[0];
                part.end_sy = seg.b[1];
                part.start_inv_d = seg.inv_a;
                part.end_inv_d = seg.inv_b;
                part.avg_dist_m = seg.avg_dist_m;
                unsafe { draw_destroyer_beam(d, &part, w, h, shimmer, s.prelock, s.firing, fx.rods_3d, fx.scale, fx.beam_r_m, fx.clock_t) };
            }
        }
        if s.firing && s.hit_visible && !in_minimap(s.hit_sx, s.hit_sy) {
            unsafe { draw_impact_bloom(d, s.hit_sx * w, s.hit_sy * h, s.hit_dist_m, fx.beam_r_m * s.width, fx.clock_t + 0.2 * k as f32) };
        }
    }

    // 3. Projector orbs (each with its own glow) + a short ME3 horizontal anamorphic streak
    for (k, s) in fx.beams.iter().enumerate() {
        if s.glow <= 0.01 || !s.proj_visible || in_minimap(s.proj_sx, s.proj_sy) { continue; }
        if s.firing && fx.muzzle_flare {
            let flicker = 0.93 + 0.07 * shimmer;
            unsafe { draw_muzzle_flare(d, s.proj_sx * w, s.proj_sy * h, s.proj_dist_m, fx.scale, s.glow * flicker) };
            continue;
        }
        if !s.firing {
            // Charging (or the afterburn once a beam stops): ME3's charge glow and crackle
            // (bigger for a charged shot, but not by its beam's full extra width)
            let scale = fx.scale * s.width.sqrt();
            unsafe { draw_charge_me3(d, s.proj_sx * w, s.proj_sy * h, s.proj_dist_m, scale, s.glow, s.charge, fx.clock_t, k as u32 + 1) };
            continue;
        }
        let world_r = fx.scale * s.width.sqrt() * if s.firing { 2.2 } else { 1.0 + 1.6 * s.glow };
        let r_px = ((world_r / s.proj_dist_m.max(12.0)) * h * 0.95 * shimmer).clamp(3.0, 40.0 * s.width.sqrt());
        unsafe { draw_gaussian_orb(d, s.proj_sx * w, s.proj_sy * h, r_px, s.glow, s.firing) };
    }
}

pub unsafe extern "C" fn on_hud(_user: *mut c_void, draw: *const ViseDrawApiV1) {
    if draw.is_null() { return; }
    let d = unsafe { &*draw };
    // Its page in the pause menu, and nothing else while that is up
    if pause_page::is_up() {
        pause_page::frame(d);
        return;
    }
    let shown = reaper::shown();
    let mut snaps = shown.reapers;
    // Glows underneath the banners
    for snap in &snaps {
        unsafe { draw_visual_fx(d, &snap.fx) };
    }
    if !config::current().show_hud {
        return;
    }
    let mut y = 22.0f32;
    if let Some(b) = shown.banner {
        let time = b.left_s.map(|s| s.max(0.0) as i32).map_or(String::new(), |s| format!("  |  {}:{:02}", s / 60, s % 60));
        // (Of several, only the nearest get a banner of their own)
        let more = snaps.len().saturating_sub(MOST_BANNERS);
        let more = if more > 0 { format!("  |  {} OUT", snaps.len()) } else { String::new() };
        y += unsafe { draw_heading(d, &format!("{}{more}{time}", b.text), y) } + 6.0;
        snaps.sort_by(|a, b| a.dist_m.total_cmp(&b.dist_m));
        snaps.truncate(MOST_BANNERS);
    }
    // How far down the military can bring them
    let helped = matches!(shown.support, crate::military::Support::Coming | crate::military::Support::Here);
    for snap in &snaps {
        y += unsafe { draw_banner(d, snap, helped, y) } + 6.0;
    }
}

/// Banners shown under an invasion's own.
const MOST_BANNERS: usize = 3;

/// An invasion's own line at height `y`; returns its height.
unsafe fn draw_heading(d: &ViseDrawApiV1, label: &str, y: f32) -> f32 {
    let (w, h) = (380.0f32, 30.0f32);
    let x = (d.viewport_width - w) * 0.5;
    if let Some(rect) = d.draw_rect {
        unsafe { rect(d.ctx, x, y, w, h, 0.42, 0.04, 0.05, 0.86, 4.0) };
    }
    if let Some(text) = d.draw_text {
        unsafe { text(d.ctx, x + w * 0.5, y + 6.0, ViseStrView::from_str(label), 1.0, 1.0, 0.95, 0.95, 1.0, VISE_TEXT_ALIGN_CENTER) };
    }
    h
}

/// One Reaper's threat banner at height `y`; returns its height. `helped`: the military is at it, so its health has a
/// mark where they can do no more.
unsafe fn draw_banner(d: &ViseDrawApiV1, snap: &HudSnapshot, helped: bool, y: f32) -> f32 {
    let w = 380.0f32;
    let beam_busy = !snap.beam_label.is_empty();
    // In a fight, and once it has been hurt: what is left of it
    let hurt = snap.health > 0.0 && (snap.in_fight || snap.health < 0.999);
    let row = if beam_busy { 52.0 } else { 36.0 };
    let h = if hurt { row + 10.0 } else { row };
    let x = (d.viewport_width - w) * 0.5;

    if let Some(rect) = d.draw_rect {
        unsafe { rect(d.ctx, x, y, w, h, 0.06, 0.02, 0.02, 0.78, 4.0) };
    }
    if let Some(outline) = d.draw_rect_outline {
        let (r, g, b) = if beam_busy {
            (1.0, 0.22, 0.28)
        } else {
            (0.65, 0.14, 0.14)
        };
        unsafe { outline(d.ctx, x, y, w, h, r, g, b, 0.9, 4.0, 1.5) };
    }
    if let Some(text) = d.draw_text {
        let state = if beam_busy {
            snap.beam_label
        } else if !snap.hunt_label.is_empty() {
            snap.hunt_label
        } else {
            snap.phase.label()
        };
        let label = format!("{}  |  {}  ({:.0} m)", snap.label, state, snap.dist_m);
        unsafe { text(d.ctx, x + w * 0.5, y + 9.0, ViseStrView::from_str(&label), 1.0, 0.96, 0.85, 0.85, 1.0, VISE_TEXT_ALIGN_CENTER) };
    }
    if beam_busy {
        if let Some(rect) = d.draw_rect {
            let bw = (w - 24.0) * snap.beam_progress.clamp(0.0, 1.0);
            unsafe { rect(d.ctx, x + 12.0, y + 34.0, w - 24.0, 8.0, 0.20, 0.05, 0.06, 0.85, 2.0) };
            unsafe { rect(d.ctx, x + 12.0, y + 34.0, bw, 8.0, 1.0, 0.28, 0.34, 0.95, 2.0) };
        }
    }
    if let Some(rect) = d.draw_rect.filter(|_| hurt) {
        let bw = (w - 24.0) * snap.health.clamp(0.0, 1.0);
        unsafe { rect(d.ctx, x + 12.0, y + row - 6.0, w - 24.0, 6.0, 0.16, 0.15, 0.15, 0.9, 2.0) };
        unsafe { rect(d.ctx, x + 12.0, y + row - 6.0, bw, 6.0, 0.93, 0.72, 0.30, 0.95, 2.0) };
        if helped {
            let at = x + 12.0 + (w - 24.0) * crate::fight::DOWN_AT;
            unsafe { rect(d.ctx, at - 1.0, y + row - 8.0, 2.0, 10.0, 0.95, 0.95, 0.98, 0.95, 0.0) };
        }
    }
    h
}

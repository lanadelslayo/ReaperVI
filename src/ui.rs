//! VISE Insert-menu tab (`register_ui`), Destroyer-style smooth Gaussian crimson/white-pink
//! laser bloom & crackling red lightning renderer, and compact Reaper threat HUD (`register_hud`).

use std::ffi::{CString, c_void};

use crate::config;
use crate::model::CLASSES;
use crate::reaper::{self, BeamStream2D, Command, EyeGlow2D, HudSnapshot, LIGHTNING_VERTS, LightningArc2D, Phase, VisualFxData};
use crate::vise_abi::{self, VISE_TEXT_ALIGN_CENTER, ViseDrawApiV1, ViseStrView};

fn cstr(s: &str) -> CString {
    CString::new(s).unwrap_or_else(|_| CString::new("").unwrap())
}

pub unsafe extern "C" fn on_ui(_user: *mut c_void) {
    let Some(b) = vise_abi::ui_bridge() else { return };
    let ctx = b.ctx;
    let snaps = reaper::snapshots();
    let mut cfg = config::current();
    let mut changed = false;

    for (i, snap) in snaps.iter().enumerate() {
        let c = &CLASSES[i];
        if let Some(f) = b.text {
            let mut line = format!("{} ({:.0} m)  |  {}", c.label, c.model.height_m, snap.phase.label());
            if snap.phase != Phase::Inactive {
                line += &format!(
                    "  |  Parts {}/{}  |  {:.0} m away, {:.0} m up",
                    snap.ready_parts, snap.total_parts, snap.dist_m, snap.altitude_m
                );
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
                ("Despawn", Command::Despawn),
            ]
            .into_iter()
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
    for s in &fx.beams {
        if s.firing || s.prelock > 0.01 {
            if fx.rods_3d && !fx.glow_2d && s.firing { continue; }
            unsafe { draw_destroyer_beam(d, s, w, h, shimmer, s.prelock, s.firing, fx.rods_3d, fx.scale) };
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
                unsafe { draw_destroyer_beam(d, &part, w, h, shimmer, s.prelock, s.firing, fx.rods_3d, fx.scale) };
            }
        }
        if s.firing && s.hit_visible && !in_minimap(s.hit_sx, s.hit_sy) {
            let hit_r = ((5.5 / s.hit_dist_m.max(12.0)) * h * 0.95 * shimmer).clamp(8.0, 72.0);
            unsafe { draw_gaussian_orb(d, s.hit_sx * w, s.hit_sy * h, hit_r, 0.95, false) };
        }
    }

    // 3. Projector orbs (each with its own glow) + a short ME3 horizontal anamorphic streak
    for s in &fx.beams {
        if s.glow <= 0.01 || !s.proj_visible || in_minimap(s.proj_sx, s.proj_sy) { continue; }
        let world_r = fx.scale * if s.firing { 2.2 } else { 1.0 + 1.6 * s.glow };
        let r_px = ((world_r / s.proj_dist_m.max(12.0)) * h * 0.95 * shimmer).clamp(3.0, 40.0);
        unsafe { draw_gaussian_orb(d, s.proj_sx * w, s.proj_sy * h, r_px, s.glow, s.firing) };
    }
}

pub unsafe extern "C" fn on_hud(_user: *mut c_void, draw: *const ViseDrawApiV1) {
    if draw.is_null() { return; }
    let d = unsafe { &*draw };
    let show_hud = config::current().show_hud;
    let mut y = 22.0f32;
    for snap in reaper::snapshots().iter().filter(|s| s.phase != Phase::Inactive) {
        // Glow underneath the banner
        unsafe { draw_visual_fx(d, &snap.fx) };
        if show_hud {
            y += unsafe { draw_banner(d, snap, y) } + 6.0;
        }
    }
}

/// One Reaper's threat banner at height `y`; returns its height.
unsafe fn draw_banner(d: &ViseDrawApiV1, snap: &HudSnapshot, y: f32) -> f32 {
    let w = 380.0f32;
    let beam_busy = !snap.beam_label.is_empty();
    let h = if beam_busy { 52.0 } else { 36.0 };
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
    h
}

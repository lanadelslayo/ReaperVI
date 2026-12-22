use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Debug)]
pub struct Config {
    pub hotkey_vk: i32,
    /// Spawns or despawns Harbinger (`hotkey_vk` is Sovereign's).
    pub hotkey_harbinger_vk: i32,
    /// Spawns or despawns the Destroyer.
    pub hotkey_destroyer_vk: i32,
    pub hover_clearance_m: f32,
    pub patrol_radius_m: f32,
    pub patrol_speed_mps: f32,
    pub beam_interval_s: f32,
    pub beam_enabled: bool,
    pub target_player: bool,
    pub storm_weather: bool,
    pub show_blip: bool,
    pub show_hud: bool,
    pub audio_volume: f32,
    pub follow_player_district: bool,
    /// Draw the beam as self-lit 3D rods (emissive shader: no scene lighting or weather, and the
    /// engine hides them behind legs, buildings and foliage). Ini key `beam_3d`; the older
    /// `beam_rods` key (lit rods, default off) is no longer read.
    pub beam_3d: bool,
    /// With `beam_3d`: also draw the soft 2D crimson glow around the rods. It's an overlay, so
    /// it can't be hidden by foliage as exactly as the rods are.
    pub beam_2d_glow: bool,
    /// The body parts are solid: vehicles, people and bullets hit them. Read when it spawns.
    pub solid_body: bool,
    /// Legs smash into buildings, feet land on low roofs, and it steers round towers.
    pub buildings: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hotkey_vk: 0x77, // F8
            hotkey_harbinger_vk: 0x72, // F3 (VODKA uses F5-F11)
            hotkey_destroyer_vk: 0x70, // F1
            hover_clearance_m: 0.0,
            patrol_radius_m: 320.0,
            patrol_speed_mps: 2.4,
            beam_interval_s: 20.0,
            beam_enabled: true,
            target_player: true,
            storm_weather: true,
            show_blip: true,
            show_hud: true,
            audio_volume: 1.0,
            follow_player_district: true,
            beam_3d: true,
            beam_2d_glow: true,
            solid_body: true,
            buildings: true,
        }
    }
}

static CFG_PATH: OnceLock<PathBuf> = OnceLock::new();
static CFG: OnceLock<Mutex<Config>> = OnceLock::new();

fn slot() -> &'static Mutex<Config> {
    CFG.get_or_init(|| Mutex::new(Config::default()))
}

pub fn current() -> Config {
    slot().lock().unwrap_or_else(|e| e.into_inner()).clone()
}

pub fn update<F: FnOnce(&mut Config)>(f: F) {
    let mut g = slot().lock().unwrap_or_else(|e| e.into_inner());
    f(&mut g);
}

/// A virtual-key code, decimal or `0x` hex.
fn parse_vk(v: &str) -> Option<i32> {
    match v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
        Some(hex) => i32::from_str_radix(hex, 16).ok(),
        None => v.parse().ok(),
    }
}

pub fn load_or_create(dir: &Path) -> Config {
    let path = dir.join("ReaperVI.ini");
    let _ = CFG_PATH.set(path.clone());
    let mut cfg = Config::default();
    if let Ok(text) = std::fs::read_to_string(&path) {
        for raw in text.lines() {
            let line = raw.split('#').next().unwrap_or("").trim();
            let Some((k, v)) = line.split_once('=') else { continue };
            let k = k.trim();
            let v = v.trim();
            match k {
                "hotkey_vk" => if let Some(n) = parse_vk(v) { cfg.hotkey_vk = n; },
                "hotkey_harbinger_vk" => if let Some(n) = parse_vk(v) { cfg.hotkey_harbinger_vk = n; },
                "hotkey_destroyer_vk" => if let Some(n) = parse_vk(v) { cfg.hotkey_destroyer_vk = n; },
                "hover_clearance_m" => if let Ok(n) = v.parse::<f32>() { cfg.hover_clearance_m = n.clamp(-15.0, 140.0); },
                "patrol_radius_m" => if let Ok(n) = v.parse::<f32>() { cfg.patrol_radius_m = n.clamp(120.0, 800.0); },
                "patrol_speed_mps" => if let Ok(n) = v.parse::<f32>() { cfg.patrol_speed_mps = n.clamp(0.6, 8.0); },
                "beam_interval_s" => if let Ok(n) = v.parse::<f32>() { cfg.beam_interval_s = n.clamp(6.0, 60.0); },
                "beam_enabled" => cfg.beam_enabled = v.eq_ignore_ascii_case("true") || v == "1",
                "target_player" => cfg.target_player = v.eq_ignore_ascii_case("true") || v == "1",
                "storm_weather" => cfg.storm_weather = v.eq_ignore_ascii_case("true") || v == "1",
                "show_blip" => cfg.show_blip = v.eq_ignore_ascii_case("true") || v == "1",
                "show_hud" => cfg.show_hud = v.eq_ignore_ascii_case("true") || v == "1",
                "audio_volume" => if let Ok(n) = v.parse::<f32>() { cfg.audio_volume = n.clamp(0.0, 2.5); },
                "follow_player_district" => cfg.follow_player_district = v.eq_ignore_ascii_case("true") || v == "1",
                "beam_3d" => cfg.beam_3d = v.eq_ignore_ascii_case("true") || v == "1",
                "beam_2d_glow" => cfg.beam_2d_glow = v.eq_ignore_ascii_case("true") || v == "1",
                "solid_body" => cfg.solid_body = v.eq_ignore_ascii_case("true") || v == "1",
                "buildings" => cfg.buildings = v.eq_ignore_ascii_case("true") || v == "1",
                _ => {}
            }
        }
    } else {
        save_to(&path, &cfg);
    }
    *slot().lock().unwrap_or_else(|e| e.into_inner()) = cfg.clone();
    cfg
}

pub fn save() {
    let cfg = current();
    if let Some(p) = CFG_PATH.get() {
        save_to(p, &cfg);
    }
}

fn save_to(path: &Path, c: &Config) {
    let content = format!(
        "# ReaperVI configuration\n\
hotkey_vk = {:#x}\n\
hotkey_harbinger_vk = {:#x}\n\
hotkey_destroyer_vk = {:#x}\n\
hover_clearance_m = {:.1}\n\
patrol_radius_m = {:.1}\n\
patrol_speed_mps = {:.1}\n\
beam_interval_s = {:.1}\n\
beam_enabled = {}\n\
target_player = {}\n\
storm_weather = {}\n\
show_blip = {}\n\
show_hud = {}\n\
audio_volume = {:.2}\n\
follow_player_district = {}\n\
beam_3d = {}\n\
beam_2d_glow = {}\n\
solid_body = {}\n\
buildings = {}\n",
        c.hotkey_vk,
        c.hotkey_harbinger_vk,
        c.hotkey_destroyer_vk,
        c.hover_clearance_m,
        c.patrol_radius_m,
        c.patrol_speed_mps,
        c.beam_interval_s,
        c.beam_enabled,
        c.target_player,
        c.storm_weather,
        c.show_blip,
        c.show_hud,
        c.audio_volume,
        c.follow_player_district,
        c.beam_3d,
        c.beam_2d_glow,
        c.solid_body,
        c.buildings,
    );
    let _ = std::fs::write(path, content);
}

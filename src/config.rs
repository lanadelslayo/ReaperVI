use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::{keys, log};

#[derive(Clone, Debug)]
pub struct Config {
    /// The keys that call each of them and send it away: virtual-key codes, 0 for none. By name in the file (`keys.rs`).
    pub hotkey_sovereign: i32,
    pub hotkey_harbinger: i32,
    pub hotkey_destroyer: i32,
    pub hover_clearance_m: f32,
    pub patrol_radius_m: f32,
    pub patrol_speed_mps: f32,
    pub beam_interval_s: f32,
    pub beam_enabled: bool,
    pub target_player: bool,
    pub storm_weather: bool,
    /// While the storm is in, the timecycle's `local_atmosphere_fog_density` (per metre) is held at
    /// most this (ReaperVI's storm has none of its own; clear sky's is about 0.00034). 0 leaves it.
    pub storm_fog_density: f32,
    /// While the storm is in, the share of the rain's fog that is kept (the murk that hid the
    /// Reapers in it): `local_atmosphere_rain_fog_intensity` and `..._rain_height_fog_intensity`
    /// are multiplied by this. 1 leaves them alone.
    pub storm_rain_fog_keep: f32,
    /// While the storm is in, `sky_scattering_aerosol_density_scale` (the far haze: about 1 in clear
    /// weather, up to 3.7 in the storm) is held at most this. 0 leaves it alone.
    pub storm_aerosol_max: f32,
    /// Once every Reaper has landed, the storm clears over this many seconds before the weather is
    /// the game's again (the haze hold fades out with it). 0 hands it back at once.
    pub storm_clear_s: f32,
    /// While a Reaper is out, the volumetric cloud layer (200-1,500 m in every weather) is raised to
    /// start `cloud_lift_margin_m` above the tallest one, so a 2 km Reaper isn't standing in the cloud.
    pub cloud_lift: bool,
    /// How far above the tallest Reaper out the cloud base is kept (m).
    pub cloud_lift_margin_m: f32,
    /// A Reaper spawned with its hotkey lands 300 m ahead at 320 m tall (scaled with its size), but
    /// no further than this (m). 0 for no limit.
    pub spawn_dist_max_m: f32,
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
    /// What their feet come down on or run into is crushed (`crush.rs`).
    pub crush: bool,
    /// They can be hurt: a Destroyer destroyed, the big two driven off (`fight.rs`).
    pub fight: bool,
    /// Multiplies what they can take. Counts from the next one that comes.
    pub reaper_toughness: f32,
    /// How many news helicopters come to film them (`news.rs`); 0 for none.
    pub news_helicopters: f32,
    /// The most aircraft of the military there are at once (`military.rs`); 0 for none.
    pub military_aircraft: f32,
    /// Parts that ride the same bone are attached to one of them, so far fewer are moved each frame.
    /// Read when it spawns.
    pub attach_parts: bool,
    /// Invasions (`invasion.rs`) start by themselves in free roam, `invasion_gap_min` to
    /// `invasion_gap_max` minutes of it apart. Each lasts `invasion_length` minutes from the last landing,
    /// with at most `invasion_most` Reapers out at once (fewer if the game can't take that many).
    pub invasions: bool,
    pub invasion_gap_min: f32,
    pub invasion_gap_max: f32,
    pub invasion_length: f32,
    pub invasion_most: f32,
    /// Logs where the plugin's time goes every 10 s (`perf.rs`). Read at start-up.
    pub perf_log: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hotkey_sovereign: 0x77, // F8
            hotkey_harbinger: 0x72, // F3 (VODKA uses F5-F11)
            hotkey_destroyer: 0x70, // F1
            hover_clearance_m: 0.0,
            patrol_radius_m: 320.0,
            patrol_speed_mps: 2.4,
            beam_interval_s: 20.0,
            beam_enabled: true,
            target_player: true,
            storm_weather: true,
            storm_fog_density: 0.0006,
            storm_rain_fog_keep: 0.15,
            storm_aerosol_max: 1.0,
            storm_clear_s: 120.0,
            spawn_dist_max_m: 1100.0,
            cloud_lift: true,
            cloud_lift_margin_m: 300.0,
            show_blip: true,
            show_hud: true,
            audio_volume: 1.0,
            follow_player_district: true,
            beam_3d: true,
            beam_2d_glow: true,
            solid_body: true,
            buildings: true,
            crush: true,
            fight: true,
            reaper_toughness: 1.0,
            news_helicopters: 2.0,
            military_aircraft: 4.0,
            attach_parts: true,
            invasions: true,
            invasion_gap_min: 20.0,
            invasion_gap_max: 45.0,
            invasion_length: 6.0,
            invasion_most: 5.0,
            perf_log: false,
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

/// The settings for the keys, and what they were called up to v0.11.0, when they took a virtual-key code.
const HOTKEYS: [(&str, &str); 3] = [
    ("hotkey_sovereign", "hotkey_vk"),
    ("hotkey_harbinger", "hotkey_harbinger_vk"),
    ("hotkey_destroyer", "hotkey_destroyer_vk"),
];
const KEYS_NOTE: &str = "# Keys go by name: F8, K, 5, Num5, PageUp, Home... None for no key. The README has them all.";

/// What a line of the file sets, and to what.
fn setting(line: &str) -> Option<(&str, &str)> {
    line.split('#').next()?.split_once('=').map(|(k, v)| (k.trim(), v.trim()))
}

/// The file with its keys by name: the old settings are renamed where they stand, and any that are missing are added,
/// so that they can be found. The rest stays as it is.
fn with_key_names(text: &str, default: &Config) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let at = |lines: &[String], key: &str| lines.iter().rposition(|l| setting(l).is_some_and(|(k, _)| k == key));
    if HOTKEYS.iter().all(|(new, old)| at(&lines, new).is_some() && at(&lines, old).is_none()) {
        return text.to_string();
    }
    let defaults = [default.hotkey_sovereign, default.hotkey_harbinger, default.hotkey_destroyer];
    // New ones go under the heading, if there is one, and then each under the one before it
    let mut next = lines.iter().take_while(|l| l.starts_with('#')).count();
    for ((new, old), default) in HOTKEYS.into_iter().zip(defaults) {
        if at(&lines, new).is_none() {
            let was = at(&lines, old);
            // (The last of two counts, as it did when it was read)
            // A number was a code, 0 for none. Nobody can have meant one of the first few, so those are the keys 1 to 9.
            let number = |v: &str| v.parse().ok().map(|n: i32| n.max(0)).filter(|n| !(1..=9).contains(n));
            let code = was.and_then(|i| setting(&lines[i])).and_then(|(_, v)| number(v).or_else(|| keys::code(v)));
            let line = format!("{new} = {}", keys::name(code.unwrap_or(default)));
            match was {
                Some(i) => lines[i] = lines[i].split_once('#').map_or(line.clone(), |(_, note)| format!("{line} #{note}")),
                None => lines.insert(next, line),
            }
        }
        lines.retain(|l| setting(l).is_none_or(|(k, _)| k != old));
        next = at(&lines, new).map_or(next, |i| i + 1);
    }
    if !lines.iter().any(|l| l == KEYS_NOTE) {
        let first = HOTKEYS.iter().filter_map(|(new, _)| lines.iter().position(|l| setting(l).is_some_and(|(k, _)| k == *new))).min();
        lines.insert(first.unwrap_or(0), KEYS_NOTE.to_string());
    }
    let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    lines.join(end) + end
}

/// The key `v` names, or the one there is now if there is no such key.
fn hotkey(setting: &str, v: &str, now: i32) -> i32 {
    keys::code(v).unwrap_or_else(|| {
        log::warn(&format!("ReaperVI.ini: no key is called \"{v}\", so {setting} stays {}. The README lists the names.", keys::name(now)));
        now
    })
}

/// What the file says goes over what is in `cfg`.
fn read_into(cfg: &mut Config, text: &str) {
    for (k, v) in text.lines().filter_map(setting) {
        match k {
            "hotkey_sovereign" => cfg.hotkey_sovereign = hotkey(k, v, cfg.hotkey_sovereign),
            "hotkey_harbinger" => cfg.hotkey_harbinger = hotkey(k, v, cfg.hotkey_harbinger),
            "hotkey_destroyer" => cfg.hotkey_destroyer = hotkey(k, v, cfg.hotkey_destroyer),
            "hover_clearance_m" => if let Ok(n) = v.parse::<f32>() { cfg.hover_clearance_m = n.clamp(-15.0, 140.0); },
            "patrol_radius_m" => if let Ok(n) = v.parse::<f32>() { cfg.patrol_radius_m = n.clamp(120.0, 800.0); },
            "patrol_speed_mps" => if let Ok(n) = v.parse::<f32>() { cfg.patrol_speed_mps = n.clamp(0.6, 8.0); },
            "beam_interval_s" => if let Ok(n) = v.parse::<f32>() { cfg.beam_interval_s = n.clamp(6.0, 60.0); },
            "beam_enabled" => cfg.beam_enabled = v.eq_ignore_ascii_case("true") || v == "1",
            "target_player" => cfg.target_player = v.eq_ignore_ascii_case("true") || v == "1",
            "storm_weather" => cfg.storm_weather = v.eq_ignore_ascii_case("true") || v == "1",
            "storm_fog_density" => if let Ok(n) = v.parse::<f32>() { cfg.storm_fog_density = n.clamp(0.0, 0.01); },
            "storm_rain_fog_keep" => if let Ok(n) = v.parse::<f32>() { cfg.storm_rain_fog_keep = n.clamp(0.0, 1.0); },
            "storm_aerosol_max" => if let Ok(n) = v.parse::<f32>() { cfg.storm_aerosol_max = n.clamp(0.0, 10.0); },
            "storm_clear_s" => if let Ok(n) = v.parse::<f32>() { cfg.storm_clear_s = n.clamp(0.0, 600.0); },
            "cloud_lift" => cfg.cloud_lift = v.eq_ignore_ascii_case("true") || v == "1",
            "cloud_lift_margin_m" => if let Ok(n) = v.parse::<f32>() { cfg.cloud_lift_margin_m = n.clamp(0.0, 3000.0); },
            "spawn_dist_max_m" => if let Ok(n) = v.parse::<f32>() { cfg.spawn_dist_max_m = n.clamp(0.0, 5000.0); },
            "show_blip" => cfg.show_blip = v.eq_ignore_ascii_case("true") || v == "1",
            "show_hud" => cfg.show_hud = v.eq_ignore_ascii_case("true") || v == "1",
            "audio_volume" => if let Ok(n) = v.parse::<f32>() { cfg.audio_volume = n.clamp(0.0, 2.5); },
            "follow_player_district" => cfg.follow_player_district = v.eq_ignore_ascii_case("true") || v == "1",
            "beam_3d" => cfg.beam_3d = v.eq_ignore_ascii_case("true") || v == "1",
            "beam_2d_glow" => cfg.beam_2d_glow = v.eq_ignore_ascii_case("true") || v == "1",
            "solid_body" => cfg.solid_body = v.eq_ignore_ascii_case("true") || v == "1",
            "buildings" => cfg.buildings = v.eq_ignore_ascii_case("true") || v == "1",
            "crush" => cfg.crush = v.eq_ignore_ascii_case("true") || v == "1",
            "fight" => cfg.fight = v.eq_ignore_ascii_case("true") || v == "1",
            "reaper_toughness" => if let Ok(n) = v.parse::<f32>() { cfg.reaper_toughness = n.clamp(0.1, 10.0); },
            "news_helicopters" => if let Ok(n) = v.parse::<f32>() { cfg.news_helicopters = n.clamp(0.0, crate::news::MOST as f32).round(); },
            "military_aircraft" => if let Ok(n) = v.parse::<f32>() { cfg.military_aircraft = n.clamp(0.0, crate::military::MOST as f32).round(); },
            "attach_parts" => cfg.attach_parts = v.eq_ignore_ascii_case("true") || v == "1",
            "invasions" => cfg.invasions = v.eq_ignore_ascii_case("true") || v == "1",
            "invasion_gap_min" => if let Ok(n) = v.parse::<f32>() { cfg.invasion_gap_min = n.clamp(1.0, 600.0); },
            "invasion_gap_max" => if let Ok(n) = v.parse::<f32>() { cfg.invasion_gap_max = n.clamp(1.0, 600.0); },
            "invasion_length" => if let Ok(n) = v.parse::<f32>() { cfg.invasion_length = n.clamp(1.0, 60.0); },
            "invasion_most" => if let Ok(n) = v.parse::<f32>() { cfg.invasion_most = n.clamp(1.0, 8.0); },
            "perf_log" => cfg.perf_log = v.eq_ignore_ascii_case("true") || v == "1",
            _ => {}
        }
    }
}

pub fn load_or_create(dir: &Path) -> Config {
    let path = dir.join("ReaperVI.ini");
    let _ = CFG_PATH.set(path.clone());
    let mut cfg = Config::default();
    if let Ok(was) = std::fs::read_to_string(&path) {
        let text = with_key_names(&was, &cfg);
        if text != was {
            match std::fs::write(&path, &text) {
                Ok(()) => log::info("ReaperVI.ini: the hotkeys go by name now, such as F8"),
                Err(e) => log::warn(&format!("ReaperVI.ini: couldn't write the hotkeys by name ({e}); they count all the same")),
            }
        }
        read_into(&mut cfg, &text);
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

/// Writes these settings to `ReaperVI.ini` and leaves the rest of the file as it is: what was only tried out in
/// the Insert menu isn't kept until it is saved there.
pub fn save_these(new: &[(&str, String)]) {
    static WRITING: Mutex<()> = Mutex::new(());
    let _one = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let Some(path) = CFG_PATH.get() else { return };
    let Ok(text) = std::fs::read_to_string(path) else { return };
    let text = new.iter().fold(text, |t, (key, value)| with_value(&t, key, value));
    let _ = std::fs::write(path, text);
}

fn with_value(text: &str, key: &str, value: &str) -> String {
    let mut found = false;
    let mut out = String::with_capacity(text.len() + 32);
    for line in text.lines() {
        if line.split('#').next().and_then(|l| l.split_once('=')).is_some_and(|(k, _)| k.trim() == key) {
            // (The last of two counts, so all of them change)
            let note = line.split_once('#').map_or(String::new(), |(_, n)| format!(" #{n}"));
            out += &format!("{key} = {value}{note}\n");
            found = true;
        } else {
            out += line;
            out.push('\n');
        }
    }
    if !found {
        out += &format!("{key} = {value}\n");
    }
    out
}

fn save_to(path: &Path, c: &Config) {
    let _ = std::fs::write(path, as_text(c));
}

pub fn as_text(c: &Config) -> String {
    format!(
        "# ReaperVI configuration\n\
{KEYS_NOTE}\n\
hotkey_sovereign = {}\n\
hotkey_harbinger = {}\n\
hotkey_destroyer = {}\n\
hover_clearance_m = {:.1}\n\
patrol_radius_m = {:.1}\n\
patrol_speed_mps = {:.1}\n\
beam_interval_s = {:.1}\n\
beam_enabled = {}\n\
target_player = {}\n\
storm_weather = {}\n\
storm_fog_density = {:.5}\n\
storm_rain_fog_keep = {:.2}\n\
storm_aerosol_max = {:.2}\n\
storm_clear_s = {:.0}\n\
spawn_dist_max_m = {:.0}\n\
cloud_lift = {}\n\
cloud_lift_margin_m = {:.0}\n\
show_blip = {}\n\
show_hud = {}\n\
audio_volume = {:.2}\n\
follow_player_district = {}\n\
beam_3d = {}\n\
beam_2d_glow = {}\n\
solid_body = {}\n\
buildings = {}\n\
crush = {}\n\
fight = {}\n\
reaper_toughness = {:.2}\n\
news_helicopters = {:.0}\n\
military_aircraft = {:.0}\n\
attach_parts = {}\n\
invasions = {}\n\
invasion_gap_min = {:.0}\n\
invasion_gap_max = {:.0}\n\
invasion_length = {:.0}\n\
invasion_most = {:.0}\n\
perf_log = {}\n",
        keys::name(c.hotkey_sovereign),
        keys::name(c.hotkey_harbinger),
        keys::name(c.hotkey_destroyer),
        c.hover_clearance_m,
        c.patrol_radius_m,
        c.patrol_speed_mps,
        c.beam_interval_s,
        c.beam_enabled,
        c.target_player,
        c.storm_weather,
        c.storm_fog_density,
        c.storm_rain_fog_keep,
        c.storm_aerosol_max,
        c.storm_clear_s,
        c.spawn_dist_max_m,
        c.cloud_lift,
        c.cloud_lift_margin_m,
        c.show_blip,
        c.show_hud,
        c.audio_volume,
        c.follow_player_district,
        c.beam_3d,
        c.beam_2d_glow,
        c.solid_body,
        c.buildings,
        c.crush,
        c.fight,
        c.reaper_toughness,
        c.news_helicopters,
        c.military_aircraft,
        c.attach_parts,
        c.invasions,
        c.invasion_gap_min,
        c.invasion_gap_max,
        c.invasion_length,
        c.invasion_most,
        c.perf_log,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_military_can_be_set() {
        let read = |v: &str| {
            let mut c = Config::default();
            read_into(&mut c, &format!("military_aircraft = {v}\n"));
            c.military_aircraft
        };
        assert_eq!(["0", "3", "9", "2.6", "-1", "lots"].map(read), [0.0, 3.0, 6.0, 3.0, 0.0, 4.0]);
        assert!(as_text(&Config::default()).contains("\nmilitary_aircraft = 4\n"));
    }

    #[test]
    fn old_keys_get_their_names() {
        let named = |text: &str| with_key_names(text, &Config::default());
        let keys = |s: &str, h: &str, d: &str| format!("{KEYS_NOTE}\nhotkey_sovereign = {s}\nhotkey_harbinger = {h}\nhotkey_destroyer = {d}\n");
        // From when there was only Sovereign, and as the last few versions wrote it
        assert_eq!(named("# ReaperVI configuration\nhotkey_vk = 0x77\nshow_hud = true\n"), format!("# ReaperVI configuration\n{}show_hud = true\n", keys("F8", "F3", "F1")));
        assert_eq!(named("hotkey_vk = 0x77\nhotkey_harbinger_vk = 0x24\nhotkey_destroyer_vk = 0x70\n"), keys("F8", "Home", "F1"));
        // Changed by hand: a plain number, none at all, a name under the old setting, a remark
        assert_eq!(named("hotkey_vk = 119\nhotkey_harbinger_vk = 0\nhotkey_destroyer_vk = k # mine\n"), keys("F8", "None", "K # mine"));
        // The new one counts if both are there, wherever they are, and the line ends stay
        let both = named("a = 1\r\nhotkey_harbinger_vk = 0x72\r\nhotkey_harbinger = F6\r\n");
        assert_eq!(both, format!("{KEYS_NOTE}\nhotkey_sovereign = F8\na = 1\nhotkey_harbinger = F6\nhotkey_destroyer = F1\n").replace('\n', "\r\n"));
        // Once done it is left alone, whatever is in it, and so is a file that is written new
        for text in [&both, "hotkey_destroyer = banana\nhotkey_harbinger=\n\n hotkey_sovereign = 5", &as_text(&Config::default())] {
            assert_eq!(&named(text), text);
        }
        assert!(as_text(&Config::default()).starts_with(&format!("# ReaperVI configuration\n{}hover", keys("F8", "F3", "F1"))));
        assert_eq!(["Home", "banana", "None"].map(|v| hotkey("hotkey_sovereign", v, 0x77)), [0x24, 0x77, 0]);
    }

    #[test]
    fn new_values_leave_the_rest_alone() {
        let ini = "# ReaperVI configuration\r\nhotkey_vk = 0x77\r\ninvasions = true # as I like it\r\nmine = 3\r\n";
        assert_eq!(with_value(ini, "invasions", "false"), "# ReaperVI configuration\nhotkey_vk = 0x77\ninvasions = false # as I like it\nmine = 3\n");
        assert_eq!(with_value("a = 1", "audio_volume", "1.2"), "a = 1\naudio_volume = 1.2\n");
        assert_eq!(with_value(ini, "military_aircraft", "0").lines().last(), Some("military_aircraft = 0"));
        // One that is commented out isn't it
        assert_eq!(with_value("# show_hud = true\n", "show_hud", "false"), "# show_hud = true\nshow_hud = false\n");
    }
}

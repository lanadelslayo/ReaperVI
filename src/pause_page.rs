//! ReaperVI's page in the game's pause menu, under "VISE Plugins".
//!
//! VISE lists the entry and holds the game's own menu still while the page is up. The page is drawn here, over
//! VISE's sidebar, and reads the keyboard, mouse and pads itself: VISE only passes on that something was pressed.
//! Settings take effect at once and are written to `ReaperVI.ini` when the page closes.

use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::config::{self, Config};
use crate::invasion::Stage;
use crate::log;
use crate::military::{self, Support};
use crate::model::{CLASS_COUNT, CLASSES};
use crate::pads;
use crate::reaper::{self, Command, Shown};
use crate::vise_abi::{
    HostPtr, VISE_OK, VISE_TEXT_ALIGN_CENTER, VISE_TEXT_ALIGN_LEFT, VISE_TEXT_ALIGN_RIGHT, ViseDrawApiV1, ViseHandle,
    VisePauseCommandV1, VisePauseEntryDescV1, ViseStrView,
};

enum Row {
    Invasion,
    /// Sends the military away, or brings it in.
    Military,
    /// One of `CLASSES`.
    Reaper(usize),
    Switch { key: &'static str, of: fn(&mut Config) -> &mut bool },
    Slider { key: &'static str, of: fn(&mut Config) -> &mut f32, range: [f32; 2], step: f32, say: fn(f32) -> String },
}

struct Line {
    /// The heading above it, if it is the first under one.
    head: &'static str,
    label: &'static str,
    about: &'static str,
    row: Row,
}

const fn switch(head: &'static str, label: &'static str, key: &'static str, of: fn(&mut Config) -> &mut bool, about: &'static str) -> Line {
    Line { head, label, about, row: Row::Switch { key, of } }
}

fn minutes(v: f32) -> String {
    format!("{v:.0} min")
}

const LINES: [Line; 22] = [
    Line { head: "REAPERS", label: "Sovereign", about: "", row: Row::Reaper(0) },
    Line { head: "", label: "Harbinger", about: "", row: Row::Reaper(1) },
    Line { head: "", label: "Destroyer", about: "", row: Row::Reaper(2) },
    Line { head: "INVASIONS", label: "Invasion", about: "", row: Row::Invasion },
    switch("", "Random invasions", "invasions", |c| &mut c.invasions, "Now and then the Reapers come by themselves in free roam. Never in a mission."),
    Line {
        head: "",
        label: "Shortest gap",
        about: "The least free roam between two invasions.",
        row: Row::Slider { key: "invasion_gap_min", of: |c| &mut c.invasion_gap_min, range: [5.0, 120.0], step: 5.0, say: minutes },
    },
    Line {
        head: "",
        label: "Longest gap",
        about: "The most free roam between two invasions.",
        row: Row::Slider { key: "invasion_gap_max", of: |c| &mut c.invasion_gap_max, range: [5.0, 180.0], step: 5.0, say: minutes },
    },
    Line {
        head: "",
        label: "Invasion length",
        about: "How long they stay once the last of them has landed.",
        row: Row::Slider { key: "invasion_length", of: |c| &mut c.invasion_length, range: [2.0, 30.0], step: 1.0, say: minutes },
    },
    Line {
        head: "",
        label: "Most Reapers at once",
        about: "Fewer come if the frame rate is low or the game has no room for more.",
        row: Row::Slider { key: "invasion_most", of: |c| &mut c.invasion_most, range: [1.0, 8.0], step: 1.0, say: |v| format!("{v:.0}") },
    },
    Line {
        head: "MILITARY",
        label: "Military support",
        about: "Aircraft attack the Reapers' armour. They come by themselves in a fight or an invasion.",
        row: Row::Military,
    },
    Line {
        head: "",
        label: "Aircraft",
        about: "The most there are at once. With a Destroyer alone it is half of that. They can be shot down.",
        row: Row::Slider { key: "military_aircraft", of: |c| &mut c.military_aircraft, range: [0.0, 6.0], step: 1.0, say: |v| if v < 0.5 { "None".into() } else { format!("{v:.0}") } },
    },
    switch("SETTINGS", "Reapers fire", "beam_enabled", |c| &mut c.beam_enabled, "They fire by themselves as they hunt."),
    Line {
        head: "",
        label: "Time between shots",
        about: "How long a Reaper waits before it fires again.",
        row: Row::Slider { key: "beam_interval_s", of: |c| &mut c.beam_interval_s, range: [6.0, 45.0], step: 1.0, say: |v| format!("{v:.0} s") },
    },
    switch("", "Storm", "storm_weather", |c| &mut c.storm_weather, "The weather turns when they arrive, and clears once they are down."),
    switch("", "Smash and avoid buildings", "buildings", |c| &mut c.buildings, "They steer round tall buildings and smash what their legs hit."),
    switch("", "Crush what they step on", "crush", |c| &mut c.crush, "Vehicles and people under their feet, you included."),
    switch("", "They can be hurt", "fight", |c| &mut c.fight, "Rockets and the like. Aim for where the beam comes from while it charges or fires."),
    Line {
        head: "",
        label: "Toughness",
        about: "How much they can take. Counts from the next Reaper that comes.",
        row: Row::Slider { key: "reaper_toughness", of: |c| &mut c.reaper_toughness, range: [0.25, 4.0], step: 0.25, say: |v| format!("{:.0}%", v * 100.0) },
    },
    Line {
        head: "",
        label: "News helicopters",
        about: "They come to film a Reaper once it has landed. They can be shot down.",
        row: Row::Slider { key: "news_helicopters", of: |c| &mut c.news_helicopters, range: [0.0, 3.0], step: 1.0, say: |v| if v < 0.5 { "None".into() } else { format!("{v:.0}") } },
    },
    switch("", "Solid bodies", "solid_body", |c| &mut c.solid_body, "You can crash into them. Counts from the next Reaper that comes."),
    switch("", "Status banner", "show_hud", |c| &mut c.show_hud, "The line at the top of the screen for each Reaper that is out."),
    Line {
        head: "",
        label: "Volume",
        about: "How loud the Reapers are.",
        row: Row::Slider { key: "audio_volume", of: |c| &mut c.audio_volume, range: [0.0, 2.0], step: 0.1, say: |v| format!("{:.0}%", v * 100.0) },
    },
];

/// What can be done with a Reaper of a class: first what Accept does unless another is picked.
fn deeds(class: usize, out: bool) -> &'static [(&'static str, Command)] {
    const CALL: [(&str, Command); 1] = [("Call", Command::SpawnPatrol)];
    const OUT: [(&str, Command); 4] =
        [("Send away", Command::Despawn), ("Fire", Command::TriggerBeam), ("Horn", Command::PlayHorn), ("Charged shot", Command::TriggerCharged)];
    match (out, CLASSES[class].charged.is_some()) {
        (false, _) => &CALL,
        (true, true) => &OUT,
        (true, false) => &OUT[..3],
    }
}

/// What a press asks of the plugin.
#[derive(Debug, PartialEq)]
enum Ask {
    Command(usize, Command),
    Invasion(bool),
    Military(bool),
}

/// The page while it is up.
struct Page {
    at: usize,
    /// Which of a class's `deeds` is picked.
    deed: [usize; CLASS_COUNT],
    /// What was just asked for, on this line. The game may only do it once it goes on.
    asked: Option<(usize, &'static str)>,
    /// A class that was called or sent away, until that shows: whether it was out then.
    waits: [Option<bool>; CLASS_COUNT],
    /// Settings that have been changed, by their name in the ini.
    changed: Vec<&'static str>,
    held: u32,
    mouse: [f32; 2],
    fresh: bool,
    repeat: u32,
    repeat_at: Instant,
    opened: Instant,
}

impl Page {
    fn new() -> Self {
        let now = Instant::now();
        Page {
            at: 0,
            deed: [0; CLASS_COUNT],
            asked: None,
            waits: [None; CLASS_COUNT],
            changed: Vec::new(),
            held: 0,
            mouse: [0.0; 2],
            fresh: true,
            repeat: 0,
            repeat_at: now,
            opened: now,
        }
    }

    /// Up and down.
    fn step(&mut self, by: isize) {
        self.at = (self.at as isize + by).rem_euclid(LINES.len() as isize) as usize;
        self.asked = None;
    }

    /// Left (-1), right (1) or Accept (0) on the line it is at.
    fn press(&mut self, by: i32, cfg: &mut Config, shown: &Shown) -> Option<Ask> {
        let line = &LINES[self.at];
        self.asked = None;
        match line.row {
            Row::Invasion if by == 0 => {
                let start = !invaded(shown);
                self.asked = Some((self.at, if start { "It starts when you close the menu." } else { "They leave when you close the menu." }));
                return Some(Ask::Invasion(start));
            }
            Row::Invasion => {}
            Row::Military => {
                let bring = military(cfg, shown).ok().filter(|_| by == 0)?;
                self.asked = Some((self.at, if bring { "They set off when you close the menu." } else { "They leave when you close the menu." }));
                return Some(Ask::Military(bring));
            }
            Row::Reaper(class) => {
                let out = is_out(shown, class);
                if self.waits[class] == Some(out) {
                    return None;
                }
                let all = deeds(class, out);
                let i = self.deed[class].min(all.len() - 1);
                if by != 0 {
                    self.deed[class] = (i as i32 + by).rem_euclid(all.len() as i32) as usize;
                    return None;
                }
                let cmd = all[i].1;
                self.asked = Some((
                    self.at,
                    match cmd {
                        Command::SpawnPatrol => "On its way. Close the menu to see it land.",
                        Command::Despawn => "It goes when you close the menu.",
                        _ => "It does when you close the menu, if it can.",
                    },
                ));
                if matches!(cmd, Command::SpawnPatrol | Command::Despawn) {
                    self.waits[class] = Some(out);
                    self.deed[class] = 0;
                }
                return Some(Ask::Command(class, cmd));
            }
            Row::Switch { key, of } => {
                let v = of(cfg);
                *v = match by {
                    0 => !*v,
                    by => by > 0,
                };
                self.change(key);
            }
            Row::Slider { key, of, range, step, .. } => {
                if by != 0 {
                    // (To the next whole step, wherever the ini had it)
                    let n = *of(cfg) / step;
                    let n = if by > 0 { (n + 0.01).floor() + 1.0 } else { (n - 0.01).ceil() - 1.0 };
                    *of(cfg) = (n * step).clamp(range[0], range[1]);
                    self.change(key);
                }
            }
        }
        None
    }

    fn change(&mut self, key: &'static str) {
        if !self.changed.contains(&key) {
            self.changed.push(key);
        }
    }

    /// The text at the foot of the page.
    fn about(&self, cfg: &Config, shown: &Shown) -> String {
        if let Some((_, text)) = self.asked.filter(|(at, _)| *at == self.at) {
            return text.into();
        }
        let line = &LINES[self.at];
        match line.row {
            Row::Invasion => {
                let s = reaper::invasion_state(shown.invasion);
                s[..1].to_uppercase() + &s[1..] + "."
            }
            Row::Reaper(class) => {
                let tall = CLASSES[class].model.height_m;
                match shown.reapers.iter().filter(|s| s.class == class).min_by(|a, b| a.dist_m.total_cmp(&b.dist_m)) {
                    Some(s) => {
                        let n = shown.reapers.iter().filter(|s| s.class == class).count();
                        let more = if n > 1 { format!(" {n} are out.") } else { String::new() };
                        format!("{tall:.0} m tall. {}, {:.0} m away.{more}", s.phase.label(), s.dist_m)
                    }
                    None => format!("{tall:.0} m tall. Not here."),
                }
            }
            Row::Military => military(cfg, shown).err().unwrap_or(line.about).into(),
            _ => line.about.into(),
        }
    }
}

/// Whether Accept would bring the military in (`true`) or send it away, or why it does nothing.
fn military(cfg: &Config, shown: &Shown) -> Result<bool, &'static str> {
    match shown.support {
        _ if shown.grounded => Err("They can't come: another mod has changed the part of the game that takes them away again."),
        Support::Coming | Support::Here => Ok(false),
        _ if shown.reapers.is_empty() => Err("There is no Reaper for them to attack."),
        _ if !cfg.fight => Err("They only come while \"They can be hurt\" is on."),
        _ if cfg.military_aircraft < 0.5 => Err("None are allowed: see \"Aircraft\" below."),
        Support::Nobody | Support::SentAway => Ok(true),
    }
}

fn is_out(shown: &Shown, class: usize) -> bool {
    shown.reapers.iter().any(|s| s.class == class)
}

fn invaded(shown: &Shown) -> bool {
    !matches!(shown.invasion, None | Some((Stage::Quiet { .. }, _)))
}

// ---- The look, as VISE draws its own list: sizes are for a screen 1,024 high ------------------------

const W: f32 = 516.0;
const LEFT: f32 = 31.0;
const TOP: f32 = 112.0;
const ROW_H: f32 = 30.0;
const HEAD_H: f32 = 28.0;
const ABOUT_Y: f32 = 886.0;
const FOOT_Y: f32 = 958.0;
/// The right part of a line, where its value is.
const VALUE_W: f32 = 190.0;
const REGULAR: i32 = 0;
const SEMIBOLD: i32 = 1;
const BOLD: i32 = 2;
const RED: [f32; 3] = [0.86, 0.17, 0.20];

/// How far down each line is.
fn tops() -> [f32; LINES.len()] {
    let mut y = TOP;
    std::array::from_fn(|i| {
        if !LINES[i].head.is_empty() {
            y += HEAD_H;
        }
        y += ROW_H;
        y - ROW_H
    })
}

/// Which line a point is on, and whether left (-1), right (1) or neither side of its value.
fn under(mouse: [f32; 2], s: f32) -> Option<(usize, i32)> {
    let [x, y] = mouse.map(|v| v / s);
    if !(LEFT..W - LEFT).contains(&x) {
        return None;
    }
    let i = tops().iter().position(|&t| (t..t + ROW_H).contains(&y))?;
    let mid = W - LEFT - VALUE_W * 0.5;
    let side = if x < W - LEFT - VALUE_W { 0 } else if x < mid { -1 } else { 1 };
    Some((i, side))
}

struct Brush<'a> {
    d: &'a ViseDrawApiV1,
    s: f32,
    a: f32,
}

impl Brush<'_> {
    fn text(&self, x: f32, y: f32, text: &str, px: f32, weight: i32, c: [f32; 3], align: i32) {
        if let Some(f) = self.d.draw_text_px {
            let px = (px * self.s).round().max(1.0);
            unsafe { f(self.d.ctx, x * self.s, y * self.s, ViseStrView::from_str(text), px, weight, c[0], c[1], c[2], self.a, align) };
        }
    }
    fn width(&self, text: &str, px: f32) -> f32 {
        let (mut w, mut h) = (0.0f32, 0.0f32);
        if let Some(f) = self.d.measure_text_px {
            unsafe { f(self.d.ctx, ViseStrView::from_str(text), px * self.s, REGULAR, &mut w, &mut h) };
        }
        if w > 0.0 { w / self.s } else { text.chars().count() as f32 * px * 0.52 }
    }
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: [f32; 3], a: f32, round: f32) {
        if let Some(f) = self.d.draw_rect {
            let s = self.s;
            unsafe { f(self.d.ctx, x * s, y * s, w * s, h * s, c[0], c[1], c[2], a * self.a, round * s) };
        }
    }
    /// Left to right.
    fn fade(&self, x: f32, y: f32, w: f32, h: f32, from: ([f32; 3], f32), to: ([f32; 3], f32)) {
        if let Some(f) = self.d.draw_rect_gradient {
            let (s, (c, a), (e, b)) = (self.s, from, to);
            unsafe { f(self.d.ctx, x * s, y * s, w * s, h * s, c[0], c[1], c[2], a * self.a, e[0], e[1], e[2], b * self.a, 0) };
        }
    }
}

fn paint(d: &ViseDrawApiV1, page: &Page, cfg: &mut Config, shown: &Shown) {
    let ease = 1.0 - (1.0 - (page.opened.elapsed().as_secs_f32() / 0.14).min(1.0)).powi(3);
    let b = Brush { d, s: d.viewport_height / 1024.0, a: ease };
    let (white, grey, dark) = ([0.96, 0.96, 0.98], [0.68, 0.68, 0.74], [0.07, 0.07, 0.10]);
    // VISE draws the same column under every page of a plugin. Again here, so the page never lacks it
    let column = [32.0 / 255.0, 32.0 / 255.0, 44.0 / 255.0];
    Brush { d, s: b.s, a: 1.0 }.rect(0.0, 0.0, W, 1024.0, column, 1.0, 0.0);
    let right = W - LEFT;
    b.text(LEFT + 2.0, 41.0, "REAPERVI", 42.0, BOLD, white, VISE_TEXT_ALIGN_LEFT);
    b.fade(LEFT, 103.0, right - LEFT, 1.5, ([1.0; 3], 0.28), ([1.0; 3], 0.08));
    for (i, (line, y)) in LINES.iter().zip(tops()).enumerate() {
        if !line.head.is_empty() {
            b.text(LEFT + 10.0, y - 21.0, line.head, 14.0, BOLD, [0.93, 0.36, 0.38], VISE_TEXT_ALIGN_LEFT);
        }
        let on = i == page.at;
        if on {
            let hi = 249.0 / 255.0;
            let split = (right - LEFT) * 0.45;
            b.rect(LEFT, y, split, ROW_H - 1.0, [hi; 3], 1.0, 0.0);
            b.fade(LEFT + split, y, right - LEFT - split, ROW_H - 1.0, ([hi; 3], 1.0), ([0.62, 0.62, 0.66], 1.0));
        }
        let (ink, value_ink) = if on { (dark, dark) } else { (white, grey) };
        b.text(LEFT + 10.0, y + 5.0, line.label, 20.0, SEMIBOLD, ink, VISE_TEXT_ALIGN_LEFT);
        // What can be stepped through shows it on the line you are at
        let steps = |text: String| if on { format!("<  {text}  >") } else { text };
        let value = match line.row {
            Row::Switch { of, .. } => {
                let v = *of(cfg);
                let (w, h, x) = (42.0, 20.0, right - 52.0);
                let y = y + (ROW_H - 1.0 - h) * 0.5;
                b.rect(x, y, w, h, if v { RED } else if on { [0.45, 0.45, 0.50] } else { [0.30, 0.30, 0.36] }, 1.0, h * 0.5);
                let knob = h - 6.0;
                b.rect(if v { x + w - knob - 3.0 } else { x + 3.0 }, y + 3.0, knob, knob, white, 1.0, knob * 0.5);
                continue;
            }
            Row::Slider { of, say, .. } => steps(say(*of(cfg))),
            Row::Invasion => if invaded(shown) { "End".into() } else { "Start".into() },
            Row::Military => match military(cfg, shown) {
                Ok(true) => "Bring in".into(),
                Ok(false) => "Send away".into(),
                Err(_) => "-".into(),
            },
            Row::Reaper(class) => {
                let out = is_out(shown, class);
                let all = deeds(class, out);
                match page.waits[class] {
                    Some(was) if was == out => if out { "Leaving".into() } else { "Coming".into() },
                    _ if all.len() > 1 => steps(all[page.deed[class].min(all.len() - 1)].0.into()),
                    _ => all[0].0.into(),
                }
            }
        };
        b.text(right - 10.0, y + 6.0, &value, 18.0, SEMIBOLD, value_ink, VISE_TEXT_ALIGN_RIGHT);
    }
    for (i, text) in wrap(&page.about(cfg, shown), right - LEFT - 12.0, |t| b.width(t, 17.0)).iter().take(2).enumerate() {
        b.text(LEFT + 6.0, ABOUT_Y + 23.0 * i as f32, text, 17.0, REGULAR, [0.84, 0.84, 0.89], VISE_TEXT_ALIGN_LEFT);
    }
    b.fade(LEFT, 941.0, right - LEFT, 1.5, ([1.0; 3], 0.28), ([1.0; 3], 0.08));
    // What the keys do here: on a pad's own names if one was used last
    let mut x = right;
    let hint = |x: &mut f32, key: &str, what: &str| {
        *x -= b.width(what, 16.0) + 4.0;
        b.text(*x, FOOT_Y + 2.0, what, 16.0, SEMIBOLD, white, VISE_TEXT_ALIGN_LEFT);
        let w = b.width(key, 13.0) + 16.0;
        *x -= w + 7.0;
        b.rect(*x, FOOT_Y, w, 22.0, white, 1.0, 4.0);
        b.text(*x + w * 0.5, FOOT_Y + 3.0, key, 13.0, BOLD, dark, VISE_TEXT_ALIGN_CENTER);
        *x -= 14.0;
    };
    let pad = pads::last_was_a_pad();
    hint(&mut x, if pad { "B" } else { "ESC" }, "Back");
    match LINES[page.at].row {
        Row::Slider { .. } => hint(&mut x, if pad { "D-PAD" } else { "A / D" }, "Change"),
        Row::Switch { .. } => hint(&mut x, if pad { "A" } else { "ENTER" }, "Switch"),
        Row::Reaper(class) if is_out(shown, class) => {
            hint(&mut x, if pad { "A" } else { "ENTER" }, "Do it");
            hint(&mut x, if pad { "D-PAD" } else { "A / D" }, "Pick");
        }
        _ => hint(&mut x, if pad { "A" } else { "ENTER" }, "Do it"),
    }
}

/// Breaks a text into lines no wider than `most`.
fn wrap(text: &str, most: f32, width: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split(' ') {
        match lines.last_mut() {
            Some(l) if width(&format!("{l} {word}")) <= most => {
                l.push(' ');
                l.push_str(word);
            }
            _ => lines.push(word.into()),
        }
    }
    lines
}

// ---- With VISE --------------------------------------------------------------------------------------

static ENTRY: Mutex<Option<(HostPtr, ViseHandle)>> = Mutex::new(None);
static PAGE: Mutex<Option<Page>> = Mutex::new(None);
/// Whether there is a `PAGE`, for the game's thread, which mustn't wait for the overlay's.
static UP: AtomicBool = AtomicBool::new(false);

/// Accept on the entry in the list.
unsafe extern "C" fn on_select(_user: *mut c_void, entry: ViseHandle) -> i32 {
    let Some((host, _)) = *ENTRY.lock().unwrap_or_else(|e| e.into_inner()) else { return 1 };
    let rc = host.pause_page_active(entry, true);
    if rc == VISE_OK {
        *PAGE.lock().unwrap_or_else(|e| e.into_inner()) = Some(Page::new());
        UP.store(true, Ordering::Release);
    } else {
        log::warn(&format!("pause menu: VISE didn't open the page ({rc})"));
    }
    1
}

/// Anything pressed in the game's menu. None of it is for the game while the page is up.
unsafe extern "C" fn on_command(_user: *mut c_void, _entry: ViseHandle, _command: *const VisePauseCommandV1) -> i32 {
    UP.load(Ordering::Acquire) as i32
}

/// Adds the entry. Without it (an older VISE, or no overlay) all of this is still in the Insert menu.
pub fn register(host: HostPtr) {
    if !host.supports_abi_1_10() || !host.has_capability("pause_menu") || !host.has_capability("overlay_draw") {
        log::info("pause menu: this VISE has no page for plugins there (it takes 0.9.8)");
        return;
    }
    let desc = VisePauseEntryDescV1::new("ReaperVI", on_select, on_command);
    match host.register_pause_entry(&desc) {
        Ok(handle) => {
            *ENTRY.lock().unwrap_or_else(|e| e.into_inner()) = Some((host, handle));
            log::info("pause menu: ReaperVI is under VISE Plugins");
        }
        Err(rc) => log::warn(&format!("pause menu: VISE didn't take the entry ({rc})")),
    }
}

pub fn unregister() {
    UP.store(false, Ordering::Release);
    if let Some(page) = PAGE.lock().unwrap_or_else(|e| e.into_inner()).take() {
        config::save_these(&values(&page.changed));
    }
    let entry = ENTRY.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some((host, handle)) = entry {
        host.unregister_pause_entry(handle);
    }
}

pub fn is_up() -> bool {
    UP.load(Ordering::Acquire)
}

/// The settings by these names, as the ini has them.
fn values(keys: &[&'static str]) -> Vec<(&'static str, String)> {
    let mut cfg = config::current();
    LINES
        .iter()
        .filter_map(|l| match l.row {
            Row::Switch { key, of } => Some((key, of(&mut cfg).to_string())),
            Row::Slider { key, of, .. } => Some((key, format!("{:.2}", *of(&mut cfg)))),
            _ => None,
        })
        .filter(|(key, _)| keys.contains(key))
        .collect()
}

/// Once a frame, on the overlay's thread.
pub fn frame(d: &ViseDrawApiV1) {
    if !is_up() || !d.has_page_drawing() || d.viewport_height <= 0.0 {
        return;
    }
    let input = pads::read(d.viewport_width, d.viewport_height);
    let shown = reaper::shown();
    let mut cfg = config::current();
    let (mut asks, mut back, mut changed) = (Vec::new(), false, Vec::new());
    {
        let mut slot = PAGE.lock().unwrap_or_else(|e| e.into_inner());
        let Some(page) = slot.as_mut() else { return };
        for (class, w) in page.waits.iter_mut().enumerate() {
            if w.is_some_and(|was| was != is_out(&shown, class)) {
                *w = None;
            }
        }
        // (What opened the page may still be down)
        if page.fresh {
            (page.fresh, page.held, page.mouse) = (false, input.held, input.mouse);
        }
        let mut pressed = input.held & !page.held;
        page.held = input.held;
        let ways = input.held & (pads::UP | pads::DOWN | pads::LEFT | pads::RIGHT);
        let now = Instant::now();
        if ways != page.repeat {
            (page.repeat, page.repeat_at) = (ways, now + Duration::from_millis(320));
        } else if ways != 0 && now >= page.repeat_at {
            pressed |= ways;
            page.repeat_at = now + Duration::from_millis(90);
        }
        let s = d.viewport_height / 1024.0;
        let moved = std::mem::replace(&mut page.mouse, input.mouse) != input.mouse;
        let click = pressed & pads::CLICK != 0;
        let spot = if moved || click { under(input.mouse, s) } else { None };
        if let Some((i, _)) = spot.filter(|&(i, _)| i != page.at) {
            page.at = i;
            page.asked = None;
        }
        if pressed & pads::BACK != 0 || (click && input.mouse[0] > W * s) {
            back = true;
        } else if let (true, Some((_, side))) = (click, spot) {
            // A click on a value steps it, anywhere else on the line is Accept. A switch has only that
            let by = if matches!(LINES[page.at].row, Row::Switch { .. } | Row::Invasion | Row::Military) { 0 } else { side };
            asks.extend(page.press(by, &mut cfg, &shown));
        } else if pressed & pads::ACCEPT != 0 {
            asks.extend(page.press(0, &mut cfg, &shown));
        } else if pressed & pads::UP != 0 {
            page.step(-1);
        } else if pressed & pads::DOWN != 0 {
            page.step(1);
        } else if pressed & pads::LEFT != 0 {
            asks.extend(page.press(-1, &mut cfg, &shown));
        } else if pressed & pads::RIGHT != 0 {
            asks.extend(page.press(1, &mut cfg, &shown));
        }
        for l in LINES.iter() {
            // Only what this page has changed, so nothing the Insert menu does at the same moment is undone
            match l.row {
                Row::Switch { key, of } if page.changed.contains(&key) => config::update(|c| *of(c) = *of(&mut cfg)),
                Row::Slider { key, of, .. } if page.changed.contains(&key) => config::update(|c| *of(c) = *of(&mut cfg)),
                _ => {}
            }
        }
        if back {
            changed = std::mem::take(&mut page.changed);
            *slot = None;
            UP.store(false, Ordering::Release);
        } else {
            paint(d, page, &mut cfg, &shown);
        }
    }
    for ask in asks {
        match ask {
            Ask::Command(class, cmd) => {
                // (The tick may hold the Reapers for a while; the picture shouldn't wait for it)
                std::thread::spawn(move || reaper::push_command(class, cmd));
            }
            Ask::Invasion(start) => {
                std::thread::spawn(move || reaper::ask_invasion(start));
            }
            Ask::Military(bring) => military::ask(bring),
        }
    }
    if back {
        if !changed.is_empty() {
            let new = values(&changed);
            std::thread::spawn(move || {
                config::save_these(&new);
                let all: Vec<String> = new.iter().map(|(k, v)| format!("{k} = {v}")).collect();
                log::info(&format!("pause menu: saved {}", all.join(", ")));
            });
        }
        let entry = *ENTRY.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((host, handle)) = entry {
            host.return_to_pause_entry(handle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reaper::{HudSnapshot, Phase};

    fn out(classes: &[usize]) -> Shown {
        let one = |&class: &usize| HudSnapshot { class, phase: Phase::Patrol, ..Default::default() };
        Shown { reapers: classes.iter().map(one).collect(), ..Default::default() }
    }

    fn at(label: &str) -> Page {
        let mut p = Page::new();
        p.at = LINES.iter().position(|l| l.label == label).unwrap();
        p
    }

    #[test]
    fn the_page_fits_and_the_mouse_finds_its_lines() {
        let t = tops();
        assert!(t[LINES.len() - 1] + ROW_H <= ABOUT_Y, "{t:?}");
        for (i, y) in t.iter().enumerate() {
            let y = (y + ROW_H * 0.5) * 1.5;
            assert_eq!(under([LEFT * 1.5 + 9.0, y], 1.5), Some((i, 0)));
            assert_eq!(under([(W - LEFT - VALUE_W + 9.0) * 1.5, y], 1.5), Some((i, -1)));
            assert_eq!(under([(W - LEFT - 9.0) * 1.5, y], 1.5), Some((i, 1)));
        }
        assert_eq!(under([W * 1.5 + 5.0, 400.0], 1.5), None);
        // The classes are the ones it names
        for l in &LINES {
            if let Row::Reaper(class) = l.row {
                assert!(CLASSES[class].label.contains(&l.label.to_uppercase()), "{} {}", CLASSES[class].label, l.label);
            }
        }
    }

    #[test]
    fn settings_change_and_are_named_as_in_the_ini() {
        let mut cfg = Config::default();
        let none = out(&[]);
        let mut p = at("Shortest gap");
        cfg.invasion_gap_min = 21.0;
        p.press(1, &mut cfg, &none);
        assert_eq!(cfg.invasion_gap_min, 25.0);
        p.press(-1, &mut cfg, &none);
        p.press(-1, &mut cfg, &none);
        assert_eq!(cfg.invasion_gap_min, 15.0);
        for _ in 0..9 {
            p.press(-1, &mut cfg, &none);
        }
        assert_eq!(cfg.invasion_gap_min, 5.0);
        p.press(0, &mut cfg, &none);
        assert_eq!((cfg.invasion_gap_min, p.changed.len()), (5.0, 1));
        let mut p = at("Volume");
        for v in [1.1f32, 1.2, 1.3, 1.4] {
            p.press(1, &mut cfg, &none);
            assert!((cfg.audio_volume - v).abs() < 1e-3, "{}", cfg.audio_volume);
        }
        let mut p = at("Storm");
        p.press(0, &mut cfg, &none);
        assert!(!cfg.storm_weather);
        p.press(1, &mut cfg, &none);
        p.press(1, &mut cfg, &none);
        assert!(cfg.storm_weather);
        assert_eq!(p.changed, ["storm_weather"]);
        // Every name is one the ini has
        let all: Vec<_> = LINES.iter().filter_map(|l| match l.row { Row::Switch { key, .. } | Row::Slider { key, .. } => Some(key), _ => None }).collect();
        assert_eq!(values(&all).len(), all.len());
        let ini = config::as_text(&Config::default());
        for key in all {
            assert!(ini.lines().any(|l| l.starts_with(&format!("{key} = "))), "{key}");
        }
    }

    #[test]
    fn reapers_are_called_once_and_sent_away() {
        let mut cfg = Config::default();
        let mut p = at("Destroyer");
        assert_eq!(p.press(1, &mut cfg, &out(&[])), None);
        assert_eq!(p.press(0, &mut cfg, &out(&[0])), Some(Ask::Command(2, Command::SpawnPatrol)));
        // Not again before it is there
        assert_eq!(p.press(0, &mut cfg, &out(&[0])), None);
        p.waits[2] = None;
        p.press(-1, &mut cfg, &out(&[2]));
        assert_eq!(p.press(0, &mut cfg, &out(&[2])), Some(Ask::Command(2, Command::TriggerCharged)));
        p.press(1, &mut cfg, &out(&[2]));
        assert_eq!(p.press(0, &mut cfg, &out(&[2])), Some(Ask::Command(2, Command::Despawn)));
        // Sovereign has no charged shot
        let mut p = at("Sovereign");
        p.press(-1, &mut cfg, &out(&[0]));
        assert_eq!(p.press(0, &mut cfg, &out(&[0])), Some(Ask::Command(0, Command::PlayHorn)));
        let mut p = at("Invasion");
        assert_eq!(p.press(0, &mut cfg, &out(&[])), Some(Ask::Invasion(true)));
        assert!(p.about(&cfg, &out(&[])).contains("close the menu"));
        p.step(-1);
        assert!(p.about(&cfg, &out(&[2])).starts_with("160 m tall. "), "{}", p.about(&cfg, &out(&[2])));
        p.step(1);
        assert!(p.about(&cfg, &out(&[])).starts_with("Waiting for the game"));
    }

    #[test]
    fn the_military_is_sent_away_and_brought_in() {
        let mut cfg = Config { military_aircraft: 4.0, fight: true, ..Default::default() };
        let with = |s: Support, classes: &[usize]| Shown { support: s, ..out(classes) };
        let mut p = at("Military support");
        assert_eq!(p.press(0, &mut cfg, &with(Support::Nobody, &[])), None);
        assert_eq!(p.about(&cfg, &with(Support::Nobody, &[])), "There is no Reaper for them to attack.");
        assert_eq!(p.press(0, &mut cfg, &with(Support::Here, &[0])), Some(Ask::Military(false)));
        assert!(p.about(&cfg, &with(Support::Here, &[0])).contains("close the menu"));
        assert_eq!(p.press(0, &mut cfg, &with(Support::Coming, &[0])), Some(Ask::Military(false)));
        assert_eq!(p.press(0, &mut cfg, &with(Support::SentAway, &[0])), Some(Ask::Military(true)));
        assert_eq!(p.press(0, &mut cfg, &with(Support::Nobody, &[2])), Some(Ask::Military(true)));
        // Nobody can come, so it says so instead of "Send away"
        for s in [Support::Nobody, Support::Coming, Support::SentAway] {
            let shown = Shown { grounded: true, ..with(s, &[2]) };
            assert_eq!(p.press(0, &mut cfg, &shown), None);
            assert!(p.about(&cfg, &shown).contains("another mod"), "{}", p.about(&cfg, &shown));
        }
        // Left and right do nothing, and neither does it with none of them allowed or Reapers that can't be hurt
        assert_eq!(p.press(1, &mut cfg, &with(Support::Here, &[0])), None);
        cfg.military_aircraft = 0.0;
        assert_eq!(p.press(0, &mut cfg, &with(Support::Nobody, &[0])), None);
        (cfg.military_aircraft, cfg.fight) = (4.0, false);
        assert_eq!(p.press(0, &mut cfg, &with(Support::Nobody, &[0])), None);
    }

    #[test]
    fn texts_wrap() {
        let w = |t: &str| t.len() as f32;
        assert_eq!(wrap("one two three", 7.0, w), ["one two", "three"]);
        for l in &LINES {
            assert!(wrap(l.about, 454.0, |t| t.len() as f32 * 17.0 * 0.52).len() <= 2, "{}", l.about);
        }
    }

    /// Every drawing call of the page as a line of text, to look at it without the game.
    #[test]
    #[ignore]
    fn print_page() {
        unsafe extern "C" fn rect(_: *mut c_void, x: f32, y: f32, w: f32, h: f32, r: f32, g: f32, b: f32, a: f32, round: f32) {
            println!("PAGE rect {x} {y} {w} {h} {r} {g} {b} {a} {round}");
        }
        unsafe extern "C" fn fade(_: *mut c_void, x: f32, y: f32, w: f32, h: f32, r: f32, g: f32, b: f32, a: f32, r1: f32, g1: f32, b1: f32, a1: f32, _: i32) {
            println!("PAGE fade {x} {y} {w} {h} {r} {g} {b} {a} {r1} {g1} {b1} {a1}");
        }
        unsafe extern "C" fn text(_: *mut c_void, x: f32, y: f32, t: ViseStrView, px: f32, weight: i32, r: f32, g: f32, b: f32, a: f32, align: i32) {
            let t = String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(t.data.cast(), t.len) }).into_owned();
            println!("PAGE text {x} {y} {px} {weight} {r} {g} {b} {a} {align} {t}");
        }
        let mut d: ViseDrawApiV1 = unsafe { std::mem::zeroed() };
        (d.size, d.viewport_width, d.viewport_height) = (size_of::<ViseDrawApiV1>() as u32, 2560.0, 1440.0);
        d.draw_rect = Some(rect);
        d.draw_rect_gradient = Some(fade);
        d.draw_text_px = Some(text);
        assert!(d.has_page_drawing());
        let mut shown = out(&[0, 2]);
        (shown.reapers[0].dist_m, shown.reapers[1].dist_m) = (812.0, 240.0);
        for label in ["Destroyer", "Random invasions", "Volume"] {
            println!("PAGE new");
            let mut p = at(label);
            p.opened = Instant::now() - Duration::from_secs(1);
            p.waits[1] = Some(false);
            paint(&d, &p, &mut Config { show_hud: false, ..Default::default() }, &shown);
        }
    }
}

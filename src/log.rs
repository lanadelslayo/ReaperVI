use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();
static LOG_START: OnceLock<Instant> = OnceLock::new();
static LOG_LOCK: Mutex<()> = Mutex::new(());

pub fn init(dir: &Path) {
    let _ = LOG_START.set(Instant::now());
    let path = dir.join("ReaperVI.log");
    let _ = LOG_PATH.set(path.clone());
    let _guard = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = std::fs::write(&path, "=== ReaperVI session start ===\n");
}

/// UTC time of day, `HH:MM:SS.mmm`, so lines can be matched with the game's `crashes.log` and other
/// mods' logs (UK local time equals UTC in winter).
fn utc_clock() -> String {
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
        % 86_400_000;
    format!("{:02}:{:02}:{:02}.{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

fn write_line(level: &str, msg: &str) {
    let Some(path) = LOG_PATH.get() else { return };
    let secs = LOG_START.get().map_or(0.0, |t| t.elapsed().as_secs_f64());
    let _guard = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "[{secs:8.3}s {}] [{level}] {msg}", utc_clock());
    }
}

pub fn info(msg: &str) {
    write_line("INFO", msg);
}

pub fn warn(msg: &str) {
    write_line("WARN", msg);
}

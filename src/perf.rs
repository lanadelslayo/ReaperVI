//! Where the plugin's time on the game thread goes (ini `perf_log`, off by default). Every 10 s it
//! logs the average and worst frame, the time per job and the time and count per native, so a change
//! can be measured in game rather than guessed at. Off, it costs one atomic load per call.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use crate::log;

const REPORT_S: f32 = 10.0;

static ON: AtomicBool = AtomicBool::new(false);
static STATE: Mutex<State> = Mutex::new(State::new());

struct Job {
    name: &'static str,
    total_us: f64,
    max_us: f64,
    /// This frame's time, kept to describe the worst frame.
    frame_us: f64,
}

struct Native {
    hash: u64,
    calls: u32,
    total_us: f64,
}

struct State {
    jobs: Vec<Job>,
    natives: Vec<Native>,
    frames: u32,
    total_us: f64,
    worst_us: f64,
    worst: String,
    /// This frame's slowest single native: its time and hash.
    slowest: (f64, u64),
    since: Option<Instant>,
}

impl State {
    const fn new() -> Self {
        Self { jobs: Vec::new(), natives: Vec::new(), frames: 0, total_us: 0.0, worst_us: 0.0, worst: String::new(), slowest: (0.0, 0), since: None }
    }
}

pub fn set_enabled(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

pub fn enabled() -> bool {
    ON.load(Ordering::Relaxed)
}

/// Times a job until it is dropped. Jobs must not nest, or their time is counted twice.
pub struct Span(&'static str, Option<Instant>);

pub fn span(name: &'static str) -> Span {
    Span(name, enabled().then(Instant::now))
}

impl Drop for Span {
    fn drop(&mut self) {
        let Some(t) = self.1 else { return };
        let us = t.elapsed().as_secs_f64() * 1e6;
        let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
        match st.jobs.iter_mut().find(|j| j.name == self.0) {
            Some(j) => j.frame_us += us,
            None => st.jobs.push(Job { name: self.0, total_us: 0.0, max_us: 0.0, frame_us: us }),
        }
    }
}

/// Counts one native call that began at `t`.
pub fn native(hash: u64, t: Instant) {
    let us = t.elapsed().as_secs_f64() * 1e6;
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if us > st.slowest.0 {
        st.slowest = (us, hash);
    }
    match st.natives.iter_mut().find(|n| n.hash == hash) {
        Some(n) => {
            n.calls += 1;
            n.total_us += us;
        }
        None => st.natives.push(Native { hash, calls: 1, total_us: us }),
    }
}

/// When a frame began, in time and in cycles: the clock's, and those this thread was given.
pub struct Frame {
    t: Instant,
    clock: u64,
    given: u64,
}

fn cycles() -> (u64, u64) {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> isize;
        fn QueryThreadCycleTime(thread: isize, cycles: *mut u64) -> i32;
    }
    let mut given = 0u64;
    unsafe {
        QueryThreadCycleTime(GetCurrentThread(), &mut given);
        (std::arch::x86_64::_rdtsc(), given)
    }
}

pub fn begin_frame() -> Option<Frame> {
    enabled().then(|| {
        let (clock, given) = cycles();
        Frame { t: Instant::now(), clock, given }
    })
}

/// Ends a frame and reports when due.
pub fn end_frame(f: Frame) {
    let t = f.t;
    let us = t.elapsed().as_secs_f64() * 1e6;
    let (clock, given) = cycles();
    // The share of the frame this thread was running for, not waiting its turn
    let ran = given.wrapping_sub(f.given) as f64 / clock.wrapping_sub(f.clock).max(1) as f64;
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let st = &mut *st;
    st.frames += 1;
    st.total_us += us;
    if us > st.worst_us {
        st.worst_us = us;
        let mut by: Vec<_> = st.jobs.iter().filter(|j| j.frame_us > 50.0).collect();
        by.sort_by(|a, b| b.frame_us.total_cmp(&a.frame_us));
        st.worst = by.iter().take(4).map(|j| format!("{} {:.2}", j.name, j.frame_us / 1000.0)).collect::<Vec<_>>().join(", ");
        st.worst += &format!("; running {:.0}% of it; slowest call {} {:.2}", ran * 100.0, crate::natives::name_of(st.slowest.1), st.slowest.0 / 1000.0);
    }
    st.slowest = (0.0, 0);
    for j in &mut st.jobs {
        j.total_us += j.frame_us;
        j.max_us = j.max_us.max(j.frame_us);
        j.frame_us = 0.0;
    }
    let since = *st.since.get_or_insert(t);
    if since.elapsed().as_secs_f32() < REPORT_S {
        return;
    }
    let n = st.frames.max(1) as f64;
    st.jobs.sort_by(|a, b| b.total_us.total_cmp(&a.total_us));
    st.natives.sort_by(|a, b| b.total_us.total_cmp(&a.total_us));
    let jobs: Vec<_> = st.jobs.iter().map(|j| format!("{} {:.2}/{:.2}", j.name, j.total_us / n / 1000.0, j.max_us / 1000.0)).collect();
    let natives: Vec<_> = st
        .natives
        .iter()
        .take(10)
        .map(|c| format!("{} x{:.0} {:.2}", crate::natives::name_of(c.hash), c.calls as f64 / n, c.total_us / n / 1000.0))
        .collect();
    log::info(&format!("perf: {} frames, avg {:.2} ms, worst {:.2} ms ({})", st.frames, st.total_us / n / 1000.0, st.worst_us / 1000.0, st.worst));
    log::info(&format!("perf: jobs (avg/max ms): {}", jobs.join(", ")));
    log::info(&format!("perf: natives (calls, ms a frame): {}", natives.join(", ")));
    *st = State::new();
}

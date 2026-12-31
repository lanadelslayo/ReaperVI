//! ReaperVI — Mass Effect 3's Sovereign, Harbinger and a Destroyer as patrolling hazards for GTA VI (VISE ABI 1.2..1.10).

mod anim;
mod buildings;
mod clear;
mod config;
mod craft;
mod crush;
mod fight;
mod flight;
mod gait;
mod glide;
mod harm;
mod invasion;
mod jet;
mod lamp;
mod keys;
mod log;
mod maptypes;
mod military;
mod missile;
mod perf;
mod model;
mod natives;
mod news;
mod pads;
mod pause_page;
mod object_spawn;
mod pools;
mod parts_gen;
mod parts_har;
mod parts_des;
mod reaper;
mod rig;
mod rockets;
mod shape;
mod sheets;
mod sweep;
mod takeoff;
mod traffic;
mod trail;
mod ui;
mod vise_abi;
mod weather;

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows_sys::Win32::Foundation::HINSTANCE;
use windows_sys::Win32::System::LibraryLoader::{DisableThreadLibraryCalls, GetModuleFileNameW};
use windows_sys::Win32::System::SystemServices::DLL_PROCESS_ATTACH;

use crate::vise_abi::{
    HOST_ABI_1_2_SIZE, HostPtr, VISE_ABI_MAJOR, VISE_ABI_MIN_MINOR, VISE_ERR_ABI_MISMATCH,
    VISE_ERR_ALREADY_REGISTERED, VISE_ERR_INVALID_ARG, VISE_OK, ViseHandle, ViseHostApiV1,
    VisePluginInfoV1, ViseStrView,
};

static MODULE_HANDLE: AtomicUsize = AtomicUsize::new(0);

const PLUGIN_NAME: &[u8] = b"ReaperVI";
const PLUGIN_VERSION: &[u8] = env!("CARGO_PKG_VERSION").as_bytes();
const PLUGIN_AUTHOR: &[u8] = b"ReaperVI";

struct Session {
    host: HostPtr,
    tick: ViseHandle,
    hud: ViseHandle,
    ui: ViseHandle,
    key: ViseHandle,
}

static SESSION: Mutex<Option<Session>> = Mutex::new(None);

fn resolve_plugin_dir(module: usize) -> PathBuf {
    let mut buf = [0u16; 520];
    let n = unsafe { GetModuleFileNameW(module as _, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 || n >= buf.len() {
        return PathBuf::from(".");
    }
    let path = PathBuf::from(String::from_utf16_lossy(&buf[..n]));
    let dir = path.parent().map(std::path::Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."));
    if dir.file_name().and_then(|s| s.to_str()).is_some_and(|s| s.eq_ignore_ascii_case(".vise-hot")) {
        if let Some(p) = dir.parent() {
            return p.to_path_buf();
        }
    }
    dir
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vise_plugin_init(
    host: *const ViseHostApiV1,
    info: *mut VisePluginInfoV1,
) -> i32 {
    if host.is_null() || info.is_null() {
        return VISE_ERR_INVALID_ARG;
    }
    let h = unsafe { &*host };
    if h.abi_major != VISE_ABI_MAJOR || h.abi_minor < VISE_ABI_MIN_MINOR || h.size < HOST_ABI_1_2_SIZE {
        return VISE_ERR_ABI_MISMATCH;
    }

    let mut slot = SESSION.lock().unwrap_or_else(|e| e.into_inner());
    if slot.is_some() {
        return VISE_ERR_ALREADY_REGISTERED;
    }

    unsafe {
        (*info).size = std::mem::size_of::<VisePluginInfoV1>() as u32;
        (*info).abi_major = VISE_ABI_MAJOR;
        (*info).abi_minor = h.abi_minor.min(10);
        (*info).name = ViseStrView::from_bytes(PLUGIN_NAME);
        (*info).version = ViseStrView::from_bytes(PLUGIN_VERSION);
        (*info).author = ViseStrView::from_bytes(PLUGIN_AUTHOR);
    }

    let dir = resolve_plugin_dir(MODULE_HANDLE.load(Ordering::Acquire));
    log::init(&dir);
    maptypes::set_plugin_dir(&dir);
    pools::raise_limits();
    let cfg = config::load_or_create(&dir);
    let (sov_bank, des_bank) = anim::load_banks(&dir.join("ReaperVI_assets"));
    let missing: Vec<&str> = [(sov_bank, anim::SOV_BANK_FILE), (des_bank, anim::DES_BANK_FILE)]
        .iter()
        .filter(|(ok, _)| !ok)
        .map(|(_, f)| *f)
        .collect();
    if !missing.is_empty() {
        log::warn(&format!(
            "animation banks missing from {}: {}. Run the ReaperVI setup to build them from your ME3 LE files.",
            dir.join("ReaperVI_assets").display(),
            missing.join(", ")
        ));
    }
    let missing = shape::load(&dir.join("ReaperVI_assets"));
    if !missing.is_empty() {
        log::info(&format!(
            "no shapes that match this plugin ({}): near legs, beam glows go by the parts' collision boxes. The ReaperVI setup builds them.",
            missing.join(", ")
        ));
    }
    sheets::load(&dir);
    let host_ptr = HostPtr(host);

    log::info(&format!(
        "ReaperVI v{} loaded from {} (hotkeys: Sovereign {}, Harbinger {}, Destroyer {}, patrol_r={:.0}m, beam={})",
        env!("CARGO_PKG_VERSION"),
        dir.display(),
        keys::name(cfg.hotkey_sovereign),
        keys::name(cfg.hotkey_harbinger),
        keys::name(cfg.hotkey_destroyer),
        cfg.patrol_radius_m,
        cfg.beam_enabled
    ));

    perf::set_enabled(cfg.perf_log);
    reaper::init(host_ptr);

    let mut tick_handle = ViseHandle::default();
    if let Some(reg_tick) = h.register_tick {
        let rc = unsafe { reg_tick(h.ctx, reaper::on_tick, std::ptr::null_mut(), &mut tick_handle) };
        if rc != VISE_OK {
            log::warn(&format!("register_tick failed ({rc})"));
            reaper::shutdown();
            return rc;
        }
    }

    let mut hud_handle = ViseHandle::default();
    if host_ptr.supports_abi_1_4() && host_ptr.has_capability("overlay_draw") {
        if let Some(reg_hud) = h.register_hud {
            let _ = unsafe { reg_hud(h.ctx, ui::on_hud, std::ptr::null_mut(), &mut hud_handle) };
        }
    }

    let mut ui_handle = ViseHandle::default();
    if let Some(reg_ui) = h.register_ui {
        let _ = unsafe { reg_ui(h.ctx, ViseStrView::from_bytes(PLUGIN_NAME), ui::on_ui, std::ptr::null_mut(), &mut ui_handle) };
    }

    let mut key_handle = ViseHandle::default();
    if host_ptr.supports_abi_1_4() && host_ptr.has_capability("keyboard") {
        if let Some(reg_key) = h.register_key {
            let _ = unsafe { reg_key(h.ctx, reaper::on_key, std::ptr::null_mut(), &mut key_handle) };
        }
    }

    pause_page::register(host_ptr);

    *slot = Some(Session { host: host_ptr, tick: tick_handle, hud: hud_handle, ui: ui_handle, key: key_handle });
    host_ptr.log_info(&format!(
        "ReaperVI ready ({} Sovereign, {} Harbinger, {} Destroyer, the pause menu's VISE Plugins, or Insert -> ReaperVI)",
        keys::name(cfg.hotkey_sovereign),
        keys::name(cfg.hotkey_harbinger),
        keys::name(cfg.hotkey_destroyer)
    ));
    VISE_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vise_plugin_shutdown(host: *const ViseHostApiV1) {
    let session = {
        let mut slot = SESSION.lock().unwrap_or_else(|e| e.into_inner());
        if slot.as_ref().is_some_and(|s| s.host.0 == host) { slot.take() } else { None }
    };
    let Some(s) = session else { return };
    pause_page::unregister();
    unsafe {
        let h = &*s.host.0;
        if s.key.is_valid() && s.host.supports_abi_1_4() {
            if let Some(f) = h.unregister_key { let _ = f(h.ctx, s.key); }
        }
        if s.ui.is_valid() {
            if let Some(f) = h.unregister_ui { let _ = f(h.ctx, s.ui); }
        }
        if s.hud.is_valid() && s.host.supports_abi_1_4() {
            if let Some(f) = h.unregister_hud { let _ = f(h.ctx, s.hud); }
        }
        if s.tick.is_valid() {
            if let Some(f) = h.unregister_tick { let _ = f(h.ctx, s.tick); }
        }
    }
    reaper::shutdown();
    pools::shutdown();
    vise_abi::reset_bridges();
    log::info("ReaperVI shut down cleanly");
}

#[unsafe(no_mangle)]
extern "system" fn DllMain(module: HINSTANCE, reason: u32, _lpv_reserved: *mut c_void) -> i32 {
    if reason == DLL_PROCESS_ATTACH {
        unsafe { DisableThreadLibraryCalls(module) };
        MODULE_HANDLE.store(module as usize, Ordering::Release);
    }
    1
}

#[cfg(test)]
mod tests {
    /// The setup runs on other people's PCs. Up to v0.11.1 the Destroyer's build read Sovereign's textures from a
    /// folder on the PC it was written on, and stopped with an error everywhere else.
    #[test]
    fn the_setup_names_no_folder_of_this_pc() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files: Vec<_> = std::fs::read_dir(root.join("tools")).unwrap().map(|f| f.unwrap().path()).collect();
        files.retain(|f| f.extension().is_some_and(|e| e == "py"));
        assert!(files.len() >= 5);
        files.extend(["setup_reaper.py", "setup_reaper.cmd", "app/ReaperVISetup.cs", "app/build_app.cmd", "scripts/reaper_vi_audio.luau"].map(|f| root.join(f)));
        for file in files {
            let text = std::fs::read_to_string(&file).unwrap();
            for (n, line) in text.lines().enumerate() {
                let code = line.trim_start();
                let own_drive = code.match_indices(':').any(|(at, _)| {
                    let path = code[at + 1..].starts_with('\\') || (code[at + 1..].starts_with('/') && !code[at + 1..].starts_with("//"));
                    let before = &code.as_bytes()[..at];
                    let letter = before.last().is_some_and(u8::is_ascii_alphabetic);
                    let alone = before.len() < 2 || !before[at - 2].is_ascii_alphanumeric();
                    path && letter && alone
                });
                // (the usage example at the top of the setup is the one place that may)
                assert!(!own_drive || code.starts_with("python setup_reaper.py --me3-dir"), "{}:{}: {code}", file.display(), n + 1);
            }
        }
    }
}

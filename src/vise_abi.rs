//! Native VISE C ABI 1.2..1.7 bindings verified against `letilav0/VISE` v0.6.2.

#![allow(dead_code)]

use std::ffi::{CString, c_char, c_void};
use std::mem::{offset_of, size_of};
use std::sync::{Mutex, OnceLock};

use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};

pub const VISE_ABI_MAJOR: u16 = 1;
pub const VISE_ABI_MIN_MINOR: u16 = 2;

pub const VISE_OK: i32 = 0;
pub const VISE_ERR_INVALID_ARG: i32 = 1;
pub const VISE_ERR_ABI_MISMATCH: i32 = 2;
pub const VISE_ERR_ALREADY_REGISTERED: i32 = 4;

pub const VISE_LOG_INFO: i32 = 2;
pub const VISE_LOG_WARN: i32 = 3;

pub const VISE_KEY_MOD_SHIFT: u32 = 1 << 0;
pub const VISE_KEY_MOD_CTRL: u32 = 1 << 1;
pub const VISE_KEY_MOD_ALT: u32 = 1 << 2;
pub const VISE_KEY_MOD_REPEAT: u32 = 1 << 3;

pub const VISE_TEXT_ALIGN_LEFT: i32 = 0;
pub const VISE_TEXT_ALIGN_CENTER: i32 = 1;
pub const VISE_TEXT_ALIGN_RIGHT: i32 = 2;
pub const VISE_GAMEUI_NOTICE_TOAST: i32 = 1;
pub const VISE_EVENT_EMIT_DEFERRED: u32 = 1 << 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ViseStrView {
    pub data: *const c_char,
    pub len: usize,
}

impl ViseStrView {
    pub const fn from_bytes(s: &'static [u8]) -> Self {
        Self { data: s.as_ptr().cast(), len: s.len() }
    }
    pub fn from_str(s: &str) -> Self {
        Self { data: s.as_ptr().cast(), len: s.len() }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ViseHandle {
    pub id: u32,
    pub generation: u32,
}

impl ViseHandle {
    pub const fn is_valid(self) -> bool {
        self.id != 0
    }
}

#[repr(C)]
pub struct ViseDrawApiV1 {
    pub size: u32,
    pub ctx: *mut c_void,
    pub viewport_width: f32,
    pub viewport_height: f32,
    pub draw_rect: Option<unsafe extern "C" fn(*mut c_void, f32, f32, f32, f32, f32, f32, f32, f32, f32)>,
    pub draw_rect_outline: Option<unsafe extern "C" fn(*mut c_void, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)>,
    pub draw_line: Option<unsafe extern "C" fn(*mut c_void, f32, f32, f32, f32, f32, f32, f32, f32, f32)>,
    pub draw_text: Option<unsafe extern "C" fn(*mut c_void, f32, f32, ViseStrView, f32, f32, f32, f32, f32, i32)>,
    pub measure_text: Option<unsafe extern "C" fn(*mut c_void, ViseStrView, f32, *mut f32, *mut f32)>,
    // From here on only if `has_page_drawing` says so (ABI 1.8, and 1.10 for the gradient). Sizes are in pixels
    pub draw_text_px: Option<unsafe extern "C" fn(*mut c_void, f32, f32, ViseStrView, f32, i32, f32, f32, f32, f32, i32)>,
    pub measure_text_px: Option<unsafe extern "C" fn(*mut c_void, ViseStrView, f32, i32, *mut f32, *mut f32)>,
    pub draw_rect_gradient: Option<unsafe extern "C" fn(*mut c_void, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, i32)>,
}

impl ViseDrawApiV1 {
    pub fn has_page_drawing(&self) -> bool {
        self.size as usize >= offset_of!(ViseDrawApiV1, draw_rect_gradient) + 8
            && self.draw_rect.is_some()
            && self.draw_text_px.is_some()
            && self.draw_rect_gradient.is_some()
    }
}

#[repr(C)]
pub struct VisePauseCommandV1 {
    pub size: u32,
    pub kind: u32,
    pub event_rva: u64,
    pub router: *mut c_void,
    pub event: *mut c_void,
}

pub type VisePauseSelectFn = unsafe extern "C" fn(*mut c_void, ViseHandle) -> i32;
pub type VisePauseCommandFn = unsafe extern "C" fn(*mut c_void, ViseHandle, *const VisePauseCommandV1) -> i32;

/// An entry under "VISE Plugins" in the pause menu.
#[repr(C)]
pub struct VisePauseEntryDescV1 {
    size: u32,
    flags: u32,
    label: ViseStrView,
    on_select: VisePauseSelectFn,
    on_command: Option<VisePauseCommandFn>,
    user: *mut c_void,
    icon_kind: u32,
    icon_index: u32,
    icon_key: u64,
}

impl VisePauseEntryDescV1 {
    pub fn new(label: &'static str, on_select: VisePauseSelectFn, on_command: VisePauseCommandFn) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            flags: 0,
            label: ViseStrView::from_str(label),
            on_select,
            on_command: Some(on_command),
            user: std::ptr::null_mut(),
            icon_kind: 0,
            icon_index: 0,
            icon_key: 0,
        }
    }
}

#[repr(C)]
pub struct ViseNativeCtxV1 {
    pub size: u32,
    pub arg_count: u32,
    pub return_count: u32,
    pub flags: u32,
    pub args: [u64; 32],
    pub returns: [u64; 4],
}

impl ViseNativeCtxV1 {
    pub fn new() -> Self {
        Self {
            size: size_of::<Self>() as u32,
            arg_count: 0,
            return_count: 0,
            flags: 0,
            args: [0; 32],
            returns: [0; 4],
        }
    }
    #[inline]
    pub fn push_u64(&mut self, v: u64) {
        if (self.arg_count as usize) < 32 {
            self.args[self.arg_count as usize] = v;
            self.arg_count += 1;
        }
    }
    #[inline]
    pub fn push_i32(&mut self, v: i32) {
        self.push_u64(v as u32 as u64);
    }
    #[inline]
    pub fn push_u32(&mut self, v: u32) {
        self.push_u64(v as u64);
    }
    #[inline]
    pub fn push_bool(&mut self, v: bool) {
        self.push_u64(if v { 1 } else { 0 });
    }
    #[inline]
    pub fn push_f32(&mut self, v: f32) {
        self.push_u64(v.to_bits() as u64);
    }
    #[inline]
    pub fn push_handle(&mut self, h: [u64; 2]) {
        self.push_u64(h[0]);
        self.push_u64(h[1]);
    }
    /// Exact VISE 2-slot Vec3 packing: lo = x | (y << 32), hi = z.
    #[inline]
    pub fn push_vec3(&mut self, v: [f32; 3]) {
        let lo = (v[0].to_bits() as u64) | ((v[1].to_bits() as u64) << 32);
        let hi = v[2].to_bits() as u64;
        self.push_u64(lo);
        self.push_u64(hi);
    }
    #[inline]
    pub fn ret_vec3(&self) -> [f32; 3] {
        let lo = self.returns[0];
        let hi = self.returns[1];
        [
            f32::from_bits((lo & 0xFFFF_FFFF) as u32),
            f32::from_bits((lo >> 32) as u32),
            f32::from_bits((hi & 0xFFFF_FFFF) as u32),
        ]
    }
    #[inline]
    pub fn ret_f32(&self) -> f32 {
        f32::from_bits((self.returns[0] & 0xFFFF_FFFF) as u32)
    }
    #[inline]
    pub fn ret_bool(&self) -> bool {
        (self.returns[0] & 0xFFFF_FFFF) != 0
    }
    #[inline]
    pub fn ret_i32(&self) -> i32 {
        (self.returns[0] & 0xFFFF_FFFF) as u32 as i32
    }
    #[inline]
    pub fn ret_handle(&self) -> [u64; 2] {
        [self.returns[0], self.returns[1]]
    }
}

#[repr(C)]
pub struct ViseTargetImageInfoV1 {
    pub size: u32,
    pub coff_timestamp: u32,
    pub base_address: u64,
    pub image_size: u64,
    pub build: ViseStrView,
}

#[repr(C)]
pub struct VisePluginInfoV1 {
    pub size: u32,
    pub abi_major: u16,
    pub abi_minor: u16,
    pub name: ViseStrView,
    pub version: ViseStrView,
    pub author: ViseStrView,
}

pub type ViseTickFn = unsafe extern "C" fn(*mut c_void, f64);
pub type ViseUiFn = unsafe extern "C" fn(*mut c_void);
pub type ViseHudFn = unsafe extern "C" fn(*mut c_void, *const ViseDrawApiV1);
pub type ViseKeyFn = unsafe extern "C" fn(*mut c_void, u32, i32, u32);

#[repr(C)]
pub struct ViseHostApiV1 {
    pub size: u32,
    pub abi_major: u16,
    pub abi_minor: u16,
    pub ctx: *mut c_void,

    pub log: Option<unsafe extern "C" fn(*mut c_void, i32, ViseStrView)>,
    pub register_tick: Option<unsafe extern "C" fn(*mut c_void, ViseTickFn, *mut c_void, *mut ViseHandle) -> i32>,
    pub unregister_tick: Option<unsafe extern "C" fn(*mut c_void, ViseHandle) -> i32>,
    pub query_capability: Option<unsafe extern "C" fn(*mut c_void, ViseStrView, *mut i32) -> i32>,
    pub register_ui: Option<unsafe extern "C" fn(*mut c_void, ViseStrView, ViseUiFn, *mut c_void, *mut ViseHandle) -> i32>,
    pub unregister_ui: Option<unsafe extern "C" fn(*mut c_void, ViseHandle) -> i32>,

    pub invoke_native: Option<unsafe extern "C" fn(*mut c_void, u64, *mut ViseNativeCtxV1) -> i32>,
    pub invoke_interface: Option<unsafe extern "C" fn(*mut c_void, u32, u32, *mut ViseNativeCtxV1) -> i32>,
    pub resolve_native_name: Option<unsafe extern "C" fn(*mut c_void, ViseStrView, *mut u64) -> i32>,

    pub is_menu_open: Option<unsafe extern "C" fn(*mut c_void, *mut i32) -> i32>,
    pub target_image: Option<unsafe extern "C" fn(*mut c_void, *mut ViseTargetImageInfoV1) -> i32>,

    pub subscribe_event: *const c_void,
    pub unsubscribe_event: *const c_void,
    pub emit_event: Option<unsafe extern "C" fn(*mut c_void, ViseStrView, ViseStrView, u32) -> i32>,

    pub register_script: *const c_void,
    pub unregister_script: *const c_void,
    pub script_wait: *const c_void,
    pub register_hud: Option<unsafe extern "C" fn(*mut c_void, ViseHudFn, *mut c_void, *mut ViseHandle) -> i32>,
    pub unregister_hud: Option<unsafe extern "C" fn(*mut c_void, ViseHandle) -> i32>,
    pub register_key: Option<unsafe extern "C" fn(*mut c_void, ViseKeyFn, *mut c_void, *mut ViseHandle) -> i32>,
    pub unregister_key: Option<unsafe extern "C" fn(*mut c_void, ViseHandle) -> i32>,

    pub register_pause_entry: Option<unsafe extern "C" fn(*mut c_void, *const VisePauseEntryDescV1, *mut ViseHandle) -> i32>,
    pub unregister_pause_entry: Option<unsafe extern "C" fn(*mut c_void, ViseHandle) -> i32>,
    pub set_pause_page_active: Option<unsafe extern "C" fn(*mut c_void, ViseHandle, i32) -> i32>,
    pub return_to_pause_entry: Option<unsafe extern "C" fn(*mut c_void, ViseHandle) -> i32>,
    pub register_hook: *const c_void,
    pub unregister_hook: *const c_void,
    pub read_log: *const c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ViseUiDrawBridge {
    pub size: u32,
    pub ctx: *mut c_void,
    pub begin_window: Option<unsafe extern "C" fn(*mut c_void, *const c_char, f32, f32, f32, f32, u32) -> i32>,
    pub end_window: Option<unsafe extern "C" fn(*mut c_void)>,
    pub text: Option<unsafe extern "C" fn(*mut c_void, *const c_char)>,
    pub button: Option<unsafe extern "C" fn(*mut c_void, *const c_char) -> i32>,
    pub checkbox: Option<unsafe extern "C" fn(*mut c_void, *const c_char, *mut i32) -> i32>,
    pub slider_float: Option<unsafe extern "C" fn(*mut c_void, *const c_char, *mut f32, f32, f32) -> i32>,
    pub slider_int: Option<unsafe extern "C" fn(*mut c_void, *const c_char, *mut i32, i32, i32) -> i32>,
    pub separator: Option<unsafe extern "C" fn(*mut c_void)>,
    pub same_line: Option<unsafe extern "C" fn(*mut c_void)>,
    pub push_style_color: Option<unsafe extern "C" fn(*mut c_void, u32, f32, f32, f32, f32)>,
    pub pop_style_color: Option<unsafe extern "C" fn(*mut c_void, i32)>,
    pub draw_rect: Option<unsafe extern "C" fn(*mut c_void, f32, f32, f32, f32, f32, f32, f32, f32, f32)>,
    pub draw_text: Option<unsafe extern "C" fn(*mut c_void, f32, f32, *const c_char, f32, f32, f32, f32)>,
    pub draw_line: Option<unsafe extern "C" fn(*mut c_void, f32, f32, f32, f32, f32, f32, f32, f32, f32)>,
    pub draw_image: Option<unsafe extern "C" fn(*mut c_void, *const c_char, f32, f32, f32, f32, f32, f32, f32, f32) -> i32>,
    pub load_font: Option<unsafe extern "C" fn(*mut c_void, *const c_char, f32) -> u32>,
    pub push_font: Option<unsafe extern "C" fn(*mut c_void, u32) -> i32>,
    pub pop_font: Option<unsafe extern "C" fn(*mut c_void)>,
    pub measure_text: Option<unsafe extern "C" fn(*mut c_void, *const c_char, u32, *mut f32, *mut f32)>,
    pub draw_text_ex: Option<unsafe extern "C" fn(*mut c_void, f32, f32, *const c_char, f32, f32, f32, f32, u32)>,
    pub create_canvas: Option<unsafe extern "C" fn(*mut c_void, u32, u32) -> u32>,
    pub update_canvas: Option<unsafe extern "C" fn(*mut c_void, u32, *const u8, usize, u32) -> i32>,
    pub draw_canvas: Option<unsafe extern "C" fn(*mut c_void, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> i32>,
    pub destroy_canvas: Option<unsafe extern "C" fn(*mut c_void, u32)>,
    pub get_viewport_size: Option<unsafe extern "C" fn(*mut c_void, *mut f32, *mut f32)>,
    pub push_clip_rect: Option<unsafe extern "C" fn(*mut c_void, f32, f32, f32, f32)>,
    pub pop_clip_rect: Option<unsafe extern "C" fn(*mut c_void)>,
    pub draw_rect_outline: Option<unsafe extern "C" fn(*mut c_void, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)>,
}

unsafe impl Send for ViseUiDrawBridge {}
unsafe impl Sync for ViseUiDrawBridge {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ViseGameUiNoticePrefix {
    pub size: u32,
    pub version: u32,
    pub available: u32,
    pub reserved: u32,
    pub ctx: *mut c_void,
    pub status: Option<unsafe extern "C" fn(*mut c_void, *mut *const c_char) -> i32>,
    pub notice_show: Option<
        unsafe extern "C" fn(*mut c_void, i32, *const c_char, *const c_char, u64, f32, *const *const c_char, u32, *mut u32) -> i32,
    >,
}
unsafe impl Send for ViseGameUiNoticePrefix {}
unsafe impl Sync for ViseGameUiNoticePrefix {}

pub const HOST_ABI_1_2_SIZE: u32 = (offset_of!(ViseHostApiV1, target_image) + 8) as u32;
pub const HOST_ABI_1_3_SIZE: u32 = (offset_of!(ViseHostApiV1, emit_event) + 8) as u32;
pub const HOST_ABI_1_4_SIZE: u32 = (offset_of!(ViseHostApiV1, unregister_key) + 8) as u32;

const _: () = {
    assert!(size_of::<ViseHostApiV1>() == 240);
    assert!(size_of::<ViseNativeCtxV1>() == 304);
    assert!(size_of::<VisePauseEntryDescV1>() == 64);
    assert!(size_of::<VisePauseCommandV1>() == 32);
    assert!(offset_of!(ViseDrawApiV1, draw_text_px) == 64);
    assert!(offset_of!(ViseHostApiV1, emit_event) + 8 == 128);
};

#[derive(Clone, Copy)]
pub struct HostPtr(pub *const ViseHostApiV1);
unsafe impl Send for HostPtr {}
unsafe impl Sync for HostPtr {}

impl HostPtr {
    pub fn log_info(self, msg: &str) {
        if self.0.is_null() { return; }
        unsafe {
            let h = &*self.0;
            if let Some(f) = h.log {
                f(h.ctx, VISE_LOG_INFO, ViseStrView::from_str(msg));
            }
        }
    }
    pub fn has_capability(self, name: &str) -> bool {
        if self.0.is_null() { return false; }
        unsafe {
            let h = &*self.0;
            let Some(f) = h.query_capability else { return false };
            let mut present = 0i32;
            f(h.ctx, ViseStrView::from_str(name), &mut present) == VISE_OK && present != 0
        }
    }
    pub fn supports_abi_1_3(self) -> bool {
        !self.0.is_null() && unsafe { (*self.0).abi_minor >= 3 && (*self.0).size >= HOST_ABI_1_3_SIZE }
    }
    pub fn supports_abi_1_4(self) -> bool {
        !self.0.is_null() && unsafe { (*self.0).abi_minor >= 4 && (*self.0).size >= HOST_ABI_1_4_SIZE }
    }
    /// The pause menu's entries under "VISE Plugins" (and the drawing their pages take).
    pub fn supports_abi_1_10(self) -> bool {
        !self.0.is_null() && unsafe { (*self.0).abi_minor >= 10 && (*self.0).size as usize >= size_of::<ViseHostApiV1>() }
    }
    /// Only with `supports_abi_1_10`, as the three below.
    pub fn register_pause_entry(self, desc: &VisePauseEntryDescV1) -> Result<ViseHandle, i32> {
        let h = unsafe { &*self.0 };
        let mut handle = ViseHandle::default();
        let rc = h.register_pause_entry.map_or(VISE_ERR_INVALID_ARG, |f| unsafe { f(h.ctx, desc, &mut handle) });
        if rc == VISE_OK { Ok(handle) } else { Err(rc) }
    }
    pub fn unregister_pause_entry(self, entry: ViseHandle) {
        let h = unsafe { &*self.0 };
        if let Some(f) = h.unregister_pause_entry {
            let _ = unsafe { f(h.ctx, entry) };
        }
    }
    /// Says that the entry's own page is up, so the game's menu gets no presses.
    pub fn pause_page_active(self, entry: ViseHandle, up: bool) -> i32 {
        let h = unsafe { &*self.0 };
        h.set_pause_page_active.map_or(VISE_ERR_INVALID_ARG, |f| unsafe { f(h.ctx, entry, up as i32) })
    }
    /// Closes the page and goes back to the list, at this entry.
    pub fn return_to_pause_entry(self, entry: ViseHandle) {
        let h = unsafe { &*self.0 };
        if let Some(f) = h.return_to_pause_entry {
            let _ = unsafe { f(h.ctx, entry) };
        }
    }
    pub fn resolve_native(self, name: &str) -> Option<u64> {
        if self.0.is_null() { return None; }
        unsafe {
            let h = &*self.0;
            let f = h.resolve_native_name?;
            let mut out = 0u64;
            if f(h.ctx, ViseStrView::from_str(name), &mut out) == VISE_OK && out != 0 {
                Some(out)
            } else {
                None
            }
        }
    }
    pub fn call_native(self, hash: u64, ctx: &mut ViseNativeCtxV1) -> bool {
        if self.0.is_null() { return false; }
        unsafe {
            let h = &*self.0;
            let Some(f) = h.invoke_native else { return false };
            if !crate::perf::enabled() {
                return f(h.ctx, hash, ctx) == VISE_OK;
            }
            let t = std::time::Instant::now();
            let ok = f(h.ctx, hash, ctx) == VISE_OK;
            crate::perf::native(hash, t);
            ok
        }
    }
    pub fn emit_event(self, name: &str, payload_json: &str) {
        if !self.supports_abi_1_3() { return; }
        unsafe {
            let h = &*self.0;
            if let Some(f) = h.emit_event {
                let _ = f(h.ctx, ViseStrView::from_str(name), ViseStrView::from_str(payload_json), VISE_EVENT_EMIT_DEFERRED);
            }
        }
    }
}

type FnGetBridge = unsafe extern "C" fn(*mut c_void, u32) -> i32;

fn vise_core_module() -> *mut c_void {
    let name: Vec<u16> = "vise_core.dll\0".encode_utf16().collect();
    unsafe { GetModuleHandleW(name.as_ptr()) }
}

static UI_BRIDGE: OnceLock<ViseUiDrawBridge> = OnceLock::new();
static GAMEUI: Mutex<Option<ViseGameUiNoticePrefix>> = Mutex::new(None);

pub fn ui_bridge() -> Option<&'static ViseUiDrawBridge> {
    if let Some(b) = UI_BRIDGE.get() { return Some(b); }
    let module = vise_core_module();
    if module.is_null() { return None; }
    let proc = unsafe { GetProcAddress(module, b"vise_core_get_ui_bridge\0".as_ptr()) }?;
    let get_bridge: FnGetBridge = unsafe { std::mem::transmute_copy(&proc) };
    let mut bridge: ViseUiDrawBridge = unsafe { std::mem::zeroed() };
    bridge.size = size_of::<ViseUiDrawBridge>() as u32;
    let ok = unsafe { get_bridge((&mut bridge as *mut ViseUiDrawBridge).cast(), size_of::<ViseUiDrawBridge>() as u32) };
    if ok == 0 || bridge.text.is_none() { return None; }
    let _ = UI_BRIDGE.set(bridge);
    UI_BRIDGE.get()
}

pub fn show_toast(title: &str, body: &str) {
    let api = {
        let mut guard = GAMEUI.lock().unwrap_or_else(|e| e.into_inner());
        if guard.is_none() {
            let module = vise_core_module();
            if !module.is_null() {
                if let Some(proc) = unsafe { GetProcAddress(module, b"vise_core_get_gameui_api\0".as_ptr()) } {
                    let get_api: FnGetBridge = unsafe { std::mem::transmute_copy(&proc) };
                    let mut out: ViseGameUiNoticePrefix = unsafe { std::mem::zeroed() };
                    out.size = size_of::<ViseGameUiNoticePrefix>() as u32;
                    let ok = unsafe { get_api((&mut out as *mut ViseGameUiNoticePrefix).cast(), size_of::<ViseGameUiNoticePrefix>() as u32) };
                    if ok != 0 && out.available != 0 {
                        *guard = Some(out);
                    }
                }
            }
        }
        *guard
    };
    let Some(api) = api else { return };
    let Some(f) = api.notice_show else { return };
    let Ok(ct) = CString::new(title) else { return };
    let Ok(cb) = CString::new(body) else { return };
    let mut id = 0u32;
    unsafe {
        let _ = f(api.ctx, VISE_GAMEUI_NOTICE_TOAST, ct.as_ptr(), cb.as_ptr(), 0, 3.0, std::ptr::null(), 0, &mut id);
    }
}

pub fn reset_bridges() {
    if let Ok(mut g) = GAMEUI.lock() {
        *g = None;
    }
}

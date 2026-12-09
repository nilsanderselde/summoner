// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.

//! Native plugin GUI window host bridge supporting HWND (Windows), NSView (macOS),
//! and X11 (Linux) child window embedding (Task F6).

use crate::vst3_host::{IEditControllerVtbl, IPlugViewVtbl, ViewRect, K_RESULT_OK};
use clap_sys::ext::gui::{
    clap_plugin_gui, clap_window, clap_window_handle, CLAP_WINDOW_API_COCOA,
    CLAP_WINDOW_API_WAYLAND, CLAP_WINDOW_API_WIN32, CLAP_WINDOW_API_X11,
};
use clap_sys::plugin::clap_plugin;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde::{Deserialize, Serialize};
use std::ffi::{c_void, CString};
use std::os::raw::{c_char, c_ulong};

/// Target operating system windowing platform type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NativePlatformWindowType {
    /// Windows Win32 HWND child window (`kPlatformTypeHWND`).
    Hwnd,
    /// macOS Cocoa NSView pointer (`kPlatformTypeNSView`).
    NsView,
    /// Linux X11 XEmbed window ID (`kPlatformTypeX11EmbedWindowID`).
    X11,
    /// Wayland (Wayland does not support sub-surface foreign reparenting; floating window fallback).
    WaylandFloating,
}

impl NativePlatformWindowType {
    pub fn current() -> Self {
        #[cfg(target_os = "windows")]
        {
            Self::Hwnd
        }
        #[cfg(target_os = "macos")]
        {
            Self::NsView
        }
        #[cfg(target_os = "linux")]
        {
            if std::env::var("WAYLAND_DISPLAY").is_ok() {
                Self::WaylandFloating
            } else {
                Self::X11
            }
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        {
            Self::Hwnd
        }
    }

    pub fn to_vst3_type_str(&self) -> &'static str {
        match self {
            Self::Hwnd => "HWND",
            Self::NsView => "NSView",
            Self::X11 => "X11EmbedWindowID",
            Self::WaylandFloating => "WaylandFloating",
        }
    }

    /// Extract platform window type and raw OS handle integer from a `raw-window-handle` 0.6 value.
    pub fn from_raw_window_handle(raw: RawWindowHandle) -> Result<(Self, usize), String> {
        match raw {
            RawWindowHandle::Win32(h) => Ok((Self::Hwnd, h.hwnd.get() as usize)),
            RawWindowHandle::AppKit(h) => Ok((Self::NsView, h.ns_view.as_ptr() as usize)),
            RawWindowHandle::Xlib(h) => {
                if h.window == 0 {
                    Err("Xlib window handle is zero".into())
                } else {
                    Ok((Self::X11, h.window as usize))
                }
            }
            RawWindowHandle::Xcb(h) => Ok((Self::X11, h.window.get() as usize)),
            RawWindowHandle::Wayland(h) => Ok((Self::WaylandFloating, h.surface.as_ptr() as usize)),
            _ => Err("Unsupported RawWindowHandle variant for native plugin embedding".into()),
        }
    }

    /// Return the corresponding CLAP window API C-string pointer.
    pub fn to_clap_api(&self) -> *const c_char {
        match self {
            Self::Hwnd => CLAP_WINDOW_API_WIN32.as_ptr(),
            Self::NsView => CLAP_WINDOW_API_COCOA.as_ptr(),
            Self::X11 => CLAP_WINDOW_API_X11.as_ptr(),
            Self::WaylandFloating => CLAP_WINDOW_API_WAYLAND.as_ptr(),
        }
    }
}

/// Life-cycle status of an embedded native plugin window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PluginWindowState {
    #[default]
    Detached,
    Attached,
    Hidden,
    Closed,
}

/// Native plugin editor window host manager handling child window embedding,
/// size constraints, high-DPI scaling, and focus management.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NativePluginWindowHost {
    pub plugin_id: String,
    pub title: String,
    pub platform: NativePlatformWindowType,
    pub parent_handle: usize,
    pub child_handle: usize,
    pub current_rect: ViewRect,
    pub min_size: (i32, i32),
    pub max_size: (i32, i32),
    pub scale_factor: f32,
    pub can_resize: bool,
    pub state: PluginWindowState,
}

impl Default for NativePluginWindowHost {
    fn default() -> Self {
        Self::new("", "Plugin Editor")
    }
}

impl NativePluginWindowHost {
    pub fn new(plugin_id: &str, title: &str) -> Self {
        Self {
            plugin_id: plugin_id.to_string(),
            title: title.to_string(),
            platform: NativePlatformWindowType::current(),
            parent_handle: 0,
            child_handle: 0,
            current_rect: ViewRect {
                left: 0,
                top: 0,
                right: 800,
                bottom: 600,
            },
            min_size: (300, 200),
            max_size: (3840, 2160),
            scale_factor: 1.0,
            can_resize: true,
            state: PluginWindowState::Detached,
        }
    }

    /// Attach plugin view to a native OS parent window handle.
    pub fn attach_to_parent(&mut self, parent_handle: usize) -> Result<(), String> {
        if parent_handle == 0 {
            return Err("Parent native window handle cannot be null".into());
        }
        self.parent_handle = parent_handle;
        self.state = PluginWindowState::Attached;
        Ok(())
    }

    /// Request window resizing according to plugin constraints.
    pub fn resize(&mut self, width: i32, height: i32) -> Result<ViewRect, String> {
        if !self.can_resize {
            return Ok(self.current_rect);
        }

        let clamped_w = width.clamp(self.min_size.0, self.max_size.0);
        let clamped_h = height.clamp(self.min_size.1, self.max_size.1);

        self.current_rect.right = self.current_rect.left + clamped_w;
        self.current_rect.bottom = self.current_rect.top + clamped_h;

        Ok(self.current_rect)
    }

    /// Set High-DPI scale factor (e.g. 1.25, 1.5, 2.0).
    pub fn set_dpi_scale(&mut self, scale: f32) {
        if scale > 0.1 && scale < 10.0 {
            self.scale_factor = scale;
        }
    }

    /// Detach and close the native window view.
    pub fn detach(&mut self) {
        self.parent_handle = 0;
        self.child_handle = 0;
        self.state = PluginWindowState::Detached;
    }

    /// Attach plugin view directly from a `RawWindowHandle` (`HWND`, `NSView`, `Xlib`/`Xcb`, or `Wayland`).
    pub fn attach_raw_window_handle(&mut self, raw: RawWindowHandle) -> Result<(), String> {
        let (platform, handle) = NativePlatformWindowType::from_raw_window_handle(raw)?;
        self.platform = platform;
        self.attach_to_parent(handle)
    }

    /// Attach plugin view from any window owner implementing `raw_window_handle::HasWindowHandle` (such as `eframe::Frame`).
    pub fn attach_window<W: HasWindowHandle>(&mut self, owner: &W) -> Result<(), String> {
        let wh = owner
            .window_handle()
            .map_err(|e| format!("Failed to acquire window handle: {e}"))?;
        self.attach_raw_window_handle(wh.as_raw())
    }

    /// Construct a C-ABI `clap_window` descriptor pointing at `self.parent_handle`.
    pub fn to_clap_window(&self) -> Result<clap_window, String> {
        if self.parent_handle == 0 && self.platform != NativePlatformWindowType::WaylandFloating {
            return Err("Parent native window handle cannot be null".into());
        }
        let specific = match self.platform {
            NativePlatformWindowType::Hwnd => clap_window_handle {
                win32: self.parent_handle as *mut c_void,
            },
            NativePlatformWindowType::NsView => clap_window_handle {
                cocoa: self.parent_handle as *mut c_void,
            },
            NativePlatformWindowType::X11 => clap_window_handle {
                x11: self.parent_handle as c_ulong,
            },
            NativePlatformWindowType::WaylandFloating => clap_window_handle {
                ptr: self.parent_handle as *mut c_void,
            },
        };
        Ok(clap_window {
            api: self.platform.to_clap_api(),
            specific,
        })
    }

    pub fn width(&self) -> i32 {
        self.current_rect.right - self.current_rect.left
    }

    pub fn height(&self) -> i32 {
        self.current_rect.bottom - self.current_rect.top
    }
}

/// Active native CLAP `clap_plugin_gui` embedded view session driving `create -> set_parent -> show -> destroy`.
pub struct ClapGuiSession {
    plugin: *const clap_plugin,
    gui: *const clap_plugin_gui,
    is_open: bool,
}

impl ClapGuiSession {
    /// Create, size, reparent, and show a CLAP plugin's native editor inside `host_win`.
    ///
    /// # Safety
    /// `plugin` and `gui` must remain valid C-ABI pointers for the lifetime of this session.
    pub unsafe fn open_embedded(
        plugin: *const clap_plugin,
        gui: *const clap_plugin_gui,
        host_win: &mut NativePluginWindowHost,
    ) -> Result<Self, String> {
        if plugin.is_null() || gui.is_null() {
            return Err("CLAP plugin and clap_plugin_gui pointers must be non-null".into());
        }
        let gui_ref = &*gui;
        let api = host_win.platform.to_clap_api();
        let is_floating = host_win.platform == NativePlatformWindowType::WaylandFloating;

        if let Some(is_supported) = gui_ref.is_api_supported {
            if !is_supported(plugin, api, is_floating) {
                return Err(format!(
                    "CLAP plugin does not support GUI API {:?}",
                    host_win.platform
                ));
            }
        }
        let create_fn = gui_ref
            .create
            .ok_or_else(|| "CLAP GUI extension missing create()".to_string())?;
        if !create_fn(plugin, api, is_floating) {
            return Err("CLAP gui.create() returned false".into());
        }

        if let Some(set_scale) = gui_ref.set_scale {
            let _ = set_scale(plugin, host_win.scale_factor as f64);
        }
        if let Some(can_resize) = gui_ref.can_resize {
            host_win.can_resize = can_resize(plugin);
        }
        let (mut w, mut h) = (
            host_win.width().max(300) as u32,
            host_win.height().max(200) as u32,
        );
        if let Some(get_size) = gui_ref.get_size {
            if get_size(plugin, &mut w, &mut h) && w > 0 && h > 0 {
                let prev_resize = host_win.can_resize;
                host_win.can_resize = true;
                let _ = host_win.resize(w as i32, h as i32);
                host_win.can_resize = prev_resize;
            }
        }

        let attach_res: Result<(), String> = (|| {
            if !is_floating {
                let cw = host_win.to_clap_window()?;
                let set_parent = gui_ref
                    .set_parent
                    .ok_or_else(|| "CLAP GUI extension missing set_parent()".to_string())?;
                if !set_parent(plugin, &cw) {
                    return Err("CLAP gui.set_parent() returned false".into());
                }
            } else if host_win.parent_handle != 0 {
                let cw = host_win.to_clap_window()?;
                if let Some(set_transient) = gui_ref.set_transient {
                    let _ = set_transient(plugin, &cw);
                }
            }
            if let Some(show_fn) = gui_ref.show {
                if !show_fn(plugin) {
                    return Err("CLAP gui.show() returned false".into());
                }
            }
            Ok(())
        })();

        if let Err(err) = attach_res {
            if let Some(destroy_fn) = gui_ref.destroy {
                destroy_fn(plugin);
            }
            return Err(err);
        }

        host_win.state = PluginWindowState::Attached;
        Ok(Self {
            plugin,
            gui,
            is_open: true,
        })
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    /// Negotiate and apply a resized embedded editor viewport.
    ///
    /// # Safety
    /// `self.plugin` and `self.gui` must remain valid while open.
    pub unsafe fn request_resize(
        &mut self,
        host_win: &mut NativePluginWindowHost,
        width: u32,
        height: u32,
    ) -> Result<(u32, u32), String> {
        if !self.is_open {
            return Err("CLAP GUI session is closed".into());
        }
        let gui_ref = &*self.gui;
        let (mut w, mut h) = (width, height);
        if let Some(adjust) = gui_ref.adjust_size {
            let _ = adjust(self.plugin, &mut w, &mut h);
        }
        let clamped = host_win.resize(w as i32, h as i32)?;
        let cw = (clamped.right - clamped.left).max(1) as u32;
        let ch = (clamped.bottom - clamped.top).max(1) as u32;
        if let Some(set_size) = gui_ref.set_size {
            if !set_size(self.plugin, cw, ch) {
                return Err("CLAP gui.set_size() rejected requested dimensions".into());
            }
        }
        Ok((cw, ch))
    }

    /// Hide the embedded CLAP view without destroying it.
    ///
    /// # Safety
    /// `self.plugin` and `self.gui` must remain valid while open.
    pub unsafe fn hide(&mut self, host_win: &mut NativePluginWindowHost) -> Result<(), String> {
        if !self.is_open {
            return Err("CLAP GUI session is closed".into());
        }
        if let Some(hide_fn) = (*self.gui).hide {
            let _ = hide_fn(self.plugin);
        }
        host_win.state = PluginWindowState::Hidden;
        Ok(())
    }

    /// Destroy the CLAP GUI instance and clear parent bindings on `host_win`.
    ///
    /// # Safety
    /// `self.plugin` and `self.gui` must remain valid for teardown.
    pub unsafe fn close(&mut self, host_win: &mut NativePluginWindowHost) {
        if self.is_open {
            if let Some(destroy_fn) = (*self.gui).destroy {
                destroy_fn(self.plugin);
            }
            self.is_open = false;
        }
        host_win.detach();
    }
}

/// Active native VST3 COM `IPlugView` embedded view session driving `isPlatformTypeSupported -> getSize -> attached -> removed`.
pub struct Vst3PlugViewSession {
    view_ptr: *mut c_void,
    is_attached: bool,
}

impl Vst3PlugViewSession {
    /// Request an `"editor"` `IPlugView` from `controller` and attach it to `host_win`.
    ///
    /// # Safety
    /// `controller` must point to a valid VST3 `IEditController` COM interface.
    pub unsafe fn open_from_controller(
        controller: *mut c_void,
        host_win: &mut NativePluginWindowHost,
    ) -> Result<Self, String> {
        if controller.is_null() {
            return Err("VST3 IEditController pointer is null".into());
        }
        let vtbl = &*(*(controller as *const *const IEditControllerVtbl));
        let view_ptr = (vtbl.create_view)(controller, c"editor".as_ptr() as *const c_char);
        if view_ptr.is_null() {
            return Err("VST3 createView('editor') returned null".into());
        }
        Self::attach_view(view_ptr, host_win)
    }

    /// Attach an existing VST3 `IPlugView` COM pointer onto `host_win.parent_handle`.
    ///
    /// # Safety
    /// `view_ptr` must be a valid VST3 `IPlugView` COM interface pointer with an active refcount.
    pub unsafe fn attach_view(
        view_ptr: *mut c_void,
        host_win: &mut NativePluginWindowHost,
    ) -> Result<Self, String> {
        if view_ptr.is_null() {
            return Err("VST3 IPlugView pointer is null".into());
        }
        if host_win.parent_handle == 0 {
            return Err("Parent native window handle cannot be null".into());
        }
        let vtbl = &*(*(view_ptr as *const *const IPlugViewVtbl));
        let type_cstr = CString::new(host_win.platform.to_vst3_type_str())
            .map_err(|_| "Invalid VST3 platform type string".to_string())?;

        if (vtbl.is_platform_type_supported)(view_ptr, type_cstr.as_ptr()) != K_RESULT_OK {
            (vtbl.base.release)(view_ptr);
            return Err(format!(
                "VST3 IPlugView does not support platform '{}'",
                host_win.platform.to_vst3_type_str()
            ));
        }

        host_win.can_resize = (vtbl.can_resize)(view_ptr) == K_RESULT_OK;
        let mut rect = ViewRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if (vtbl.get_size)(view_ptr, &mut rect) == K_RESULT_OK
            && rect.right > rect.left
            && rect.bottom > rect.top
        {
            host_win.current_rect = rect;
        }

        let res = (vtbl.attached)(
            view_ptr,
            host_win.parent_handle as *mut c_void,
            type_cstr.as_ptr(),
        );
        if res != K_RESULT_OK {
            (vtbl.base.release)(view_ptr);
            return Err(format!("VST3 IPlugView::attached failed with code {res}"));
        }

        host_win.state = PluginWindowState::Attached;
        Ok(Self {
            view_ptr,
            is_attached: true,
        })
    }

    pub fn is_attached(&self) -> bool {
        self.is_attached
    }

    pub fn view_ptr(&self) -> *mut c_void {
        self.view_ptr
    }

    /// Constrain and apply a host resize to the attached `IPlugView`.
    ///
    /// # Safety
    /// `self.view_ptr` must remain valid while attached.
    pub unsafe fn resize(
        &mut self,
        host_win: &mut NativePluginWindowHost,
        width: i32,
        height: i32,
    ) -> Result<ViewRect, String> {
        if !self.is_attached || self.view_ptr.is_null() {
            return Err("VST3 IPlugView session is not attached".into());
        }
        let vtbl = &*(*(self.view_ptr as *const *const IPlugViewVtbl));
        let mut rect = host_win.resize(width, height)?;
        let _ = (vtbl.check_size_constraint)(self.view_ptr, &mut rect);
        if (vtbl.on_size)(self.view_ptr, &mut rect) != K_RESULT_OK {
            return Err("VST3 IPlugView::onSize failed".into());
        }
        host_win.current_rect = rect;
        Ok(rect)
    }

    /// Remove and release the `IPlugView` COM object, detaching `host_win`.
    ///
    /// # Safety
    /// `self.view_ptr` must remain valid until `close` finishes.
    pub unsafe fn close(&mut self, host_win: &mut NativePluginWindowHost) {
        if !self.view_ptr.is_null() {
            let vtbl = &*(*(self.view_ptr as *const *const IPlugViewVtbl));
            if self.is_attached {
                let _ = (vtbl.removed)(self.view_ptr);
                self.is_attached = false;
            }
            (vtbl.base.release)(self.view_ptr);
            self.view_ptr = std::ptr::null_mut();
        }
        host_win.detach();
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vst3_host::{FUnknownVtbl, TBool, TResult, TUID};
    use std::num::{NonZeroIsize, NonZeroU32};
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

    #[test]
    fn test_native_plugin_window_lifecycle_and_resizing() {
        let mut host = NativePluginWindowHost::new("vst3.synthesizer", "Synthesizer Pro");
        assert_eq!(host.state, PluginWindowState::Detached);
        assert_eq!(host.width(), 800);
        assert_eq!(host.height(), 600);

        // Fail on null handle
        assert!(host.attach_to_parent(0).is_err());

        // Attach with mock native handle
        assert!(host.attach_to_parent(0x12345678).is_ok());
        assert_eq!(host.state, PluginWindowState::Attached);

        // Resize within bounds
        let rect = host.resize(1024, 768).unwrap();
        assert_eq!(rect.right - rect.left, 1024);
        assert_eq!(rect.bottom - rect.top, 768);

        // Clamp to min/max
        let rect_clamped = host.resize(100, 5000).unwrap();
        assert_eq!(rect_clamped.right - rect_clamped.left, 300);
        assert_eq!(rect_clamped.bottom - rect_clamped.top, 2160);

        // Detach
        host.detach();
        assert_eq!(host.state, PluginWindowState::Detached);
        assert_eq!(host.parent_handle, 0);
    }

    #[test]
    fn test_raw_window_handle_extraction_and_clap_window() {
        let mut host = NativePluginWindowHost::new("clap.synth", "CLAP Embedded");

        let win32 = RawWindowHandle::Win32(raw_window_handle::Win32WindowHandle::new(
            NonZeroIsize::new(0x000B_1234).unwrap(),
        ));
        host.attach_raw_window_handle(win32).unwrap();
        assert_eq!(host.platform, NativePlatformWindowType::Hwnd);
        assert_eq!(host.parent_handle, 0x000B_1234);
        let cw = host.to_clap_window().unwrap();
        assert_eq!(
            unsafe { std::ffi::CStr::from_ptr(cw.api) },
            CLAP_WINDOW_API_WIN32
        );
        assert_eq!(unsafe { cw.specific.win32 } as usize, 0x000B_1234);

        let xcb = RawWindowHandle::Xcb(raw_window_handle::XcbWindowHandle::new(
            NonZeroU32::new(42).unwrap(),
        ));
        host.attach_raw_window_handle(xcb).unwrap();
        assert_eq!(host.platform, NativePlatformWindowType::X11);
        assert_eq!(host.parent_handle, 42);
        let cw_x11 = host.to_clap_window().unwrap();
        assert_eq!(
            unsafe { std::ffi::CStr::from_ptr(cw_x11.api) },
            CLAP_WINDOW_API_X11
        );
        assert_eq!(unsafe { cw_x11.specific.x11 }, 42);

        let zero_xlib = RawWindowHandle::Xlib(raw_window_handle::XlibWindowHandle::new(0));
        assert!(NativePlatformWindowType::from_raw_window_handle(zero_xlib).is_err());
    }

    // ---- Synthetic CLAP GUI extension mock ----
    static CLAP_CREATED: AtomicBool = AtomicBool::new(false);
    static CLAP_PARENTED: AtomicU32 = AtomicU32::new(0);
    static CLAP_SHOWN: AtomicBool = AtomicBool::new(false);
    static CLAP_WIDTH: AtomicU32 = AtomicU32::new(640);
    static CLAP_HEIGHT: AtomicU32 = AtomicU32::new(480);

    unsafe extern "C" fn mock_clap_is_api_supported(
        _p: *const clap_plugin,
        _api: *const c_char,
        _floating: bool,
    ) -> bool {
        true
    }
    unsafe extern "C" fn mock_clap_create(
        _p: *const clap_plugin,
        _api: *const c_char,
        _floating: bool,
    ) -> bool {
        CLAP_CREATED.store(true, Ordering::SeqCst);
        true
    }
    unsafe extern "C" fn mock_clap_destroy(_p: *const clap_plugin) {
        CLAP_CREATED.store(false, Ordering::SeqCst);
        CLAP_SHOWN.store(false, Ordering::SeqCst);
    }
    unsafe extern "C" fn mock_clap_set_scale(_p: *const clap_plugin, _scale: f64) -> bool {
        true
    }
    unsafe extern "C" fn mock_clap_get_size(
        _p: *const clap_plugin,
        w: *mut u32,
        h: *mut u32,
    ) -> bool {
        *w = CLAP_WIDTH.load(Ordering::SeqCst);
        *h = CLAP_HEIGHT.load(Ordering::SeqCst);
        true
    }
    unsafe extern "C" fn mock_clap_can_resize(_p: *const clap_plugin) -> bool {
        true
    }
    unsafe extern "C" fn mock_clap_adjust_size(
        _p: *const clap_plugin,
        w: *mut u32,
        h: *mut u32,
    ) -> bool {
        *w = (*w).max(320);
        *h = (*h).max(240);
        true
    }
    unsafe extern "C" fn mock_clap_set_size(_p: *const clap_plugin, w: u32, h: u32) -> bool {
        CLAP_WIDTH.store(w, Ordering::SeqCst);
        CLAP_HEIGHT.store(h, Ordering::SeqCst);
        true
    }
    unsafe extern "C" fn mock_clap_set_parent(
        _p: *const clap_plugin,
        win: *const clap_window,
    ) -> bool {
        #[allow(clippy::unnecessary_cast)]
        let val = unsafe { (*win).specific.x11 } as u32;
        CLAP_PARENTED.store(val, Ordering::SeqCst);
        val != 0
    }
    unsafe extern "C" fn mock_clap_show(_p: *const clap_plugin) -> bool {
        CLAP_SHOWN.store(true, Ordering::SeqCst);
        true
    }
    unsafe extern "C" fn mock_clap_hide(_p: *const clap_plugin) -> bool {
        CLAP_SHOWN.store(false, Ordering::SeqCst);
        true
    }

    #[test]
    fn test_clap_gui_session_embedded_lifecycle() {
        CLAP_CREATED.store(false, Ordering::SeqCst);
        CLAP_PARENTED.store(0, Ordering::SeqCst);
        CLAP_SHOWN.store(false, Ordering::SeqCst);
        CLAP_WIDTH.store(720, Ordering::SeqCst);
        CLAP_HEIGHT.store(480, Ordering::SeqCst);

        let plugin = clap_plugin {
            desc: std::ptr::null(),
            plugin_data: std::ptr::null_mut(),
            init: None,
            destroy: None,
            activate: None,
            deactivate: None,
            start_processing: None,
            stop_processing: None,
            reset: None,
            process: None,
            get_extension: None,
            on_main_thread: None,
        };
        let gui = clap_plugin_gui {
            is_api_supported: Some(mock_clap_is_api_supported),
            get_preferred_api: None,
            create: Some(mock_clap_create),
            destroy: Some(mock_clap_destroy),
            set_scale: Some(mock_clap_set_scale),
            get_size: Some(mock_clap_get_size),
            can_resize: Some(mock_clap_can_resize),
            get_resize_hints: None,
            adjust_size: Some(mock_clap_adjust_size),
            set_size: Some(mock_clap_set_size),
            set_parent: Some(mock_clap_set_parent),
            set_transient: None,
            suggest_title: None,
            show: Some(mock_clap_show),
            hide: Some(mock_clap_hide),
        };

        let mut host = NativePluginWindowHost::new("clap.demo", "CLAP Demo");
        host.platform = NativePlatformWindowType::X11;
        host.attach_to_parent(9911).unwrap();

        let mut session = unsafe { ClapGuiSession::open_embedded(&plugin, &gui, &mut host) }
            .expect("CLAP embedded GUI should attach");
        assert!(session.is_open());
        assert!(CLAP_CREATED.load(Ordering::SeqCst));
        assert!(CLAP_SHOWN.load(Ordering::SeqCst));
        assert_eq!(CLAP_PARENTED.load(Ordering::SeqCst), 9911);
        assert_eq!(host.width(), 720);
        assert_eq!(host.height(), 480);

        let (rw, rh) = unsafe { session.request_resize(&mut host, 960, 600) }.unwrap();
        assert_eq!((rw, rh), (960, 600));
        assert_eq!(CLAP_WIDTH.load(Ordering::SeqCst), 960);

        unsafe { session.hide(&mut host) }.unwrap();
        assert_eq!(host.state, PluginWindowState::Hidden);
        assert!(!CLAP_SHOWN.load(Ordering::SeqCst));

        unsafe { session.close(&mut host) };
        assert!(!session.is_open());
        assert!(!CLAP_CREATED.load(Ordering::SeqCst));
        assert_eq!(host.state, PluginWindowState::Detached);
    }

    // ---- Synthetic VST3 IPlugView COM mock ----
    #[repr(C)]
    struct MockPlugView {
        vtbl: *const IPlugViewVtbl,
        ref_count: AtomicU32,
        attached_parent: AtomicU32,
        width: i32,
        height: i32,
    }

    unsafe extern "system" fn mock_pv_qi(
        _this: *mut c_void,
        _iid: *const TUID,
        _obj: *mut *mut c_void,
    ) -> TResult {
        1
    }
    unsafe extern "system" fn mock_pv_add_ref(this: *mut c_void) -> u32 {
        (*(this as *mut MockPlugView))
            .ref_count
            .fetch_add(1, Ordering::SeqCst)
            + 1
    }
    unsafe extern "system" fn mock_pv_release(this: *mut c_void) -> u32 {
        (*(this as *mut MockPlugView))
            .ref_count
            .fetch_sub(1, Ordering::SeqCst)
            .saturating_sub(1)
    }
    unsafe extern "system" fn mock_pv_supported(
        _this: *mut c_void,
        platform_type: *const c_char,
    ) -> TResult {
        if platform_type.is_null() {
            1
        } else {
            K_RESULT_OK
        }
    }
    unsafe extern "system" fn mock_pv_attached(
        this: *mut c_void,
        parent: *mut c_void,
        _platform_type: *const c_char,
    ) -> TResult {
        if parent.is_null() {
            return 2;
        }
        (*(this as *mut MockPlugView))
            .attached_parent
            .store(parent as usize as u32, Ordering::SeqCst);
        K_RESULT_OK
    }
    unsafe extern "system" fn mock_pv_removed(this: *mut c_void) -> TResult {
        (*(this as *mut MockPlugView))
            .attached_parent
            .store(0, Ordering::SeqCst);
        K_RESULT_OK
    }
    unsafe extern "system" fn mock_pv_wheel(_this: *mut c_void, _d: f32) -> TResult {
        K_RESULT_OK
    }
    unsafe extern "system" fn mock_pv_key(
        _this: *mut c_void,
        _k: u16,
        _kc: i16,
        _m: i16,
    ) -> TResult {
        K_RESULT_OK
    }
    unsafe extern "system" fn mock_pv_get_size(this: *mut c_void, size: *mut ViewRect) -> TResult {
        let mv = &*(this as *const MockPlugView);
        *size = ViewRect {
            left: 0,
            top: 0,
            right: mv.width,
            bottom: mv.height,
        };
        K_RESULT_OK
    }
    unsafe extern "system" fn mock_pv_on_size(
        this: *mut c_void,
        new_size: *mut ViewRect,
    ) -> TResult {
        let mv = &mut *(this as *mut MockPlugView);
        mv.width = (*new_size).right - (*new_size).left;
        mv.height = (*new_size).bottom - (*new_size).top;
        K_RESULT_OK
    }
    unsafe extern "system" fn mock_pv_on_focus(_this: *mut c_void, _state: TBool) -> TResult {
        K_RESULT_OK
    }
    unsafe extern "system" fn mock_pv_set_frame(
        _this: *mut c_void,
        _frame: *mut c_void,
    ) -> TResult {
        K_RESULT_OK
    }
    unsafe extern "system" fn mock_pv_can_resize(_this: *mut c_void) -> TResult {
        K_RESULT_OK
    }
    unsafe extern "system" fn mock_pv_check_constraint(
        _this: *mut c_void,
        _rect: *mut ViewRect,
    ) -> TResult {
        K_RESULT_OK
    }

    #[test]
    fn test_vst3_plug_view_session_lifecycle() {
        static VTBL: IPlugViewVtbl = IPlugViewVtbl {
            base: FUnknownVtbl {
                query_interface: mock_pv_qi,
                add_ref: mock_pv_add_ref,
                release: mock_pv_release,
            },
            is_platform_type_supported: mock_pv_supported,
            attached: mock_pv_attached,
            removed: mock_pv_removed,
            on_wheel: mock_pv_wheel,
            on_key_down: mock_pv_key,
            on_key_up: mock_pv_key,
            get_size: mock_pv_get_size,
            on_size: mock_pv_on_size,
            on_focus: mock_pv_on_focus,
            set_frame: mock_pv_set_frame,
            can_resize: mock_pv_can_resize,
            check_size_constraint: mock_pv_check_constraint,
        };

        let mut view_obj = MockPlugView {
            vtbl: &VTBL,
            ref_count: AtomicU32::new(1),
            attached_parent: AtomicU32::new(0),
            width: 820,
            height: 540,
        };
        let view_ptr = (&mut view_obj as *mut MockPlugView).cast::<c_void>();

        let mut host = NativePluginWindowHost::new("vst3.demo", "VST3 Demo");
        host.attach_to_parent(0x55AA).unwrap();

        let mut session = unsafe { Vst3PlugViewSession::attach_view(view_ptr, &mut host) }
            .expect("VST3 IPlugView should attach");
        assert!(session.is_attached());
        assert_eq!(view_obj.attached_parent.load(Ordering::SeqCst), 0x55AA);
        assert_eq!(host.width(), 820);
        assert_eq!(host.height(), 540);

        let resized = unsafe { session.resize(&mut host, 1100, 700) }.unwrap();
        assert_eq!(resized.right - resized.left, 1100);
        assert_eq!(view_obj.width, 1100);

        unsafe { session.close(&mut host) };
        assert!(!session.is_attached());
        assert_eq!(view_obj.attached_parent.load(Ordering::SeqCst), 0);
        assert_eq!(view_obj.ref_count.load(Ordering::SeqCst), 0);
        assert_eq!(host.state, PluginWindowState::Detached);
    }
}

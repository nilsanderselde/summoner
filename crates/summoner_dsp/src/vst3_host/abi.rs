// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Steinberg VST3 COM ABI structs, vtables, `RustBStream`, and bundle path helpers.

use serde::{Deserialize, Serialize};
use std::ffi::{c_char, c_void};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI32, Ordering};

// Steinberg VST3 COM ABI Definitions & Constants
// ============================================================================

pub type TResult = i32;
pub type TBool = u8;
pub type TUID = [u8; 16];

pub const K_RESULT_OK: TResult = 0;
pub const K_RESULT_FALSE: TResult = 1;
pub const K_INVALID_ARGUMENT: TResult = 2;
pub const K_NOT_IMPLEMENTED: TResult = 3;
pub const K_INTERNAL_ERROR: TResult = 4;
pub const K_NOT_INITIALIZED: TResult = 5;

// Standard VST3 Interface Identifiers (IIDs)
pub const IID_FUNKNOWN: TUID = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46,
];
pub const IID_IPLUGIN_FACTORY: TUID = [
    0x7A, 0x4E, 0x86, 0x49, 0xED, 0x8A, 0x4F, 0xEB, 0x84, 0x44, 0x49, 0x82, 0x58, 0x16, 0xE9, 0x49,
];
pub const IID_ICOMPONENT: TUID = [
    0xE8, 0x31, 0xFF, 0x31, 0xF2, 0xD5, 0x47, 0x48, 0x92, 0x8E, 0xBB, 0xEE, 0x25, 0x69, 0x6E, 0x80,
];
pub const IID_IAUDIO_PROCESSOR: TUID = [
    0x42, 0x42, 0x20, 0x02, 0xDE, 0xD8, 0x42, 0x80, 0xA0, 0x41, 0x0E, 0xA2, 0xD4, 0x27, 0x5B, 0x2D,
];
pub const IID_IEDIT_CONTROLLER: TUID = [
    0xDC, 0xC5, 0x9B, 0x20, 0xA4, 0x87, 0x41, 0xBE, 0xA1, 0x4B, 0x10, 0x7E, 0x6A, 0x99, 0x54, 0x6E,
];
pub const IID_IPLUG_VIEW: TUID = [
    0x5B, 0xE3, 0x47, 0x60, 0x8F, 0x4B, 0x42, 0xB8, 0xB7, 0xDE, 0xD5, 0xDB, 0x9D, 0xEB, 0xBE, 0xFA,
];
pub const IID_IBSTREAM: TUID = [
    0xC3, 0x5D, 0x27, 0x2E, 0x2C, 0x94, 0x41, 0xEF, 0x8E, 0x70, 0xDC, 0xB0, 0x99, 0xBF, 0x1A, 0x43,
];
pub const IID_IPARAMETER_CHANGES: TUID = [
    0xA4, 0x77, 0x96, 0x63, 0xEE, 0xBB, 0x4A, 0x1E, 0x82, 0x7E, 0x59, 0x02, 0x82, 0x9D, 0x7A, 0x14,
];
pub const IID_IEVENT_LIST: TUID = [
    0x3A, 0xEC, 0xD6, 0xBD, 0xA7, 0x67, 0x04, 0x88, 0x49, 0x0E, 0xC1, 0xF8, 0xD8, 0x2F, 0x39, 0xF8,
];

// Media Types and Directions
pub const K_AUDIO: i32 = 0;
pub const K_EVENT: i32 = 1;
pub const K_INPUT: i32 = 0;
pub const K_OUTPUT: i32 = 1;

// Speaker Arrangements
pub const K_SPEAKER_ARR_STEREO: u64 = 0x03; // Left | Right

// Process Modes
pub const K_REALTIME: i32 = 0;
pub const K_SAMPLE_32: i32 = 0;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PClassInfo {
    pub cid: TUID,
    pub cardinality: i32,
    pub category: [c_char; 32],
    pub name: [c_char; 64],
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PFactoryInfo {
    pub vendor: [c_char; 64],
    pub url: [c_char; 256],
    pub email: [c_char; 128],
    pub flags: i32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BusInfo {
    pub media_type: i32,
    pub direction: i32,
    pub channel_count: i32,
    pub name: [u16; 128],
    pub bus_type: i32,
    pub flags: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ProcessSetup {
    pub process_mode: i32,
    pub symbolic_sample_size: i32,
    pub max_samples_per_block: i32,
    pub sample_rate: f64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AudioBusBuffers {
    pub num_channels: i32,
    pub silence_flags: u64,
    pub channel_buffers32: *mut *mut f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ProcessData {
    pub process_mode: i32,
    pub symbolic_sample_size: i32,
    pub num_samples: i32,
    pub num_inputs: i32,
    pub num_outputs: i32,
    pub inputs: *mut AudioBusBuffers,
    pub outputs: *mut AudioBusBuffers,
    pub input_parameter_changes: *mut c_void,
    pub output_parameter_changes: *mut c_void,
    pub input_events: *mut c_void,
    pub output_events: *mut c_void,
    pub process_context: *mut c_void,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ParameterInfo {
    pub id: u32,
    pub title: [u16; 128],
    pub short_title: [u16; 128],
    pub units: [u16; 128],
    pub step_count: i32,
    pub default_normalized_value: f64,
    pub unit_id: i32,
    pub flags: i32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

// ============================================================================
// COM VTable Definitions
// ============================================================================

#[repr(C)]
pub struct FUnknownVtbl {
    pub query_interface: unsafe extern "system" fn(
        this: *mut c_void,
        iid: *const TUID,
        obj: *mut *mut c_void,
    ) -> TResult,
    pub add_ref: unsafe extern "system" fn(this: *mut c_void) -> u32,
    pub release: unsafe extern "system" fn(this: *mut c_void) -> u32,
}

#[repr(C)]
pub struct IPluginFactoryVtbl {
    pub base: FUnknownVtbl,
    pub get_factory_info:
        unsafe extern "system" fn(this: *mut c_void, info: *mut PFactoryInfo) -> TResult,
    pub count_classes: unsafe extern "system" fn(this: *mut c_void) -> i32,
    pub get_class_info:
        unsafe extern "system" fn(this: *mut c_void, index: i32, info: *mut PClassInfo) -> TResult,
    pub create_instance: unsafe extern "system" fn(
        this: *mut c_void,
        cid: *const TUID,
        iid: *const TUID,
        obj: *mut *mut c_void,
    ) -> TResult,
}

#[repr(C)]
pub struct IComponentVtbl {
    pub base: FUnknownVtbl,
    pub initialize: unsafe extern "system" fn(this: *mut c_void, context: *mut c_void) -> TResult,
    pub terminate: unsafe extern "system" fn(this: *mut c_void) -> TResult,
    pub get_controller_class_id:
        unsafe extern "system" fn(this: *mut c_void, class_id: *mut TUID) -> TResult,
    pub set_io_mode: unsafe extern "system" fn(this: *mut c_void, mode: i32) -> TResult,
    pub get_bus_count:
        unsafe extern "system" fn(this: *mut c_void, media_type: i32, dir: i32) -> i32,
    pub get_bus_info: unsafe extern "system" fn(
        this: *mut c_void,
        media_type: i32,
        dir: i32,
        index: i32,
        bus: *mut BusInfo,
    ) -> TResult,
    pub get_routing_info: unsafe extern "system" fn(
        this: *mut c_void,
        in_info: *mut c_void,
        out_info: *mut c_void,
    ) -> TResult,
    pub activate_bus: unsafe extern "system" fn(
        this: *mut c_void,
        media_type: i32,
        dir: i32,
        index: i32,
        state: TBool,
    ) -> TResult,
    pub set_active: unsafe extern "system" fn(this: *mut c_void, state: TBool) -> TResult,
    pub set_state: unsafe extern "system" fn(this: *mut c_void, state: *mut c_void) -> TResult,
    pub get_state: unsafe extern "system" fn(this: *mut c_void, state: *mut c_void) -> TResult,
}

#[repr(C)]
pub struct IAudioProcessorVtbl {
    pub base: FUnknownVtbl,
    pub set_bus_arrangements: unsafe extern "system" fn(
        this: *mut c_void,
        inputs: *mut u64,
        num_ins: i32,
        outputs: *mut u64,
        num_outs: i32,
    ) -> TResult,
    pub get_bus_arrangement: unsafe extern "system" fn(
        this: *mut c_void,
        dir: i32,
        index: i32,
        arr: *mut u64,
    ) -> TResult,
    pub can_process_sample_size:
        unsafe extern "system" fn(this: *mut c_void, symbolic_sample_size: i32) -> TResult,
    pub get_latency_samples: unsafe extern "system" fn(this: *mut c_void) -> u32,
    pub setup_processing:
        unsafe extern "system" fn(this: *mut c_void, setup: *mut ProcessSetup) -> TResult,
    pub set_processing: unsafe extern "system" fn(this: *mut c_void, state: TBool) -> TResult,
    pub process: unsafe extern "system" fn(this: *mut c_void, data: *mut ProcessData) -> TResult,
    pub get_tail_samples: unsafe extern "system" fn(this: *mut c_void) -> u32,
}

#[repr(C)]
pub struct IEditControllerVtbl {
    pub base: FUnknownVtbl,
    pub set_component_state:
        unsafe extern "system" fn(this: *mut c_void, state: *mut c_void) -> TResult,
    pub set_state: unsafe extern "system" fn(this: *mut c_void, state: *mut c_void) -> TResult,
    pub get_state: unsafe extern "system" fn(this: *mut c_void, state: *mut c_void) -> TResult,
    pub get_parameter_count: unsafe extern "system" fn(this: *mut c_void) -> i32,
    pub get_parameter_info: unsafe extern "system" fn(
        this: *mut c_void,
        param_index: i32,
        info: *mut ParameterInfo,
    ) -> TResult,
    pub get_param_string_by_value: unsafe extern "system" fn(
        this: *mut c_void,
        id: u32,
        value_normalized: f64,
        string: *mut [u16; 128],
    ) -> TResult,
    pub get_param_value_by_string: unsafe extern "system" fn(
        this: *mut c_void,
        id: u32,
        string: *const u16,
        value_normalized: *mut f64,
    ) -> TResult,
    pub normalized_param_to_plain:
        unsafe extern "system" fn(this: *mut c_void, id: u32, value_normalized: f64) -> f64,
    pub plain_param_to_normalized:
        unsafe extern "system" fn(this: *mut c_void, id: u32, plain_value: f64) -> f64,
    pub get_param_normalized: unsafe extern "system" fn(this: *mut c_void, id: u32) -> f64,
    pub set_param_normalized:
        unsafe extern "system" fn(this: *mut c_void, id: u32, value: f64) -> TResult,
    pub set_component_handler:
        unsafe extern "system" fn(this: *mut c_void, handler: *mut c_void) -> TResult,
    pub create_view:
        unsafe extern "system" fn(this: *mut c_void, name: *const c_char) -> *mut c_void,
}

#[repr(C)]
pub struct IPlugViewVtbl {
    pub base: FUnknownVtbl,
    pub is_platform_type_supported:
        unsafe extern "system" fn(this: *mut c_void, platform_type: *const c_char) -> TResult,
    pub attached: unsafe extern "system" fn(
        this: *mut c_void,
        parent: *mut c_void,
        platform_type: *const c_char,
    ) -> TResult,
    pub removed: unsafe extern "system" fn(this: *mut c_void) -> TResult,
    pub on_wheel: unsafe extern "system" fn(this: *mut c_void, distance: f32) -> TResult,
    pub on_key_down: unsafe extern "system" fn(
        this: *mut c_void,
        key: u16,
        key_code: i16,
        modifiers: i16,
    ) -> TResult,
    pub on_key_up: unsafe extern "system" fn(
        this: *mut c_void,
        key: u16,
        key_code: i16,
        modifiers: i16,
    ) -> TResult,
    pub get_size: unsafe extern "system" fn(this: *mut c_void, size: *mut ViewRect) -> TResult,
    pub on_size: unsafe extern "system" fn(this: *mut c_void, new_size: *mut ViewRect) -> TResult,
    pub on_focus: unsafe extern "system" fn(this: *mut c_void, state: TBool) -> TResult,
    pub set_frame: unsafe extern "system" fn(this: *mut c_void, frame: *mut c_void) -> TResult,
    pub can_resize: unsafe extern "system" fn(this: *mut c_void) -> TResult,
    pub check_size_constraint:
        unsafe extern "system" fn(this: *mut c_void, rect: *mut ViewRect) -> TResult,
}

#[repr(C)]
pub struct IBStreamVtbl {
    pub base: FUnknownVtbl,
    pub read: unsafe extern "system" fn(
        this: *mut c_void,
        buffer: *mut c_void,
        num_bytes: i32,
        num_bytes_read: *mut i32,
    ) -> TResult,
    pub write: unsafe extern "system" fn(
        this: *mut c_void,
        buffer: *const c_void,
        num_bytes: i32,
        num_bytes_written: *mut i32,
    ) -> TResult,
    pub seek: unsafe extern "system" fn(
        this: *mut c_void,
        mode: i32,
        pos: i64,
        result: *mut i64,
    ) -> TResult,
    pub tell: unsafe extern "system" fn(this: *mut c_void, pos: *mut i64) -> TResult,
}

// ============================================================================
// In-Memory IBStream Implementation for State Persistence (Task F7)
// ============================================================================

#[repr(C)]
pub struct RustBStream {
    pub vptr: *const IBStreamVtbl,
    pub ref_count: AtomicI32,
    pub data: Vec<u8>,
    pub position: usize,
}

static RUST_BSTREAM_VTBL: IBStreamVtbl = IBStreamVtbl {
    base: FUnknownVtbl {
        query_interface: rust_bstream_query_interface,
        add_ref: rust_bstream_add_ref,
        release: rust_bstream_release,
    },
    read: rust_bstream_read,
    write: rust_bstream_write,
    seek: rust_bstream_seek,
    tell: rust_bstream_tell,
};

impl RustBStream {
    pub fn new(data: Vec<u8>) -> Box<Self> {
        Box::new(Self {
            vptr: &RUST_BSTREAM_VTBL,
            ref_count: AtomicI32::new(1),
            data,
            position: 0,
        })
    }
}

unsafe extern "system" fn rust_bstream_query_interface(
    this: *mut c_void,
    iid: *const TUID,
    obj: *mut *mut c_void,
) -> TResult {
    if obj.is_null() || iid.is_null() {
        return K_INVALID_ARGUMENT;
    }
    let iid_ref = *iid;
    if iid_ref == IID_FUNKNOWN || iid_ref == IID_IBSTREAM {
        *obj = this;
        rust_bstream_add_ref(this);
        K_RESULT_OK
    } else {
        *obj = std::ptr::null_mut();
        K_RESULT_FALSE
    }
}

unsafe extern "system" fn rust_bstream_add_ref(this: *mut c_void) -> u32 {
    let stream = &*(this as *mut RustBStream);
    stream.ref_count.fetch_add(1, Ordering::SeqCst) as u32 + 1
}

unsafe extern "system" fn rust_bstream_release(this: *mut c_void) -> u32 {
    let stream = &*(this as *mut RustBStream);
    let count = stream.ref_count.fetch_sub(1, Ordering::SeqCst) - 1;
    if count == 0 {
        let _ = Box::from_raw(this as *mut RustBStream);
    }
    count as u32
}

pub(super) unsafe extern "system" fn rust_bstream_read(
    this: *mut c_void,
    buffer: *mut c_void,
    num_bytes: i32,
    num_bytes_read: *mut i32,
) -> TResult {
    let stream = &mut *(this as *mut RustBStream);
    if buffer.is_null() || num_bytes < 0 {
        return K_INVALID_ARGUMENT;
    }
    let to_read = (num_bytes as usize).min(stream.data.len().saturating_sub(stream.position));
    if to_read > 0 {
        std::ptr::copy_nonoverlapping(
            stream.data.as_ptr().add(stream.position),
            buffer as *mut u8,
            to_read,
        );
        stream.position += to_read;
    }
    if !num_bytes_read.is_null() {
        *num_bytes_read = to_read as i32;
    }
    K_RESULT_OK
}

pub(super) unsafe extern "system" fn rust_bstream_write(
    this: *mut c_void,
    buffer: *const c_void,
    num_bytes: i32,
    num_bytes_written: *mut i32,
) -> TResult {
    let stream = &mut *(this as *mut RustBStream);
    if buffer.is_null() || num_bytes < 0 {
        return K_INVALID_ARGUMENT;
    }
    let count = num_bytes as usize;
    if stream.position + count > stream.data.len() {
        stream.data.resize(stream.position + count, 0);
    }
    std::ptr::copy_nonoverlapping(
        buffer as *const u8,
        stream.data.as_mut_ptr().add(stream.position),
        count,
    );
    stream.position += count;
    if !num_bytes_written.is_null() {
        *num_bytes_written = count as i32;
    }
    K_RESULT_OK
}

pub(super) unsafe extern "system" fn rust_bstream_seek(
    this: *mut c_void,
    mode: i32,
    pos: i64,
    result: *mut i64,
) -> TResult {
    let stream = &mut *(this as *mut RustBStream);
    let new_pos = match mode {
        0 => pos,                            // SeekSet
        1 => stream.position as i64 + pos,   // SeekCur
        2 => stream.data.len() as i64 + pos, // SeekEnd
        _ => return K_INVALID_ARGUMENT,
    };
    if new_pos < 0 {
        return K_INVALID_ARGUMENT;
    }
    stream.position = new_pos as usize;
    if !result.is_null() {
        *result = new_pos;
    }
    K_RESULT_OK
}

pub(super) unsafe extern "system" fn rust_bstream_tell(
    this: *mut c_void,
    pos: *mut i64,
) -> TResult {
    let stream = &*(this as *mut RustBStream);
    if !pos.is_null() {
        *pos = stream.position as i64;
    }
    K_RESULT_OK
}

// ============================================================================
// Cross-Platform VST3 Bundle Binary Resolution (Task F1)
// ============================================================================

/// Locate the executable dynamic library within a `.vst3` bundle directory or raw file.
pub fn resolve_vst3_binary_path(bundle_path: &Path) -> Result<PathBuf, String> {
    if !bundle_path.exists() {
        return Err(format!("VST3 path does not exist: {:?}", bundle_path));
    }

    if bundle_path.is_file() {
        return Ok(bundle_path.to_path_buf());
    }

    let stem = bundle_path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| "Invalid bundle path stem".to_string())?;

    // Check platform-specific locations within the VST3 bundle:
    #[cfg(target_os = "windows")]
    {
        let win_64 = bundle_path
            .join("Contents")
            .join("x86_64-win")
            .join(format!("{}.vst3", stem));
        if win_64.exists() {
            return Ok(win_64);
        }
        let win_arm64 = bundle_path
            .join("Contents")
            .join("arm64-win")
            .join(format!("{}.vst3", stem));
        if win_arm64.exists() {
            return Ok(win_arm64);
        }
    }

    #[cfg(target_os = "macos")]
    {
        let mac_binary = bundle_path.join("Contents").join("MacOS").join(stem);
        if mac_binary.exists() {
            return Ok(mac_binary);
        }
    }

    #[cfg(target_os = "linux")]
    {
        let linux_x86_64 = bundle_path
            .join("Contents")
            .join("x86_64-linux")
            .join(format!("{}.so", stem));
        if linux_x86_64.exists() {
            return Ok(linux_x86_64);
        }
        let linux_vst3 = bundle_path
            .join("Contents")
            .join("x86_64-linux")
            .join(format!("{}.vst3", stem));
        if linux_vst3.exists() {
            return Ok(linux_vst3);
        }
    }

    // Fallback: look for any .vst3, .dll, .so, or dylib inside Contents/
    if let Ok(entries) = std::fs::read_dir(bundle_path.join("Contents")) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                return Ok(path);
            }
        }
    }

    Ok(bundle_path.to_path_buf())
}

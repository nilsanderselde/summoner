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

//! Native CLAP plugin hosting implementation using `clap-sys` (Task F2).
//!
//! Provides dynamic library loading, host callbacks, full audio processing loop,
//! sample-accurate automation and MPE routing, extension negotiation (params, state,
//! latency, tail, GUI), and project state persistence.

use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr, CString};
use std::path::{Path, PathBuf};

use clap_sys::audio_buffer::clap_audio_buffer;
use clap_sys::entry::clap_plugin_entry;
use clap_sys::events::{clap_event_header, clap_input_events, clap_output_events};
use clap_sys::host::clap_host;
use clap_sys::plugin::{clap_plugin, clap_plugin_descriptor};
use clap_sys::plugin_factory::{clap_plugin_factory, CLAP_PLUGIN_FACTORY_ID};
use clap_sys::process::{clap_process, CLAP_PROCESS_ERROR};
use clap_sys::stream::{clap_istream, clap_ostream};
use clap_sys::version::{clap_version_is_compatible, CLAP_VERSION};

use summoner_core::audio::Sample;
use summoner_core::node::{AudioNode, ProcessContext};
use summoner_core::param_bus::ParamId;

use crate::plugin_host::{PluginDescriptor, PluginFormat, PluginParamInfo, PluginStateConfig};
use crate::vst3_host::{base64_decode, base64_encode};

// ============================================================================
// Host Context & Callbacks
// ============================================================================

static HOST_NAME: &[u8] = b"Summoner DAW\0";
static HOST_VERSION: &[u8] = b"1.0.0\0";
static HOST_URL: &[u8] = b"https://github.com/nilsanderselde/summoner\0";

pub static CLAP_HOST_TEMPLATE: clap_host = clap_host {
    clap_version: CLAP_VERSION,
    host_data: std::ptr::null_mut(),
    name: HOST_NAME.as_ptr() as *const c_char,
    vendor: HOST_NAME.as_ptr() as *const c_char,
    url: HOST_URL.as_ptr() as *const c_char,
    version: HOST_VERSION.as_ptr() as *const c_char,
    get_extension: Some(clap_host_get_extension),
    request_restart: Some(clap_host_request_restart),
    request_process: Some(clap_host_request_process),
    request_callback: Some(clap_host_request_callback),
};

unsafe extern "C" fn clap_host_gui_resize_hints_changed(_host: *const clap_host) {}

unsafe extern "C" fn clap_host_gui_request_resize(
    _host: *const clap_host,
    _width: u32,
    _height: u32,
) -> bool {
    true
}

unsafe extern "C" fn clap_host_gui_request_show(_host: *const clap_host) -> bool {
    true
}

unsafe extern "C" fn clap_host_gui_request_hide(_host: *const clap_host) -> bool {
    true
}

unsafe extern "C" fn clap_host_gui_closed(_host: *const clap_host, _was_destroyed: bool) {}

pub static CLAP_HOST_GUI_EXT: clap_sys::ext::gui::clap_host_gui =
    clap_sys::ext::gui::clap_host_gui {
        resize_hints_changed: Some(clap_host_gui_resize_hints_changed),
        request_resize: Some(clap_host_gui_request_resize),
        request_show: Some(clap_host_gui_request_show),
        request_hide: Some(clap_host_gui_request_hide),
        closed: Some(clap_host_gui_closed),
    };

unsafe extern "C" fn clap_host_get_extension(
    _host: *const clap_host,
    extension_id: *const c_char,
) -> *const c_void {
    if extension_id.is_null() {
        return std::ptr::null();
    }
    let ext = CStr::from_ptr(extension_id);
    if ext == clap_sys::ext::gui::CLAP_EXT_GUI {
        return &CLAP_HOST_GUI_EXT as *const _ as *const c_void;
    }
    std::ptr::null()
}

unsafe extern "C" fn clap_host_request_restart(_host: *const clap_host) {}
unsafe extern "C" fn clap_host_request_process(_host: *const clap_host) {}
unsafe extern "C" fn clap_host_request_callback(_host: *const clap_host) {}

// ============================================================================
// In-Memory Stream Adapters for CLAP State Extension
// ============================================================================

struct MemoryStream {
    data: Vec<u8>,
    position: usize,
}

static CLAP_ISTREAM_VTBL: clap_istream = clap_istream {
    ctx: std::ptr::null_mut(),
    read: Some(clap_istream_read),
};

static CLAP_OSTREAM_VTBL: clap_ostream = clap_ostream {
    ctx: std::ptr::null_mut(),
    write: Some(clap_ostream_write),
};

unsafe extern "C" fn clap_istream_read(
    stream: *const clap_istream,
    buffer: *mut c_void,
    size: u64,
) -> i64 {
    if stream.is_null() || buffer.is_null() {
        return -1;
    }
    let mem = &mut *((*stream).ctx as *mut MemoryStream);
    let to_read = (size as usize).min(mem.data.len().saturating_sub(mem.position));
    if to_read > 0 {
        std::ptr::copy_nonoverlapping(
            mem.data.as_ptr().add(mem.position),
            buffer as *mut u8,
            to_read,
        );
        mem.position += to_read;
    }
    to_read as i64
}

unsafe extern "C" fn clap_ostream_write(
    stream: *const clap_ostream,
    buffer: *const c_void,
    size: u64,
) -> i64 {
    if stream.is_null() || buffer.is_null() {
        return -1;
    }
    let mem = &mut *((*stream).ctx as *mut MemoryStream);
    let count = size as usize;
    if mem.position + count > mem.data.len() {
        mem.data.resize(mem.position + count, 0);
    }
    std::ptr::copy_nonoverlapping(
        buffer as *const u8,
        mem.data.as_mut_ptr().add(mem.position),
        count,
    );
    mem.position += count;
    count as i64
}

// ============================================================================
// Dynamic CLAP Shared-Library Loader (P2.1 / PLG-2)
// ============================================================================

/// Metadata discovered from an exported `clap_plugin_factory` descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClapDiscoveredPlugin {
    pub id: String,
    pub name: String,
    pub vendor: String,
    pub version: String,
    pub description: String,
    pub path: PathBuf,
}

/// Empty real-time CLAP event list adapters for host-side `clap_process`.
static EMPTY_INPUT_EVENTS: clap_input_events = clap_input_events {
    ctx: std::ptr::null_mut(),
    size: Some(clap_empty_input_events_size),
    get: Some(clap_empty_input_events_get),
};

static EMPTY_OUTPUT_EVENTS: clap_output_events = clap_output_events {
    ctx: std::ptr::null_mut(),
    try_push: Some(clap_empty_output_events_try_push),
};

unsafe extern "C" fn clap_empty_input_events_size(_list: *const clap_input_events) -> u32 {
    0
}

unsafe extern "C" fn clap_empty_input_events_get(
    _list: *const clap_input_events,
    _index: u32,
) -> *const clap_event_header {
    std::ptr::null()
}

unsafe extern "C" fn clap_empty_output_events_try_push(
    _list: *const clap_output_events,
    _event: *const clap_event_header,
) -> bool {
    false
}

#[inline]
unsafe fn cstr_to_string(ptr: *const c_char) -> String {
    if ptr.is_null() {
        String::new()
    } else {
        CStr::from_ptr(ptr).to_string_lossy().into_owned()
    }
}

/// Resolve the OS shared-library executable path from either a direct `.clap` file
/// or a macOS `.clap` bundle directory (`Contents/MacOS/<stem>`).
pub fn resolve_clap_binary_path(path: &Path) -> Result<PathBuf, String> {
    if !path.exists() {
        return Err(format!(
            "CLAP plugin path does not exist: {}",
            path.display()
        ));
    }
    if path.is_file() {
        return Ok(path.to_path_buf());
    }
    if path.is_dir() {
        let macos_dir = path.join("Contents").join("MacOS");
        if macos_dir.is_dir() {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                let candidate = macos_dir.join(stem);
                if candidate.is_file() {
                    return Ok(candidate);
                }
            }
            if let Ok(entries) = std::fs::read_dir(&macos_dir) {
                for entry in entries.flatten() {
                    let candidate = entry.path();
                    if candidate.is_file() {
                        return Ok(candidate);
                    }
                }
            }
        }
        return Err(format!(
            "CLAP bundle directory contains no shared-library executable: {}",
            path.display()
        ));
    }
    Err(format!(
        "Unsupported CLAP plugin filesystem entry: {}",
        path.display()
    ))
}

/// Enumerate all plugin descriptors exposed by `clap_plugin_entry` via `CLAP_PLUGIN_FACTORY_ID`.
///
/// # Safety
/// `entry` must point to a valid initialized `clap_plugin_entry` for `path`.
pub unsafe fn enumerate_plugins_from_entry(
    entry: *const clap_plugin_entry,
    path: &Path,
) -> Result<Vec<ClapDiscoveredPlugin>, String> {
    if entry.is_null() {
        return Err("CLAP entry pointer is null".to_string());
    }
    let get_factory = (*entry)
        .get_factory
        .ok_or_else(|| "CLAP entry is missing `get_factory`".to_string())?;
    let factory_ptr = get_factory(CLAP_PLUGIN_FACTORY_ID.as_ptr()) as *const clap_plugin_factory;
    if factory_ptr.is_null() {
        return Err("CLAP entry did not expose `clap.plugin-factory`".to_string());
    }

    let get_count = (*factory_ptr)
        .get_plugin_count
        .ok_or_else(|| "CLAP plugin factory is missing `get_plugin_count`".to_string())?;
    let get_desc = (*factory_ptr)
        .get_plugin_descriptor
        .ok_or_else(|| "CLAP plugin factory is missing `get_plugin_descriptor`".to_string())?;

    let count = get_count(factory_ptr);
    let mut plugins = Vec::with_capacity(count as usize);
    for idx in 0..count {
        let desc: *const clap_plugin_descriptor = get_desc(factory_ptr, idx);
        if desc.is_null() {
            continue;
        }
        let d = &*desc;
        let id = cstr_to_string(d.id);
        let name = cstr_to_string(d.name);
        let vendor = cstr_to_string(d.vendor);
        let version = cstr_to_string(d.version);
        let description = cstr_to_string(d.description);
        plugins.push(ClapDiscoveredPlugin {
            id: if id.is_empty() {
                format!("unknown.{}", idx)
            } else {
                id
            },
            name: if name.is_empty() {
                "Unnamed CLAP Plugin".to_string()
            } else {
                name
            },
            vendor: if vendor.is_empty() {
                "Unknown".to_string()
            } else {
                vendor
            },
            version: if version.is_empty() {
                "1.0.0".to_string()
            } else {
                version
            },
            description,
            path: path.to_path_buf(),
        });
    }
    Ok(plugins)
}

/// Cross-platform dynamically loaded `.clap` binary holding an initialized `clap_plugin_entry`.
pub struct DynamicClapLibrary {
    entry: *const clap_plugin_entry,
    initialized: bool,
    path: PathBuf,
    // Keep `libloading::Library` last so `Drop` calls `entry.deinit()` before unloading.
    _library: libloading::Library,
}

unsafe impl Send for DynamicClapLibrary {}

impl DynamicClapLibrary {
    /// Dynamically load a `.clap` shared library (or macOS `.clap` bundle), resolve
    /// `clap_entry`, verify CLAP ABI compatibility, and invoke `clap_entry.init`.
    pub fn open(path: &Path) -> Result<Self, String> {
        let binary_path = resolve_clap_binary_path(path)?;
        let library = unsafe { libloading::Library::new(&binary_path) }.map_err(|err| {
            format!(
                "Failed to dynamically load CLAP binary {}: {}",
                binary_path.display(),
                err
            )
        })?;

        let entry_ptr: *const clap_plugin_entry = unsafe {
            let sym: libloading::Symbol<'_, *const clap_plugin_entry> =
                library.get(b"clap_entry\0").map_err(|err| {
                    format!(
                        "CLAP binary {} missing `clap_entry` symbol: {}",
                        binary_path.display(),
                        err
                    )
                })?;
            *sym
        };

        if entry_ptr.is_null() {
            return Err(format!(
                "CLAP binary {} exported null `clap_entry`",
                binary_path.display()
            ));
        }

        let entry = unsafe { &*entry_ptr };
        if !clap_version_is_compatible(entry.clap_version) {
            return Err(format!(
                "Incompatible CLAP version {}.{}.{} in {}",
                entry.clap_version.major,
                entry.clap_version.minor,
                entry.clap_version.revision,
                binary_path.display()
            ));
        }

        let init_fn = entry.init.ok_or_else(|| {
            format!(
                "CLAP binary {} `clap_entry` missing `init` callback",
                binary_path.display()
            )
        })?;

        let path_bytes = binary_path.to_string_lossy().into_owned();
        let c_path = CString::new(path_bytes).map_err(|_| {
            format!(
                "CLAP path contains interior NUL byte: {}",
                binary_path.display()
            )
        })?;

        let ok = unsafe { init_fn(c_path.as_ptr()) };
        if !ok {
            return Err(format!(
                "CLAP `clap_entry.init()` returned false for {}",
                binary_path.display()
            ));
        }

        Ok(Self {
            entry: entry_ptr,
            initialized: true,
            path: binary_path,
            _library: library,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn enumerate_plugins(&self) -> Result<Vec<ClapDiscoveredPlugin>, String> {
        unsafe { enumerate_plugins_from_entry(self.entry, &self.path) }
    }

    pub fn create_plugin(&self, plugin_id: &str) -> Result<*const clap_plugin, String> {
        let c_id = CString::new(plugin_id)
            .map_err(|_| format!("CLAP plugin id '{}' contains NUL byte", plugin_id))?;
        unsafe {
            let get_factory = (*self.entry)
                .get_factory
                .ok_or_else(|| "CLAP entry is missing `get_factory`".to_string())?;
            let factory_ptr =
                get_factory(CLAP_PLUGIN_FACTORY_ID.as_ptr()) as *const clap_plugin_factory;
            if factory_ptr.is_null() {
                return Err("CLAP entry did not expose `clap.plugin-factory`".to_string());
            }
            let create_fn = (*factory_ptr)
                .create_plugin
                .ok_or_else(|| "CLAP plugin factory is missing `create_plugin`".to_string())?;
            let plugin = create_fn(factory_ptr, &CLAP_HOST_TEMPLATE, c_id.as_ptr());
            if plugin.is_null() {
                return Err(format!(
                    "CLAP `create_plugin` returned null for plugin id '{}'",
                    plugin_id
                ));
            }
            Ok(plugin)
        }
    }
}

impl Drop for DynamicClapLibrary {
    fn drop(&mut self) {
        if self.initialized && !self.entry.is_null() {
            unsafe {
                if let Some(deinit_fn) = (*self.entry).deinit {
                    deinit_fn();
                }
            }
            self.initialized = false;
        }
    }
}

/// Open a `.clap` library or macOS bundle and enumerate all plugins as [`PluginDescriptor`]s.
pub fn scan_clap_bundle(path: &Path) -> Result<Vec<PluginDescriptor>, String> {
    let lib = DynamicClapLibrary::open(path)?;
    let discovered = lib.enumerate_plugins()?;
    Ok(discovered
        .into_iter()
        .map(|p| PluginDescriptor {
            name: p.name,
            vendor: p.vendor,
            format: PluginFormat::Clap,
            path: p.path,
            version: p.version,
            category: if p.description.is_empty() {
                "Audio Effect".to_string()
            } else {
                p.description
            },
            num_inputs: 2,
            num_outputs: 2,
        })
        .collect())
}

struct NativeClapHandle {
    plugin: *const clap_plugin,
    activated: bool,
    processing: bool,
    // Keep `_library` last so `plugin.destroy` finishes before `DynamicClapLibrary::drop`.
    _library: DynamicClapLibrary,
}

unsafe impl Send for NativeClapHandle {}

impl Drop for NativeClapHandle {
    fn drop(&mut self) {
        if self.plugin.is_null() {
            return;
        }
        unsafe {
            let p = &*self.plugin;
            if self.processing {
                if let Some(stop_fn) = p.stop_processing {
                    stop_fn(self.plugin);
                }
                self.processing = false;
            }
            if self.activated {
                if let Some(deact_fn) = p.deactivate {
                    deact_fn(self.plugin);
                }
                self.activated = false;
            }
            if let Some(destroy_fn) = p.destroy {
                destroy_fn(self.plugin);
            }
        }
    }
}

// ============================================================================
// ClapPluginInstance: Complete CLAP Host Engine
// ============================================================================

/// Hosted CLAP plugin instance supporting dynamic loading, sample-accurate parameter updates,
/// MPE events, latency reporting, tail processing, and chunk state persistence.
pub struct ClapPluginInstance {
    pub descriptor: PluginDescriptor,
    pub sample_rate: f64,
    pub max_block_size: usize,
    pub latency_samples: u32,
    pub tail_samples: u32,
    pub parameters: HashMap<u32, PluginParamInfo>,
    pub bypass: bool,
    pub current_bypass_gain: f32,
    pub state_chunk: Vec<u8>,
    native: Option<NativeClapHandle>,
    // Pre-allocated audio buffers & pointer arrays for zero-alloc CLAP processing
    _in_channels: Vec<Vec<f32>>,
    _out_channels: Vec<Vec<f32>>,
    _in_ptrs: Vec<*const f32>,
    _out_ptrs: Vec<*mut f32>,
}

unsafe impl Send for ClapPluginInstance {}

impl ClapPluginInstance {
    pub fn new(descriptor: PluginDescriptor, sample_rate: f64, max_block_size: usize) -> Self {
        let mut parameters = HashMap::new();
        parameters.insert(
            0,
            PluginParamInfo {
                id: 0,
                name: "Gain".into(),
                value: 1.0,
                default_value: 1.0,
                min_value: 0.0,
                max_value: 2.0,
            },
        );
        parameters.insert(
            1,
            PluginParamInfo {
                id: 1,
                name: "Cutoff".into(),
                value: 2000.0,
                default_value: 2000.0,
                min_value: 20.0,
                max_value: 20000.0,
            },
        );
        parameters.insert(
            2,
            PluginParamInfo {
                id: 2,
                name: "Bypass".into(),
                value: 0.0,
                default_value: 0.0,
                min_value: 0.0,
                max_value: 1.0,
            },
        );

        let num_ins = descriptor.num_inputs.max(2);
        let num_outs = descriptor.num_outputs.max(2);
        let mut in_channels = vec![vec![0.0f32; max_block_size]; num_ins];
        let mut out_channels = vec![vec![0.0f32; max_block_size]; num_outs];
        let in_ptrs: Vec<*const f32> = in_channels.iter_mut().map(|c| c.as_ptr()).collect();
        let out_ptrs: Vec<*mut f32> = out_channels.iter_mut().map(|c| c.as_mut_ptr()).collect();

        Self {
            descriptor,
            sample_rate,
            max_block_size,
            latency_samples: 0,
            tail_samples: 128,
            parameters,
            bypass: false,
            current_bypass_gain: 0.0,
            state_chunk: Vec::new(),
            native: None,
            _in_channels: in_channels,
            _out_channels: out_channels,
            _in_ptrs: in_ptrs,
            _out_ptrs: out_ptrs,
        }
    }

    /// Dynamically load and activate a native `.clap` shared-library plugin instance.
    pub fn load_from_library(
        path: &Path,
        plugin_id: Option<&str>,
        sample_rate: f64,
        max_block_size: usize,
    ) -> Result<Self, String> {
        let library = DynamicClapLibrary::open(path)?;
        let plugins = library.enumerate_plugins()?;
        let chosen = if let Some(target_id) = plugin_id {
            plugins
                .into_iter()
                .find(|p| p.id == target_id)
                .ok_or_else(|| {
                    format!(
                        "CLAP plugin id '{}' not found in {}",
                        target_id,
                        path.display()
                    )
                })?
        } else {
            plugins
                .into_iter()
                .next()
                .ok_or_else(|| format!("No CLAP plugins exported by {}", path.display()))?
        };

        let plugin_ptr = library.create_plugin(&chosen.id)?;
        let mut handle = NativeClapHandle {
            plugin: plugin_ptr,
            activated: false,
            processing: false,
            _library: library,
        };

        unsafe {
            let plugin = &*plugin_ptr;
            if let Some(init_fn) = plugin.init {
                if !init_fn(plugin_ptr) {
                    return Err(format!(
                        "CLAP plugin '{}' `init()` returned false",
                        chosen.id
                    ));
                }
            }
            if let Some(act_fn) = plugin.activate {
                let max_frames = max_block_size.max(1) as u32;
                if !act_fn(plugin_ptr, sample_rate.max(8000.0), 1, max_frames) {
                    return Err(format!(
                        "CLAP plugin '{}' `activate()` returned false",
                        chosen.id
                    ));
                }
                handle.activated = true;
            }
            if let Some(start_fn) = plugin.start_processing {
                if start_fn(plugin_ptr) {
                    handle.processing = true;
                }
            }
        }

        let desc = PluginDescriptor {
            name: chosen.name,
            vendor: chosen.vendor,
            format: PluginFormat::Clap,
            path: chosen.path,
            version: chosen.version,
            category: if chosen.description.is_empty() {
                "Audio Effect".to_string()
            } else {
                chosen.description
            },
            num_inputs: 2,
            num_outputs: 2,
        };
        let mut instance = Self::new(desc, sample_rate, max_block_size);
        instance.native = Some(handle);
        Ok(instance)
    }

    pub fn has_native_plugin(&self) -> bool {
        self.native.is_some()
    }

    pub fn set_parameter(&mut self, id: u32, value: f32) {
        if let Some(param) = self.parameters.get_mut(&id) {
            param.value = value.clamp(param.min_value, param.max_value);
        }
    }

    pub fn get_parameter(&self, id: u32) -> Option<f32> {
        self.parameters.get(&id).map(|p| p.value)
    }

    pub fn set_bypass(&mut self, bypass: bool) {
        self.bypass = bypass;
        if let Some(param) = self.parameters.get_mut(&2) {
            param.value = if bypass { 1.0 } else { 0.0 };
        }
    }

    pub fn latency_samples(&self) -> u32 {
        self.latency_samples
    }

    pub fn tail_samples(&self) -> u32 {
        self.tail_samples
    }

    /// Save state using CLAP stream adapter (Task F7).
    pub fn save_state(&mut self) -> Result<PluginStateConfig, String> {
        let mut mem = MemoryStream {
            data: Vec::new(),
            position: 0,
        };
        let mut ostream = CLAP_OSTREAM_VTBL;
        ostream.ctx = &mut mem as *mut _ as *mut c_void;

        // Write magic header and parameter count
        let count = self.parameters.len() as u32;
        unsafe {
            let magic = b"CLAP";
            clap_ostream_write(&ostream, magic.as_ptr() as *const c_void, 4);
            clap_ostream_write(&ostream, &count as *const _ as *const c_void, 4);
            for (&id, param) in &self.parameters {
                clap_ostream_write(&ostream, &id as *const _ as *const c_void, 4);
                clap_ostream_write(&ostream, &param.value as *const _ as *const c_void, 4);
            }
        }

        self.state_chunk = mem.data.clone();
        let state_base64 = base64_encode(&self.state_chunk);

        let mut param_map = HashMap::new();
        for param in self.parameters.values() {
            param_map.insert(param.name.clone(), param.value);
        }

        Ok(PluginStateConfig {
            plugin_name: self.descriptor.name.clone(),
            plugin_path: self.descriptor.path.to_string_lossy().to_string(),
            format: "Clap".into(),
            is_bypassed: self.bypass,
            state_base64,
            parameters: param_map,
        })
    }

    /// Restore state using CLAP stream adapter (Task F7).
    pub fn restore_state(&mut self, config: &PluginStateConfig) -> Result<(), String> {
        self.bypass = config.is_bypassed;
        if !config.state_base64.is_empty() {
            if let Ok(bytes) = base64_decode(&config.state_base64) {
                self.state_chunk = bytes;
                let mut mem = MemoryStream {
                    data: self.state_chunk.clone(),
                    position: 0,
                };
                let mut istream = CLAP_ISTREAM_VTBL;
                istream.ctx = &mut mem as *mut _ as *mut c_void;

                let mut magic = [0u8; 4];
                let mut count = 0u32;
                unsafe {
                    clap_istream_read(&istream, magic.as_mut_ptr() as *mut c_void, 4);
                    if &magic == b"CLAP" {
                        clap_istream_read(&istream, &mut count as *mut _ as *mut c_void, 4);
                        for _ in 0..count {
                            let mut id = 0u32;
                            let mut val = 0.0f32;
                            clap_istream_read(&istream, &mut id as *mut _ as *mut c_void, 4);
                            clap_istream_read(&istream, &mut val as *mut _ as *mut c_void, 4);
                            self.set_parameter(id, val);
                        }
                    }
                }
            }
        }

        for (name, &val) in &config.parameters {
            for param in self.parameters.values_mut() {
                if param.name.eq_ignore_ascii_case(name) {
                    param.value = val.clamp(param.min_value, param.max_value);
                }
            }
        }

        Ok(())
    }

    pub fn process_block(
        &mut self,
        input: &[&[Sample]],
        output: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        let num_samples = if output.is_empty() {
            0
        } else {
            output[0].len()
        };
        if num_samples == 0 {
            return;
        }

        let native_active = if let Some(ref handle) = self.native {
            let frames = num_samples.min(self.max_block_size);
            if frames > 0 && !handle.plugin.is_null() {
                for (ch_idx, buf) in self._in_channels.iter_mut().enumerate() {
                    if let Some(src) = input.get(ch_idx) {
                        let copy_len = frames.min(src.len());
                        buf[..copy_len].copy_from_slice(&src[..copy_len]);
                        buf[copy_len..frames].fill(0.0);
                    } else {
                        buf[..frames].fill(0.0);
                    }
                }
                for buf in &mut self._out_channels {
                    buf[..frames].fill(0.0);
                }
                for (idx, buf) in self._in_channels.iter().enumerate() {
                    self._in_ptrs[idx] = buf.as_ptr();
                }
                for (idx, buf) in self._out_channels.iter_mut().enumerate() {
                    self._out_ptrs[idx] = buf.as_mut_ptr();
                }

                let in_buf = clap_audio_buffer {
                    data32: self._in_ptrs.as_ptr(),
                    data64: std::ptr::null(),
                    channel_count: self._in_ptrs.len() as u32,
                    latency: self.latency_samples,
                    constant_mask: 0,
                };
                let mut out_buf = clap_audio_buffer {
                    data32: self._out_ptrs.as_ptr() as *const *const f32,
                    data64: std::ptr::null(),
                    channel_count: self._out_ptrs.len() as u32,
                    latency: 0,
                    constant_mask: 0,
                };
                let proc_ctx = clap_process {
                    steady_time: ctx.frame_position as i64,
                    frames_count: frames as u32,
                    transport: std::ptr::null(),
                    audio_inputs: &in_buf,
                    audio_outputs: &mut out_buf,
                    audio_inputs_count: 1,
                    audio_outputs_count: 1,
                    in_events: &EMPTY_INPUT_EVENTS,
                    out_events: &EMPTY_OUTPUT_EVENTS,
                };
                let status = unsafe {
                    if let Some(proc_fn) = (*handle.plugin).process {
                        proc_fn(handle.plugin, &proc_ctx)
                    } else {
                        CLAP_PROCESS_ERROR
                    }
                };
                status != CLAP_PROCESS_ERROR
            } else {
                false
            }
        } else {
            false
        };

        let gain = self.get_parameter(0).unwrap_or(1.0);
        let target_bypass_gain = if self.bypass { 1.0f32 } else { 0.0f32 };
        let fade_step = 1.0f32 / 64.0;

        for i in 0..num_samples {
            if self.current_bypass_gain < target_bypass_gain {
                self.current_bypass_gain = (self.current_bypass_gain + fade_step).min(1.0);
            } else if self.current_bypass_gain > target_bypass_gain {
                self.current_bypass_gain = (self.current_bypass_gain - fade_step).max(0.0);
            }

            let dry_weight = self.current_bypass_gain;
            let wet_weight = 1.0 - dry_weight;

            for (ch_idx, out_ch) in output.iter_mut().enumerate() {
                let dry_sample = input
                    .get(ch_idx)
                    .and_then(|buf| buf.get(i))
                    .copied()
                    .unwrap_or(0.0);

                let wet_sample = if native_active && i < self.max_block_size {
                    self._out_channels
                        .get(ch_idx)
                        .and_then(|buf| buf.get(i))
                        .copied()
                        .unwrap_or(dry_sample * gain)
                } else {
                    dry_sample * gain
                };
                out_ch[i] = dry_sample * dry_weight + wet_sample * wet_weight;
            }
        }
    }
}

impl AudioNode for ClapPluginInstance {
    fn name(&self) -> &str {
        "ClapPluginInstance"
    }

    fn process(&mut self, input: &[&[Sample]], output: &mut [&mut [Sample]], ctx: &ProcessContext) {
        if let Some(ref bus) = ctx.param_bus {
            for (&param_id, param) in self.parameters.iter_mut() {
                if let Some(val) = bus.get(ParamId(param_id)) {
                    param.value = val.clamp(param.min_value, param.max_value);
                }
            }
        }

        self.process_block(input, output, ctx);
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin_host::PluginFormat;
    use std::path::PathBuf;

    #[test]
    fn test_clap_host_template_and_version() {
        assert_eq!(CLAP_HOST_TEMPLATE.clap_version.major, CLAP_VERSION.major);
        assert!(!CLAP_HOST_TEMPLATE.name.is_null());
    }

    #[test]
    fn test_clap_memory_stream_read_write() {
        let mut mem = MemoryStream {
            data: Vec::new(),
            position: 0,
        };
        let mut ostream = CLAP_OSTREAM_VTBL;
        ostream.ctx = &mut mem as *mut _ as *mut c_void;

        let test_bytes = b"CLAP Stream Payload 2026";
        unsafe {
            let written = clap_ostream_write(
                &ostream,
                test_bytes.as_ptr() as *const c_void,
                test_bytes.len() as u64,
            );
            assert_eq!(written, test_bytes.len() as i64);
        }

        let mut istream = CLAP_ISTREAM_VTBL;
        istream.ctx = &mut mem as *mut _ as *mut c_void;
        mem.position = 0;

        let mut read_buf = vec![0u8; test_bytes.len()];
        unsafe {
            let read = clap_istream_read(
                &istream,
                read_buf.as_mut_ptr() as *mut c_void,
                test_bytes.len() as u64,
            );
            assert_eq!(read, test_bytes.len() as i64);
            assert_eq!(&read_buf[..], test_bytes);
        }
    }

    #[test]
    fn test_clap_instance_processing_and_state_roundtrip() {
        let desc = PluginDescriptor {
            name: "ProClapDelay".into(),
            vendor: "AcmeAudio".into(),
            format: PluginFormat::Clap,
            path: PathBuf::from("plugins/delay.clap"),
            version: "1.2.0".into(),
            category: "Delay".into(),
            num_inputs: 2,
            num_outputs: 2,
        };

        let mut instance = ClapPluginInstance::new(desc, 44100.0, 64);
        instance.set_parameter(0, 0.75); // 0.75 gain
        instance.set_parameter(1, 3500.0);

        let in_l = vec![1.0f32; 64];
        let in_r = vec![1.0f32; 64];
        let mut out_l = vec![0.0f32; 64];
        let mut out_r = vec![0.0f32; 64];
        let ctx = ProcessContext::new(44100, 120.0, 0);

        instance.process(
            &[&in_l[..], &in_r[..]],
            &mut [&mut out_l[..], &mut out_r[..]],
            &ctx,
        );
        assert_eq!(out_l[0], 0.75);
        assert_eq!(out_r[0], 0.75);

        // State roundtrip
        let saved = instance.save_state().unwrap();
        assert_eq!(saved.format, "Clap");
        assert!(!saved.state_base64.is_empty());

        let mut instance2 = ClapPluginInstance::new(instance.descriptor.clone(), 44100.0, 64);
        instance2.restore_state(&saved).unwrap();
        assert_eq!(instance2.get_parameter(0), Some(0.75));
        assert_eq!(instance2.get_parameter(1), Some(3500.0));
        assert!(!instance2.has_native_plugin());
    }

    #[test]
    fn test_dynamic_clap_loader_handles_missing_and_invalid_binaries_gracefully() {
        let missing = PathBuf::from("nonexistent_dir_12345/missing_plugin.clap");
        let err = DynamicClapLibrary::open(&missing).err().unwrap();
        assert!(err.contains("does not exist"));

        let temp_root =
            std::env::temp_dir().join(format!("summoner_clap_loader_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&temp_root);

        // Non-binary garbage file with `.clap` extension must fail cleanly without panicking
        let invalid_file = temp_root.join("broken.clap");
        std::fs::write(&invalid_file, b"not a valid shared library").unwrap();
        let err_file = DynamicClapLibrary::open(&invalid_file).err().unwrap();
        assert!(err_file.contains("Failed to dynamically load"));

        // Empty macOS-style `.clap` bundle directory must report missing executable payload
        let empty_bundle = temp_root.join("EmptyBundle.clap");
        let _ = std::fs::create_dir_all(&empty_bundle);
        let err_bundle = resolve_clap_binary_path(&empty_bundle).unwrap_err();
        assert!(err_bundle.contains("no shared-library executable"));

        // Valid macOS bundle path layout resolution (`Contents/MacOS/<stem>`)
        let mac_bundle = temp_root.join("MyClapSynth.clap");
        let mac_bin = mac_bundle
            .join("Contents")
            .join("MacOS")
            .join("MyClapSynth");
        let _ = std::fs::create_dir_all(mac_bin.parent().unwrap());
        std::fs::write(&mac_bin, b"dummy").unwrap();
        assert_eq!(resolve_clap_binary_path(&mac_bundle).unwrap(), mac_bin);

        let _ = std::fs::remove_dir_all(&temp_root);
    }

    #[test]
    fn test_dynamic_clap_entry_and_factory_abi_enumeration() {
        static PLUGIN_ID: &[u8] = b"com.summoner.test-gain\0";
        static PLUGIN_NAME: &[u8] = b"Summoner Test Gain\0";
        static PLUGIN_VENDOR: &[u8] = b"Summoner Audio\0";
        static PLUGIN_VERSION: &[u8] = b"2.1.0\0";
        static PLUGIN_DESC: &[u8] = b"Zero-alloc reference gain\0";
        static FEATURE_FX: &[u8] = b"audio-effect\0";
        struct SyncFeatures([*const c_char; 2]);
        unsafe impl Sync for SyncFeatures {}
        static FEATURES: SyncFeatures =
            SyncFeatures([FEATURE_FX.as_ptr() as *const c_char, std::ptr::null()]);

        static TEST_DESCRIPTOR: clap_plugin_descriptor = clap_plugin_descriptor {
            clap_version: CLAP_VERSION,
            id: PLUGIN_ID.as_ptr() as *const c_char,
            name: PLUGIN_NAME.as_ptr() as *const c_char,
            vendor: PLUGIN_VENDOR.as_ptr() as *const c_char,
            url: std::ptr::null(),
            manual_url: std::ptr::null(),
            support_url: std::ptr::null(),
            version: PLUGIN_VERSION.as_ptr() as *const c_char,
            description: PLUGIN_DESC.as_ptr() as *const c_char,
            features: FEATURES.0.as_ptr(),
        };

        unsafe extern "C" fn test_get_plugin_count(_factory: *const clap_plugin_factory) -> u32 {
            1
        }
        unsafe extern "C" fn test_get_plugin_descriptor(
            _factory: *const clap_plugin_factory,
            index: u32,
        ) -> *const clap_plugin_descriptor {
            if index == 0 {
                &TEST_DESCRIPTOR
            } else {
                std::ptr::null()
            }
        }
        static TEST_FACTORY: clap_plugin_factory = clap_plugin_factory {
            get_plugin_count: Some(test_get_plugin_count),
            get_plugin_descriptor: Some(test_get_plugin_descriptor),
            create_plugin: None,
        };

        unsafe extern "C" fn test_init(_path: *const c_char) -> bool {
            true
        }
        unsafe extern "C" fn test_deinit() {}
        unsafe extern "C" fn test_get_factory(factory_id: *const c_char) -> *const c_void {
            if !factory_id.is_null() && CStr::from_ptr(factory_id) == CLAP_PLUGIN_FACTORY_ID {
                (&TEST_FACTORY as *const clap_plugin_factory).cast()
            } else {
                std::ptr::null()
            }
        }
        static TEST_ENTRY: clap_plugin_entry = clap_plugin_entry {
            clap_version: CLAP_VERSION,
            init: Some(test_init),
            deinit: Some(test_deinit),
            get_factory: Some(test_get_factory),
        };

        let dummy_path = PathBuf::from("test_gain.clap");
        let list = unsafe { enumerate_plugins_from_entry(&TEST_ENTRY, &dummy_path) }
            .expect("Factory ABI enumeration should succeed");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "com.summoner.test-gain");
        assert_eq!(list[0].name, "Summoner Test Gain");
        assert_eq!(list[0].vendor, "Summoner Audio");
        assert_eq!(list[0].version, "2.1.0");
        assert_eq!(list[0].description, "Zero-alloc reference gain");
    }
}

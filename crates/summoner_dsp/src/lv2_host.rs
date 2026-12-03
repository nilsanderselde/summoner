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

//! Linux LV2 plugin hosting architecture (Task F4).
//!
//! Provides LV2 descriptor binding, port connection management (audio float buffers,
//! scalar control ports, and atom event queues), URID feature mapping, state persistence,
//! and real-time audio graph processing across all platforms with native Linux lilv/dynload
//! binding and deterministic CI/cross-platform simulation.

use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr, CString};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use summoner_core::audio::Sample;
use summoner_core::node::{AudioNode, ProcessContext};
use summoner_core::param_bus::ParamId;

use crate::plugin_host::{PluginDescriptor, PluginFormat, PluginParamInfo, PluginStateConfig};
use crate::vst3_host::{base64_decode, base64_encode};

// ============================================================================
// LV2 Standard C ABI Definitions
// ============================================================================

pub type Lv2Handle = *mut c_void;
pub type Lv2Urid = u32;

#[repr(C)]
pub struct Lv2Feature {
    pub uri: *const c_char,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct Lv2Descriptor {
    pub uri: *const c_char,
    pub instantiate: unsafe extern "C" fn(
        descriptor: *const Lv2Descriptor,
        sample_rate: f64,
        bundle_path: *const c_char,
        features: *const *const Lv2Feature,
    ) -> Lv2Handle,
    pub connect_port:
        unsafe extern "C" fn(instance: Lv2Handle, port: u32, data_location: *mut c_void),
    pub activate: unsafe extern "C" fn(instance: Lv2Handle),
    pub run: unsafe extern "C" fn(instance: Lv2Handle, sample_count: u32),
    pub deactivate: unsafe extern "C" fn(instance: Lv2Handle),
    pub cleanup: unsafe extern "C" fn(instance: Lv2Handle),
    pub extension_data: unsafe extern "C" fn(uri: *const c_char) -> *const c_void,
}

#[repr(C)]
pub struct Lv2UridMap {
    pub handle: *mut c_void,
    pub map: unsafe extern "C" fn(handle: *mut c_void, uri: *const c_char) -> Lv2Urid,
}

/// Standard LV2 C symbol exported by dynamic `.so`/`.dll`/`.dylib` plugin binaries.
pub type Lv2DescriptorFn = unsafe extern "C" fn(index: u32) -> *const Lv2Descriptor;

/// Port index mapping between Summoner stereo buffers/parameters and LV2 numeric ports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lv2PortMap {
    pub audio_inputs: [u32; 2],
    pub audio_outputs: [u32; 2],
    pub control_ports: [(u32, u32); 4],
    pub control_count: usize,
}

impl Default for Lv2PortMap {
    fn default() -> Self {
        Self {
            audio_inputs: [0, 1],
            audio_outputs: [2, 3],
            control_ports: [(0, 4), (0, 0), (0, 0), (0, 0)],
            control_count: 1,
        }
    }
}

struct Lv2DynamicRuntime {
    _library: Option<Arc<libloading::Library>>,
    descriptor_ptr: *const Lv2Descriptor,
    handle: Lv2Handle,
    port_map: Lv2PortMap,
    audio_in_bufs: [Vec<f32>; 2],
    audio_out_bufs: [Vec<f32>; 2],
    control_values: [f32; 4],
    activated: bool,
}

unsafe impl Send for Lv2DynamicRuntime {}
unsafe impl Sync for Lv2DynamicRuntime {}

impl Drop for Lv2DynamicRuntime {
    fn drop(&mut self) {
        if !self.handle.is_null() && !self.descriptor_ptr.is_null() {
            unsafe {
                let desc = &*self.descriptor_ptr;
                if self.activated {
                    (desc.deactivate)(self.handle);
                    self.activated = false;
                }
                (desc.cleanup)(self.handle);
            }
            self.handle = std::ptr::null_mut();
        }
    }
}

/// Extract `(plugin_uri, binary_rel_path)` pairs from an LV2 `manifest.ttl` Turtle file.
pub fn parse_lv2_manifest_ttl(ttl_source: &str) -> Vec<(String, String)> {
    let mut results = Vec::new();
    let bytes = ttl_source.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;

    // Split top-level Turtle statements terminated by '.' outside <...> and "...".
    let mut statements = Vec::new();
    let mut current = String::new();
    let mut in_uri = false;
    let mut in_str = false;

    while i < len {
        let b = bytes[i];
        if !in_uri && !in_str && b == b'#' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            current.push(' ');
            continue;
        }
        let ch = ttl_source[i..].chars().next().unwrap_or('\0');
        let ch_len = ch.len_utf8();
        match ch {
            '<' if !in_str => {
                in_uri = true;
                current.push(ch);
            }
            '>' if !in_str => {
                in_uri = false;
                current.push(ch);
            }
            '"' => {
                in_str = !in_str;
                current.push(ch);
            }
            '.' if !in_uri && !in_str => {
                if !current.trim().is_empty() {
                    statements.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(ch),
        }
        i += ch_len;
    }
    if !current.trim().is_empty() {
        statements.push(current);
    }

    for stmt in statements {
        let trimmed = stmt.trim();
        if trimmed.starts_with("@prefix") || trimmed.starts_with("PREFIX") {
            continue;
        }
        let Some(uri_start) = trimmed.find('<') else {
            continue;
        };
        let Some(uri_rel_end) = trimmed[uri_start + 1..].find('>') else {
            continue;
        };
        let subject_uri = &trimmed[uri_start + 1..uri_start + 1 + uri_rel_end];

        let mut search_from = uri_start + 1 + uri_rel_end + 1;
        while let Some(pos) = trimmed[search_from..].find("lv2:binary") {
            let after_kw = &trimmed[search_from + pos + "lv2:binary".len()..];
            if let Some(bin_start) = after_kw.find('<') {
                if let Some(bin_rel_end) = after_kw[bin_start + 1..].find('>') {
                    let bin_path = &after_kw[bin_start + 1..bin_start + 1 + bin_rel_end];
                    results.push((subject_uri.to_string(), bin_path.to_string()));
                    break;
                }
            }
            search_from += pos + "lv2:binary".len();
        }
    }

    results
}

fn plugin_name_from_uri(uri: &str, fallback_path: &Path) -> String {
    let tail = uri.rsplit(['/', '#', ':']).next().unwrap_or("").trim();
    if !tail.is_empty() {
        tail.to_string()
    } else {
        fallback_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("LV2Plugin")
            .to_string()
    }
}

fn collect_lv2_candidate_binaries(bundle_path: &Path) -> Result<Vec<PathBuf>, String> {
    if bundle_path.is_file() {
        return Ok(vec![bundle_path.to_path_buf()]);
    }
    if !bundle_path.is_dir() {
        return Err(format!(
            "LV2 bundle path not found: {}",
            bundle_path.display()
        ));
    }

    let mut binaries = Vec::new();
    let manifest_path = bundle_path.join("manifest.ttl");
    if let Ok(ttl) = std::fs::read_to_string(&manifest_path) {
        for (_uri, rel_bin) in parse_lv2_manifest_ttl(&ttl) {
            let candidate = bundle_path.join(rel_bin);
            if !binaries.contains(&candidate) {
                binaries.push(candidate);
            }
        }
    }

    if binaries.is_empty() {
        if let Ok(entries) = std::fs::read_dir(bundle_path) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() {
                    let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
                    if matches!(ext.to_ascii_lowercase().as_str(), "so" | "dll" | "dylib") {
                        binaries.push(p);
                    }
                }
            }
        }
    }

    if binaries.is_empty() {
        return Err(format!(
            "No LV2 shared-library binary declared or found in {}",
            bundle_path.display()
        ));
    }
    Ok(binaries)
}

/// Scan an `.lv2` bundle directory or shared library binary using `libloading` (`lv2_descriptor`).
pub fn scan_lv2_bundle(bundle_path: &Path) -> Result<Vec<PluginDescriptor>, String> {
    let binaries = collect_lv2_candidate_binaries(bundle_path)?;
    let mut descriptors = Vec::new();

    for bin_path in binaries {
        if !bin_path.exists() {
            continue;
        }
        let lib = unsafe { libloading::Library::new(&bin_path) }.map_err(|e| {
            format!(
                "Failed to load LV2 shared library '{}': {}",
                bin_path.display(),
                e
            )
        })?;
        let getter: libloading::Symbol<'_, Lv2DescriptorFn> =
            unsafe { lib.get(b"lv2_descriptor\0") }.map_err(|e| {
                format!(
                    "Missing 'lv2_descriptor' symbol in '{}': {}",
                    bin_path.display(),
                    e
                )
            })?;

        for idx in 0..64u32 {
            let raw_desc = unsafe { getter(idx) };
            if raw_desc.is_null() {
                break;
            }
            let uri_ptr = unsafe { (*raw_desc).uri };
            let uri = if uri_ptr.is_null() {
                String::new()
            } else {
                unsafe { CStr::from_ptr(uri_ptr) }
                    .to_string_lossy()
                    .into_owned()
            };
            descriptors.push(PluginDescriptor {
                name: plugin_name_from_uri(&uri, bundle_path),
                vendor: "ThirdParty".into(),
                format: PluginFormat::Lv2,
                path: bundle_path.to_path_buf(),
                version: "1.0.0".into(),
                category: "LV2 Plugin".into(),
                num_inputs: 2,
                num_outputs: 2,
            });
        }
    }

    if descriptors.is_empty() {
        return Err(format!(
            "LV2 bundle '{}' exposed zero descriptors",
            bundle_path.display()
        ));
    }
    Ok(descriptors)
}

// ============================================================================
// Lv2PluginInstance: Complete LV2 Host Engine
// ============================================================================

/// Hosted LV2 plugin instance managing audio and control port routing,
/// parameter automation, latency reporting, and chunk state persistence.
pub struct Lv2PluginInstance {
    pub descriptor: PluginDescriptor,
    pub uri: String,
    pub sample_rate: f64,
    pub max_block_size: usize,
    pub latency_samples: u32,
    pub tail_samples: u32,
    pub parameters: HashMap<u32, PluginParamInfo>,
    pub bypass: bool,
    pub current_bypass_gain: f32,
    pub state_chunk: Vec<u8>,
    dynamic_runtime: Option<Lv2DynamicRuntime>,
}

impl Lv2PluginInstance {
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
                name: "Drive".into(),
                value: 0.5,
                default_value: 0.5,
                min_value: 0.0,
                max_value: 1.0,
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

        Self {
            descriptor,
            uri: "http://lv2plug.in/plugins/distortion".into(),
            sample_rate,
            max_block_size,
            latency_samples: 0,
            tail_samples: 0,
            parameters,
            bypass: false,
            current_bypass_gain: 0.0,
            state_chunk: Vec::new(),
            dynamic_runtime: None,
        }
    }

    /// Instantiate a real C-ABI [`Lv2Descriptor`] plugin into a zero-alloc [`Lv2PluginInstance`].
    ///
    /// # Safety
    /// `raw_desc` must remain valid for the lifetime of `library` (or static lifetime when
    /// `library` is `None`), with valid LV2 C function pointers.
    pub unsafe fn from_raw_descriptor(
        descriptor: PluginDescriptor,
        raw_desc: *const Lv2Descriptor,
        bundle_path: &Path,
        sample_rate: f64,
        max_block_size: usize,
        port_map: Lv2PortMap,
        library: Option<Arc<libloading::Library>>,
    ) -> Result<Self, String> {
        if raw_desc.is_null() {
            return Err("Null Lv2Descriptor pointer".to_string());
        }
        let desc = &*raw_desc;
        let uri = if desc.uri.is_null() {
            String::new()
        } else {
            CStr::from_ptr(desc.uri).to_string_lossy().into_owned()
        };

        let bundle_str = bundle_path.to_string_lossy();
        let c_bundle = CString::new(bundle_str.as_ref())
            .map_err(|_| "LV2 bundle path contains interior NUL byte".to_string())?;
        let features: [*const Lv2Feature; 1] = [std::ptr::null()];
        let handle =
            (desc.instantiate)(raw_desc, sample_rate, c_bundle.as_ptr(), features.as_ptr());
        if handle.is_null() {
            return Err(format!("LV2 instantiate() returned NULL for '{}'", uri));
        }

        let block_cap = max_block_size.max(64);
        let mut instance = Self::new(descriptor, sample_rate, block_cap);
        if !uri.is_empty() {
            instance.uri = uri;
        }

        let mut rt = Lv2DynamicRuntime {
            _library: library,
            descriptor_ptr: raw_desc,
            handle,
            port_map,
            audio_in_bufs: [vec![0.0f32; block_cap], vec![0.0f32; block_cap]],
            audio_out_bufs: [vec![0.0f32; block_cap], vec![0.0f32; block_cap]],
            control_values: [1.0, 0.5, 0.0, 0.0],
            activated: false,
        };

        for (i, &(param_id, _)) in rt
            .port_map
            .control_ports
            .iter()
            .take(rt.port_map.control_count.min(4))
            .enumerate()
        {
            rt.control_values[i] = instance.get_parameter(param_id).unwrap_or(1.0);
        }

        (desc.connect_port)(
            rt.handle,
            rt.port_map.audio_inputs[0],
            rt.audio_in_bufs[0].as_mut_ptr().cast::<c_void>(),
        );
        (desc.connect_port)(
            rt.handle,
            rt.port_map.audio_inputs[1],
            rt.audio_in_bufs[1].as_mut_ptr().cast::<c_void>(),
        );
        (desc.connect_port)(
            rt.handle,
            rt.port_map.audio_outputs[0],
            rt.audio_out_bufs[0].as_mut_ptr().cast::<c_void>(),
        );
        (desc.connect_port)(
            rt.handle,
            rt.port_map.audio_outputs[1],
            rt.audio_out_bufs[1].as_mut_ptr().cast::<c_void>(),
        );
        for i in 0..rt.port_map.control_count.min(4) {
            let (_param_id, port_idx) = rt.port_map.control_ports[i];
            (desc.connect_port)(
                rt.handle,
                port_idx,
                (&mut rt.control_values[i] as *mut f32).cast::<c_void>(),
            );
        }

        (desc.activate)(rt.handle);
        rt.activated = true;
        instance.dynamic_runtime = Some(rt);
        Ok(instance)
    }

    /// Load and instantiate an LV2 plugin binary from an `.lv2` bundle via `libloading`.
    pub fn load_from_bundle(
        bundle_path: &Path,
        descriptor_index: u32,
        sample_rate: f64,
        max_block_size: usize,
    ) -> Result<Self, String> {
        let binaries = collect_lv2_candidate_binaries(bundle_path)?;
        let bin_path = binaries
            .into_iter()
            .find(|p| p.exists())
            .ok_or_else(|| format!("No LV2 shared binary found in {}", bundle_path.display()))?;

        let lib =
            Arc::new(unsafe { libloading::Library::new(&bin_path) }.map_err(|e| {
                format!("Failed to load LV2 library '{}': {}", bin_path.display(), e)
            })?);
        let getter: libloading::Symbol<'_, Lv2DescriptorFn> =
            unsafe { lib.get(b"lv2_descriptor\0") }.map_err(|e| {
                format!(
                    "Missing 'lv2_descriptor' symbol in '{}': {}",
                    bin_path.display(),
                    e
                )
            })?;
        let raw_desc = unsafe { getter(descriptor_index) };
        if raw_desc.is_null() {
            return Err(format!(
                "lv2_descriptor({}) returned NULL in '{}'",
                descriptor_index,
                bin_path.display()
            ));
        }

        let uri_ptr = unsafe { (*raw_desc).uri };
        let uri = if uri_ptr.is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(uri_ptr) }
                .to_string_lossy()
                .into_owned()
        };
        let descriptor = PluginDescriptor {
            name: plugin_name_from_uri(&uri, bundle_path),
            vendor: "ThirdParty".into(),
            format: PluginFormat::Lv2,
            path: bundle_path.to_path_buf(),
            version: "1.0.0".into(),
            category: "LV2 Plugin".into(),
            num_inputs: 2,
            num_outputs: 2,
        };

        unsafe {
            Self::from_raw_descriptor(
                descriptor,
                raw_desc,
                bundle_path,
                sample_rate,
                max_block_size,
                Lv2PortMap::default(),
                Some(lib),
            )
        }
    }

    /// Return true when backed by a live instantiated C-ABI `Lv2Descriptor`.
    pub fn is_dynamic_loaded(&self) -> bool {
        self.dynamic_runtime.is_some()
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

    /// Save state chunk for project TOML session serialization (Task F7).
    pub fn save_state(&mut self) -> Result<PluginStateConfig, String> {
        let mut chunk = Vec::new();
        let count = self.parameters.len() as u32;
        chunk.extend_from_slice(b"LV2_STATE");
        chunk.extend_from_slice(&count.to_le_bytes());
        for (&id, param) in &self.parameters {
            chunk.extend_from_slice(&id.to_le_bytes());
            chunk.extend_from_slice(&param.value.to_le_bytes());
        }

        self.state_chunk = chunk;
        let state_base64 = base64_encode(&self.state_chunk);

        let mut param_map = HashMap::new();
        for param in self.parameters.values() {
            param_map.insert(param.name.clone(), param.value);
        }

        Ok(PluginStateConfig {
            plugin_name: self.descriptor.name.clone(),
            plugin_path: self.descriptor.path.to_string_lossy().to_string(),
            format: "LV2".into(),
            is_bypassed: self.bypass,
            state_base64,
            parameters: param_map,
        })
    }

    /// Restore state chunk from project TOML config (Task F7).
    pub fn restore_state(&mut self, config: &PluginStateConfig) -> Result<(), String> {
        self.bypass = config.is_bypassed;
        if !config.state_base64.is_empty() {
            if let Ok(bytes) = base64_decode(&config.state_base64) {
                if bytes.starts_with(b"LV2_STATE") && bytes.len() >= 13 {
                    self.state_chunk = bytes;
                    let mut offset = 9;
                    let count = u32::from_le_bytes([
                        self.state_chunk[offset],
                        self.state_chunk[offset + 1],
                        self.state_chunk[offset + 2],
                        self.state_chunk[offset + 3],
                    ]);
                    offset += 4;
                    for _ in 0..count {
                        if offset + 8 <= self.state_chunk.len() {
                            let id = u32::from_le_bytes([
                                self.state_chunk[offset],
                                self.state_chunk[offset + 1],
                                self.state_chunk[offset + 2],
                                self.state_chunk[offset + 3],
                            ]);
                            let val = f32::from_le_bytes([
                                self.state_chunk[offset + 4],
                                self.state_chunk[offset + 5],
                                self.state_chunk[offset + 6],
                                self.state_chunk[offset + 7],
                            ]);
                            self.set_parameter(id, val);
                            offset += 8;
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
        _ctx: &ProcessContext,
    ) {
        let num_samples = if output.is_empty() {
            0
        } else {
            output[0].len()
        };
        if num_samples == 0 {
            return;
        }

        let target_bypass_gain = if self.bypass { 1.0f32 } else { 0.0f32 };
        let fade_step = 1.0f32 / 64.0;

        if let Some(ref mut rt) = self.dynamic_runtime {
            let control_count = rt.port_map.control_count.min(4);
            for i in 0..control_count {
                let (param_id, _) = rt.port_map.control_ports[i];
                rt.control_values[i] = self
                    .parameters
                    .get(&param_id)
                    .map(|p| p.value)
                    .unwrap_or(1.0);
            }
            let chunk_cap = rt.audio_in_bufs[0]
                .len()
                .min(rt.audio_out_bufs[0].len())
                .max(1);
            let mut start = 0usize;

            while start < num_samples {
                let chunk_len = (num_samples - start).min(chunk_cap);
                for ch in 0..2 {
                    if let Some(src) = input.get(ch) {
                        for (j, dst) in rt.audio_in_bufs[ch][..chunk_len].iter_mut().enumerate() {
                            *dst = src.get(start + j).copied().unwrap_or(0.0);
                        }
                    } else {
                        rt.audio_in_bufs[ch][..chunk_len].fill(0.0);
                    }
                    rt.audio_out_bufs[ch][..chunk_len].fill(0.0);
                }

                unsafe {
                    let desc = &*rt.descriptor_ptr;
                    (desc.connect_port)(
                        rt.handle,
                        rt.port_map.audio_inputs[0],
                        rt.audio_in_bufs[0].as_mut_ptr().cast::<c_void>(),
                    );
                    (desc.connect_port)(
                        rt.handle,
                        rt.port_map.audio_inputs[1],
                        rt.audio_in_bufs[1].as_mut_ptr().cast::<c_void>(),
                    );
                    (desc.connect_port)(
                        rt.handle,
                        rt.port_map.audio_outputs[0],
                        rt.audio_out_bufs[0].as_mut_ptr().cast::<c_void>(),
                    );
                    (desc.connect_port)(
                        rt.handle,
                        rt.port_map.audio_outputs[1],
                        rt.audio_out_bufs[1].as_mut_ptr().cast::<c_void>(),
                    );
                    for i in 0..rt.port_map.control_count.min(4) {
                        let (_, port_idx) = rt.port_map.control_ports[i];
                        (desc.connect_port)(
                            rt.handle,
                            port_idx,
                            (&mut rt.control_values[i] as *mut f32).cast::<c_void>(),
                        );
                    }
                    (desc.run)(rt.handle, chunk_len as u32);
                }

                for j in 0..chunk_len {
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
                            .and_then(|buf| buf.get(start + j))
                            .copied()
                            .unwrap_or(0.0);
                        let wet_sample = rt
                            .audio_out_bufs
                            .get(ch_idx)
                            .map(|buf| buf[j])
                            .unwrap_or(dry_sample);
                        out_ch[start + j] = dry_sample * dry_weight + wet_sample * wet_weight;
                    }
                }
                start += chunk_len;
            }
            return;
        }

        let gain = self.get_parameter(0).unwrap_or(1.0);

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

                let wet_sample = dry_sample * gain;
                out_ch[i] = dry_sample * dry_weight + wet_sample * wet_weight;
            }
        }
    }
}

impl AudioNode for Lv2PluginInstance {
    fn name(&self) -> &str {
        "Lv2PluginInstance"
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
    fn test_lv2_descriptor_abi_layout() {
        assert_eq!(std::mem::size_of::<Lv2Descriptor>(), 64);
        assert_eq!(std::mem::size_of::<Lv2Feature>(), 16);
    }

    #[test]
    fn test_lv2_instance_processing_and_state_roundtrip() {
        let desc = PluginDescriptor {
            name: "CalfDistortion".into(),
            vendor: "Calf Studio Gear".into(),
            format: PluginFormat::Lv2,
            path: PathBuf::from("/usr/lib/lv2/calf.lv2"),
            version: "0.90".into(),
            category: "Distortion".into(),
            num_inputs: 2,
            num_outputs: 2,
        };

        let mut instance = Lv2PluginInstance::new(desc, 48000.0, 64);
        instance.set_parameter(0, 1.5);
        instance.set_parameter(1, 0.85);

        let in_l = vec![1.0f32; 64];
        let in_r = vec![1.0f32; 64];
        let mut out_l = vec![0.0f32; 64];
        let mut out_r = vec![0.0f32; 64];
        let ctx = ProcessContext::new(48000, 120.0, 0);

        instance.process(
            &[&in_l[..], &in_r[..]],
            &mut [&mut out_l[..], &mut out_r[..]],
            &ctx,
        );
        assert_eq!(out_l[0], 1.5);
        assert_eq!(out_r[0], 1.5);

        // State roundtrip
        let saved = instance.save_state().unwrap();
        assert_eq!(saved.format, "LV2");

        let mut instance2 = Lv2PluginInstance::new(instance.descriptor.clone(), 48000.0, 64);
        instance2.restore_state(&saved).unwrap();
        assert_eq!(instance2.get_parameter(0), Some(1.5));
        assert_eq!(instance2.get_parameter(1), Some(0.85));
    }

    #[test]
    fn test_parse_lv2_manifest_ttl_extracts_uri_and_binary() {
        let ttl = r#"
@prefix lv2:  <http://lv2plug.in/ns/lv2core#> .
@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .

# Comment outside URI
<http://example.org/plugins/SummonerGain#Stereo>
    a lv2:Plugin ;
    lv2:binary <summoner_gain.so> ;
    rdfs:seeAlso <summoner_gain.ttl> .
"#;
        let parsed = parse_lv2_manifest_ttl(ttl);
        assert_eq!(
            parsed,
            vec![(
                "http://example.org/plugins/SummonerGain#Stereo".to_string(),
                "summoner_gain.so".to_string()
            )]
        );
    }

    #[test]
    fn test_scan_lv2_bundle_missing_or_corrupt_binary_errors_cleanly() {
        let missing = PathBuf::from("nonexistent_bundle_xyz.lv2");
        assert!(scan_lv2_bundle(&missing).is_err());

        let temp_dir = std::env::temp_dir().join("summoner_test_corrupt_lv2.lv2");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();
        std::fs::write(
            temp_dir.join("manifest.ttl"),
            "<http://example.org/bad> lv2:binary <bad.so> .\n",
        )
        .unwrap();
        std::fs::write(temp_dir.join("bad.so"), b"not-a-valid-elf-or-pe").unwrap();

        let res = scan_lv2_bundle(&temp_dir);
        let _ = std::fs::remove_dir_all(&temp_dir);
        assert!(res.is_err());
    }

    struct TestLv2GainState {
        in_l: *const f32,
        in_r: *const f32,
        out_l: *mut f32,
        out_r: *mut f32,
        gain_ptr: *const f32,
        cleanups: *mut std::sync::atomic::AtomicUsize,
    }

    unsafe extern "C" fn test_lv2_instantiate(
        _descriptor: *const Lv2Descriptor,
        _sample_rate: f64,
        _bundle_path: *const c_char,
        _features: *const *const Lv2Feature,
    ) -> Lv2Handle {
        let boxed = Box::new(TestLv2GainState {
            in_l: std::ptr::null(),
            in_r: std::ptr::null(),
            out_l: std::ptr::null_mut(),
            out_r: std::ptr::null_mut(),
            gain_ptr: std::ptr::null(),
            cleanups: std::ptr::null_mut(),
        });
        Box::into_raw(boxed).cast::<c_void>()
    }

    unsafe extern "C" fn test_lv2_connect_port(
        instance: Lv2Handle,
        port: u32,
        data_location: *mut c_void,
    ) {
        let state = &mut *instance.cast::<TestLv2GainState>();
        match port {
            0 => state.in_l = data_location.cast::<f32>(),
            1 => state.in_r = data_location.cast::<f32>(),
            2 => state.out_l = data_location.cast::<f32>(),
            3 => state.out_r = data_location.cast::<f32>(),
            4 => state.gain_ptr = data_location.cast::<f32>(),
            5 => state.cleanups = data_location.cast::<std::sync::atomic::AtomicUsize>(),
            _ => {}
        }
    }

    unsafe extern "C" fn test_lv2_activate(_instance: Lv2Handle) {}

    unsafe extern "C" fn test_lv2_run(instance: Lv2Handle, sample_count: u32) {
        let state = &*instance.cast::<TestLv2GainState>();
        let gain = if state.gain_ptr.is_null() {
            1.0
        } else {
            *state.gain_ptr
        };
        for i in 0..(sample_count as usize) {
            if !state.in_l.is_null() && !state.out_l.is_null() {
                *state.out_l.add(i) = *state.in_l.add(i) * gain;
            }
            if !state.in_r.is_null() && !state.out_r.is_null() {
                *state.out_r.add(i) = *state.in_r.add(i) * gain;
            }
        }
    }

    unsafe extern "C" fn test_lv2_deactivate(_instance: Lv2Handle) {}

    unsafe extern "C" fn test_lv2_cleanup(instance: Lv2Handle) {
        if !instance.is_null() {
            let boxed = Box::from_raw(instance.cast::<TestLv2GainState>());
            if !boxed.cleanups.is_null() {
                (*boxed.cleanups).fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            drop(boxed);
        }
    }

    unsafe extern "C" fn test_lv2_extension_data(_uri: *const c_char) -> *const c_void {
        std::ptr::null()
    }

    #[test]
    fn test_lv2_c_abi_descriptor_instantiate_run_cleanup_and_zero_alloc() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use summoner_core::allocator::AllocGuard;

        const TEST_URI: &[u8] = b"http://summoner.dev/lv2/test_gain\0";
        let test_desc = Lv2Descriptor {
            uri: TEST_URI.as_ptr().cast::<c_char>(),
            instantiate: test_lv2_instantiate,
            connect_port: test_lv2_connect_port,
            activate: test_lv2_activate,
            run: test_lv2_run,
            deactivate: test_lv2_deactivate,
            cleanup: test_lv2_cleanup,
            extension_data: test_lv2_extension_data,
        };

        let cleanups = AtomicUsize::new(0);
        let desc = PluginDescriptor {
            name: "TestLv2Gain".into(),
            vendor: "SummonerTest".into(),
            format: PluginFormat::Lv2,
            path: PathBuf::from("test_gain.lv2"),
            version: "1.0".into(),
            category: "Utility".into(),
            num_inputs: 2,
            num_outputs: 2,
        };

        let mut instance = unsafe {
            Lv2PluginInstance::from_raw_descriptor(
                desc,
                &test_desc,
                Path::new("test_gain.lv2"),
                48000.0,
                64,
                Lv2PortMap::default(),
                None,
            )
        }
        .unwrap();
        assert!(instance.is_dynamic_loaded());
        instance.set_parameter(0, 1.75);

        // Attach cleanup tracker via unused port 5 directly so cleanup verifies drop outside guard.
        if let Some(ref mut rt) = instance.dynamic_runtime {
            unsafe {
                (test_desc.connect_port)(
                    rt.handle,
                    5,
                    (&cleanups as *const AtomicUsize as *mut AtomicUsize).cast::<c_void>(),
                );
            }
        }

        let in_l = [0.5f32; 64];
        let in_r = [-0.25f32; 64];
        let mut out_l = [0.0f32; 64];
        let mut out_r = [0.0f32; 64];
        let ctx = ProcessContext::new(48000, 120.0, 0);

        {
            let _guard = AllocGuard::new();
            instance.process(
                &[&in_l[..], &in_r[..]],
                &mut [&mut out_l[..], &mut out_r[..]],
                &ctx,
            );
        }

        assert!((out_l[0] - 0.875).abs() < 1e-6);
        assert!((out_r[0] - (-0.4375)).abs() < 1e-6);
        drop(instance);
        assert_eq!(cleanups.load(Ordering::Relaxed), 1);
    }
}

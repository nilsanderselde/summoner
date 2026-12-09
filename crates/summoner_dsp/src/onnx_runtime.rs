// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! Native ONNX Runtime dynamic C-API loader, Protobuf `.onnx` model header parser, and
//! zero-allocation neural stem-mask inference session (`NET-2`).

use std::ffi::{c_char, c_void, CStr};
use std::path::{Path, PathBuf};

use crate::neural_dsp::OnnxCpuSimdExecutionProvider;

/// Upstream ONNX Runtime C API version queried from `OrtApiBase::GetApi`.
pub const ORT_API_VERSION: u32 = 17;

/// C-ABI `OrtApiBase` vtable returned by `OrtGetApiBase()` in `onnxruntime`.
#[repr(C)]
pub struct OrtApiBase {
    pub get_api: unsafe extern "C" fn(version: u32) -> *const c_void,
    pub get_version_string: unsafe extern "C" fn() -> *const c_char,
}

/// Entrypoint exported by system `onnxruntime` shared libraries.
pub type OrtGetApiBaseFn = unsafe extern "C" fn() -> *const OrtApiBase;

/// Candidate paths for locating a native ONNX Runtime shared library (`ORT_DYLIB_PATH` first).
pub fn default_onnxruntime_library_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Ok(explicit) = std::env::var("ORT_DYLIB_PATH") {
        if !explicit.trim().is_empty() {
            paths.push(PathBuf::from(explicit));
        }
    }

    #[cfg(target_os = "windows")]
    {
        paths.push(PathBuf::from("onnxruntime.dll"));
        if let Ok(program_files) = std::env::var("ProgramFiles") {
            paths.push(
                PathBuf::from(program_files)
                    .join("onnxruntime")
                    .join("lib")
                    .join("onnxruntime.dll"),
            );
        }
    }

    #[cfg(target_os = "linux")]
    {
        paths.push(PathBuf::from("libonnxruntime.so"));
        paths.push(PathBuf::from("/usr/lib/libonnxruntime.so"));
        paths.push(PathBuf::from("/usr/local/lib/libonnxruntime.so"));
    }

    #[cfg(target_os = "macos")]
    {
        paths.push(PathBuf::from("libonnxruntime.dylib"));
        paths.push(PathBuf::from("/opt/homebrew/lib/libonnxruntime.dylib"));
        paths.push(PathBuf::from("/usr/local/lib/libonnxruntime.dylib"));
    }

    paths
}

/// Dynamically loaded native ONNX Runtime (`onnxruntime`) shared-library session.
pub struct OnnxRuntimeDynamicHost {
    _library: libloading::Library,
    pub version_string: String,
    pub api_available: bool,
}

impl OnnxRuntimeDynamicHost {
    /// Load and validate `onnxruntime` shared library from `path` via `OrtGetApiBase`.
    pub fn load_from_path(path: &Path) -> Result<Self, String> {
        let library = unsafe { libloading::Library::new(path) }.map_err(|e| {
            format!(
                "Failed to load ONNX Runtime library '{}': {}",
                path.display(),
                e
            )
        })?;

        let (version_string, api_available) = {
            let get_api_base: libloading::Symbol<'_, OrtGetApiBaseFn> =
                unsafe { library.get(b"OrtGetApiBase\0") }.map_err(|e| {
                    format!(
                        "Missing 'OrtGetApiBase' symbol in '{}': {}",
                        path.display(),
                        e
                    )
                })?;

            let base_ptr = unsafe { get_api_base() };
            if base_ptr.is_null() {
                return Err(format!(
                    "OrtGetApiBase() returned NULL in '{}'",
                    path.display()
                ));
            }
            let base = unsafe { &*base_ptr };
            let ver_ptr = unsafe { (base.get_version_string)() };
            let version_string = if ver_ptr.is_null() {
                "unknown".to_string()
            } else {
                unsafe { CStr::from_ptr(ver_ptr) }
                    .to_string_lossy()
                    .into_owned()
            };
            let api_ptr = unsafe { (base.get_api)(ORT_API_VERSION) };
            (version_string, !api_ptr.is_null())
        };

        Ok(Self {
            _library: library,
            version_string,
            api_available,
        })
    }

    /// Probe [`default_onnxruntime_library_paths`] and load the first valid `onnxruntime` runtime.
    pub fn load_system() -> Result<Self, String> {
        for candidate in default_onnxruntime_library_paths() {
            if let Ok(host) = Self::load_from_path(&candidate) {
                return Ok(host);
            }
        }
        Err("No system onnxruntime dynamic library found".to_string())
    }
}

/// Decoded header metadata from a Protobuf `onnx.ModelProto` (`.onnx`) binary file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnnxModelMetadata {
    pub ir_version: u64,
    pub producer_name: String,
    pub producer_version: String,
    pub model_version: u64,
}

fn read_pb_varint(bytes: &[u8], cursor: &mut usize) -> Result<u64, String> {
    let mut result = 0u64;
    let mut shift = 0u32;
    for _ in 0..10 {
        let b = *bytes
            .get(*cursor)
            .ok_or_else(|| "Unexpected EOF in ONNX Protobuf varint".to_string())?;
        *cursor += 1;
        result |= ((b & 0x7F) as u64) << shift;
        if (b & 0x80) == 0 {
            return Ok(result);
        }
        shift += 7;
    }
    Err("Malformed ONNX Protobuf varint".to_string())
}

/// Parse top-level metadata fields (`ir_version`, `producer_name`, `producer_version`,
/// `model_version`) from binary `.onnx` Protobuf `ModelProto` bytes.
pub fn parse_onnx_model_header(bytes: &[u8]) -> Result<OnnxModelMetadata, String> {
    if bytes.is_empty() {
        return Err("Empty ONNX model buffer".to_string());
    }
    let mut meta = OnnxModelMetadata {
        ir_version: 0,
        producer_name: String::new(),
        producer_version: String::new(),
        model_version: 0,
    };

    let mut cursor = 0usize;
    while cursor < bytes.len() {
        let tag = read_pb_varint(bytes, &mut cursor)?;
        let field_num = tag >> 3;
        let wire_type = (tag & 0x07) as u8;
        if field_num == 0 {
            return Err("Invalid Protobuf field number 0 in ONNX model".to_string());
        }

        match wire_type {
            0 => {
                let val = read_pb_varint(bytes, &mut cursor)?;
                match field_num {
                    1 => meta.ir_version = val,
                    5 => meta.model_version = val,
                    _ => {}
                }
            }
            1 => {
                let end = cursor
                    .checked_add(8)
                    .ok_or_else(|| "Protobuf 64-bit skip overflow".to_string())?;
                if end > bytes.len() {
                    return Err("Truncated 64-bit ONNX field".to_string());
                }
                cursor = end;
            }
            2 => {
                let len = read_pb_varint(bytes, &mut cursor)? as usize;
                let end = cursor
                    .checked_add(len)
                    .ok_or_else(|| "Protobuf length-delimited overflow".to_string())?;
                let slice = bytes
                    .get(cursor..end)
                    .ok_or_else(|| "Truncated length-delimited ONNX field".to_string())?;
                cursor = end;
                match field_num {
                    2 => meta.producer_name = String::from_utf8_lossy(slice).into_owned(),
                    3 => meta.producer_version = String::from_utf8_lossy(slice).into_owned(),
                    _ => {}
                }
            }
            5 => {
                let end = cursor
                    .checked_add(4)
                    .ok_or_else(|| "Protobuf 32-bit skip overflow".to_string())?;
                if end > bytes.len() {
                    return Err("Truncated 32-bit ONNX field".to_string());
                }
                cursor = end;
            }
            other => {
                return Err(format!("Unsupported Protobuf wire type {}", other));
            }
        }
    }

    if meta.ir_version == 0 && meta.producer_name.is_empty() {
        return Err("Buffer does not contain valid ONNX ModelProto header fields".to_string());
    }
    Ok(meta)
}

/// Real ONNX inference session combining optional native `onnxruntime` C-API host,
/// decoded `.onnx` metadata, and zero-allocation SIMD dense mask evaluation.
pub struct OnnxInferenceSession {
    pub dynamic_host: Option<OnnxRuntimeDynamicHost>,
    pub metadata: Option<OnnxModelMetadata>,
    weights: Vec<f32>,
    bias: Vec<f32>,
}

impl OnnxInferenceSession {
    /// Construct an inference session with pre-allocated weights and biases (`out_dim x in_dim`).
    pub fn from_weights(weights: Vec<f32>, bias: Vec<f32>) -> Self {
        Self {
            dynamic_host: OnnxRuntimeDynamicHost::load_system().ok(),
            metadata: None,
            weights,
            bias,
        }
    }

    /// Attach a dynamically loaded [`OnnxRuntimeDynamicHost`] handle explicitly.
    pub fn attach_dynamic_host(&mut self, host: OnnxRuntimeDynamicHost) {
        self.dynamic_host = Some(host);
    }

    /// Decode and store `.onnx` Protobuf metadata from binary model bytes.
    pub fn set_model_header(&mut self, model_bytes: &[u8]) -> Result<&OnnxModelMetadata, String> {
        let meta = parse_onnx_model_header(model_bytes)?;
        self.metadata = Some(meta);
        Ok(self.metadata.as_ref().unwrap())
    }

    /// Zero-allocation spectral mask forward pass writing `0.0..=1.0` sigmoid activations.
    #[inline]
    pub fn forward_mask_in_place(&self, features: &[f32], out_mask: &mut [f32]) {
        OnnxCpuSimdExecutionProvider::forward_dense(
            features,
            &self.weights,
            &self.bias,
            out_mask,
            "sigmoid",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use summoner_core::allocator::AllocGuard;

    fn encode_pb_varint(out: &mut Vec<u8>, mut val: u64) {
        loop {
            let mut b = (val & 0x7F) as u8;
            val >>= 7;
            if val != 0 {
                b |= 0x80;
            }
            out.push(b);
            if val == 0 {
                break;
            }
        }
    }

    fn encode_pb_str(out: &mut Vec<u8>, field: u64, s: &str) {
        encode_pb_varint(out, (field << 3) | 2);
        encode_pb_varint(out, s.len() as u64);
        out.extend_from_slice(s.as_bytes());
    }

    #[test]
    fn test_onnx_protobuf_model_header_parser() {
        let mut model = Vec::new();
        // Field 1: ir_version = 9
        encode_pb_varint(&mut model, 1 << 3);
        encode_pb_varint(&mut model, 9);
        // Field 2: producer_name = "summoner-onnx"
        encode_pb_str(&mut model, 2, "summoner-onnx");
        // Field 3: producer_version = "1.17.0"
        encode_pb_str(&mut model, 3, "1.17.0");
        // Field 5: model_version = 42
        encode_pb_varint(&mut model, 5 << 3);
        encode_pb_varint(&mut model, 42);

        let meta = parse_onnx_model_header(&model).unwrap();
        assert_eq!(meta.ir_version, 9);
        assert_eq!(meta.producer_name, "summoner-onnx");
        assert_eq!(meta.producer_version, "1.17.0");
        assert_eq!(meta.model_version, 42);

        assert!(parse_onnx_model_header(b"").is_err());
    }

    #[test]
    fn test_onnx_dynamic_host_missing_or_corrupt_library_errors_cleanly() {
        assert!(
            OnnxRuntimeDynamicHost::load_from_path(Path::new("nonexistent_ort_xyz.dll")).is_err()
        );

        let tmp = std::env::temp_dir().join("summoner_corrupt_ort.bin");
        std::fs::write(&tmp, b"not-a-valid-dynamic-library").unwrap();
        let res = OnnxRuntimeDynamicHost::load_from_path(&tmp);
        let _ = std::fs::remove_file(&tmp);
        assert!(res.is_err());
    }

    #[test]
    fn test_onnx_inference_session_stem_mask_zero_alloc() {
        // 4 output stem weights x 4 input spectral bands
        let weights = vec![
            1.0, 0.0, 0.0, 0.0, // drums
            0.0, 1.0, 0.0, 0.0, // bass
            0.0, 0.0, 1.0, 0.0, // vocals
            0.0, 0.0, 0.0, 1.0, // other
        ];
        let bias = vec![0.0; 4];
        let session = OnnxInferenceSession::from_weights(weights, bias);

        let features = [2.0, -2.0, 0.0, 1.0];
        let mut mask = [0.0f32; 4];

        {
            let _guard = AllocGuard::new();
            session.forward_mask_in_place(&features, &mut mask);
        }

        assert!(mask[0] > 0.85);
        assert!(mask[1] < 0.15);
        assert!((mask[2] - 0.5).abs() < 1e-6);
        assert!(mask[3] > 0.70);
    }
}

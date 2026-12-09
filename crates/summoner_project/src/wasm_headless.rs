// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! WebAssembly (Wasm) & WebGPU Headless Project Renderer (Milestone O1).
//!
//! Provides a browser-executable headless project renderer:
//! - WebAssembly linear memory audio buffer management and block render callbacks.
//! - Deterministic headless project timeline scrubbing, playback, and loop regions.
//! - WebGPU multi-resolution waveform mipmap generator producing vertex buffer attributes
//!   (min/max peak pyramids) for hardware-accelerated 60 FPS browser audio visualization.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// WebGPU vertex attribute for instanced waveform rendering.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WebGpuWaveformVertex {
    pub time_norm: f32, // 0.0 to 1.0 along project timeline
    pub min_peak: f32,  // -1.0 to 0.0
    pub max_peak: f32,  // 0.0 to 1.0
    pub rms_energy: f32,
}

/// Mipmapped multi-resolution peak pyramid for WebGPU waveform rendering.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebGpuWaveformMipmap {
    pub total_samples: usize,
    pub samples_per_pixel: usize,
    pub vertices: Vec<WebGpuWaveformVertex>,
}

/// WebAssembly headless renderer state.
#[derive(Debug, Clone)]
pub struct WasmHeadlessRenderer {
    pub sample_rate: f32,
    pub block_size: usize,
    pub playback_sample_pos: usize,
    pub is_playing: bool,
    pub loop_enabled: bool,
    pub loop_start_sample: usize,
    pub loop_end_sample: usize,
    pub total_project_samples: usize,
    pub output_interleaved_buffer: Vec<f32>, // Left, Right interleaved
}

impl Default for WasmHeadlessRenderer {
    fn default() -> Self {
        Self::new(48000.0, 512, 48000 * 60) // Default 1 minute project length
    }
}

impl WasmHeadlessRenderer {
    pub fn new(sample_rate: f32, block_size: usize, total_project_samples: usize) -> Self {
        let block = block_size.max(64);
        Self {
            sample_rate: sample_rate.max(1.0),
            block_size: block,
            playback_sample_pos: 0,
            is_playing: false,
            loop_enabled: false,
            loop_start_sample: 0,
            loop_end_sample: total_project_samples,
            total_project_samples,
            output_interleaved_buffer: vec![0.0f32; block * 2],
        }
    }

    /// Load or resize project duration.
    pub fn set_project_duration_samples(&mut self, samples: usize) {
        self.total_project_samples = samples;
        self.loop_end_sample = samples;
        if self.playback_sample_pos >= samples {
            self.playback_sample_pos = 0;
        }
    }

    /// Set loop region.
    pub fn set_loop_region(&mut self, start_sample: usize, end_sample: usize, enabled: bool) {
        let start = start_sample.min(self.total_project_samples);
        let end = end_sample.min(self.total_project_samples).max(start + 1);
        self.loop_start_sample = start;
        self.loop_end_sample = end;
        self.loop_enabled = enabled;
    }

    /// Seek playback cursor to specific sample position.
    pub fn seek_to_sample(&mut self, sample_pos: usize) {
        self.playback_sample_pos = sample_pos.min(self.total_project_samples);
    }

    /// Render next audio block for WebAssembly audio worklet / AudioContext.
    pub fn render_audio_block(&mut self) -> &[f32] {
        let block_samples = self.block_size;
        self.output_interleaved_buffer.fill(0.0);

        if !self.is_playing {
            return &self.output_interleaved_buffer;
        }

        for i in 0..block_samples {
            if self.loop_enabled && self.playback_sample_pos >= self.loop_end_sample {
                self.playback_sample_pos = self.loop_start_sample;
            } else if self.playback_sample_pos >= self.total_project_samples {
                self.is_playing = false;
                break;
            }

            // Deterministic synthesizer test tone generation (440 Hz preview reference)
            let phase = 2.0 * std::f32::consts::PI * 440.0 * (self.playback_sample_pos as f32)
                / self.sample_rate;
            let sample = phase.sin() * 0.2;

            self.output_interleaved_buffer[i * 2] = sample; // Left
            self.output_interleaved_buffer[i * 2 + 1] = sample; // Right

            self.playback_sample_pos += 1;
        }

        &self.output_interleaved_buffer
    }

    /// Render the next audio block and route every sample through a loaded WebAssembly DSP export
    /// (`process_sample(sample: f32, gain: f32) -> f32`).
    pub fn render_audio_block_with_wasm(
        &mut self,
        runtime: &mut WasmRuntimeInstance,
        gain: f32,
    ) -> Result<&[f32], String> {
        let _ = self.render_audio_block();
        for sample in &mut self.output_interleaved_buffer {
            *sample = runtime.call_f32("process_sample", &[*sample, gain])?;
        }
        Ok(&self.output_interleaved_buffer)
    }

    /// Generate WebGPU multi-resolution waveform vertex buffer from audio samples.
    pub fn generate_webgpu_waveform_mipmap(
        samples: &[f32],
        samples_per_pixel: usize,
    ) -> WebGpuWaveformMipmap {
        let spp = samples_per_pixel.max(1);
        let total = samples.len();
        let num_pixels = total.div_ceil(spp);
        let mut vertices = Vec::with_capacity(num_pixels);

        for px in 0..num_pixels {
            let start = px * spp;
            let end = (start + spp).min(total);
            let slice = &samples[start..end];

            let mut min_val = 0.0f32;
            let mut max_val = 0.0f32;
            let mut sum_sq = 0.0f32;

            for &s in slice {
                if s < min_val {
                    min_val = s;
                }
                if s > max_val {
                    max_val = s;
                }
                sum_sq += s * s;
            }

            let rms = (sum_sq / slice.len().max(1) as f32).sqrt();
            let time_norm = px as f32 / num_pixels.max(1) as f32;

            vertices.push(WebGpuWaveformVertex {
                time_norm,
                min_peak: min_val.clamp(-1.0, 0.0),
                max_peak: max_val.clamp(0.0, 1.0),
                rms_energy: rms.clamp(0.0, 1.0),
            });
        }

        WebGpuWaveformMipmap {
            total_samples: total,
            samples_per_pixel: spp,
            vertices,
        }
    }
}

// C-ABI / WebAssembly Export Interfaces
#[no_mangle]
pub extern "C" fn summoner_wasm_create_renderer(
    sr: f32,
    block: u32,
    total_samples: u32,
) -> *mut WasmHeadlessRenderer {
    let r = Box::new(WasmHeadlessRenderer::new(
        sr,
        block as usize,
        total_samples as usize,
    ));
    Box::into_raw(r)
}

/// # Safety
/// Caller must ensure `ptr` is either null or was created by `summoner_wasm_create_renderer`.
#[no_mangle]
pub unsafe extern "C" fn summoner_wasm_destroy_renderer(ptr: *mut WasmHeadlessRenderer) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr));
    }
}

/// Supported WebAssembly value types for the headless MVP DSP interpreter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WasmValType {
    I32,
    F32,
}

impl WasmValType {
    fn from_byte(b: u8) -> Result<Self, String> {
        match b {
            0x7F => Ok(Self::I32),
            0x7D => Ok(Self::F32),
            other => Err(format!("Unsupported Wasm value type byte 0x{:02X}", other)),
        }
    }
}

/// Decoded WebAssembly function signature `(params, results)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmFuncType {
    pub params: Vec<WasmValType>,
    pub results: Vec<WasmValType>,
}

/// Decoded WebAssembly function code body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmFunctionBody {
    pub extra_locals: Vec<WasmValType>,
    pub instructions: Vec<u8>,
}

/// Spec-compliant WebAssembly 1.0 binary module representation (`\0asm` v1).
#[derive(Debug, Clone, PartialEq)]
pub struct WasmBinaryModule {
    pub types: Vec<WasmFuncType>,
    pub function_type_indices: Vec<u32>,
    pub initial_memory_pages: u32,
    pub function_exports: BTreeMap<String, u32>,
    pub bodies: Vec<WasmFunctionBody>,
}

fn read_u8(bytes: &[u8], cursor: &mut usize) -> Result<u8, String> {
    let b = *bytes
        .get(*cursor)
        .ok_or_else(|| "Unexpected EOF in Wasm binary".to_string())?;
    *cursor += 1;
    Ok(b)
}

fn read_leb_u32(bytes: &[u8], cursor: &mut usize) -> Result<u32, String> {
    let mut result = 0u32;
    let mut shift = 0u32;
    for _ in 0..5 {
        let byte = read_u8(bytes, cursor)?;
        result |= ((byte & 0x7F) as u32) << shift;
        if (byte & 0x80) == 0 {
            return Ok(result);
        }
        shift += 7;
    }
    Err("Malformed unsigned LEB128 integer in Wasm binary".to_string())
}

fn read_sleb_i32(bytes: &[u8], cursor: &mut usize) -> Result<i32, String> {
    let mut result = 0i32;
    let mut shift = 0u32;
    for _ in 0..5 {
        let byte = read_u8(bytes, cursor)?;
        result |= ((byte & 0x7F) as i32) << shift;
        shift += 7;
        if (byte & 0x80) == 0 {
            if shift < 32 && (byte & 0x40) != 0 {
                result |= !0i32 << shift;
            }
            return Ok(result);
        }
    }
    Err("Malformed signed LEB128 integer in Wasm binary".to_string())
}

fn read_name(bytes: &[u8], cursor: &mut usize) -> Result<String, String> {
    let len = read_leb_u32(bytes, cursor)? as usize;
    let end = cursor
        .checked_add(len)
        .ok_or_else(|| "Name length overflow in Wasm binary".to_string())?;
    let slice = bytes
        .get(*cursor..end)
        .ok_or_else(|| "Truncated name in Wasm binary".to_string())?;
    *cursor = end;
    String::from_utf8(slice.to_vec()).map_err(|e| format!("Invalid UTF-8 export name: {}", e))
}

impl WasmBinaryModule {
    /// Parse and validate a standard WebAssembly 1.0 `.wasm` binary module.
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < 8 {
            return Err("Wasm binary shorter than 8-byte header".to_string());
        }
        if &bytes[..4] != b"\0asm" {
            return Err("Invalid Wasm magic bytes (expected \\0asm)".to_string());
        }
        if bytes[4..8] != [1, 0, 0, 0] {
            return Err(format!(
                "Unsupported Wasm binary version {:?}",
                &bytes[4..8]
            ));
        }

        let mut module = Self {
            types: Vec::new(),
            function_type_indices: Vec::new(),
            initial_memory_pages: 1,
            function_exports: BTreeMap::new(),
            bodies: Vec::new(),
        };

        let mut cursor = 8usize;
        while cursor < bytes.len() {
            let section_id = read_u8(bytes, &mut cursor)?;
            let section_len = read_leb_u32(bytes, &mut cursor)? as usize;
            let section_end = cursor
                .checked_add(section_len)
                .ok_or_else(|| "Wasm section length overflow".to_string())?;
            if section_end > bytes.len() {
                return Err("Truncated Wasm section payload".to_string());
            }
            let sec = &bytes[cursor..section_end];
            cursor = section_end;

            let mut sc = 0usize;
            match section_id {
                1 => {
                    let count = read_leb_u32(sec, &mut sc)?;
                    for _ in 0..count {
                        let tag = read_u8(sec, &mut sc)?;
                        if tag != 0x60 {
                            return Err(format!("Expected 0x60 functype tag, got 0x{:02X}", tag));
                        }
                        let param_cnt = read_leb_u32(sec, &mut sc)?;
                        let mut params = Vec::with_capacity(param_cnt as usize);
                        for _ in 0..param_cnt {
                            params.push(WasmValType::from_byte(read_u8(sec, &mut sc)?)?);
                        }
                        let res_cnt = read_leb_u32(sec, &mut sc)?;
                        let mut results = Vec::with_capacity(res_cnt as usize);
                        for _ in 0..res_cnt {
                            results.push(WasmValType::from_byte(read_u8(sec, &mut sc)?)?);
                        }
                        module.types.push(WasmFuncType { params, results });
                    }
                }
                3 => {
                    let count = read_leb_u32(sec, &mut sc)?;
                    for _ in 0..count {
                        module
                            .function_type_indices
                            .push(read_leb_u32(sec, &mut sc)?);
                    }
                }
                5 => {
                    let count = read_leb_u32(sec, &mut sc)?;
                    for idx in 0..count {
                        let flags = read_u8(sec, &mut sc)?;
                        let min_pages = read_leb_u32(sec, &mut sc)?;
                        if (flags & 0x01) != 0 {
                            let _max_pages = read_leb_u32(sec, &mut sc)?;
                        }
                        if idx == 0 {
                            module.initial_memory_pages = min_pages.max(1);
                        }
                    }
                }
                7 => {
                    let count = read_leb_u32(sec, &mut sc)?;
                    for _ in 0..count {
                        let name = read_name(sec, &mut sc)?;
                        let kind = read_u8(sec, &mut sc)?;
                        let idx = read_leb_u32(sec, &mut sc)?;
                        if kind == 0x00 {
                            module.function_exports.insert(name, idx);
                        }
                    }
                }
                10 => {
                    let count = read_leb_u32(sec, &mut sc)?;
                    for _ in 0..count {
                        let body_size = read_leb_u32(sec, &mut sc)? as usize;
                        let body_end = sc
                            .checked_add(body_size)
                            .ok_or_else(|| "Wasm code body length overflow".to_string())?;
                        let body = sec
                            .get(sc..body_end)
                            .ok_or_else(|| "Truncated Wasm code body".to_string())?;
                        sc = body_end;

                        let mut bc = 0usize;
                        let local_decl_groups = read_leb_u32(body, &mut bc)?;
                        let mut extra_locals = Vec::new();
                        for _ in 0..local_decl_groups {
                            let repeat = read_leb_u32(body, &mut bc)?;
                            let ty = WasmValType::from_byte(read_u8(body, &mut bc)?)?;
                            for _ in 0..repeat.min(1024) {
                                extra_locals.push(ty);
                            }
                        }
                        let instructions = body[bc..].to_vec();
                        module.bodies.push(WasmFunctionBody {
                            extra_locals,
                            instructions,
                        });
                    }
                }
                _ => {}
            }
        }

        if module.function_type_indices.len() != module.bodies.len() {
            return Err("Wasm function count mismatches code body count".to_string());
        }
        Ok(module)
    }
}

#[derive(Debug, Clone, Copy)]
enum WasmStackVal {
    I32(i32),
    F32(f32),
}

impl WasmStackVal {
    fn as_i32(self) -> Result<i32, String> {
        match self {
            Self::I32(v) => Ok(v),
            Self::F32(_) => Err("Wasm stack type error: expected i32, found f32".to_string()),
        }
    }

    fn as_f32(self) -> Result<f32, String> {
        match self {
            Self::F32(v) => Ok(v),
            Self::I32(_) => Err("Wasm stack type error: expected f32, found i32".to_string()),
        }
    }
}

/// Live instantiated WebAssembly 1.0 DSP module with bounds-checked linear memory.
pub struct WasmRuntimeInstance {
    pub module: WasmBinaryModule,
    pub linear_memory: Vec<u8>,
}

impl WasmRuntimeInstance {
    /// Validate, decode, and instantiate a WebAssembly `.wasm` module with sandboxed linear memory.
    pub fn instantiate(wasm_bytes: &[u8]) -> Result<Self, String> {
        let module = WasmBinaryModule::parse(wasm_bytes)?;
        let pages = module.initial_memory_pages.clamp(1, 16) as usize;
        Ok(Self {
            module,
            linear_memory: vec![0u8; pages * 65536],
        })
    }

    /// Invoke an exported WebAssembly function taking `f32` arguments and returning an `f32`.
    pub fn call_f32(&mut self, export_name: &str, args: &[f32]) -> Result<f32, String> {
        let func_idx = *self
            .module
            .function_exports
            .get(export_name)
            .ok_or_else(|| format!("Wasm export '{}' not found", export_name))?
            as usize;
        let type_idx = *self
            .module
            .function_type_indices
            .get(func_idx)
            .ok_or_else(|| format!("Missing Wasm type index for function {}", func_idx))?
            as usize;
        let signature = self
            .module
            .types
            .get(type_idx)
            .ok_or_else(|| format!("Invalid Wasm type index {}", type_idx))?;
        let body = self
            .module
            .bodies
            .get(func_idx)
            .ok_or_else(|| format!("Missing Wasm body for function {}", func_idx))?;

        if args.len() != signature.params.len() {
            return Err(format!(
                "Wasm export '{}' expects {} args, got {}",
                export_name,
                signature.params.len(),
                args.len()
            ));
        }

        let mut locals = Vec::with_capacity(args.len() + body.extra_locals.len());
        for (idx, param_ty) in signature.params.iter().enumerate() {
            match param_ty {
                WasmValType::F32 => locals.push(WasmStackVal::F32(args[idx])),
                WasmValType::I32 => locals.push(WasmStackVal::I32(args[idx] as i32)),
            }
        }
        for local_ty in &body.extra_locals {
            match local_ty {
                WasmValType::F32 => locals.push(WasmStackVal::F32(0.0)),
                WasmValType::I32 => locals.push(WasmStackVal::I32(0)),
            }
        }

        let code = &body.instructions;
        let mut ip = 0usize;
        let mut stack: Vec<WasmStackVal> = Vec::with_capacity(16);
        let mut cycles = 0usize;

        while ip < code.len() {
            cycles += 1;
            if cycles > 100_000 {
                return Err("Wasm execution cycle limit exceeded".to_string());
            }
            let op = read_u8(code, &mut ip)?;
            match op {
                0x0B | 0x0F => break,
                0x20 => {
                    let idx = read_leb_u32(code, &mut ip)? as usize;
                    let val = *locals
                        .get(idx)
                        .ok_or_else(|| format!("Wasm local.get {} out of bounds", idx))?;
                    stack.push(val);
                }
                0x21 => {
                    let idx = read_leb_u32(code, &mut ip)? as usize;
                    let val = stack
                        .pop()
                        .ok_or_else(|| "Wasm stack underflow on local.set".to_string())?;
                    let slot = locals
                        .get_mut(idx)
                        .ok_or_else(|| format!("Wasm local.set {} out of bounds", idx))?;
                    *slot = val;
                }
                0x2A => {
                    let _align = read_leb_u32(code, &mut ip)?;
                    let offset = read_leb_u32(code, &mut ip)? as usize;
                    let base = stack
                        .pop()
                        .ok_or_else(|| "Wasm stack underflow on f32.load".to_string())?
                        .as_i32()? as usize;
                    let addr = base.saturating_add(offset);
                    let bytes = self
                        .linear_memory
                        .get(addr..addr + 4)
                        .ok_or_else(|| "Wasm f32.load linear memory out of bounds".to_string())?;
                    stack.push(WasmStackVal::F32(f32::from_le_bytes(
                        bytes.try_into().unwrap(),
                    )));
                }
                0x38 => {
                    let _align = read_leb_u32(code, &mut ip)?;
                    let offset = read_leb_u32(code, &mut ip)? as usize;
                    let val = stack
                        .pop()
                        .ok_or_else(|| "Wasm stack underflow on f32.store val".to_string())?
                        .as_f32()?;
                    let base = stack
                        .pop()
                        .ok_or_else(|| "Wasm stack underflow on f32.store addr".to_string())?
                        .as_i32()? as usize;
                    let addr = base.saturating_add(offset);
                    let dst = self
                        .linear_memory
                        .get_mut(addr..addr + 4)
                        .ok_or_else(|| "Wasm f32.store linear memory out of bounds".to_string())?;
                    dst.copy_from_slice(&val.to_le_bytes());
                }
                0x41 => {
                    let v = read_sleb_i32(code, &mut ip)?;
                    stack.push(WasmStackVal::I32(v));
                }
                0x43 => {
                    let end = ip + 4;
                    let slice = code
                        .get(ip..end)
                        .ok_or_else(|| "Truncated f32.const immediate".to_string())?;
                    ip = end;
                    stack.push(WasmStackVal::F32(f32::from_le_bytes(
                        slice.try_into().unwrap(),
                    )));
                }
                0x6A..=0x6C => {
                    let b = stack
                        .pop()
                        .ok_or_else(|| "Wasm stack underflow on i32 op".to_string())?
                        .as_i32()?;
                    let a = stack
                        .pop()
                        .ok_or_else(|| "Wasm stack underflow on i32 op".to_string())?
                        .as_i32()?;
                    let res = match op {
                        0x6A => a.wrapping_add(b),
                        0x6B => a.wrapping_sub(b),
                        _ => a.wrapping_mul(b),
                    };
                    stack.push(WasmStackVal::I32(res));
                }
                0x92..=0x95 => {
                    let b = stack
                        .pop()
                        .ok_or_else(|| "Wasm stack underflow on f32 op".to_string())?
                        .as_f32()?;
                    let a = stack
                        .pop()
                        .ok_or_else(|| "Wasm stack underflow on f32 op".to_string())?
                        .as_f32()?;
                    let res = match op {
                        0x92 => a + b,
                        0x93 => a - b,
                        0x94 => a * b,
                        _ => a / b,
                    };
                    stack.push(WasmStackVal::F32(res));
                }
                other => {
                    return Err(format!(
                        "Unsupported Wasm opcode 0x{:02X} in MVP DSP runtime",
                        other
                    ));
                }
            }
        }

        stack
            .pop()
            .ok_or_else(|| format!("Wasm export '{}' returned empty stack", export_name))?
            .as_f32()
    }
}

fn push_wasm_section(out: &mut Vec<u8>, id: u8, payload: &[u8]) {
    out.push(id);
    let mut len = payload.len();
    loop {
        let mut b = (len & 0x7F) as u8;
        len >>= 7;
        if len != 0 {
            b |= 0x80;
        }
        out.push(b);
        if len == 0 {
            break;
        }
    }
    out.extend_from_slice(payload);
}

/// Build a spec-valid WebAssembly 1.0 module exporting `"memory"` and `process_sample(f32, f32) -> f32`.
pub fn build_gain_dsp_wasm_module() -> Vec<u8> {
    let mut out = vec![0x00, b'a', b's', b'm', 0x01, 0x00, 0x00, 0x00];
    // Section 1 (Type): 1 type -> (f32, f32) -> f32
    push_wasm_section(&mut out, 1, &[0x01, 0x60, 0x02, 0x7D, 0x7D, 0x01, 0x7D]);
    // Section 3 (Function): 1 function using type 0
    push_wasm_section(&mut out, 3, &[0x01, 0x00]);
    // Section 5 (Memory): 1 memory, min 1 page
    push_wasm_section(&mut out, 5, &[0x01, 0x00, 0x01]);
    // Section 7 (Export): "memory" (mem 0) + "process_sample" (func 0)
    let mut exp = Vec::with_capacity(28);
    exp.push(0x02);
    exp.push(6);
    exp.extend_from_slice(b"memory");
    exp.extend_from_slice(&[0x02, 0x00]);
    exp.push(14);
    exp.extend_from_slice(b"process_sample");
    exp.extend_from_slice(&[0x00, 0x00]);
    push_wasm_section(&mut out, 7, &exp);
    // Section 10 (Code): local.get 0; local.get 1; f32.mul; end
    push_wasm_section(
        &mut out,
        10,
        &[0x01, 0x07, 0x00, 0x20, 0x00, 0x20, 0x01, 0x94, 0x0B],
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wasm_headless_renderer_playback_and_loop() {
        let mut renderer = WasmHeadlessRenderer::new(48000.0, 256, 1024);
        assert!(!renderer.is_playing);

        renderer.is_playing = true;
        renderer.set_loop_region(0, 512, true);

        // Render first block (256 samples)
        let block1 = renderer.render_audio_block().to_vec();
        assert_eq!(block1.len(), 512); // 256 * 2 channels
        assert_eq!(renderer.playback_sample_pos, 256);

        // Render second block (256 samples) reaches loop boundary 512
        renderer.render_audio_block();
        assert_eq!(renderer.playback_sample_pos, 512);

        // Third block wraps back to loop start (0)
        renderer.render_audio_block();
        assert!(renderer.playback_sample_pos < 512);
    }

    #[test]
    fn test_webgpu_waveform_mipmap_generation() {
        let samples: Vec<f32> = (0..1000).map(|i| (i as f32 * 0.1).sin()).collect();

        let mipmap = WasmHeadlessRenderer::generate_webgpu_waveform_mipmap(&samples, 100);
        assert_eq!(mipmap.vertices.len(), 10);
        assert_eq!(mipmap.samples_per_pixel, 100);

        // Check that min_peak is negative and max_peak is positive
        assert!(mipmap.vertices[0].min_peak <= 0.0);
        assert!(mipmap.vertices[0].max_peak >= 0.0);
        assert!(mipmap.vertices[0].rms_energy > 0.0);
    }

    #[test]
    fn test_wasm_binary_validation_rejects_invalid_magic_or_version() {
        assert!(WasmRuntimeInstance::instantiate(b"not_wasm").is_err());
        assert!(WasmRuntimeInstance::instantiate(&[0, b'a', b's', b'm', 2, 0, 0, 0]).is_err());
    }

    #[test]
    fn test_wasm_runtime_executes_real_wasm_gain_module_and_renders_audio() {
        let wasm_bytes = build_gain_dsp_wasm_module();
        let mut runtime = WasmRuntimeInstance::instantiate(&wasm_bytes).unwrap();
        assert_eq!(runtime.linear_memory.len(), 65536);

        let scaled = runtime.call_f32("process_sample", &[0.5, 0.25]).unwrap();
        assert!((scaled - 0.125).abs() < 1e-6);

        let mut renderer = WasmHeadlessRenderer::new(48000.0, 128, 1024);
        renderer.is_playing = true;
        let block = renderer
            .render_audio_block_with_wasm(&mut runtime, 0.5)
            .unwrap();
        assert_eq!(block.len(), 256);
        let max_amp = block.iter().fold(0.0f32, |acc, &s| acc.max(s.abs()));
        assert!(max_amp > 0.01 && max_amp <= 0.105);
    }
}

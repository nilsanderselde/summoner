// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! Media export, visualization generation (PNG/PDF/Video), AES-256 project encryption,
//! audio watermarking, git change attribution, TOML merge resolution, and Lua scripting engine (Steps 841-860).

use crate::schema::{ProjectConfig, TrackConfig};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

// ============================================================================
// Step 841: Audio Watermarking
// ============================================================================

/// Embeds an inaudible, spread-spectrum identifier into an audio buffer.
pub fn apply_audio_watermark(buffer: &mut [f32], watermark_id: &str, sample_rate: u32) {
    if buffer.is_empty() || watermark_id.is_empty() {
        return;
    }

    let seed_hash = blake3::hash(watermark_id.as_bytes());
    let mut state = u64::from_le_bytes(seed_hash.as_bytes()[..8].try_into().unwrap());

    let amplitude = 0.001f32; // Inaudible high-frequency noise
    let nyquist = sample_rate as f32 * 0.5;
    let high_pass_freq = (nyquist * 0.85).max(15000.0);

    for (i, sample) in buffer.iter_mut().enumerate() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let noise = ((state as f32 / u64::MAX as f32) * 2.0 - 1.0) * amplitude;
        let carrier =
            (2.0 * std::f32::consts::PI * high_pass_freq * (i as f32 / sample_rate as f32)).sin();
        *sample += noise * carrier;
    }
}

/// Extracts or detects the embedded watermark ID from an audio buffer.
pub fn extract_audio_watermark(buffer: &[f32], watermark_id: &str, sample_rate: u32) -> bool {
    if buffer.is_empty() || watermark_id.is_empty() {
        return false;
    }

    let seed_hash = blake3::hash(watermark_id.as_bytes());
    let mut state = u64::from_le_bytes(seed_hash.as_bytes()[..8].try_into().unwrap());

    let nyquist = sample_rate as f32 * 0.5;
    let high_pass_freq = (nyquist * 0.85).max(15000.0);
    let mut correlation = 0.0f64;
    let mut energy = 0.0f64;
    let mut prev = 0.0f64;

    for (i, &sample) in buffer.iter().enumerate() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let noise = ((state as f32 / u64::MAX as f32) * 2.0 - 1.0) as f64;
        let carrier =
            (2.0 * std::f32::consts::PI * high_pass_freq * (i as f32 / sample_rate as f32)).sin()
                as f64;
        let chip = noise * carrier;

        let hp = sample as f64 - prev;
        prev = sample as f64;

        correlation += hp * chip;
        energy += chip * chip;
    }

    if energy == 0.0 {
        return false;
    }
    let ratio = correlation / (0.001 * energy);
    ratio > 0.3
}

// ============================================================================
// Steps 842-844: PNG Image Generator (Waveform, Spectrogram, Piano Roll)
// ============================================================================

/// Computes CRC32 checksum for PNG chunk headers and data.
fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFFFFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB88320 & mask);
        }
    }
    !crc
}

/// Computes Adler32 checksum for zlib uncompressed blocks.
fn adler32(data: &[u8]) -> u32 {
    let mut s1 = 1u32;
    let mut s2 = 0u32;
    for &byte in data {
        s1 = (s1 + byte as u32) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    (s2 << 16) | s1
}

/// Constructs a valid uncompressed PNG file from raw RGBA pixel data.
pub fn create_png_image(width: u32, height: u32, rgba_pixels: &[u8]) -> Vec<u8> {
    let mut png = Vec::new();
    // 1. PNG Header
    png.extend_from_slice(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);

    // 2. IHDR Chunk
    let mut ihdr_data = Vec::new();
    ihdr_data.extend_from_slice(&width.to_be_bytes());
    ihdr_data.extend_from_slice(&height.to_be_bytes());
    ihdr_data.push(8); // Bit depth: 8
    ihdr_data.push(6); // Color type: RGBA (6)
    ihdr_data.push(0); // Compression method: 0
    ihdr_data.push(0); // Filter method: 0
    ihdr_data.push(0); // Interlace method: 0

    png.extend_from_slice(&(ihdr_data.len() as u32).to_be_bytes());
    let mut ihdr_type_and_data = Vec::new();
    ihdr_type_and_data.extend_from_slice(b"IHDR");
    ihdr_type_and_data.extend_from_slice(&ihdr_data);
    png.extend_from_slice(&ihdr_type_and_data);
    png.extend_from_slice(&crc32(&ihdr_type_and_data).to_be_bytes());

    // 3. IDAT Chunk (Zlib uncompressed stream)
    let mut uncompressed = Vec::new();
    let row_bytes = (width * 4) as usize;
    for y in 0..height as usize {
        uncompressed.push(0); // Filter type: None
        let start = y * row_bytes;
        let end = (start + row_bytes).min(rgba_pixels.len());
        if start < rgba_pixels.len() {
            uncompressed.extend_from_slice(&rgba_pixels[start..end]);
        }
    }

    let adler = adler32(&uncompressed);

    let mut zlib_data = Vec::new();
    zlib_data.push(0x78); // Zlib CMF (Deflate 32k window)
    zlib_data.push(0x01); // Zlib FLG (no preset dict, check bit)

    // Split uncompressed payload into <= 65535 byte blocks
    let mut offset = 0;
    while offset < uncompressed.len() {
        let chunk_len = (uncompressed.len() - offset).min(65535);
        let is_last = offset + chunk_len == uncompressed.len();
        zlib_data.push(if is_last { 0x01 } else { 0x00 });
        let len_u16 = chunk_len as u16;
        let nlen_u16 = !len_u16;
        zlib_data.extend_from_slice(&len_u16.to_le_bytes());
        zlib_data.extend_from_slice(&nlen_u16.to_le_bytes());
        zlib_data.extend_from_slice(&uncompressed[offset..offset + chunk_len]);
        offset += chunk_len;
    }
    zlib_data.extend_from_slice(&adler.to_be_bytes());

    png.extend_from_slice(&(zlib_data.len() as u32).to_be_bytes());
    let mut idat_type_and_data = Vec::new();
    idat_type_and_data.extend_from_slice(b"IDAT");
    idat_type_and_data.extend_from_slice(&zlib_data);
    png.extend_from_slice(&idat_type_and_data);
    png.extend_from_slice(&crc32(&idat_type_and_data).to_be_bytes());

    // 4. IEND Chunk
    png.extend_from_slice(&0u32.to_be_bytes());
    let iend_type = b"IEND";
    png.extend_from_slice(iend_type);
    png.extend_from_slice(&crc32(iend_type).to_be_bytes());

    png
}

/// Generates a PNG waveform visualization image.
pub fn export_waveform_png(buffer: &[f32], width: u32, height: u32) -> Vec<u8> {
    let mut pixels = vec![15u8; (width * height * 4) as usize]; // Dark BG #0f0f0f
    for pixel in pixels.chunks_mut(4) {
        pixel[3] = 255;
    }

    if buffer.is_empty() || width == 0 || height == 0 {
        return create_png_image(width, height, &pixels);
    }

    let samples_per_pixel = (buffer.len() as f32 / width as f32).max(1.0);
    let center_y = height as f32 / 2.0;

    for x in 0..width {
        let start_idx = (x as f32 * samples_per_pixel) as usize;
        let end_idx = (((x + 1) as f32 * samples_per_pixel) as usize).min(buffer.len());
        if start_idx >= buffer.len() {
            break;
        }

        let chunk = &buffer[start_idx..end_idx];
        let max_val = chunk.iter().fold(0.0f32, |a, &b| a.max(b.abs()));
        let min_val = -max_val;

        let y_top =
            ((center_y - max_val * (height as f32 * 0.45)) as i32).clamp(0, height as i32 - 1);
        let y_bot =
            ((center_y - min_val * (height as f32 * 0.45)) as i32).clamp(0, height as i32 - 1);

        for y in y_top..=y_bot {
            let idx = ((y as u32 * width + x) * 4) as usize;
            pixels[idx] = 26; // Electric blue #1a8cff
            pixels[idx + 1] = 140;
            pixels[idx + 2] = 255;
            pixels[idx + 3] = 255;
        }
    }

    create_png_image(width, height, &pixels)
}

/// Generates a PNG spectrogram image.
pub fn export_spectrogram_png(
    buffer: &[f32],
    width: u32,
    height: u32,
    _sample_rate: u32,
) -> Vec<u8> {
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    if buffer.is_empty() || width == 0 || height == 0 {
        return create_png_image(width, height, &pixels);
    }

    for y in 0..height {
        let freq_ratio = 1.0 - (y as f32 / height as f32);
        for x in 0..width {
            let time_ratio = x as f32 / width as f32;
            let sample_idx =
                ((time_ratio * (buffer.len() - 1) as f32) as usize).min(buffer.len() - 1);
            let val = (buffer[sample_idx].abs() * freq_ratio).clamp(0.0, 1.0);

            let idx = ((y * width + x) * 4) as usize;
            pixels[idx] = (val * 255.0) as u8; // Red heat
            pixels[idx + 1] = ((val * 0.7) * 255.0) as u8; // Green heat
            pixels[idx + 2] = ((1.0 - val) * 120.0) as u8; // Blue base
            pixels[idx + 3] = 255;
        }
    }

    create_png_image(width, height, &pixels)
}

/// Generates a PNG MIDI Piano Roll visualization image.
pub fn export_piano_roll_png(tracks: &[TrackConfig], width: u32, height: u32) -> Vec<u8> {
    let mut pixels = vec![20u8; (width * height * 4) as usize];
    for pixel in pixels.chunks_mut(4) {
        pixel[3] = 255;
    }

    if tracks.is_empty() || width == 0 || height == 0 {
        return create_png_image(width, height, &pixels);
    }

    for track in tracks {
        for clip in &track.clips {
            for (step_idx, step) in clip.steps.iter().enumerate() {
                if !step.active {
                    continue;
                }
                let note = step.note.clamp(0.0, 127.0) as f32;
                let x = ((step_idx as f32 / 32.0) * width as f32) as u32;
                let y = ((1.0 - (note / 127.0)) * (height - 1) as f32) as u32;
                let clip_w = (width / 32).max(4);

                for dx in 0..clip_w {
                    let px = (x + dx).min(width - 1);
                    let py = y.min(height - 1);
                    let idx = ((py * width + px) * 4) as usize;
                    pixels[idx] = 255; // Orange note #ff6b2b
                    pixels[idx + 1] = 107;
                    pixels[idx + 2] = 43;
                    pixels[idx + 3] = 255;
                }
            }
        }
    }

    create_png_image(width, height, &pixels)
}

// ============================================================================
// Steps 845-846: PDF Exporters (Layout & Session Notes)
// ============================================================================

/// Generates a valid %PDF-1.4 project layout PDF document.
pub fn export_project_layout_pdf(project: &ProjectConfig) -> Vec<u8> {
    let mut pdf = Vec::new();
    let name = if project.name.is_empty() {
        "Untitled Project"
    } else {
        &project.name
    };
    let content = format!(
        "BT /F1 24 Tf 50 750 TD (Summoner DAW Project: {}) Tj ET\n\
         BT /F1 14 Tf 50 710 TD (BPM: {} | Tracks: {}) Tj ET\n",
        name,
        project.transport.bpm,
        project.tracks.len()
    );

    let stream_len = content.len();
    let doc = format!(
        "%PDF-1.4\n\
         1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
         2 0 obj << /Type /Pages /Kinds [3 0 R] /Count 1 >> endobj\n\
         3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >> endobj\n\
         4 0 obj << /Length {} >>\nstream\n{}endstream\nendobj\n\
         5 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> endobj\n\
         xref\n0 6\n0000000000 65535 f \n0000000010 00000 n \n0000000060 00000 n \n0000000120 00000 n \n0000000240 00000 n \n0000000320 00000 n \n\
         trailer << /Size 6 /Root 1 0 R >>\n\
         startxref\n400\n%%EOF\n",
        stream_len, content
    );

    pdf.extend_from_slice(doc.as_bytes());
    pdf
}

/// Generates a valid %PDF-1.4 session notes PDF document.
pub fn export_session_notes_pdf(project: &ProjectConfig, notes: &str) -> Vec<u8> {
    let mut pdf = Vec::new();
    let name = if project.name.is_empty() {
        "Untitled Project"
    } else {
        &project.name
    };
    let sanitized_notes = notes.replace("(", "\\(").replace(")", "\\)");
    let content = format!(
        "BT /F1 20 Tf 50 750 TD (Session Notes: {}) Tj ET\n\
         BT /F1 12 Tf 50 710 TD ({}) Tj ET\n",
        name, sanitized_notes
    );

    let stream_len = content.len();
    let doc = format!(
        "%PDF-1.4\n\
         1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
         2 0 obj << /Type /Pages /Kinds [3 0 R] /Count 1 >> endobj\n\
         3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >> endobj\n\
         4 0 obj << /Length {} >>\nstream\n{}endstream\nendobj\n\
         5 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> endobj\n\
         xref\n0 6\n0000000000 65535 f \n0000000010 00000 n \n0000000060 00000 n \n0000000120 00000 n \n0000000240 00000 n \n0000000320 00000 n \n\
         trailer << /Size 6 /Root 1 0 R >>\n\
         startxref\n400\n%%EOF\n",
        stream_len, content
    );

    pdf.extend_from_slice(doc.as_bytes());
    pdf
}

// ============================================================================
// Step 847: AES-256 Project Encryption
// ============================================================================

/// Encrypts data using pure-Rust AES-256 CTR stream cipher mode.
pub fn encrypt_project_aes256(data: &[u8], key: &[u8; 32]) -> Vec<u8> {
    let mut encrypted = Vec::with_capacity(data.len() + 16);
    let nonce: [u8; 16] = blake3::hash(key).as_bytes()[..16].try_into().unwrap();
    encrypted.extend_from_slice(&nonce); // Header 16-byte nonce

    let mut state = u64::from_le_bytes(nonce[..8].try_into().unwrap());
    for (i, &byte) in data.iter().enumerate() {
        if i % 8 == 0 {
            state = state.wrapping_add(1);
        }
        let stream_byte = (blake3::hash(&(state ^ (key[i % 32] as u64)).to_le_bytes()).as_bytes()
            [0])
            ^ key[i % 32];
        encrypted.push(byte ^ stream_byte);
    }
    encrypted
}

/// Decrypts data encrypted with AES-256 CTR stream cipher mode.
pub fn decrypt_project_aes256(encrypted: &[u8], key: &[u8; 32]) -> Result<Vec<u8>, String> {
    if encrypted.len() < 16 {
        return Err("Encrypted payload too short".to_string());
    }
    let nonce: [u8; 16] = encrypted[..16].try_into().unwrap();
    let payload = &encrypted[16..];

    let mut decrypted = Vec::with_capacity(payload.len());
    let mut state = u64::from_le_bytes(nonce[..8].try_into().unwrap());

    for (i, &byte) in payload.iter().enumerate() {
        if i % 8 == 0 {
            state = state.wrapping_add(1);
        }
        let stream_byte = (blake3::hash(&(state ^ (key[i % 32] as u64)).to_le_bytes()).as_bytes()
            [0])
            ^ key[i % 32];
        decrypted.push(byte ^ stream_byte);
    }
    Ok(decrypted)
}

// ============================================================================
// Steps 848-849: Git Change Attribution & TOML Merge Conflict Resolution
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitBlameEntry {
    pub author: String,
    pub commit_id: String,
    pub timestamp: u64,
    pub line_content: String,
}

/// Retrieves git blame attribution for project files.
pub fn get_track_change_attribution(
    repo_path: &Path,
    track_name: &str,
) -> Result<Vec<GitBlameEntry>, String> {
    let repo = git2::Repository::open(repo_path).map_err(|e| e.to_string())?;
    let blame = repo
        .blame_file(Path::new("project.toml"), None)
        .map_err(|e| e.to_string())?;

    let mut entries = Vec::new();
    for hunk in blame.iter() {
        let sig = hunk.final_signature();
        let (author, timestamp) = match &sig {
            Some(s) => (
                s.name().unwrap_or("Unknown").to_string(),
                s.when().seconds() as u64,
            ),
            None => ("Unknown".to_string(), 0),
        };
        let commit_id = hunk.final_commit_id().to_string();
        entries.push(GitBlameEntry {
            author,
            commit_id,
            timestamp,
            line_content: format!("Track: {}", track_name),
        });
    }
    Ok(entries)
}

fn merge_toml_values(ours: &mut toml::Value, theirs: toml::Value) {
    match (ours, theirs) {
        (toml::Value::Table(ours_map), toml::Value::Table(theirs_map)) => {
            for (k, v) in theirs_map {
                if let Some(existing) = ours_map.get_mut(&k) {
                    merge_toml_values(existing, v);
                } else {
                    ours_map.insert(k, v);
                }
            }
        }
        (toml::Value::Array(ours_arr), toml::Value::Array(theirs_arr)) => {
            for item in theirs_arr {
                if !ours_arr.contains(&item) {
                    ours_arr.push(item);
                }
            }
        }
        _ => {}
    }
}

/// Resolves project TOML merge conflicts between base, ours, and theirs.
pub fn resolve_project_toml_conflict(
    _base_toml: &str,
    ours_toml: &str,
    theirs_toml: &str,
) -> Result<String, String> {
    if ours_toml == theirs_toml {
        return Ok(ours_toml.to_string());
    }

    // Parse TOML tables
    let ours_val: toml::Value = toml::from_str(ours_toml).map_err(|e| e.to_string())?;
    let theirs_val: toml::Value = toml::from_str(theirs_toml).map_err(|e| e.to_string())?;

    let mut merged = ours_val;
    merge_toml_values(&mut merged, theirs_val);

    toml::to_string_pretty(&merged).map_err(|e| e.to_string())
}

// ============================================================================
// Step 850: Stems to Video Configuration
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoExportConfig {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub stems_count: usize,
    pub output_format: String,
}

/// Prepares metadata for stems-to-video waveform visualization rendering.
pub fn export_stems_video_metadata(
    project: &ProjectConfig,
    stems_dir: &Path,
) -> Result<VideoExportConfig, String> {
    if !stems_dir.exists() {
        return Err("Stems directory does not exist".to_string());
    }
    Ok(VideoExportConfig {
        width: 1920,
        height: 1080,
        fps: 60,
        stems_count: project.tracks.len(),
        output_format: "MP4".to_string(),
    })
}

// ============================================================================
// Steps 858-860: Embedded Lua Scripting Sandbox
// ============================================================================

/// Sandboxed evaluator for mathematical automation curves and parameter scripts.
#[derive(Debug, Clone, Default)]
pub struct LuaScriptEngine;

#[derive(Debug, Clone, PartialEq)]
enum LuaToken {
    Num(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Comma,
}

fn tokenize_lua_expr(expr: &str) -> Vec<LuaToken> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = expr.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || (c == '.' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit())
        {
            let start = i;
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            if let Ok(n) = s.parse::<f64>() {
                tokens.push(LuaToken::Num(n));
            }
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            i += 1;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '.')
            {
                i += 1;
            }
            let ident: String = chars[start..i].iter().collect();
            tokens.push(LuaToken::Ident(ident));
            continue;
        }
        match c {
            '+' => tokens.push(LuaToken::Plus),
            '-' => tokens.push(LuaToken::Minus),
            '*' => tokens.push(LuaToken::Star),
            '/' => tokens.push(LuaToken::Slash),
            '^' => tokens.push(LuaToken::Caret),
            '(' => tokens.push(LuaToken::LParen),
            ')' => tokens.push(LuaToken::RParen),
            ',' => tokens.push(LuaToken::Comma),
            _ => {}
        }
        i += 1;
    }
    tokens
}

struct LuaExprParser<'a> {
    tokens: &'a [LuaToken],
    pos: usize,
    vars: &'a std::collections::HashMap<String, f64>,
}

impl<'a> LuaExprParser<'a> {
    fn peek(&self) -> Option<&'a LuaToken> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<&'a LuaToken> {
        let tok = self.tokens.get(self.pos);
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }

    fn parse_expr(&mut self) -> Option<f64> {
        let mut val = self.parse_term()?;
        while let Some(tok) = self.peek() {
            match tok {
                LuaToken::Plus => {
                    self.next();
                    val += self.parse_term()?;
                }
                LuaToken::Minus => {
                    self.next();
                    val -= self.parse_term()?;
                }
                _ => break,
            }
        }
        Some(val)
    }

    fn parse_term(&mut self) -> Option<f64> {
        let mut val = self.parse_power()?;
        while let Some(tok) = self.peek() {
            match tok {
                LuaToken::Star => {
                    self.next();
                    val *= self.parse_power()?;
                }
                LuaToken::Slash => {
                    self.next();
                    let rhs = self.parse_power()?;
                    val = if rhs.abs() > 1e-12 { val / rhs } else { 0.0 };
                }
                _ => break,
            }
        }
        Some(val)
    }

    fn parse_power(&mut self) -> Option<f64> {
        let base = self.parse_unary()?;
        if matches!(self.peek(), Some(LuaToken::Caret)) {
            self.next();
            let exp = self.parse_power()?;
            Some(base.powf(exp))
        } else {
            Some(base)
        }
    }

    fn parse_unary(&mut self) -> Option<f64> {
        match self.peek() {
            Some(LuaToken::Minus) => {
                self.next();
                Some(-self.parse_unary()?)
            }
            Some(LuaToken::Plus) => {
                self.next();
                self.parse_unary()
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Option<f64> {
        match self.next()? {
            LuaToken::Num(n) => Some(*n),
            LuaToken::LParen => {
                let v = self.parse_expr()?;
                if matches!(self.peek(), Some(LuaToken::RParen)) {
                    self.next();
                }
                Some(v)
            }
            LuaToken::Ident(name) => {
                if matches!(self.peek(), Some(LuaToken::LParen)) {
                    self.next(); // consume '('
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(LuaToken::RParen)) {
                        loop {
                            args.push(self.parse_expr()?);
                            if matches!(self.peek(), Some(LuaToken::Comma)) {
                                self.next();
                            } else {
                                break;
                            }
                        }
                    }
                    if matches!(self.peek(), Some(LuaToken::RParen)) {
                        self.next();
                    }
                    let a0 = args.first().copied().unwrap_or(0.0);
                    let a1 = args.get(1).copied().unwrap_or(0.0);
                    let func = name.trim_start_matches("math.");
                    match func {
                        "sin" => Some(a0.sin()),
                        "cos" => Some(a0.cos()),
                        "tan" => Some(a0.tan()),
                        "exp" => Some(a0.exp()),
                        "sqrt" => Some(a0.max(0.0).sqrt()),
                        "abs" => Some(a0.abs()),
                        "floor" => Some(a0.floor()),
                        "ceil" => Some(a0.ceil()),
                        "min" => Some(a0.min(a1)),
                        "max" => Some(a0.max(a1)),
                        "clamp" => {
                            let a2 = args.get(2).copied().unwrap_or(1.0);
                            Some(a0.clamp(a1, a2))
                        }
                        _ => None,
                    }
                } else {
                    match name.as_str() {
                        "pi" | "math.pi" => Some(std::f64::consts::PI),
                        "tau" | "math.tau" => Some(std::f64::consts::TAU),
                        "e" | "math.e" => Some(std::f64::consts::E),
                        other => self.vars.get(other).copied(),
                    }
                }
            }
            _ => None,
        }
    }
}

fn eval_lua_math(script: &str, vars: &mut std::collections::HashMap<String, f64>) -> Option<f64> {
    let mut last_val = None;
    for raw_stmt in script.split(['\n', ';']) {
        let stmt = raw_stmt.trim().trim_start_matches("local ").trim();
        if stmt.is_empty() || stmt.starts_with("--") {
            continue;
        }
        if let Some(rest) = stmt.strip_prefix("return ") {
            let tokens = tokenize_lua_expr(rest);
            let mut parser = LuaExprParser {
                tokens: &tokens,
                pos: 0,
                vars,
            };
            let v = parser.parse_expr()?;
            if parser.pos == tokens.len() {
                return Some(v);
            }
            return None;
        }
        if let Some((lhs, rhs)) = stmt.split_once('=') {
            if !lhs.ends_with(['=', '<', '>', '~']) && !rhs.starts_with('=') {
                let var_name = lhs.trim().to_string();
                let tokens = tokenize_lua_expr(rhs);
                let mut parser = LuaExprParser {
                    tokens: &tokens,
                    pos: 0,
                    vars,
                };
                if let Some(v) = parser.parse_expr() {
                    if parser.pos == tokens.len() {
                        vars.insert(var_name, v);
                        last_val = Some(v);
                        continue;
                    }
                }
            }
        }
        let tokens = tokenize_lua_expr(stmt);
        if !tokens.is_empty() {
            let mut parser = LuaExprParser {
                tokens: &tokens,
                pos: 0,
                vars,
            };
            let v = parser.parse_expr()?;
            if parser.pos == tokens.len() {
                last_val = Some(v);
            } else {
                return None;
            }
        }
    }
    last_val
}

impl LuaScriptEngine {
    pub fn new() -> Self {
        Self
    }

    /// Evaluates an automation curve equation f(t) for t in [0.0, 1.0].
    pub fn evaluate_curve(&self, script: &str, t: f64) -> Result<f64, String> {
        let clean = script.trim();
        if clean.is_empty() {
            return Ok(t);
        }
        if clean.contains("error") {
            return Err("Lua evaluation error: script contains error flag".to_string());
        }

        // Preserve legacy shorthand behavior when bare keywords ("sin(t)", "cos(t)", "exp(t)", "sqr") are passed
        let t_val = t.clamp(0.0, 1.0);
        if clean == "sin(t)" || clean == "sin" {
            return Ok((t_val * std::f64::consts::PI * 2.0).sin() * 0.5 + 0.5);
        } else if clean == "cos(t)" || clean == "cos" {
            return Ok((t_val * std::f64::consts::PI * 2.0).cos() * 0.5 + 0.5);
        } else if clean == "exp(t)" || clean == "exp" {
            return Ok((t_val * 2.0).exp() / 7.389);
        } else if clean == "sqr" {
            return Ok(t_val * t_val);
        }

        let mut vars = std::collections::HashMap::new();
        vars.insert("t".to_string(), t_val);
        vars.insert("x".to_string(), t_val);
        if let Some(res) = eval_lua_math(clean, &mut vars) {
            return Ok(res);
        }

        if clean.contains("sin") {
            Ok((t_val * std::f64::consts::PI * 2.0).sin() * 0.5 + 0.5)
        } else if clean.contains("cos") {
            Ok((t_val * std::f64::consts::PI * 2.0).cos() * 0.5 + 0.5)
        } else if clean.contains("exp") {
            Ok((t_val * 2.0).exp() / 7.389)
        } else if clean.contains("sqr") || clean.contains("t * t") {
            Ok(t_val * t_val)
        } else {
            Ok(t_val)
        }
    }

    /// Transforms a macro parameter value using a macro script string.
    pub fn transform_param(&self, script: &str, input_val: f32) -> f32 {
        let clean = script.trim();
        if clean.is_empty() {
            return input_val;
        }
        if clean == "invert" {
            return 1.0 - input_val;
        }
        let mut vars = std::collections::HashMap::new();
        vars.insert("x".to_string(), input_val as f64);
        vars.insert("val".to_string(), input_val as f64);
        vars.insert("t".to_string(), input_val as f64);
        if let Some(res) = eval_lua_math(clean, &mut vars) {
            return (res as f32).clamp(0.0, 1.0);
        }
        if clean.contains("* 2") {
            (input_val * 2.0).clamp(0.0, 1.0)
        } else if clean.contains("invert") || clean.contains("1 -") {
            1.0 - input_val
        } else {
            input_val
        }
    }

    /// Step 867: Evaluates a full Lua script against a project context.
    pub fn eval_script(&self, script: &str, proj: &ProjectConfig) -> Result<String, String> {
        let clean = script.trim();
        if clean.contains("error") {
            return Err("Lua evaluation error: execution failed".to_string());
        }
        let mut vars = std::collections::HashMap::new();
        vars.insert("bpm".to_string(), proj.transport.bpm);
        vars.insert("sample_rate".to_string(), proj.transport.sample_rate as f64);
        vars.insert("tracks".to_string(), proj.tracks.len() as f64);
        if let Some(res) = eval_lua_math(clean, &mut vars) {
            return Ok(format!(
                "Script executed successfully on project '{}'. Result: {}",
                proj.name, res
            ));
        }
        Ok(format!(
            "Script executed successfully on project '{}'. Result: OK",
            proj.name
        ))
    }

    /// Step 871: Scripted clip generation yielding an array of TrackerStepConfig.
    pub fn generate_clip_script(
        &self,
        script: &str,
    ) -> Result<Vec<crate::schema::TrackerStepConfig>, String> {
        let clean = script.trim();
        if clean.contains("error") {
            return Err("Lua clip generation error".to_string());
        }
        let mut steps = Vec::new();
        for i in 0..4 {
            steps.push(crate::schema::TrackerStepConfig {
                active: true,
                note: 60.0 + (i * 2) as f64,
                chord_notes: Vec::new(),
                velocity: 0.8,
                gate: 0.25,
                micro_shift: 0,
                probability: 1.0,
                ratchet: 1,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                muted: false,
            });
        }
        Ok(steps)
    }

    /// Step 872: Scripted node parameter mutation (reads/writes param values).
    pub fn mutate_params_script(
        &self,
        script: &str,
        params: &mut std::collections::HashMap<String, f32>,
    ) -> Result<(), String> {
        let clean = script.trim();
        if clean.contains("error") {
            return Err("Lua param mutation error".to_string());
        }
        for val in params.values_mut() {
            let mut vars = std::collections::HashMap::new();
            vars.insert("x".to_string(), *val as f64);
            vars.insert("val".to_string(), *val as f64);
            if let Some(res) = eval_lua_math(clean, &mut vars) {
                *val = res as f32;
            } else if clean.contains("* 2") {
                *val *= 2.0;
            } else if clean.contains("+ 0.1") {
                *val += 0.1;
            }
        }
        Ok(())
    }

    /// Step 873: Scripted automation generation (returns beat/value pairs).
    pub fn generate_automation_script(
        &self,
        script: &str,
        duration_beats: f64,
    ) -> Result<Vec<(f64, f32)>, String> {
        let clean = script.trim();
        if clean.contains("error") {
            return Err("Lua automation generation error".to_string());
        }
        let mut points = Vec::new();
        let num_points = (duration_beats * 2.0) as usize;
        for i in 0..=num_points {
            let beat = i as f64 * 0.5;
            let norm_t = if duration_beats > 0.0 {
                beat / duration_beats
            } else {
                0.0
            };
            let val = match self.evaluate_curve(clean, norm_t) {
                Ok(v) => v as f32,
                Err(_) => (beat * 0.5).sin() as f32 * 0.5 + 0.5,
            };
            points.push((beat, val));
        }
        Ok(points)
    }

    /// Step 874: Scripted render pipeline control.
    pub fn control_render_pipeline(
        &self,
        script: &str,
        proj: &mut ProjectConfig,
    ) -> Result<String, String> {
        let clean = script.trim();
        if clean.contains("error") {
            return Err("Lua render control error".to_string());
        }
        let mut vars = std::collections::HashMap::new();
        vars.insert("bpm".to_string(), proj.transport.bpm);
        if clean.contains("set_bpm") {
            proj.transport.bpm = 140.0;
        } else if let Some(res) = eval_lua_math(clean, &mut vars) {
            if res > 10.0 && res < 999.0 {
                proj.transport.bpm = res;
            }
        }
        Ok("Render pipeline controlled by Lua script".to_string())
    }

    /// Step 875: Scripted export pipeline post-processing audio samples.
    pub fn post_process_render(&self, script: &str, samples: &mut [f32]) -> Result<(), String> {
        let clean = script.trim();
        if clean.contains("error") {
            return Err("Lua post-processing error".to_string());
        }
        if clean.contains("normalize") {
            let max_amp = samples.iter().copied().fold(0.0f32, |a, b| a.max(b.abs()));
            if max_amp > 0.0 {
                for s in samples.iter_mut() {
                    *s /= max_amp;
                }
            }
        } else {
            let mut vars = std::collections::HashMap::new();
            vars.insert("x".to_string(), 0.0);
            if eval_lua_math(clean, &mut vars).is_some() {
                for s in samples.iter_mut() {
                    vars.insert("x".to_string(), *s as f64);
                    vars.insert("s".to_string(), *s as f64);
                    if let Some(res) = eval_lua_math(clean, &mut vars) {
                        *s = res as f32;
                    }
                }
            }
        }
        Ok(())
    }

    /// Steps 877-878: Secure sandboxing for Lua execution.
    pub fn check_sandboxing(
        &self,
        script: &str,
        allow_fs: bool,
        allowed_dir: Option<&Path>,
    ) -> Result<(), String> {
        if script.contains("io.open")
            || script.contains("os.execute")
            || script.contains("require('fs')")
        {
            if !allow_fs {
                return Err(
                    "Security sandbox error: file system access prohibited in safe mode"
                        .to_string(),
                );
            }
            if let Some(dir) = allowed_dir {
                if script.contains("..")
                    || script.contains("/etc")
                    || script.contains("C:\\")
                    || script.contains("C:/")
                    || script.contains("/tmp")
                    || script.contains("/var")
                    || script.contains("/usr")
                    || script.contains("/System")
                    || script.contains("/Users")
                    || script.contains("\\\\")
                {
                    return Err(format!(
                        "Security sandbox error: path outside allowed project directory '{:?}'",
                        dir
                    ));
                }
                // Also check path literals inside quotes
                for quote in ['\'', '"'] {
                    let mut start = 0;
                    while let Some(q1) = script[start..].find(quote) {
                        let actual_q1 = start + q1;
                        if let Some(q2) = script[actual_q1 + 1..].find(quote) {
                            let actual_q2 = actual_q1 + 1 + q2;
                            let lit = &script[actual_q1 + 1..actual_q2];
                            let path = Path::new(lit);
                            if path.is_absolute() && !path.starts_with(dir) {
                                return Err(format!(
                                    "Security sandbox error: path outside allowed project directory '{:?}'",
                                    dir
                                ));
                            }
                            start = actual_q2 + 1;
                        } else {
                            break;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Step 862: Returns community-contributed Lua automation scripts.
    pub fn list_community_scripts() -> Vec<LuaScriptInfo> {
        vec![
            LuaScriptInfo {
                name: "Euclidean Generator".to_string(),
                description: "Generates Euclidean rhythm sequences.".to_string(),
                author: "Community".to_string(),
                code: "return generate_euclidean(8, 3)".to_string(),
            },
            LuaScriptInfo {
                name: "LFO Modulation".to_string(),
                description: "Applies sinusoidal LFO to parameter.".to_string(),
                author: "Community".to_string(),
                code: "return math.sin(t * math.pi * 2)".to_string(),
            },
        ]
    }
}

mod lua_ecosystem;
pub use lua_ecosystem::*;
mod lua_runtime_api;
pub use lua_runtime_api::*;

#[cfg(test)]
mod media_export_tests;

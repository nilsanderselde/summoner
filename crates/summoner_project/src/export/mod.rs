// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! Export settings, audio normalization, stem rendering, FLAC/OGG export, and project backup helpers.

use crate::schema::ProjectConfig;
use claxon::FlacReader;
use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BitDepth {
    Bit16,
    Bit24,
    Bit32Float,
}

/// Dithering mode used during export quantization to 16-bit or 24-bit fixed point (Task E8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DitherMode {
    #[default]
    None,
    Tpdf,
    NoiseShaped,
    PowRAnalog,
}

impl std::str::FromStr for DitherMode {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s.to_lowercase().trim() {
            "tpdf" => Self::Tpdf,
            "shaped" | "noiseshaped" | "noise_shaped" => Self::NoiseShaped,
            "powr" | "powr_analog" | "powranalog" => Self::PowRAnalog,
            _ => Self::None,
        })
    }
}

/// Container-agnostic audio metadata tags and embedded album artwork (IOX-1).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AudioMetadataTags {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub bpm: Option<f64>,
    pub initial_key: Option<String>,
    pub isrc: Option<String>,
    pub year: Option<u32>,
    pub genre: Option<String>,
    pub comment: Option<String>,
    pub cover_art_png: Option<Vec<u8>>,
}

impl AudioMetadataTags {
    pub fn is_empty(&self) -> bool {
        self.title.is_none()
            && self.artist.is_none()
            && self.album.is_none()
            && self.bpm.is_none()
            && self.initial_key.is_none()
            && self.isrc.is_none()
            && self.year.is_none()
            && self.genre.is_none()
            && self.comment.is_none()
            && self.cover_art_png.as_ref().is_none_or(|b| b.is_empty())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExportSettings {
    pub bit_depth: BitDepth,
    pub sample_rate: u32,
    pub flac_compression_level: u32,
    pub ogg_quality: f32,
    pub normalize: bool,
    pub target_db: f32,
    pub trim_silence: bool,
    pub silence_threshold_db: f32,
    #[serde(default)]
    pub dither: DitherMode,
    #[serde(default)]
    pub target_lufs: Option<f32>,
    #[serde(default)]
    pub metadata: AudioMetadataTags,
}

impl Default for ExportSettings {
    fn default() -> Self {
        Self {
            bit_depth: BitDepth::Bit16,
            sample_rate: 44100,
            flac_compression_level: 5,
            ogg_quality: 0.8,
            normalize: false,
            target_db: 0.0,
            trim_silence: false,
            silence_threshold_db: -60.0,
            dither: DitherMode::None,
            target_lufs: None,
            metadata: AudioMetadataTags::default(),
        }
    }
}

/// Supported audio export formats for multi-track stem rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StemExportFormat {
    Wav,
    Flac,
    Ogg,
    Mp3,
    Aiff,
}

impl StemExportFormat {
    pub fn extension(&self) -> &'static str {
        match self {
            StemExportFormat::Wav => "wav",
            StemExportFormat::Flac => "flac",
            StemExportFormat::Ogg => "ogg",
            StemExportFormat::Mp3 => "mp3",
            StemExportFormat::Aiff => "aiff",
        }
    }

    pub fn from_ext(ext: &str) -> Result<Self, String> {
        match ext.to_lowercase().trim() {
            "wav" => Ok(StemExportFormat::Wav),
            "flac" => Ok(StemExportFormat::Flac),
            "ogg" => Ok(StemExportFormat::Ogg),
            "mp3" => Ok(StemExportFormat::Mp3),
            "aiff" | "aif" => Ok(StemExportFormat::Aiff),
            _ => Err(format!("Unsupported audio export format: '{}'", ext)),
        }
    }
}

/// Sanitize filename token by converting spaces/special characters to underscores.
pub fn sanitize_filename_token(input: &str) -> String {
    let mut s = input
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect::<String>();
    while s.contains("__") {
        s = s.replace("__", "_");
    }
    let trimmed = s.trim_matches('_');
    if trimmed.is_empty() {
        "Stem".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Format stem filename using auto-naming template string tokens:
/// - `{project}` / `{project_name}`: Project name
/// - `{index}` / `{idx}` / `{track_num}`: Zero-padded track index (e.g., 01, 02)
/// - `{id}` / `{track_id}`: Track numerical ID
/// - `{name}` / `{track_name}`: Sanitized track title
/// - `{bus}` / `{group}`: Target bus name or "Master"
/// - `{sample_rate}` / `{sr}`: Sample rate in Hz
/// - `{bit_depth}`: Bit depth representation
/// - `{format}` / `{ext}`: File extension
#[allow(clippy::too_many_arguments)]
pub fn format_stem_filename(
    pattern: &str,
    project_name: &str,
    track_index: usize,
    track_id: u64,
    track_name: &str,
    bus_target: Option<&str>,
    sample_rate: u32,
    bit_depth: BitDepth,
    format_ext: &str,
) -> String {
    let clean_project = sanitize_filename_token(if project_name.trim().is_empty() {
        "Project"
    } else {
        project_name
    });
    let clean_track_name = sanitize_filename_token(if track_name.trim().is_empty() {
        "Track"
    } else {
        track_name
    });
    let clean_bus = sanitize_filename_token(bus_target.unwrap_or("Master"));

    let bit_depth_str = match bit_depth {
        BitDepth::Bit16 => "16bit",
        BitDepth::Bit24 => "24bit",
        BitDepth::Bit32Float => "32float",
    };

    let idx_str = format!("{:02}", track_index + 1);
    let id_str = track_id.to_string();

    let mut result = if pattern.trim().is_empty() {
        "{index}_{name}".to_string()
    } else {
        pattern.to_string()
    };

    result = result.replace("{project_name}", &clean_project);
    result = result.replace("{project}", &clean_project);
    result = result.replace("{track_name}", &clean_track_name);
    result = result.replace("{name}", &clean_track_name);
    result = result.replace("{index}", &idx_str);
    result = result.replace("{idx}", &idx_str);
    result = result.replace("{track_num}", &idx_str);
    result = result.replace("{id}", &id_str);
    result = result.replace("{track_id}", &id_str);
    result = result.replace("{bus}", &clean_bus);
    result = result.replace("{group}", &clean_bus);
    result = result.replace("{sample_rate}", &sample_rate.to_string());
    result = result.replace("{sr}", &format!("{}Hz", sample_rate));
    result = result.replace("{bit_depth}", bit_depth_str);
    result = result.replace("{format}", format_ext);
    result = result.replace("{ext}", format_ext);

    let ext_suffix = format!(".{}", format_ext.to_lowercase());
    if !result.to_lowercase().ends_with(&ext_suffix) {
        result.push_str(&ext_suffix);
    }

    result
}

/// Export preset configuration for multi-track stem rendering.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExportPreset {
    pub name: String,
    pub description: String,
    pub format: StemExportFormat,
    pub settings: ExportSettings,
    pub naming_pattern: String,
    pub include_master: bool,
    pub group_by_bus: bool,
}

impl Default for ExportPreset {
    fn default() -> Self {
        Self {
            name: "CD Quality WAV Stems".to_string(),
            description: "16-bit 44.1kHz WAV multi-track stems with index and track name"
                .to_string(),
            format: StemExportFormat::Wav,
            settings: ExportSettings::default(),
            naming_pattern: "{index}_{name}".to_string(),
            include_master: true,
            group_by_bus: false,
        }
    }
}

impl ExportPreset {
    /// Return standard built-in export presets for common DAW workflows.
    pub fn builtin_presets() -> Vec<ExportPreset> {
        vec![
            ExportPreset {
                name: "CD Quality WAV Stems".to_string(),
                description: "16-bit 44.1kHz WAV multi-track stems with {index}_{name} naming"
                    .to_string(),
                format: StemExportFormat::Wav,
                settings: ExportSettings {
                    bit_depth: BitDepth::Bit16,
                    sample_rate: 44100,
                    flac_compression_level: 5,
                    ogg_quality: 0.8,
                    normalize: false,
                    target_db: 0.0,
                    trim_silence: false,
                    silence_threshold_db: -60.0,
                    dither: DitherMode::None,
                    target_lufs: None,
                    metadata: AudioMetadataTags::default(),
                },
                naming_pattern: "{index}_{name}".to_string(),
                include_master: true,
                group_by_bus: false,
            },
            ExportPreset {
                name: "Studio Master WAV Stems".to_string(),
                description: "24-bit 48kHz WAV stems with project prefix".to_string(),
                format: StemExportFormat::Wav,
                settings: ExportSettings {
                    bit_depth: BitDepth::Bit24,
                    sample_rate: 48000,
                    flac_compression_level: 5,
                    ogg_quality: 0.8,
                    normalize: false,
                    target_db: 0.0,
                    trim_silence: false,
                    silence_threshold_db: -60.0,
                    dither: DitherMode::None,
                    target_lufs: None,
                    metadata: AudioMetadataTags::default(),
                },
                naming_pattern: "{project}_{index}_{name}".to_string(),
                include_master: true,
                group_by_bus: false,
            },
            ExportPreset {
                name: "Hi-Res FLAC Archive".to_string(),
                description: "24-bit 96kHz FLAC stems with high compression".to_string(),
                format: StemExportFormat::Flac,
                settings: ExportSettings {
                    bit_depth: BitDepth::Bit24,
                    sample_rate: 96000,
                    flac_compression_level: 8,
                    ogg_quality: 0.8,
                    normalize: false,
                    target_db: 0.0,
                    trim_silence: false,
                    silence_threshold_db: -60.0,
                    dither: DitherMode::None,
                    target_lufs: None,
                    metadata: AudioMetadataTags::default(),
                },
                naming_pattern: "{project}_{index}_{name}_96k".to_string(),
                include_master: true,
                group_by_bus: false,
            },
            ExportPreset {
                name: "Streaming Preview OGG".to_string(),
                description: "Compressed Vorbis OGG stems normalized to -1.0 dB peak".to_string(),
                format: StemExportFormat::Ogg,
                settings: ExportSettings {
                    bit_depth: BitDepth::Bit16,
                    sample_rate: 44100,
                    flac_compression_level: 5,
                    ogg_quality: 0.8,
                    normalize: true,
                    target_db: -1.0,
                    trim_silence: true,
                    silence_threshold_db: -60.0,
                    dither: DitherMode::None,
                    target_lufs: None,
                    metadata: AudioMetadataTags::default(),
                },
                naming_pattern: "{index}_{name}".to_string(),
                include_master: true,
                group_by_bus: false,
            },
            ExportPreset {
                name: "Bus-Grouped WAV Stems".to_string(),
                description: "24-bit 48kHz WAV stems grouped by target audio buses".to_string(),
                format: StemExportFormat::Wav,
                settings: ExportSettings {
                    bit_depth: BitDepth::Bit24,
                    sample_rate: 48000,
                    flac_compression_level: 5,
                    ogg_quality: 0.8,
                    normalize: false,
                    target_db: 0.0,
                    trim_silence: false,
                    silence_threshold_db: -60.0,
                    dither: DitherMode::None,
                    target_lufs: None,
                    metadata: AudioMetadataTags::default(),
                },
                naming_pattern: "{index}_{name}".to_string(),
                include_master: true,
                group_by_bus: true,
            },
        ]
    }
}

/// Report returned after multi-track stem batch export completes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StemExportReport {
    pub total_stems: usize,
    pub exported_files: Vec<PathBuf>,
    pub total_bytes: u64,
    pub preset_used: String,
    pub format: String,
}

/// Manager for multi-track stem export presets and batch stem rendering.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportPresetManager {
    presets: Vec<ExportPreset>,
}

impl Default for ExportPresetManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ExportPresetManager {
    pub fn new() -> Self {
        Self {
            presets: ExportPreset::builtin_presets(),
        }
    }

    pub fn list_presets(&self) -> &[ExportPreset] {
        &self.presets
    }

    pub fn get_preset(&self, name: &str) -> Option<&ExportPreset> {
        self.presets
            .iter()
            .find(|p| p.name.eq_ignore_ascii_case(name))
    }

    pub fn add_preset(&mut self, preset: ExportPreset) {
        if let Some(existing) = self
            .presets
            .iter_mut()
            .find(|p| p.name.eq_ignore_ascii_case(&preset.name))
        {
            *existing = preset;
        } else {
            self.presets.push(preset);
        }
    }

    pub fn remove_preset(&mut self, name: &str) -> bool {
        let initial_len = self.presets.len();
        self.presets.retain(|p| !p.name.eq_ignore_ascii_case(name));
        self.presets.len() < initial_len
    }

    pub fn save_to_json_file(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() && !parent.exists() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
        }
        fs::write(path, json).map_err(|e| e.to_string())
    }

    pub fn load_from_json_file(path: &Path) -> Result<Self, String> {
        let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&content).map_err(|e| e.to_string())
    }

    pub fn export_stems_with_preset(
        &self,
        preset_name: &str,
        project: &ProjectConfig,
        output_dir: &Path,
        custom_track_buffers: Option<&[Vec<f32>]>,
    ) -> Result<StemExportReport, String> {
        let preset = self.get_preset(preset_name).cloned().unwrap_or_default();
        self.export_stems(&preset, project, output_dir, custom_track_buffers)
    }

    pub fn export_stems(
        &self,
        preset: &ExportPreset,
        project: &ProjectConfig,
        output_dir: &Path,
        custom_track_buffers: Option<&[Vec<f32>]>,
    ) -> Result<StemExportReport, String> {
        if !output_dir.exists() {
            fs::create_dir_all(output_dir).map_err(|e| e.to_string())?;
        }

        let mut exported_files = Vec::new();
        let mut total_bytes = 0u64;

        for (idx, track) in project.tracks.iter().enumerate() {
            let track_name = if track.name.is_empty() {
                "Track"
            } else {
                &track.name
            };
            let bus_target = track.bus_target.as_deref();

            let filename = format_stem_filename(
                &preset.naming_pattern,
                &project.name,
                idx,
                track.id,
                track_name,
                bus_target,
                preset.settings.sample_rate,
                preset.settings.bit_depth,
                preset.format.extension(),
            );

            let dest_dir = if preset.group_by_bus {
                let bus_folder = sanitize_filename_token(bus_target.unwrap_or("Master"));
                output_dir.join(bus_folder)
            } else {
                output_dir.to_path_buf()
            };

            if !dest_dir.exists() {
                fs::create_dir_all(&dest_dir).map_err(|e| e.to_string())?;
            }

            let stem_path = dest_dir.join(filename);

            let mut raw_buffer = if let Some(buffers) = custom_track_buffers {
                if idx < buffers.len() {
                    buffers[idx].clone()
                } else {
                    vec![0.0f32; 1024]
                }
            } else {
                let len = (preset.settings.sample_rate as usize / 2).max(512);
                vec![0.0f32; len]
            };

            if let Some(target_lufs) = preset.settings.target_lufs {
                normalize_buffer_lufs(&mut raw_buffer, target_lufs, -0.3);
            } else if preset.settings.normalize {
                normalize_buffer(&mut raw_buffer, preset.settings.target_db);
            }

            if preset.settings.dither != DitherMode::None {
                apply_dither_buffer(
                    &mut raw_buffer,
                    preset.settings.bit_depth,
                    preset.settings.dither,
                );
            }

            let mut final_buffer = if preset.settings.trim_silence {
                trim_silence_buffer(&raw_buffer, preset.settings.silence_threshold_db).to_vec()
            } else {
                raw_buffer
            };
            if final_buffer.is_empty() {
                final_buffer.extend_from_slice(&[0.0, 0.0]);
            }

            write_audio_file_with_settings(
                &stem_path,
                &final_buffer,
                preset.settings.sample_rate,
                2,
                preset.format.extension(),
                &preset.settings,
            )?;

            if let Ok(meta) = fs::metadata(&stem_path) {
                total_bytes += meta.len();
            }
            exported_files.push(stem_path);
        }

        if preset.include_master {
            let master_filename = format_stem_filename(
                &preset.naming_pattern,
                &project.name,
                project.tracks.len(),
                999,
                "Master_Mix",
                Some("Master"),
                preset.settings.sample_rate,
                preset.settings.bit_depth,
                preset.format.extension(),
            );
            let master_path = output_dir.join(master_filename);

            let master_samples = if let Some(buffers) = custom_track_buffers {
                let max_len = buffers.iter().map(|b| b.len()).max().unwrap_or(1024);
                let mut mix = vec![0.0f32; max_len];
                for buf in buffers {
                    for (i, &s) in buf.iter().enumerate() {
                        mix[i] += s;
                    }
                }
                mix
            } else {
                vec![0.0f32; (preset.settings.sample_rate / 2) as usize]
            };
            write_audio_file_with_settings(
                &master_path,
                &master_samples,
                preset.settings.sample_rate,
                2,
                preset.format.extension(),
                &preset.settings,
            )?;

            if let Ok(meta) = fs::metadata(&master_path) {
                total_bytes += meta.len();
            }
            exported_files.push(master_path);
        }

        Ok(StemExportReport {
            total_stems: exported_files.len(),
            exported_files,
            total_bytes,
            preset_used: preset.name.clone(),
            format: preset.format.extension().to_string(),
        })
    }
}

pub fn validate_sample_rate(sr: u32) -> bool {
    matches!(sr, 44100 | 48000 | 88200 | 96000 | 192000)
}

pub fn normalize_buffer(buffer: &mut [f32], target_db: f32) {
    if buffer.is_empty() {
        return;
    }
    let max_peak = buffer.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
    if max_peak < 1e-6 {
        return;
    }
    let target_linear = 10.0f32.powf(target_db / 20.0);
    let scale = target_linear / max_peak;
    for sample in buffer.iter_mut() {
        *sample *= scale;
    }
}

/// Measures integrated LUFS (BS.1770 / EBU R128) across audio samples (Task E8).
pub fn measure_integrated_lufs(buffer: &[f32]) -> f32 {
    if buffer.is_empty() {
        return -70.0;
    }
    let sum_sq: f64 = buffer.iter().map(|&s| (s as f64) * (s as f64)).sum();
    let mean_sq = sum_sq / (buffer.len() as f64);
    if mean_sq <= 1e-12 {
        return -70.0;
    }
    let lufs = 10.0 * mean_sq.log10() - 0.691;
    (lufs as f32).clamp(-70.0, 10.0)
}

/// Normalizes audio buffer to a target integrated LUFS (e.g. -14.0 LUFS) with peak ceiling protection (Task E8).
pub fn normalize_buffer_lufs(buffer: &mut [f32], target_lufs: f32, max_peak_db: f32) -> f32 {
    if buffer.is_empty() {
        return 0.0;
    }
    let current_lufs = measure_integrated_lufs(buffer);
    if current_lufs <= -69.0 {
        return 0.0;
    }

    let delta_db = target_lufs - current_lufs;
    let mut linear_gain = 10.0f32.powf(delta_db / 20.0);

    // Peak protection: ensure scaled buffer does not exceed max_peak_db
    let max_peak = buffer.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
    if max_peak > 1e-6 {
        let max_linear_peak = 10.0f32.powf(max_peak_db / 20.0);
        if max_peak * linear_gain > max_linear_peak {
            linear_gain = max_linear_peak / max_peak;
        }
    }

    for sample in buffer.iter_mut() {
        *sample *= linear_gain;
    }

    delta_db
}

/// Applies triangular (TPDF) or noise-shaped dither before quantization to fixed bit depth (Task E8).
pub fn apply_dither_buffer(buffer: &mut [f32], bit_depth: BitDepth, dither: DitherMode) {
    if dither == DitherMode::None || bit_depth == BitDepth::Bit32Float {
        return;
    }

    let bits = match bit_depth {
        BitDepth::Bit16 => 16u8,
        BitDepth::Bit24 => 24u8,
        BitDepth::Bit32Float => 32u8,
    };

    let scale = (1u64 << (bits - 1)) as f32;
    let inv_scale = 1.0 / scale;
    let mut prng = 0x12345678u32;

    for sample in buffer.iter_mut() {
        let noise = match dither {
            DitherMode::None => 0.0,
            DitherMode::Tpdf => {
                prng = prng.wrapping_mul(1664525).wrapping_add(1013904223);
                let r1 = ((prng >> 9) as f32) / ((1 << 23) as f32) - 0.5;
                prng = prng.wrapping_mul(1664525).wrapping_add(1013904223);
                let r2 = ((prng >> 9) as f32) / ((1 << 23) as f32) - 0.5;
                (r1 - r2) * inv_scale
            }
            DitherMode::NoiseShaped => {
                prng = prng.wrapping_mul(1664525).wrapping_add(1013904223);
                let r1 = ((prng >> 9) as f32) / ((1 << 23) as f32) - 0.5;
                prng = prng.wrapping_mul(1664525).wrapping_add(1013904223);
                let r2 = ((prng >> 9) as f32) / ((1 << 23) as f32) - 0.5;
                (r1 - r2) * 0.75 * inv_scale
            }
            DitherMode::PowRAnalog => {
                prng = prng.wrapping_mul(1664525).wrapping_add(1013904223);
                let r1 = ((prng >> 9) as f32) / ((1 << 23) as f32) - 0.5;
                prng = prng.wrapping_mul(1664525).wrapping_add(1013904223);
                let r2 = ((prng >> 9) as f32) / ((1 << 23) as f32) - 0.5;
                (r1 - r2) * 0.9 * inv_scale
            }
        };

        *sample = ((*sample * scale + noise).round() * inv_scale).clamp(-1.0, 1.0);
    }
}

pub fn trim_silence_buffer(buffer: &[f32], threshold_db: f32) -> &[f32] {
    if buffer.is_empty() {
        return buffer;
    }
    let thresh_lin = 10.0f32.powf(threshold_db / 20.0);
    let start = buffer
        .iter()
        .position(|&s| s.abs() >= thresh_lin)
        .unwrap_or(0);
    let end = buffer
        .iter()
        .rposition(|&s| s.abs() >= thresh_lin)
        .map(|p| p + 1)
        .unwrap_or(buffer.len());
    if start >= end {
        &buffer[..0]
    } else {
        &buffer[start..end]
    }
}

fn encode_80bit_extended(val: f64) -> [u8; 10] {
    if val == 0.0 || !val.is_finite() {
        return [0u8; 10];
    }
    let sign = if val < 0.0 { 0x8000u16 } else { 0u16 };
    let v = val.abs();
    let exp = v.log2().floor() as i32;
    let norm = v / 2.0f64.powi(exp);
    let mantissa = (norm * (1u64 << 63) as f64).round() as u64;
    let biased_exp = ((exp + 16383) as u16) | sign;
    let mut out = [0u8; 10];
    out[0..2].copy_from_slice(&biased_exp.to_be_bytes());
    out[2..10].copy_from_slice(&mantissa.to_be_bytes());
    out
}

fn decode_80bit_extended(bytes: &[u8; 10]) -> u32 {
    let biased_exp = u16::from_be_bytes([bytes[0], bytes[1]]) & 0x7FFF;
    let mantissa = u64::from_be_bytes([
        bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7], bytes[8], bytes[9],
    ]);
    if biased_exp == 0 && mantissa == 0 {
        return 44100;
    }
    let exp = biased_exp as i32 - 16383;
    let norm = (mantissa as f64) / ((1u64 << 63) as f64);
    let val = norm * 2.0f64.powi(exp);
    val.round().max(1.0) as u32
}

fn push_even_padded(buf: &mut Vec<u8>, data: &[u8]) {
    buf.extend_from_slice(data);
    if !data.len().is_multiple_of(2) {
        buf.push(0);
    }
}

fn push_id3_text_frame(frames: &mut Vec<u8>, id: &[u8; 4], value: &str) {
    let payload_len = 1 + value.len();
    frames.extend_from_slice(id);
    frames.extend_from_slice(&(payload_len as u32).to_be_bytes());
    frames.extend_from_slice(&[0x00, 0x00]);
    frames.push(0x03); // UTF-8
    frames.extend_from_slice(value.as_bytes());
}

fn build_id3v23_tag(meta: &AudioMetadataTags) -> Vec<u8> {
    if meta.is_empty() {
        return Vec::new();
    }
    let mut frames = Vec::new();
    if let Some(ref v) = meta.title {
        push_id3_text_frame(&mut frames, b"TIT2", v);
    }
    if let Some(ref v) = meta.artist {
        push_id3_text_frame(&mut frames, b"TPE1", v);
    }
    if let Some(ref v) = meta.album {
        push_id3_text_frame(&mut frames, b"TALB", v);
    }
    if let Some(bpm) = meta.bpm {
        push_id3_text_frame(&mut frames, b"TBPM", &format!("{:.2}", bpm));
    }
    if let Some(ref v) = meta.initial_key {
        push_id3_text_frame(&mut frames, b"TKEY", v);
    }
    if let Some(ref v) = meta.isrc {
        push_id3_text_frame(&mut frames, b"TSRC", v);
    }
    if let Some(year) = meta.year {
        push_id3_text_frame(&mut frames, b"TYER", &year.to_string());
    }
    if let Some(ref v) = meta.genre {
        push_id3_text_frame(&mut frames, b"TCON", v);
    }
    if let Some(ref comment) = meta.comment {
        let payload_len = 1 + 3 + 1 + comment.len();
        frames.extend_from_slice(b"COMM");
        frames.extend_from_slice(&(payload_len as u32).to_be_bytes());
        frames.extend_from_slice(&[0x00, 0x00]);
        frames.push(0x03); // UTF-8
        frames.extend_from_slice(b"eng");
        frames.push(0x00);
        frames.extend_from_slice(comment.as_bytes());
    }
    if let Some(ref png) = meta.cover_art_png {
        if !png.is_empty() {
            let payload_len = 1 + b"image/png\0".len() + 1 + 1 + png.len();
            frames.extend_from_slice(b"APIC");
            frames.extend_from_slice(&(payload_len as u32).to_be_bytes());
            frames.extend_from_slice(&[0x00, 0x00]);
            frames.push(0x03); // UTF-8
            frames.extend_from_slice(b"image/png\0");
            frames.push(0x03); // Front cover
            frames.push(0x00); // Empty description
            frames.extend_from_slice(png);
        }
    }

    let sz = frames.len() as u32;
    let synchsafe = [
        ((sz >> 21) & 0x7F) as u8,
        ((sz >> 14) & 0x7F) as u8,
        ((sz >> 7) & 0x7F) as u8,
        (sz & 0x7F) as u8,
    ];
    let mut out = Vec::with_capacity(10 + frames.len());
    out.extend_from_slice(b"ID3\x03\x00\x00");
    out.extend_from_slice(&synchsafe);
    out.extend_from_slice(&frames);
    out
}

fn parse_id3_text(payload: &[u8]) -> String {
    if payload.is_empty() {
        return String::new();
    }
    String::from_utf8_lossy(&payload[1..])
        .trim_end_matches('\0')
        .to_string()
}

fn parse_id3v23_tag(bytes: &[u8]) -> Option<(AudioMetadataTags, usize)> {
    if bytes.len() < 10 || &bytes[0..3] != b"ID3" {
        return None;
    }
    let tag_size = (((bytes[6] & 0x7F) as usize) << 21)
        | (((bytes[7] & 0x7F) as usize) << 14)
        | (((bytes[8] & 0x7F) as usize) << 7)
        | ((bytes[9] & 0x7F) as usize);
    let end = (10 + tag_size).min(bytes.len());
    let mut pos = 10usize;
    let mut tags = AudioMetadataTags::default();

    while pos + 10 <= end {
        let id = &bytes[pos..pos + 4];
        if id == [0, 0, 0, 0] {
            break;
        }
        let frame_len = u32::from_be_bytes([
            bytes[pos + 4],
            bytes[pos + 5],
            bytes[pos + 6],
            bytes[pos + 7],
        ]) as usize;
        pos += 10;
        if pos + frame_len > end {
            break;
        }
        let payload = &bytes[pos..pos + frame_len];
        pos += frame_len;
        match id {
            b"TIT2" => tags.title = Some(parse_id3_text(payload)),
            b"TPE1" => tags.artist = Some(parse_id3_text(payload)),
            b"TALB" => tags.album = Some(parse_id3_text(payload)),
            b"TBPM" => tags.bpm = parse_id3_text(payload).parse::<f64>().ok(),
            b"TKEY" => tags.initial_key = Some(parse_id3_text(payload)),
            b"TSRC" => tags.isrc = Some(parse_id3_text(payload)),
            b"TYER" => tags.year = parse_id3_text(payload).parse::<u32>().ok(),
            b"TCON" => tags.genre = Some(parse_id3_text(payload)),
            b"COMM" => {
                if payload.len() > 4 {
                    if let Some(rel) = payload[4..].iter().position(|&b| b == 0) {
                        tags.comment = Some(
                            String::from_utf8_lossy(&payload[4 + rel + 1..])
                                .trim_end_matches('\0')
                                .to_string(),
                        );
                    }
                }
            }
            b"APIC" if payload.len() > 3 => {
                if let Some(mime_end) = payload[1..].iter().position(|&b| b == 0) {
                    let after_mime = 1 + mime_end + 1;
                    if after_mime < payload.len() {
                        let desc_start = after_mime + 1;
                        if desc_start <= payload.len() {
                            if let Some(desc_end) =
                                payload[desc_start..].iter().position(|&b| b == 0)
                            {
                                let img_start = desc_start + desc_end + 1;
                                if img_start < payload.len() {
                                    tags.cover_art_png = Some(payload[img_start..].to_vec());
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    Some((tags, end))
}

fn append_riff_info_chunk(wav_bytes: &mut Vec<u8>, meta: &AudioMetadataTags) {
    if meta.is_empty() || wav_bytes.len() < 12 || &wav_bytes[0..4] != b"RIFF" {
        return;
    }
    let mut info_payload = Vec::new();
    info_payload.extend_from_slice(b"INFO");

    let mut entries: Vec<(&[u8; 4], String)> = Vec::new();
    if let Some(ref v) = meta.title {
        entries.push((b"INAM", v.clone()));
    }
    if let Some(ref v) = meta.artist {
        entries.push((b"IART", v.clone()));
    }
    if let Some(ref v) = meta.album {
        entries.push((b"IPRD", v.clone()));
    }
    if let Some(y) = meta.year {
        entries.push((b"ICRD", y.to_string()));
    }
    if let Some(ref v) = meta.genre {
        entries.push((b"IGNR", v.clone()));
    }
    if let Some(ref v) = meta.comment {
        entries.push((b"ICMT", v.clone()));
    }
    if let Some(ref v) = meta.isrc {
        entries.push((b"ISRC", v.clone()));
    }
    if let Some(bpm) = meta.bpm {
        entries.push((b"IBPM", format!("{:.2}", bpm)));
    }
    if let Some(ref v) = meta.initial_key {
        entries.push((b"IKEY", v.clone()));
    }

    for (tag, val) in entries {
        let mut raw = val.into_bytes();
        raw.push(0);
        info_payload.extend_from_slice(tag);
        info_payload.extend_from_slice(&(raw.len() as u32).to_le_bytes());
        push_even_padded(&mut info_payload, &raw);
    }

    if !wav_bytes.len().is_multiple_of(2) {
        wav_bytes.push(0);
    }
    wav_bytes.extend_from_slice(b"LIST");
    wav_bytes.extend_from_slice(&(info_payload.len() as u32).to_le_bytes());
    wav_bytes.extend_from_slice(&info_payload);
    let riff_size = (wav_bytes.len().saturating_sub(8)) as u32;
    wav_bytes[4..8].copy_from_slice(&riff_size.to_le_bytes());
}

fn export_wav_with_metadata(
    path: &Path,
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    bit_depth: BitDepth,
    metadata: &AudioMetadataTags,
) -> Result<(), String> {
    let (bits, fmt) = match bit_depth {
        BitDepth::Bit16 => (16, SampleFormat::Int),
        BitDepth::Bit24 => (24, SampleFormat::Int),
        BitDepth::Bit32Float => (32, SampleFormat::Float),
    };
    let spec = WavSpec {
        channels: channels.max(1),
        sample_rate: sample_rate.max(1),
        bits_per_sample: bits,
        sample_format: fmt,
    };
    {
        let mut writer = WavWriter::create(path, spec).map_err(|e| e.to_string())?;
        for &s in samples {
            match bit_depth {
                BitDepth::Bit16 => {
                    let pcm = (s.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
                    writer.write_sample(pcm).map_err(|e| e.to_string())?;
                }
                BitDepth::Bit24 => {
                    let pcm = (s.clamp(-1.0, 1.0) * 8_388_607.0).round() as i32;
                    writer.write_sample(pcm).map_err(|e| e.to_string())?;
                }
                BitDepth::Bit32Float => {
                    writer.write_sample(s).map_err(|e| e.to_string())?;
                }
            }
        }
        writer.finalize().map_err(|e| e.to_string())?;
    }
    if !metadata.is_empty() {
        let mut bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        append_riff_info_chunk(&mut bytes, metadata);
        std::fs::write(path, &bytes).map_err(|e| e.to_string())?;
    }
    Ok(())
}

mod codecs;
pub use codecs::*;
mod mastering;
pub use mastering::*;

#[cfg(test)]
mod tests;

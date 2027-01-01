// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Native file picker dialogs via `rfd`.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// Prompt the user to choose an existing Summoner `.toml` project file.
pub fn open_toml() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Open Summoner Project")
        .add_filter("Summoner Project", &["toml"])
        .pick_file()
}

/// Prompt the user for a destination `.toml` path to save the project.
pub fn save_toml(default_name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Save Summoner Project")
        .set_file_name(default_name)
        .add_filter("Summoner Project", &["toml"])
        .save_file()
}

/// Prompt the user for a destination audio file path in the selected export format.
pub fn export_audio(
    default_name: &str,
    format: summoner_project::export::StemExportFormat,
) -> Option<PathBuf> {
    let ext = format.extension();
    let label = format!("{} Audio", ext.to_ascii_uppercase());
    rfd::FileDialog::new()
        .set_title(format!("Export Audio ({})", ext.to_ascii_uppercase()))
        .set_file_name(default_name)
        .add_filter(&label, &[ext])
        .save_file()
}

/// Prompt the user for a destination `.wav` path for offline audio export.
#[allow(dead_code)]
pub fn export_wav(default_name: &str) -> Option<PathBuf> {
    export_audio(
        default_name,
        summoner_project::export::StemExportFormat::Wav,
    )
}

/// Prompt the user for a folder to export a generated Rust CLAP plugin crate into.
pub fn export_clap_dir() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Export CLAP Plugin Folder")
        .pick_folder()
}

/// Prompt the user to choose a third-party plugin binary or bundle (CLAP / VST3 / LV2 / AU).
pub fn open_plugin_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Load Audio Plugin (CLAP / VST3 / LV2 / AU)")
        .add_filter("Audio Plugins", &["clap", "vst3", "dll", "so", "dylib"])
        .pick_file()
}

/// Prompt the user for a directory to scan for VST3 / CLAP / LV2 / AU plugins.
pub fn pick_plugin_scan_dir() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Scan Plugin Directory (VST3 / CLAP / LV2 / AU)")
        .pick_folder()
}

/// Prompt the user to choose a `.summondevice` package to import.
pub fn open_summondevice() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Import Summoner Device Package (.summondevice)")
        .add_filter("Summoner Device Package", &["summondevice"])
        .pick_file()
}

/// Prompt the user for a destination `.summondevice` package path.
pub fn save_summondevice(default_name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Export Summoner Device Package (.summondevice)")
        .set_file_name(default_name)
        .add_filter("Summoner Device Package", &["summondevice"])
        .save_file()
}

/// Prompt the user to choose a `.spack` sample pack archive to mount.
pub fn open_spack_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Mount Sample Pack (.spack)")
        .add_filter("Summoner Sample Pack", &["spack"])
        .pick_file()
}

/// Prompt the user to choose an external sample library folder to mount.
pub fn pick_library_mount_dir() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Mount Sample Library Folder")
        .pick_folder()
}

/// Prompt the user to choose a track instrument preset (`.preset.toml` or `.sfz`).
pub fn open_instrument_preset_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Load Track Instrument Preset (.preset.toml / .sfz)")
        .add_filter("Instrument Preset", &["toml", "sfz"])
        .pick_file()
}

pub fn save_musicxml(default_name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Export MusicXML Score")
        .set_file_name(default_name)
        .add_filter("MusicXML", &["musicxml", "xml"])
        .save_file()
}

pub fn open_musicxml() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Import MusicXML Score")
        .add_filter("MusicXML", &["musicxml", "xml"])
        .pick_file()
}

pub fn save_aaf_xml(default_name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Export AAF / OMF Session XML")
        .set_file_name(default_name)
        .add_filter("AAF XML", &["xml", "aaf"])
        .save_file()
}

pub fn open_aaf_xml() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Import AAF / OMF Session XML")
        .add_filter("AAF XML", &["xml", "aaf"])
        .pick_file()
}

pub fn save_adm_bwf(default_name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Export Dolby Atmos ADM-BWF (.adm.wav)")
        .set_file_name(default_name)
        .add_filter("ADM-BWF WAV", &["wav"])
        .save_file()
}

pub fn save_png(title: &str, default_name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title(title)
        .set_file_name(default_name)
        .add_filter("PNG Image", &["png"])
        .save_file()
}

pub fn save_pdf(default_name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Export Project Layout PDF")
        .set_file_name(default_name)
        .add_filter("PDF Document", &["pdf"])
        .save_file()
}

/// Prompt the user for a folder to export per-track WAV stems into.
pub fn export_stems_dir() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Export Stems Folder")
        .pick_folder()
}

/// Prompt the user to choose an audio file (WAV/FLAC/MP3/OGG) to import onto a track.
pub fn open_audio_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Import Audio Clip")
        .add_filter("Audio Files", &["wav", "flac", "mp3", "ogg"])
        .pick_file()
}

/// Prompt the user to choose a sample bank or audio file (SFZ/SF2/WAV/FLAC/OGG/MP3) for a sampler device.
pub fn open_sampler_bank_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Load Sample Bank / Audio")
        .add_filter(
            "Sample Bank / Audio",
            &["sfz", "sf2", "wav", "flac", "ogg", "mp3"],
        )
        .pick_file()
}

/// Prompt the user to choose a Scala tuning file (`.scl`).
pub fn open_scl_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Load Scala Tuning (.scl)")
        .add_filter("Scala Tuning", &["scl"])
        .pick_file()
}

/// Prompt the user to choose a Standard MIDI File (`.mid`/`.midi`).
pub fn open_midi_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Import MIDI File")
        .add_filter("MIDI Files", &["mid", "midi"])
        .pick_file()
}

/// Prompt the user for a destination `.mid` path to export MIDI.
pub fn save_midi_file(default_name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Export MIDI File")
        .set_file_name(default_name)
        .add_filter("MIDI Files", &["mid"])
        .save_file()
}

/// Prompt the user to choose a Summoner device preset `.toml` file.
pub fn open_preset_toml() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Load Device Preset")
        .add_filter("Device Preset", &["toml"])
        .pick_file()
}

/// Prompt the user for a destination `.toml` path to save a device preset.
pub fn save_preset_toml(default_name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Save Device Preset")
        .set_file_name(default_name)
        .add_filter("Device Preset", &["toml"])
        .save_file()
}

/// Estimate an audio file's duration in beats (reads WAV RIFF headers; falls back to 4.0 beats).
pub fn estimate_audio_duration_beats(path: &Path, bpm: f64) -> f64 {
    let safe_bpm = bpm.clamp(20.0, 300.0);
    if let Some(secs) = read_wav_duration_secs(path) {
        return (secs * (safe_bpm / 60.0)).clamp(0.25, 256.0);
    }
    4.0
}

fn read_wav_duration_secs(path: &Path) -> Option<f64> {
    let mut f = std::fs::File::open(path).ok()?;
    let mut hdr = [0u8; 12];
    f.read_exact(&mut hdr).ok()?;
    if &hdr[0..4] != b"RIFF" || &hdr[8..12] != b"WAVE" {
        return None;
    }
    let mut byte_rate: Option<u32> = None;
    let mut data_size: Option<u32> = None;
    let mut chunk_hdr = [0u8; 8];
    while f.read_exact(&mut chunk_hdr).is_ok() {
        let id = &chunk_hdr[0..4];
        let size = u32::from_le_bytes([chunk_hdr[4], chunk_hdr[5], chunk_hdr[6], chunk_hdr[7]]);
        if id == b"fmt " && size >= 16 {
            let mut fmt = [0u8; 16];
            f.read_exact(&mut fmt).ok()?;
            byte_rate = Some(u32::from_le_bytes([fmt[8], fmt[9], fmt[10], fmt[11]]));
            let skip = (size - 16) as i64 + (size & 1) as i64;
            if skip > 0 {
                f.seek(SeekFrom::Current(skip)).ok()?;
            }
        } else if id == b"data" {
            data_size = Some(size);
            break;
        } else {
            let skip = size as i64 + (size & 1) as i64;
            f.seek(SeekFrom::Current(skip)).ok()?;
        }
    }
    let br = byte_rate?;
    let ds = data_size?;
    if br == 0 || ds == 0 {
        return None;
    }
    Some(ds as f64 / br as f64)
}

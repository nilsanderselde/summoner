// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Notation (`MusicXML`), post-production (`AAF`/`OMF`, `ADM-BWF`), and visual (`PNG`/`PDF`)
//! export/import helpers shared between the `File` menu, `Export Options`, and tests.

use std::fs;
use std::path::Path;
use summoner_engine::{render_project_to_audio_buffer, WavRenderOptions};
use summoner_project::aaf_omf::{export_aaf_xml, import_aaf_xml, AafSession};
use summoner_project::media_export::{
    export_piano_roll_png, export_project_layout_pdf, export_spectrogram_png, export_waveform_png,
};
use summoner_project::musicxml::{export_musicxml, import_musicxml, MusicXmlScore};
use summoner_project::schema::ProjectConfig;

pub fn export_project_musicxml_file(project: &ProjectConfig, path: &Path) -> Result<(), String> {
    let score = MusicXmlScore::from_project(project);
    let xml = export_musicxml(&score);
    fs::write(path, xml).map_err(|e| format!("Failed to write MusicXML: {e}"))
}

pub fn import_project_musicxml_file(path: &Path) -> Result<ProjectConfig, String> {
    let xml = fs::read_to_string(path).map_err(|e| format!("Failed to read MusicXML: {e}"))?;
    let score = import_musicxml(&xml).map_err(|e| format!("Invalid MusicXML: {e}"))?;
    Ok(score.to_project())
}

pub fn export_project_aaf_file(project: &ProjectConfig, path: &Path) -> Result<(), String> {
    let aaf = AafSession::from_project(project, project.transport.sample_rate.max(1));
    let xml = export_aaf_xml(&aaf);
    fs::write(path, xml).map_err(|e| format!("Failed to write AAF XML: {e}"))
}

pub fn import_project_aaf_file(path: &Path) -> Result<ProjectConfig, String> {
    let xml = fs::read_to_string(path).map_err(|e| format!("Failed to read AAF XML: {e}"))?;
    let aaf = import_aaf_xml(&xml).map_err(|e| format!("Invalid AAF XML: {e}"))?;
    Ok(aaf.to_project())
}

pub fn export_project_adm_bwf_file(project: &ProjectConfig, path: &Path) -> Result<(), String> {
    let bytes = summoner_project::export_adm_bwf(project)
        .map_err(|e| format!("Failed to export ADM-BWF: {e}"))?;
    fs::write(path, bytes).map_err(|e| format!("Failed to write ADM-BWF: {e}"))
}

fn render_mono_mix(
    project: &ProjectConfig,
    explicit_frames: Option<usize>,
) -> Result<(Vec<f32>, u32), String> {
    let opts = WavRenderOptions {
        explicit_frames,
        ..Default::default()
    };
    let (stereo, sr) = render_project_to_audio_buffer(project, &opts)?;
    let mut mono = Vec::with_capacity(stereo.len() / 2);
    for ch in stereo.as_chunks::<2>().0 {
        mono.push(0.5 * (ch[0] + ch[1]));
    }
    Ok((mono, sr))
}

pub fn export_project_waveform_png_file(
    project: &ProjectConfig,
    path: &Path,
    explicit_frames: Option<usize>,
) -> Result<(), String> {
    let (mono, _) = render_mono_mix(project, explicit_frames)?;
    let png = export_waveform_png(&mono, 1200, 320);
    fs::write(path, png).map_err(|e| format!("Failed to write waveform PNG: {e}"))
}

pub fn export_project_spectrogram_png_file(
    project: &ProjectConfig,
    path: &Path,
    explicit_frames: Option<usize>,
) -> Result<(), String> {
    let (mono, sr) = render_mono_mix(project, explicit_frames)?;
    let png = export_spectrogram_png(&mono, 1200, 400, sr);
    fs::write(path, png).map_err(|e| format!("Failed to write spectrogram PNG: {e}"))
}

pub fn export_project_piano_roll_png_file(
    project: &ProjectConfig,
    path: &Path,
) -> Result<(), String> {
    let png = export_piano_roll_png(&project.tracks, 1200, 400);
    fs::write(path, png).map_err(|e| format!("Failed to write piano roll PNG: {e}"))
}

pub fn export_project_layout_pdf_file(project: &ProjectConfig, path: &Path) -> Result<(), String> {
    let pdf = export_project_layout_pdf(project);
    fs::write(path, pdf).map_err(|e| format!("Failed to write layout PDF: {e}"))
}

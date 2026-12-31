// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Compact Export Options modal matching `summon render-wav` / `export-stems` CLI flags.

use egui::{Context, RichText};
use summoner_engine::StemBounceOptions;
use summoner_project::export::{DitherMode, StemExportFormat};

/// Persistent UI options passed to audio and stem export.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExportOptions {
    pub format: StemExportFormat,
    pub bit_depth: u16,
    pub sample_rate_override: Option<u32>,
    pub normalize_lufs: Option<f32>,
    pub dither: DitherMode,
    pub include_master_stem: bool,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            format: StemExportFormat::Wav,
            bit_depth: 16,
            sample_rate_override: None,
            normalize_lufs: None,
            dither: DitherMode::None,
            include_master_stem: true,
        }
    }
}

impl ExportOptions {
    pub fn to_stem_options(
        self,
        project_sample_rate: u32,
        prefix: Option<String>,
    ) -> StemBounceOptions {
        StemBounceOptions {
            sample_rate: self.sample_rate_override.unwrap_or(project_sample_rate),
            bit_depth: self.bit_depth,
            target_lufs: self.normalize_lufs,
            dither_mode: self.dither,
            include_master: self.include_master_stem,
            filename_prefix: prefix,
            ..StemBounceOptions::default()
        }
    }
}

/// Action emitted by the Export Options modal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportModalAction {
    Wav,
    Stems,
    MusicXml,
    Aaf,
    AdmBwf,
    WaveformPng,
    SpectrogramPng,
    PianoRollPng,
    LayoutPdf,
}

/// Render the Export Options modal window. Returns any triggered action.
pub fn show(ctx: &Context, open: &mut bool, opts: &mut ExportOptions) -> Option<ExportModalAction> {
    if !*open {
        return None;
    }
    let mut action = None;
    egui::Window::new("Export Options")
        .open(open)
        .collapsible(false)
        .resizable(false)
        .default_width(300.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Format:");
                for (fmt, label) in [
                    (StemExportFormat::Wav, "WAV"),
                    (StemExportFormat::Flac, "FLAC"),
                    (StemExportFormat::Mp3, "MP3"),
                    (StemExportFormat::Ogg, "OGG"),
                    (StemExportFormat::Aiff, "AIFF"),
                ] {
                    ui.selectable_value(&mut opts.format, fmt, label);
                }
            });
            ui.horizontal(|ui| {
                ui.label("Bit Depth:");
                for bits in [16u16, 24u16] {
                    ui.selectable_value(&mut opts.bit_depth, bits, format!("{bits}-bit PCM"));
                }
            });
            ui.horizontal(|ui| {
                ui.label("Sample Rate:");
                ui.selectable_value(&mut opts.sample_rate_override, None, "Project");
                ui.selectable_value(&mut opts.sample_rate_override, Some(44_100), "44.1k");
                ui.selectable_value(&mut opts.sample_rate_override, Some(48_000), "48k");
                ui.selectable_value(&mut opts.sample_rate_override, Some(96_000), "96k");
            });
            ui.horizontal(|ui| {
                ui.label("Normalize:");
                ui.selectable_value(&mut opts.normalize_lufs, None, "Off");
                ui.selectable_value(&mut opts.normalize_lufs, Some(-14.0), "-14 LUFS");
                ui.selectable_value(&mut opts.normalize_lufs, Some(-9.0), "-9 LUFS");
            });
            ui.horizontal(|ui| {
                ui.label("Dither:");
                ui.selectable_value(&mut opts.dither, DitherMode::None, "None");
                ui.selectable_value(&mut opts.dither, DitherMode::Tpdf, "TPDF");
                ui.selectable_value(&mut opts.dither, DitherMode::NoiseShaped, "Shaped");
            });
            ui.checkbox(
                &mut opts.include_master_stem,
                "Include Master stem in stem bounce",
            );
            ui.separator();
            ui.horizontal(|ui| {
                let fmt_label = opts.format.extension().to_ascii_uppercase();
                if ui
                    .button(RichText::new(format!("Export {fmt_label}...")).strong())
                    .clicked()
                {
                    action = Some(ExportModalAction::Wav);
                }
                if ui.button("Export Stems...").clicked() {
                    action = Some(ExportModalAction::Stems);
                }
            });
            ui.separator();
            ui.label(RichText::new("Score, Post-Production & Visual Export:").small());
            ui.horizontal_wrapped(|ui| {
                for (lbl, act) in [
                    ("MusicXML", ExportModalAction::MusicXml),
                    ("AAF", ExportModalAction::Aaf),
                    ("ADM-BWF", ExportModalAction::AdmBwf),
                    ("Wave PNG", ExportModalAction::WaveformPng),
                    ("Spec PNG", ExportModalAction::SpectrogramPng),
                    ("Roll PNG", ExportModalAction::PianoRollPng),
                    ("Layout PDF", ExportModalAction::LayoutPdf),
                ] {
                    if ui.small_button(lbl).clicked() {
                        action = Some(act);
                    }
                }
            });
        });
    action
}

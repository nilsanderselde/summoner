// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Transport, File, Export, Import, and Edit action dispatch for `App`.

use crate::app::App;
use crate::command::Command;
use crate::file_dialog;
use crate::session;
use crate::transport::TransportAction;
use std::time::{Duration, Instant};
use summoner_engine::{
    bounce_project_stems_with_format, render_project_to_file_with_format, WavRenderOptions,
};

impl App {
    pub(super) fn handle_action(&mut self, action: TransportAction) {
        match action {
            TransportAction::PlayToggle => {
                let next = !self.engine.is_playing();
                if next && self.count_in_bars > 0 {
                    self.engine.start_count_in(self.count_in_bars);
                }
                self.engine.set_playing(next);
            }
            TransportAction::StopAndRewind => {
                self.engine.set_playing(false);
                self.engine.seek_frame(0);
            }
            TransportAction::SeekToBeat(beat) => {
                self.seek_to_beat(beat);
            }
            TransportAction::MetronomeToggle => {
                self.metronome_enabled = !self.metronome_enabled;
                self.engine.set_metronome_enabled(self.metronome_enabled);
            }
            TransportAction::SetMetronomeGain(g) => {
                self.metronome_gain = g.clamp(0.0, 1.5);
                self.engine.set_metronome_gain(self.metronome_gain);
            }
            TransportAction::SetCountInBars(bars) => {
                self.count_in_bars = bars.min(2);
            }
            TransportAction::ToggleTheme => {
                self.theme_mode = self.theme_mode.toggle();
            }
            TransportAction::TapTempo => {
                let now = Instant::now();
                if let Some(&last) = self.tap_times.last() {
                    if now.duration_since(last) > Duration::from_secs(2) {
                        self.tap_times.clear();
                    }
                }
                self.tap_times.push(now);
                if self.tap_times.len() > 5 {
                    self.tap_times.remove(0);
                }
                if self.tap_times.len() >= 2 {
                    let span = self
                        .tap_times
                        .last()
                        .unwrap()
                        .duration_since(self.tap_times[0])
                        .as_secs_f64();
                    let intervals = (self.tap_times.len() - 1) as f64;
                    if span > 0.05 {
                        let bpm = (60.0 * intervals / span).clamp(20.0, 300.0);
                        self.session
                            .apply(Command::SetBpm((bpm * 10.0).round() / 10.0));
                    }
                }
            }
            TransportAction::ToggleKeys => {
                self.keys_mode = !self.keys_mode;
                self.release_held_keys();
                if self.keys_mode {
                    self.set_status(format!(
                        "Keys mode ON (C{}–C{}) — play A–K, Z/X octave",
                        self.keys_octave,
                        self.keys_octave + 1
                    ));
                } else {
                    self.set_status("Keys mode OFF.");
                }
            }
            TransportAction::ToggleRecord => {
                self.record_armed = !self.record_armed;
                if self.record_armed {
                    self.set_status("Recording armed — play Keys or MIDI while playing");
                } else {
                    self.set_status("Recording disarmed.");
                }
            }
            TransportAction::AudioSettings => {
                self.show_audio_settings = !self.show_audio_settings;
            }
            TransportAction::Shortcuts => {
                self.show_shortcuts = !self.show_shortcuts;
            }
            TransportAction::LuaScripts => {
                self.show_lua_scripts = !self.show_lua_scripts;
            }
            TransportAction::AssetManager => {
                self.show_asset_manager = !self.show_asset_manager;
            }
            TransportAction::HistoryDoctor => {
                self.show_history_doctor = !self.show_history_doctor;
            }
            TransportAction::NewSession => {
                let proj = session::starter_project();
                self.engine.set_playing(false);
                self.engine.seek_frame(0);
                self.session.apply(Command::LoadProject {
                    project: Box::new(proj),
                    path: None,
                });
                self.mixer_snapshots = [None, None, None, None];
                self.mixer_morph_t = 0.0;
                self.selected_track_id = self.session.project.tracks.first().map(|t| t.id);
                self.selected_clip_idx = 0;
                self.device_target_master = false;
                self.set_status("Created new starter session.");
            }
            TransportAction::NewTemplate(tpl) => {
                let proj = tpl.build();
                self.engine.set_playing(false);
                self.engine.seek_frame(0);
                self.session.apply(Command::LoadProject {
                    project: Box::new(proj),
                    path: None,
                });
                self.mixer_snapshots = [None, None, None, None];
                self.mixer_morph_t = 0.0;
                self.selected_track_id = self.session.project.tracks.first().map(|t| t.id);
                self.selected_clip_idx = 0;
                self.device_target_master = false;
                self.set_status(format!("Loaded template: {}", tpl.label()));
            }
            TransportAction::LoadDemo(demo) => {
                let proj = demo.build();
                self.engine.set_playing(false);
                self.engine.seek_frame(0);
                self.session.apply(Command::LoadProject {
                    project: Box::new(proj),
                    path: None,
                });
                self.mixer_snapshots = [None, None, None, None];
                self.mixer_morph_t = 0.0;
                self.selected_track_id = self.session.project.tracks.first().map(|t| t.id);
                self.selected_clip_idx = 0;
                self.device_target_master = false;
                self.set_status(format!("Loaded demo: {}", demo.label()));
            }
            TransportAction::Open => {
                if let Some(path) = file_dialog::open_toml() {
                    self.load_project_file(&path, "Opened");
                }
            }
            TransportAction::OpenRecent(idx) => {
                if let Some(path) = self.recent_files.get(idx).cloned() {
                    self.load_project_file(&path, "Opened");
                }
            }
            TransportAction::ReloadFromDisk => {
                if let Some(path) = self.session.path.clone() {
                    self.load_project_file(&path, "Reloaded");
                } else {
                    self.set_status("No file saved on disk to reload");
                }
            }
            TransportAction::Save => {
                if self.session.path.is_some() {
                    match self.session.save(None) {
                        Ok(p) => {
                            self.record_recent(&p);
                            self.set_status(format!("Saved {}", p.display()));
                        }
                        Err(e) => self.set_status(format!("Save failed: {e}")),
                    }
                } else {
                    self.handle_action(TransportAction::SaveAs);
                }
            }
            TransportAction::SaveAs => {
                let default_name = format!(
                    "{}.toml",
                    crate::app_input::sanitize_filename(&self.session.project.name)
                );
                if let Some(path) = file_dialog::save_toml(&default_name) {
                    match self.session.save(Some(path)) {
                        Ok(p) => {
                            self.record_recent(&p);
                            self.set_status(format!("Saved {}", p.display()));
                        }
                        Err(e) => self.set_status(format!("Save failed: {e}")),
                    }
                }
            }
            TransportAction::ExportWav => {
                let eo = self.export_options;
                let ext = eo.format.extension();
                let default_name = format!(
                    "{}.{ext}",
                    crate::app_input::sanitize_filename(&self.session.project.name)
                );
                if let Some(path) = file_dialog::export_audio(&default_name, eo.format) {
                    let wopts = WavRenderOptions {
                        sample_rate: eo.sample_rate_override,
                        bit_depth: eo.bit_depth,
                        explicit_frames: None,
                        target_lufs: eo.normalize_lufs,
                        dither_mode: eo.dither,
                        param_bus: None,
                    };
                    match render_project_to_file_with_format(
                        &self.session.project,
                        &path,
                        eo.format,
                        &wopts,
                    ) {
                        Ok(frames) => {
                            self.set_status(format!(
                                "Exported {frames} frames ({}, {}-bit) to {}",
                                ext.to_ascii_uppercase(),
                                eo.bit_depth,
                                path.display()
                            ));
                        }
                        Err(e) => self.set_status(format!("Export failed: {e}")),
                    }
                }
            }
            TransportAction::ExportStems => {
                if let Some(dir) = file_dialog::export_stems_dir() {
                    let prefix = crate::app_input::sanitize_filename(&self.session.project.name);
                    let opts = self
                        .export_options
                        .to_stem_options(self.session.project.transport.sample_rate, Some(prefix));
                    match bounce_project_stems_with_format(
                        &self.session.project,
                        &dir,
                        &opts,
                        self.export_options.format,
                    ) {
                        Ok(report) => {
                            self.set_status(format!(
                                "Exported {} {} stems to {}",
                                report.stem_files.len(),
                                self.export_options.format.extension().to_ascii_uppercase(),
                                dir.display()
                            ));
                        }
                        Err(e) => self.set_status(format!("Stem export failed: {e}")),
                    }
                }
            }
            TransportAction::ExportOptions => {
                self.show_export_options = !self.show_export_options;
            }
            TransportAction::ExportClapPlugin => {
                if let Some(dir) = file_dialog::export_clap_dir() {
                    match summoner_project::clap_export::export_project_as_clap_plugin(
                        &self.session.project,
                        self.session.path.as_deref(),
                        &dir,
                    ) {
                        Ok(plugin_dir) => {
                            self.set_status(format!(
                                "Exported CLAP plugin crate to {}",
                                plugin_dir.display()
                            ));
                        }
                        Err(e) => self.set_status(format!("CLAP export failed: {e}")),
                    }
                }
            }
            TransportAction::ExportMusicXml => {
                let def = format!(
                    "{}.musicxml",
                    crate::app_input::sanitize_filename(&self.session.project.name)
                );
                if let Some(path) = file_dialog::save_musicxml(&def) {
                    match crate::session_interop::export_project_musicxml_file(
                        &self.session.project,
                        &path,
                    ) {
                        Ok(()) => {
                            self.set_status(format!("Exported MusicXML to {}", path.display()))
                        }
                        Err(e) => self.set_status(format!("MusicXML export failed: {e}")),
                    }
                }
            }
            TransportAction::ImportMusicXml => {
                if let Some(path) = file_dialog::open_musicxml() {
                    match crate::session_interop::import_project_musicxml_file(&path) {
                        Ok(proj) => {
                            self.engine.set_playing(false);
                            self.engine.seek_frame(0);
                            self.session.apply(Command::LoadProject {
                                project: Box::new(proj),
                                path: None,
                            });
                            self.selected_track_id =
                                self.session.project.tracks.first().map(|t| t.id);
                            self.selected_clip_idx = 0;
                            self.device_target_master = false;
                            self.set_status(format!("Imported MusicXML {}", path.display()));
                        }
                        Err(e) => self.set_status(format!("MusicXML import failed: {e}")),
                    }
                }
            }
            TransportAction::ExportAaf => {
                let def = format!(
                    "{}.aaf.xml",
                    crate::app_input::sanitize_filename(&self.session.project.name)
                );
                if let Some(path) = file_dialog::save_aaf_xml(&def) {
                    match crate::session_interop::export_project_aaf_file(
                        &self.session.project,
                        &path,
                    ) {
                        Ok(()) => self.set_status(format!("Exported AAF to {}", path.display())),
                        Err(e) => self.set_status(format!("AAF export failed: {e}")),
                    }
                }
            }
            TransportAction::ImportAaf => {
                if let Some(path) = file_dialog::open_aaf_xml() {
                    match crate::session_interop::import_project_aaf_file(&path) {
                        Ok(proj) => {
                            self.engine.set_playing(false);
                            self.engine.seek_frame(0);
                            self.session.apply(Command::LoadProject {
                                project: Box::new(proj),
                                path: None,
                            });
                            self.selected_track_id =
                                self.session.project.tracks.first().map(|t| t.id);
                            self.selected_clip_idx = 0;
                            self.device_target_master = false;
                            self.set_status(format!("Imported AAF {}", path.display()));
                        }
                        Err(e) => self.set_status(format!("AAF import failed: {e}")),
                    }
                }
            }
            TransportAction::ExportAdmBwf => {
                let def = format!(
                    "{}.adm.wav",
                    crate::app_input::sanitize_filename(&self.session.project.name)
                );
                if let Some(path) = file_dialog::save_adm_bwf(&def) {
                    match crate::session_interop::export_project_adm_bwf_file(
                        &self.session.project,
                        &path,
                    ) {
                        Ok(()) => {
                            self.set_status(format!("Exported ADM-BWF to {}", path.display()))
                        }
                        Err(e) => self.set_status(format!("ADM-BWF export failed: {e}")),
                    }
                }
            }
            TransportAction::ExportWaveformPng => {
                let def = format!(
                    "{}_waveform.png",
                    crate::app_input::sanitize_filename(&self.session.project.name)
                );
                if let Some(path) = file_dialog::save_png("Export Waveform PNG", &def) {
                    match crate::session_interop::export_project_waveform_png_file(
                        &self.session.project,
                        &path,
                        None,
                    ) {
                        Ok(()) => {
                            self.set_status(format!("Exported waveform PNG to {}", path.display()))
                        }
                        Err(e) => self.set_status(format!("Waveform PNG export failed: {e}")),
                    }
                }
            }
            TransportAction::ExportSpectrogramPng => {
                let def = format!(
                    "{}_spectrogram.png",
                    crate::app_input::sanitize_filename(&self.session.project.name)
                );
                if let Some(path) = file_dialog::save_png("Export Spectrogram PNG", &def) {
                    match crate::session_interop::export_project_spectrogram_png_file(
                        &self.session.project,
                        &path,
                        None,
                    ) {
                        Ok(()) => self
                            .set_status(format!("Exported spectrogram PNG to {}", path.display())),
                        Err(e) => self.set_status(format!("Spectrogram PNG export failed: {e}")),
                    }
                }
            }
            TransportAction::ExportPianoRollPng => {
                let def = format!(
                    "{}_piano_roll.png",
                    crate::app_input::sanitize_filename(&self.session.project.name)
                );
                if let Some(path) = file_dialog::save_png("Export Piano Roll PNG", &def) {
                    match crate::session_interop::export_project_piano_roll_png_file(
                        &self.session.project,
                        &path,
                    ) {
                        Ok(()) => self
                            .set_status(format!("Exported piano roll PNG to {}", path.display())),
                        Err(e) => self.set_status(format!("Piano roll PNG export failed: {e}")),
                    }
                }
            }
            TransportAction::ExportLayoutPdf => {
                let def = format!(
                    "{}_layout.pdf",
                    crate::app_input::sanitize_filename(&self.session.project.name)
                );
                if let Some(path) = file_dialog::save_pdf(&def) {
                    match crate::session_interop::export_project_layout_pdf_file(
                        &self.session.project,
                        &path,
                    ) {
                        Ok(()) => {
                            self.set_status(format!("Exported layout PDF to {}", path.display()))
                        }
                        Err(e) => self.set_status(format!("Layout PDF export failed: {e}")),
                    }
                }
            }
            TransportAction::ExportMidi => {
                let default_name = format!(
                    "{}.mid",
                    crate::app_input::sanitize_filename(&self.session.project.name)
                );
                if let Some(path) = file_dialog::save_midi_file(&default_name) {
                    let bytes = crate::session_routing::export_smf_bytes(&self.session.project);
                    match std::fs::write(&path, bytes) {
                        Ok(()) => self.set_status(format!("Exported MIDI to {}", path.display())),
                        Err(e) => self.set_status(format!("MIDI export failed: {e}")),
                    }
                }
            }
            TransportAction::ImportMidi => {
                if let Some(path) = file_dialog::open_midi_file() {
                    let name = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Imported MIDI")
                        .to_string();
                    match std::fs::read(&path)
                        .map_err(|e| e.to_string())
                        .and_then(|b| crate::session_routing::import_smf_bytes(&b, &name))
                    {
                        Ok(proj) => {
                            self.engine.set_playing(false);
                            self.engine.seek_frame(0);
                            self.session.apply(Command::LoadProject {
                                project: Box::new(proj),
                                path: None,
                            });
                            self.mixer_snapshots = [None, None, None, None];
                            self.mixer_morph_t = 0.0;
                            self.selected_track_id =
                                self.session.project.tracks.first().map(|t| t.id);
                            self.selected_clip_idx = 0;
                            self.device_target_master = false;
                            self.set_status(format!("Imported MIDI: {name}"));
                        }
                        Err(e) => self.set_status(format!("MIDI import failed: {e}")),
                    }
                }
            }
            TransportAction::ImportAudioClip => {
                let Some(tid) = self.selected_track_id else {
                    self.set_status("Select a track before importing an audio clip.");
                    return;
                };
                if let Some(path) = file_dialog::open_audio_file() {
                    let name = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Audio Clip")
                        .to_string();
                    let dur_beats = file_dialog::estimate_audio_duration_beats(
                        &path,
                        self.session.project.transport.bpm,
                    );
                    let start_beat = self
                        .session
                        .project
                        .tracks
                        .iter()
                        .find(|t| t.id == tid)
                        .and_then(|t| {
                            t.audio_clips
                                .iter()
                                .map(|c| c.start_beat + c.duration_beats)
                                .reduce(f64::max)
                        })
                        .unwrap_or(0.0);
                    let file_path = path.to_string_lossy().to_string();
                    if self.session.apply(Command::ImportAudioClip {
                        track_id: tid,
                        file_path,
                        name: name.clone(),
                        start_beat,
                        duration_beats: dur_beats,
                    }) {
                        self.set_status(format!("Imported '{name}' ({dur_beats:.1} beats)."));
                    }
                }
            }
            TransportAction::Undo => {
                self.session.undo();
                self.ensure_valid_selection();
            }
            TransportAction::Redo => {
                self.session.redo();
                self.ensure_valid_selection();
            }
        }
    }
}

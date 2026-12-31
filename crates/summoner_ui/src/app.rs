// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Application shell: owns `Session`, `LiveEngineHandle`, and routes the 3 main views.

use crate::audio_settings;
use crate::catalog;
use crate::command::Command;
use crate::devices::{self, DeviceAction, DevicesState};
use crate::file_dialog;
use crate::mixer::{self, MixerAction, MixerMeters};
use crate::scope::ScopeBuffer;
use crate::sequencer::{self, SeqEditMode, SequencerParams};
use crate::session::{self, Session};
use crate::shortcuts_modal;
use crate::sidebar::{self, SidebarAction, SidebarState};
use crate::theme;
use crate::transport::{self, MainView, TransportAction, TransportState};
use egui::{Key, RichText};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};
use summoner_core::param_bus::ParamBus;
use summoner_engine::{
    bounce_project_stems_with_format, render_project_to_file_with_format, spawn_live_engine,
    spawn_live_engine_with_settings, AudioDeviceInfo, AudioEngineSettings, LiveEngineHandle,
    MidiPortInfo, WavRenderOptions,
};
use summoner_project::schema::{AutomationCurve, ProjectConfig};

pub struct App {
    pub(super) session: Session,
    pub(super) engine: LiveEngineHandle,
    pub(super) view: MainView,
    pub(super) selected_track_id: Option<u64>,
    pub(super) selected_clip_idx: usize,
    device_target_master: bool,
    timeline_px_per_beat: f32,
    seq_mode: SeqEditMode,
    piano_roll_octave: i32,
    piano_roll_fold: bool,
    step_paint_state: Option<bool>,
    show_step_expr: bool,
    plock_param: String,
    auto_target_key: String,
    auto_curve: AutomationCurve,
    metronome_enabled: bool,
    metronome_gain: f32,
    count_in_bars: u32,
    theme_mode: theme::ThemeMode,
    pub(super) show_audio_settings: bool,
    pub(super) show_shortcuts: bool,
    pub(super) show_export_options: bool,
    pub(super) show_lua_scripts: bool,
    lua_modal: crate::lua_modal::LuaModalState,
    pub(super) show_asset_manager: bool,
    assets_modal: crate::assets_modal::AssetsModalState,
    pub(super) show_history_doctor: bool,
    history_modal: crate::history_modal::HistoryModalState,
    export_options: crate::export_settings::ExportOptions,
    audio_settings: AudioEngineSettings,
    cached_audio_devices: Option<Vec<AudioDeviceInfo>>,
    cached_midi_ports: Option<Vec<MidiPortInfo>>,
    pub(super) keys_mode: bool,
    pub(super) record_armed: bool,
    pub(super) keys_octave: i32,
    pub(super) held_keys: Vec<(Key, u8)>,
    device_search: String,
    device_filter: catalog::DeviceBrowserFilter,
    show_device_picker: bool,
    new_param_names: HashMap<usize, String>,
    master_peaks: (f32, f32),
    master_lufs: f32,
    track_peaks: Vec<(f32, f32)>,
    scope: ScopeBuffer,
    status_message: Option<(String, Instant)>,
    last_synced_revision: u64,
    last_reload_at: Instant,
    renaming_track_id: Option<u64>,
    rename_buf: String,
    track_filter: String,
    renaming_project: bool,
    project_name_buf: String,
    tap_times: Vec<Instant>,
    rng_seed: u64,
    clip_clipboard: Option<Vec<summoner_project::schema::TrackerStepConfig>>,
    chain_clipboard: Option<Vec<summoner_project::schema::NodeConfig>>,
    mixer_snapshots: [Option<summoner_project::mixer_snapshots::MixerSnapshot>; 4],
    mixer_morph_t: f32,
    recent_files: Vec<PathBuf>,
    collapsed_folders: HashSet<u64>,
    midi_learn_target: Option<crate::device_mod::MidiLearnTarget>,
    last_window_title: String,
    pending_note_off: Option<(usize, u8, Instant)>,
}

impl App {
    pub fn new(project: ProjectConfig, path: Option<PathBuf>) -> Self {
        let recent_files: Vec<PathBuf> = path.iter().cloned().collect();
        let session = Session::new(project, path);
        let selected_track_id = session.project.tracks.first().map(|t| t.id);
        let track_count = session.project.tracks.len();
        let param_bus = Arc::new(ParamBus::new());
        let engine = spawn_live_engine(&session.project, param_bus, false);
        let rev = session.revision();
        Self {
            session,
            engine,
            view: MainView::Sequencer,
            selected_track_id,
            selected_clip_idx: 0,
            device_target_master: false,
            timeline_px_per_beat: 56.0,
            seq_mode: SeqEditMode::StepGrid,
            piano_roll_octave: 3,
            piano_roll_fold: false,
            step_paint_state: None,
            show_step_expr: false,
            plock_param: String::new(),
            auto_target_key: "track.gain".to_string(),
            auto_curve: AutomationCurve::Linear,
            metronome_enabled: false,
            metronome_gain: 0.7,
            count_in_bars: 0,
            theme_mode: theme::ThemeMode::Dark,
            show_audio_settings: false,
            show_shortcuts: false,
            show_export_options: false,
            show_lua_scripts: false,
            lua_modal: crate::lua_modal::LuaModalState::default(),
            show_asset_manager: false,
            assets_modal: crate::assets_modal::AssetsModalState::default(),
            show_history_doctor: false,
            history_modal: crate::history_modal::HistoryModalState::default(),
            export_options: crate::export_settings::ExportOptions::default(),
            audio_settings: AudioEngineSettings::default(),
            cached_audio_devices: None,
            cached_midi_ports: None,
            keys_mode: false,
            record_armed: false,
            keys_octave: 4,
            held_keys: Vec::new(),
            device_search: String::new(),
            device_filter: catalog::DeviceBrowserFilter::All,
            show_device_picker: false,
            new_param_names: HashMap::new(),
            master_peaks: (0.0, 0.0),
            master_lufs: -70.0,
            track_peaks: vec![(0.0, 0.0); track_count],
            scope: ScopeBuffer::new(),
            status_message: None,
            last_synced_revision: rev,
            last_reload_at: Instant::now(),
            renaming_track_id: None,
            rename_buf: String::new(),
            track_filter: String::new(),
            renaming_project: false,
            project_name_buf: String::new(),
            tap_times: Vec::new(),
            rng_seed: 0x517c_c1b7_2722_0a95,
            clip_clipboard: None,
            chain_clipboard: None,
            mixer_snapshots: [None, None, None, None],
            mixer_morph_t: 0.0,
            recent_files,
            collapsed_folders: HashSet::new(),
            midi_learn_target: None,
            last_window_title: String::new(),
            pending_note_off: None,
        }
    }

    pub(super) fn set_status(&mut self, msg: impl Into<String>) {
        self.status_message = Some((msg.into(), Instant::now()));
    }

    fn record_recent(&mut self, path: &Path) {
        self.recent_files.retain(|p| p != path);
        self.recent_files.insert(0, path.to_path_buf());
        self.recent_files.truncate(6);
    }

    fn load_project_file(&mut self, path: &Path, verb: &str) {
        match Session::open(path) {
            Ok(opened) => {
                self.engine.set_playing(false);
                self.engine.seek_frame(0);
                self.session.apply(Command::LoadProject {
                    project: Box::new(opened.project),
                    path: Some(path.to_path_buf()),
                });
                self.mixer_snapshots = [None, None, None, None];
                self.mixer_morph_t = 0.0;
                self.selected_track_id = self.session.project.tracks.first().map(|t| t.id);
                self.selected_clip_idx = 0;
                self.device_target_master = false;
                self.record_recent(path);
                self.set_status(format!("{verb} {}", path.display()));
            }
            Err(e) => self.set_status(format!("{verb} failed: {e}")),
        }
    }

    pub(super) fn current_beat(&self) -> f64 {
        let sr = self.engine.sample_rate.max(1) as f64;
        let bpm = self.session.project.transport.bpm.max(1.0);
        let frames = self.engine.frame_position.load(Ordering::Relaxed) as f64;
        frames * bpm / (sr * 60.0)
    }

    fn seek_to_beat(&self, beat: f64) {
        let sr = self.engine.sample_rate.max(1) as f64;
        let bpm = self.session.project.transport.bpm.max(1.0);
        let frame = (beat.max(0.0) * sr * 60.0 / bpm).round() as u64;
        self.engine.seek_frame(frame);
    }

    fn ensure_valid_selection(&mut self) {
        if let Some(tid) = self.selected_track_id {
            if !self.session.project.tracks.iter().any(|t| t.id == tid) {
                self.selected_track_id = self.session.project.tracks.first().map(|t| t.id);
                self.selected_clip_idx = 0;
            }
        } else {
            self.selected_track_id = self.session.project.tracks.first().map(|t| t.id);
            self.selected_clip_idx = 0;
        }
    }

    fn add_track_from_template(&mut self, base_name: String, instrument: String) {
        let next_num = self.session.project.tracks.len() + 1;
        let name = if self
            .session
            .project
            .tracks
            .iter()
            .any(|t| t.name == base_name)
        {
            format!("{base_name} {next_num}")
        } else {
            base_name
        };
        self.session.apply(Command::AddTrack { name, instrument });
        if let Some(last) = self.session.project.tracks.last() {
            self.selected_track_id = Some(last.id);
            self.selected_clip_idx = 0;
            self.device_target_master = false;
        }
    }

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

    pub(super) fn release_held_keys(&mut self) {
        if let Some(tid) = self.selected_track_id {
            if let Some(t_idx) = self.session.project.tracks.iter().position(|t| t.id == tid) {
                for (_, note) in self.held_keys.drain(..) {
                    self.engine.audition_note(t_idx, note, 0.0, false);
                }
            }
        }
        self.held_keys.clear();
    }

    fn trigger_audition(&mut self, track_id: u64, note: u8, velocity: f32) {
        let Some(track_idx) = self
            .session
            .project
            .tracks
            .iter()
            .position(|t| t.id == track_id)
        else {
            return;
        };
        // Don't wake the audio engine for empty tracks with no instrument nodes.
        if self.session.project.tracks[track_idx].nodes.is_empty() {
            return;
        }
        if let Some((prev_idx, prev_note, _)) = self.pending_note_off.take() {
            self.engine.audition_note(prev_idx, prev_note, 0.0, false);
        }
        self.engine.audition_note(track_idx, note, velocity, true);
        self.pending_note_off =
            Some((track_idx, note, Instant::now() + Duration::from_millis(350)));
    }

    fn sync_engine(&mut self, ctx: &egui::Context) {
        if self.engine.has_stream_error() {
            self.set_status("Audio device error — attempting recovery...");
            self.engine
                .recover_if_needed(&self.session.project, &AudioEngineSettings::default());
        }

        let rev = self.session.revision();
        let pointer_down = ctx.input(|i| i.pointer.any_down());
        if rev != self.last_synced_revision
            && (!pointer_down || self.last_reload_at.elapsed() >= Duration::from_millis(60))
        {
            self.engine.reload_project(self.session.project.clone());
            self.last_synced_revision = rev;
            self.last_reload_at = Instant::now();
        }

        // Poll lock-free stereo master & per-track peak meters
        let (ml, mr) = self.engine.take_master_peaks();
        self.master_peaks.0 = (self.master_peaks.0 * 0.88).max(ml).clamp(0.0, 1.5);
        self.master_peaks.1 = (self.master_peaks.1 * 0.88).max(mr).clamp(0.0, 1.5);
        self.master_lufs = self.engine.master_lufs();

        let track_len = self.session.project.tracks.len();
        if self.track_peaks.len() != track_len {
            self.track_peaks.resize(track_len, (0.0, 0.0));
        }
        let mut any_track_hot = false;
        for (i, slot) in self.track_peaks.iter_mut().enumerate() {
            let (tl, tr) = self.engine.take_track_peaks(i);
            slot.0 = (slot.0 * 0.88).max(tl).clamp(0.0, 1.5);
            slot.1 = (slot.1 * 0.88).max(tr).clamp(0.0, 1.5);
            if slot.0 > 0.002 || slot.1 > 0.002 {
                any_track_hot = true;
            }
        }

        // Feed live waveform oscilloscope
        let mut buf = [0.0f32; 2048];
        let n = self.engine.read_output_samples(&mut buf);
        if n > 0 {
            self.scope.push_slice(&buf[..n]);
        } else {
            self.scope.decay();
        }

        // Auto-release click-auditioned note after short preview duration
        if let Some((t_idx, note, deadline)) = self.pending_note_off {
            if Instant::now() >= deadline {
                self.engine.audition_note(t_idx, note, 0.0, false);
                self.pending_note_off = None;
            }
        }

        // Route live hardware MIDI input (notes to selected track; CC to learn or midi_mappings)
        let active_midi_track = self.selected_track_id.and_then(|tid| {
            self.session
                .project
                .tracks
                .iter()
                .position(|t| t.id == tid)
                .map(|t_idx| {
                    (
                        t_idx,
                        self.session.project.tracks[t_idx].midi_channel_filter,
                    )
                })
        });
        let live_beat = self.current_beat();
        let is_playing = self.engine.is_playing();
        while let Some(ev) = self.engine.try_recv_midi() {
            match ev.event {
                summoner_core::midi::MidiEvent::NoteOn(ch, note, vel) => {
                    if let Some((t_idx, ch_filter)) = active_midi_track {
                        if ch_filter.is_none_or(|f| ch + 1 == f) {
                            let vel_f = vel as f32 / 127.0;
                            self.engine.audition_note(t_idx, note, vel_f, true);
                            if vel > 0 && self.record_armed && is_playing {
                                if let Some(tid) = self.selected_track_id {
                                    crate::session_clips::record_live_note_into_clip(
                                        &mut self.session,
                                        tid,
                                        self.selected_clip_idx,
                                        live_beat,
                                        note,
                                        vel_f,
                                    );
                                }
                            }
                        }
                    }
                }
                summoner_core::midi::MidiEvent::NoteOff(ch, note, _) => {
                    if let Some((t_idx, ch_filter)) = active_midi_track {
                        if ch_filter.is_none_or(|f| ch + 1 == f) {
                            self.engine.audition_note(t_idx, note, 0.0, false);
                        }
                    }
                }
                summoner_core::midi::MidiEvent::ControlChange(ch, cc, val) => {
                    if let Some((track_id, param_id, min_val, max_val)) =
                        self.midi_learn_target.take()
                    {
                        self.session.apply(Command::UpsertMidiMapping {
                            channel: ch + 1,
                            cc,
                            track_id,
                            param_id: param_id.clone(),
                            min_val,
                            max_val,
                        });
                        self.set_status(format!(
                            "Learned MIDI Ch {} CC {} -> {param_id}",
                            ch + 1,
                            cc
                        ));
                    } else {
                        crate::session_routing::apply_midi_cc(&mut self.session, ch, cc, val);
                    }
                }
                _ => {}
            }
        }

        let master_hot = self.master_peaks.0 > 0.002 || self.master_peaks.1 > 0.002;
        if self.engine.is_playing()
            || master_hot
            || any_track_hot
            || self.pending_note_off.is_some()
        {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
    }

    fn show_track_sidebar(&mut self, ui: &mut egui::Ui) {
        if let Some(action) = sidebar::show(
            ui,
            &mut self.session,
            SidebarState {
                selected_track_id: &mut self.selected_track_id,
                selected_clip_idx: &mut self.selected_clip_idx,
                device_target_master: &mut self.device_target_master,
                renaming_track_id: &mut self.renaming_track_id,
                rename_buf: &mut self.rename_buf,
                track_filter: &mut self.track_filter,
                track_peaks: &self.track_peaks,
                collapsed_folders: &self.collapsed_folders,
            },
        ) {
            match action {
                SidebarAction::AddTrackTemplate { name, instrument } => {
                    self.add_track_from_template(name, instrument);
                }
                SidebarAction::AddReturnTrack { name, effect_kind } => {
                    self.session
                        .apply(Command::AddReturnTrack { name, effect_kind });
                }
                SidebarAction::AddFolderTrack(name) => {
                    self.session.apply(Command::AddFolderTrack { name });
                }
                SidebarAction::ToggleFolderCollapse(fid) => {
                    if !self.collapsed_folders.remove(&fid) {
                        self.collapsed_folders.insert(fid);
                    }
                }
                SidebarAction::OpenMasterDevices => {
                    self.device_target_master = true;
                    self.view = MainView::Devices;
                }
                SidebarAction::EnsureSelection => {
                    self.ensure_valid_selection();
                }
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.style().visuals.dark_mode != self.theme_mode.is_dark() {
            theme::apply(ctx, self.theme_mode);
        }
        let pal = theme::palette(ctx);
        self.handle_shortcuts(ctx);

        let current_beat = self.current_beat();
        let is_playing = self.engine.is_playing();
        let cpu_load_pct = self.engine.cpu_load_pct();
        let transport_action = egui::TopBottomPanel::top("transport")
            .exact_height(66.0)
            .show(ctx, |ui| {
                ui.add_space(3.0);
                transport::show(
                    ui,
                    &mut self.session,
                    &mut self.view,
                    TransportState {
                        is_playing,
                        metronome_enabled: self.metronome_enabled,
                        metronome_gain: self.metronome_gain,
                        count_in_bars: self.count_in_bars,
                        theme_mode: self.theme_mode,
                        current_beat,
                        meter_l: self.master_peaks.0,
                        meter_r: self.master_peaks.1,
                        master_lufs: self.master_lufs,
                        cpu_load_pct,
                        midi_active: self.engine.is_midi_active(),
                        keys_mode: self.keys_mode,
                        record_armed: self.record_armed,
                        renaming_project: &mut self.renaming_project,
                        project_name_buf: &mut self.project_name_buf,
                        recent_files: &self.recent_files,
                    },
                )
            })
            .inner;
        if let Some(a) = transport_action {
            self.handle_action(a);
        }

        if let Some((ref msg, at)) = self.status_message {
            if at.elapsed() < Duration::from_secs(5) {
                let text = msg.clone();
                egui::TopBottomPanel::bottom("status")
                    .exact_height(24.0)
                    .show(ctx, |ui| {
                        ui.label(RichText::new(text).small().color(pal.text_muted));
                    });
            } else {
                self.status_message = None;
            }
        }

        if self.keys_mode {
            let held_notes: Vec<u8> = self.held_keys.iter().map(|&(_, n)| n).collect();
            let (root_note, scale_type, scale_lock) = self
                .selected_track_id
                .and_then(|tid| self.session.project.tracks.iter().find(|t| t.id == tid))
                .map(|t| (t.root_note, t.scale_type.clone(), t.scale_lock))
                .unwrap_or((0, "Minor".to_string(), false));
            let mut clicked_note = None;
            egui::TopBottomPanel::bottom("mini_keyboard")
                .exact_height(66.0)
                .show(ctx, |ui| {
                    clicked_note = crate::mini_keyboard::show(
                        ui,
                        &mut self.keys_octave,
                        &held_notes,
                        root_note,
                        &scale_type,
                        scale_lock,
                    );
                });
            if let (Some(tid), Some(midi)) = (self.selected_track_id, clicked_note) {
                self.trigger_audition(tid, midi, 0.85);
            }
        }

        if self.view != MainView::Mixer {
            egui::SidePanel::left("tracks")
                .exact_width(236.0)
                .resizable(false)
                .frame(egui::Frame::side_top_panel(&ctx.style()).fill(pal.panel))
                .show(ctx, |ui| {
                    self.show_track_sidebar(ui);
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| match self.view {
            MainView::Sequencer => {
                let mut seek_beat = None;
                let mut audition_note = None;
                sequencer::show(
                    ui,
                    &mut self.session,
                    SequencerParams {
                        selected_track_id: &mut self.selected_track_id,
                        selected_clip_idx: &mut self.selected_clip_idx,
                        px_per_beat: &mut self.timeline_px_per_beat,
                        current_beat,
                        seek_beat: &mut seek_beat,
                        edit_mode: &mut self.seq_mode,
                        piano_roll_octave: &mut self.piano_roll_octave,
                        piano_roll_fold: &mut self.piano_roll_fold,
                        paint_state: &mut self.step_paint_state,
                        show_step_expr: &mut self.show_step_expr,
                        plock_param: &mut self.plock_param,
                        auto_target_key: &mut self.auto_target_key,
                        auto_curve: &mut self.auto_curve,
                        rng_seed: &mut self.rng_seed,
                        clip_clipboard: &mut self.clip_clipboard,
                        audition_note: &mut audition_note,
                    },
                );
                if let Some(beat) = seek_beat {
                    self.seek_to_beat(beat);
                }
                if let (Some(tid), Some(note)) = (self.selected_track_id, audition_note) {
                    self.trigger_audition(tid, note, 0.85);
                }
            }
            MainView::Mixer => {
                if let Some(action) = mixer::show(
                    ui,
                    &mut self.session,
                    &mut self.selected_track_id,
                    MixerMeters {
                        track_peaks: &self.track_peaks,
                        master_peaks: self.master_peaks,
                        master_lufs: self.master_lufs,
                        scope: &self.scope,
                        snapshots: &mut self.mixer_snapshots,
                        morph_t: &mut self.mixer_morph_t,
                        collapsed_folders: &self.collapsed_folders,
                        midi_learn_target: &mut self.midi_learn_target,
                    },
                ) {
                    match action {
                        MixerAction::SelectTrack(tid) => {
                            self.selected_track_id = Some(tid);
                            self.selected_clip_idx = 0;
                        }
                        MixerAction::OpenTrackDevices(tid) => {
                            self.selected_track_id = Some(tid);
                            self.device_target_master = false;
                            self.view = MainView::Devices;
                        }
                        MixerAction::OpenMasterDevices => {
                            self.device_target_master = true;
                            self.view = MainView::Devices;
                        }
                        MixerAction::AutomateTrackVolume(tid) => {
                            self.selected_track_id = Some(tid);
                            self.auto_target_key = "track.gain".to_string();
                            self.seq_mode = SeqEditMode::Automation;
                            self.view = MainView::Sequencer;
                        }
                        MixerAction::AutomateMasterVolume => {
                            self.auto_target_key = "master.gain".to_string();
                            self.seq_mode = SeqEditMode::Automation;
                            self.view = MainView::Sequencer;
                        }
                        MixerAction::AddTrackTemplate { name, instrument } => {
                            self.add_track_from_template(name, instrument);
                        }
                        MixerAction::AddReturnTrack { name, effect_kind } => {
                            self.session
                                .apply(Command::AddReturnTrack { name, effect_kind });
                        }
                        MixerAction::AddBusTrack(name) => {
                            self.session.apply(Command::AddBusTrack { name });
                        }
                        MixerAction::AddFolderTrack(name) => {
                            self.session.apply(Command::AddFolderTrack { name });
                        }
                        MixerAction::ToggleFolderCollapse(fid) => {
                            if !self.collapsed_folders.remove(&fid) {
                                self.collapsed_folders.insert(fid);
                            }
                        }
                        MixerAction::AddVcaTrack { name, group } => {
                            self.session.apply(Command::AddVcaTrack { name, group });
                        }
                    }
                }
            }
            MainView::Devices => {
                if let Some(dev_action) = devices::show(
                    ui,
                    &mut self.session,
                    DevicesState {
                        selected_track_id: self.selected_track_id,
                        target_master: &mut self.device_target_master,
                        show_picker: &mut self.show_device_picker,
                        search: &mut self.device_search,
                        filter: &mut self.device_filter,
                        new_param_names: &mut self.new_param_names,
                        chain_clipboard: &mut self.chain_clipboard,
                        midi_learn_target: &mut self.midi_learn_target,
                    },
                ) {
                    if let Some(DeviceAction::AuditionTrack(tid)) = route_device_action(
                        dev_action,
                        &mut self.selected_track_id,
                        &mut self.auto_target_key,
                        &mut self.seq_mode,
                        &mut self.view,
                    ) {
                        let root = self
                            .session
                            .project
                            .tracks
                            .iter()
                            .find(|t| t.id == tid)
                            .map(|t| t.root_note % 12)
                            .unwrap_or(0);
                        self.trigger_audition(tid, 60 + root, 0.85);
                    }
                }
            }
        });

        if audio_settings::show(
            ctx,
            &mut self.show_audio_settings,
            &mut self.audio_settings,
            &mut self.cached_audio_devices,
            &mut self.cached_midi_ports,
            audio_settings::EngineStats {
                cpu_load_pct,
                xruns: self.engine.xruns(),
                reconnects: self.engine.reconnects(),
                project: &self.session.project,
                project_path: self.session.path.as_deref(),
            },
        ) {
            let was_playing = self.engine.is_playing();
            let prev_frame = self.engine.frame_position.load(Ordering::Relaxed);
            let bus = Arc::clone(&self.engine.param_bus);
            let fresh = spawn_live_engine_with_settings(
                &self.session.project,
                bus,
                was_playing,
                &self.audio_settings,
            );
            fresh.set_metronome_enabled(self.metronome_enabled);
            fresh.set_metronome_gain(self.metronome_gain);
            if prev_frame > 0 {
                fresh.seek_frame(prev_frame);
            }
            self.engine = fresh;
            self.set_status("Audio engine restarted with updated settings.");
        }

        shortcuts_modal::show(ctx, &mut self.show_shortcuts);
        crate::lua_modal::show(
            ctx,
            &mut self.show_lua_scripts,
            &mut self.session,
            &mut self.lua_modal,
            self.selected_track_id,
            self.selected_clip_idx,
        );
        crate::assets_modal::show(
            ctx,
            &mut self.show_asset_manager,
            &mut self.session,
            &mut self.assets_modal,
            self.selected_track_id,
        );
        crate::history_modal::show(
            ctx,
            &mut self.show_history_doctor,
            &mut self.session,
            &mut self.history_modal,
        );
        if let Some(eact) = crate::export_settings::show(
            ctx,
            &mut self.show_export_options,
            &mut self.export_options,
        ) {
            use crate::export_settings::ExportModalAction;
            let mapped = match eact {
                ExportModalAction::Wav => TransportAction::ExportWav,
                ExportModalAction::Stems => TransportAction::ExportStems,
                ExportModalAction::MusicXml => TransportAction::ExportMusicXml,
                ExportModalAction::Aaf => TransportAction::ExportAaf,
                ExportModalAction::AdmBwf => TransportAction::ExportAdmBwf,
                ExportModalAction::WaveformPng => TransportAction::ExportWaveformPng,
                ExportModalAction::SpectrogramPng => TransportAction::ExportSpectrogramPng,
                ExportModalAction::PianoRollPng => TransportAction::ExportPianoRollPng,
                ExportModalAction::LayoutPdf => TransportAction::ExportLayoutPdf,
            };
            self.handle_action(mapped);
        }

        if ctx.input(|i| i.pointer.any_released()) {
            self.session.end_gesture();
            self.step_paint_state = None;
        }

        self.sync_engine(ctx);

        let dirty_mark = if self.session.dirty { "*" } else { "" };
        let title = format!("Summoner — {}{dirty_mark}", self.session.project.name);
        if title != self.last_window_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            ctx.request_repaint();
            self.last_window_title = title;
        }
    }
}

/// Route cross-view `DeviceAction` mutations against app navigation/selection state.
/// Returns `Some(DeviceAction::AuditionTrack(..))` for the caller to trigger live audio.
pub(crate) fn route_device_action(
    dev_action: DeviceAction,
    selected_track_id: &mut Option<u64>,
    auto_target_key: &mut String,
    seq_mode: &mut SeqEditMode,
    view: &mut MainView,
) -> Option<DeviceAction> {
    match dev_action {
        DeviceAction::AutomateParam {
            target,
            node_idx,
            param_id,
        } => {
            match target {
                crate::command::DeviceTarget::Track(track_id) => {
                    *selected_track_id = Some(track_id);
                    *auto_target_key = format!("node.{node_idx}.{param_id}");
                }
                crate::command::DeviceTarget::Master => {
                    *auto_target_key = format!("master.node.{node_idx}.{param_id}");
                }
            }
            *seq_mode = SeqEditMode::Automation;
            *view = MainView::Sequencer;
            None
        }
        DeviceAction::AutomateMacro(name) => {
            *auto_target_key = format!("macro.{name}");
            *seq_mode = SeqEditMode::Automation;
            *view = MainView::Sequencer;
            None
        }
        audition @ DeviceAction::AuditionTrack(_) => Some(audition),
    }
}

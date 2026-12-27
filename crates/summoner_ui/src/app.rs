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
use crate::theme;
use crate::transport::{self, MainView, TransportAction, TransportState};
use egui::{Color32, Key, RichText, Rounding, Sense, Stroke};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};
use summoner_core::param_bus::ParamBus;
use summoner_engine::{
    bounce_project_stems_to_wav, render_project_to_wav, spawn_live_engine,
    spawn_live_engine_with_settings, AudioDeviceInfo, AudioEngineSettings, LiveEngineHandle,
    MidiPortInfo, StemBounceOptions,
};
use summoner_project::schema::{AutomationCurve, ProjectConfig};

pub struct App {
    session: Session,
    engine: LiveEngineHandle,
    view: MainView,
    selected_track_id: Option<u64>,
    selected_clip_idx: usize,
    device_target_master: bool,
    timeline_px_per_beat: f32,
    seq_mode: SeqEditMode,
    piano_roll_octave: i32,
    step_paint_state: Option<bool>,
    show_step_expr: bool,
    auto_target_key: String,
    auto_curve: AutomationCurve,
    metronome_enabled: bool,
    show_audio_settings: bool,
    show_shortcuts: bool,
    audio_settings: AudioEngineSettings,
    cached_audio_devices: Option<Vec<AudioDeviceInfo>>,
    cached_midi_ports: Option<Vec<MidiPortInfo>>,
    keys_mode: bool,
    keys_octave: i32,
    held_keys: Vec<(Key, u8)>,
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
    renaming_project: bool,
    project_name_buf: String,
    tap_times: Vec<Instant>,
    rng_seed: u64,
    clip_clipboard: Option<Vec<summoner_project::schema::TrackerStepConfig>>,
    pending_note_off: Option<(usize, u8, Instant)>,
}

impl App {
    pub fn new(project: ProjectConfig, path: Option<PathBuf>) -> Self {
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
            step_paint_state: None,
            show_step_expr: false,
            auto_target_key: "track.gain".to_string(),
            auto_curve: AutomationCurve::Linear,
            metronome_enabled: false,
            show_audio_settings: false,
            show_shortcuts: false,
            audio_settings: AudioEngineSettings::default(),
            cached_audio_devices: None,
            cached_midi_ports: None,
            keys_mode: false,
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
            renaming_project: false,
            project_name_buf: String::new(),
            tap_times: Vec::new(),
            rng_seed: 0x517c_c1b7_2722_0a95,
            clip_clipboard: None,
            pending_note_off: None,
        }
    }

    fn set_status(&mut self, msg: impl Into<String>) {
        self.status_message = Some((msg.into(), Instant::now()));
    }

    fn current_beat(&self) -> f64 {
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

    fn handle_action(&mut self, action: TransportAction) {
        match action {
            TransportAction::PlayToggle => {
                let next = !self.engine.is_playing();
                self.engine.set_playing(next);
            }
            TransportAction::StopAndRewind => {
                self.engine.set_playing(false);
                self.engine.seek_frame(0);
            }
            TransportAction::MetronomeToggle => {
                self.metronome_enabled = !self.metronome_enabled;
                self.engine.set_metronome_enabled(self.metronome_enabled);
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
            TransportAction::AudioSettings => {
                self.show_audio_settings = !self.show_audio_settings;
            }
            TransportAction::Shortcuts => {
                self.show_shortcuts = !self.show_shortcuts;
            }
            TransportAction::NewSession => {
                let proj = session::starter_project();
                self.engine.set_playing(false);
                self.engine.seek_frame(0);
                self.session.apply(Command::LoadProject {
                    project: Box::new(proj),
                    path: None,
                });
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
                self.selected_track_id = self.session.project.tracks.first().map(|t| t.id);
                self.selected_clip_idx = 0;
                self.device_target_master = false;
                self.set_status(format!("Loaded template: {}", tpl.label()));
            }
            TransportAction::Open => {
                if let Some(path) = file_dialog::open_toml() {
                    match Session::open(&path) {
                        Ok(opened) => {
                            self.engine.set_playing(false);
                            self.engine.seek_frame(0);
                            self.session.apply(Command::LoadProject {
                                project: Box::new(opened.project),
                                path: Some(path.clone()),
                            });
                            self.selected_track_id =
                                self.session.project.tracks.first().map(|t| t.id);
                            self.selected_clip_idx = 0;
                            self.device_target_master = false;
                            self.set_status(format!("Opened {}", path.display()));
                        }
                        Err(e) => self.set_status(format!("Open failed: {e}")),
                    }
                }
            }
            TransportAction::Save => {
                if self.session.path.is_some() {
                    match self.session.save(None) {
                        Ok(p) => self.set_status(format!("Saved {}", p.display())),
                        Err(e) => self.set_status(format!("Save failed: {e}")),
                    }
                } else {
                    self.handle_action(TransportAction::SaveAs);
                }
            }
            TransportAction::SaveAs => {
                let default_name =
                    format!("{}.toml", sanitize_filename(&self.session.project.name));
                if let Some(path) = file_dialog::save_toml(&default_name) {
                    match self.session.save(Some(path)) {
                        Ok(p) => self.set_status(format!("Saved {}", p.display())),
                        Err(e) => self.set_status(format!("Save failed: {e}")),
                    }
                }
            }
            TransportAction::ExportWav => {
                let default_name = format!("{}.wav", sanitize_filename(&self.session.project.name));
                if let Some(path) = file_dialog::export_wav(&default_name) {
                    match render_project_to_wav(&self.session.project, &path, None, None) {
                        Ok(frames) => {
                            self.set_status(format!(
                                "Exported {frames} frames to {}",
                                path.display()
                            ));
                        }
                        Err(e) => self.set_status(format!("Export failed: {e}")),
                    }
                }
            }
            TransportAction::ExportStems => {
                if let Some(dir) = file_dialog::export_stems_dir() {
                    let opts = StemBounceOptions {
                        sample_rate: self.session.project.transport.sample_rate,
                        filename_prefix: Some(sanitize_filename(&self.session.project.name)),
                        ..Default::default()
                    };
                    match bounce_project_stems_to_wav(&self.session.project, &dir, &opts) {
                        Ok(report) => {
                            self.set_status(format!(
                                "Exported {} stems to {}",
                                report.stem_files.len(),
                                dir.display()
                            ));
                        }
                        Err(e) => self.set_status(format!("Stem export failed: {e}")),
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

    fn release_held_keys(&mut self) {
        if let Some(tid) = self.selected_track_id {
            if let Some(t_idx) = self.session.project.tracks.iter().position(|t| t.id == tid) {
                for (_, note) in self.held_keys.drain(..) {
                    self.engine.audition_note(t_idx, note, 0.0, false);
                }
            }
        }
        self.held_keys.clear();
    }

    fn handle_keys_piano(&mut self, ctx: &egui::Context) {
        const KEY_MAP: &[(Key, i32)] = &[
            (Key::A, 0),
            (Key::W, 1),
            (Key::S, 2),
            (Key::E, 3),
            (Key::D, 4),
            (Key::F, 5),
            (Key::T, 6),
            (Key::G, 7),
            (Key::Y, 8),
            (Key::H, 9),
            (Key::U, 10),
            (Key::J, 11),
            (Key::K, 12),
        ];
        let Some(tid) = self.selected_track_id else {
            return;
        };
        let Some(t_idx) = self.session.project.tracks.iter().position(|t| t.id == tid) else {
            return;
        };
        let mut oct_delta = 0i32;
        let mut pressed = Vec::new();
        let mut released = Vec::new();
        ctx.input(|i| {
            if i.modifiers.command {
                return;
            }
            if i.key_pressed(Key::Z) {
                oct_delta -= 1;
            }
            if i.key_pressed(Key::X) {
                oct_delta += 1;
            }
            for &(key, semi) in KEY_MAP {
                if i.key_pressed(key) {
                    let note = ((self.keys_octave + 1) * 12 + semi).clamp(0, 127) as u8;
                    pressed.push((key, note));
                }
                if i.key_released(key) {
                    released.push(key);
                }
            }
        });
        if oct_delta != 0 {
            self.release_held_keys();
            self.keys_octave = (self.keys_octave + oct_delta).clamp(1, 7);
            self.set_status(format!(
                "Keys octave: C{}–C{}",
                self.keys_octave,
                self.keys_octave + 1
            ));
        }
        for key in released {
            if let Some(pos) = self.held_keys.iter().position(|&(k, _)| k == key) {
                let (_, note) = self.held_keys.remove(pos);
                self.engine.audition_note(t_idx, note, 0.0, false);
            }
        }
        for (key, note) in pressed {
            if !self.held_keys.iter().any(|&(k, _)| k == key) {
                self.engine.audition_note(t_idx, note, 0.85, true);
                self.held_keys.push((key, note));
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        if self.keys_mode {
            self.handle_keys_piano(ctx);
        }
        let mut actions = Vec::new();
        let mut new_view = None;
        let mut toggle_mute = false;
        let mut toggle_solo = false;
        let mut toggle_loop = false;
        ctx.input(|i| {
            if i.key_pressed(Key::Space) {
                actions.push(TransportAction::PlayToggle);
            }
            if i.key_pressed(Key::Home) {
                actions.push(TransportAction::StopAndRewind);
            }
            if i.key_pressed(Key::Num1) {
                new_view = Some(MainView::Sequencer);
            }
            if i.key_pressed(Key::Num2) {
                new_view = Some(MainView::Mixer);
            }
            if i.key_pressed(Key::Num3) {
                new_view = Some(MainView::Devices);
            }
            if i.key_pressed(Key::F1) {
                actions.push(TransportAction::Shortcuts);
            }
            if !i.modifiers.command && !self.keys_mode {
                if i.key_pressed(Key::M) {
                    toggle_mute = true;
                }
                if i.key_pressed(Key::S) {
                    toggle_solo = true;
                }
                if i.key_pressed(Key::L) {
                    toggle_loop = true;
                }
            }
            if i.modifiers.command {
                if i.key_pressed(Key::Z) {
                    if i.modifiers.shift {
                        actions.push(TransportAction::Redo);
                    } else {
                        actions.push(TransportAction::Undo);
                    }
                } else if i.key_pressed(Key::Y) {
                    actions.push(TransportAction::Redo);
                } else if i.key_pressed(Key::S) {
                    actions.push(TransportAction::Save);
                } else if i.key_pressed(Key::O) {
                    actions.push(TransportAction::Open);
                }
            }
        });
        if let Some(v) = new_view {
            self.view = v;
        }
        if toggle_loop {
            let next = !self.session.project.loop_enabled;
            self.session.apply(Command::SetLoopEnabled(next));
        }
        if let Some(tid) = self.selected_track_id {
            if toggle_mute {
                self.session
                    .apply(Command::ToggleTrackMute { track_id: tid });
            }
            if toggle_solo {
                self.session
                    .apply(Command::ToggleTrackSolo { track_id: tid });
            }
        }
        for a in actions {
            self.handle_action(a);
        }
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

        // Route live hardware MIDI input to selected track
        if let Some(tid) = self.selected_track_id {
            if let Some(t_idx) = self.session.project.tracks.iter().position(|t| t.id == tid) {
                while let Some(ev) = self.engine.try_recv_midi() {
                    match ev.event {
                        summoner_core::midi::MidiEvent::NoteOn(_, note, vel) => {
                            self.engine
                                .audition_note(t_idx, note, vel as f32 / 127.0, true);
                        }
                        summoner_core::midi::MidiEvent::NoteOff(_, note, _) => {
                            self.engine.audition_note(t_idx, note, 0.0, false);
                        }
                        _ => {}
                    }
                }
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
        ui.label(
            RichText::new("TRACKS")
                .small()
                .strong()
                .color(theme::TEXT_MUTED),
        );
        ui.add_space(4.0);

        let tracks = self.session.project.tracks.clone();
        egui::ScrollArea::vertical()
            .id_source("sidebar_tracks")
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for (idx, track) in tracks.iter().enumerate() {
                    let selected =
                        !self.device_target_master && self.selected_track_id == Some(track.id);
                    let t_col = theme::track_color(track, idx);
                    let frame_fill = if selected { theme::CARD } else { theme::PANEL };
                    let frame_stroke = Stroke::new(
                        if selected { 1.5_f32 } else { 1.0_f32 },
                        if selected { t_col } else { theme::BORDER },
                    );
                    egui::Frame::none()
                        .fill(frame_fill)
                        .stroke(frame_stroke)
                        .rounding(Rounding::same(6.0))
                        .inner_margin(egui::Margin::symmetric(6.0, 5.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (sw, sw_resp) =
                                    ui.allocate_exact_size(egui::vec2(8.0, 20.0), Sense::click());
                                ui.painter().rect_filled(sw, Rounding::same(2.0), t_col);
                                if sw_resp
                                    .on_hover_text("Click to cycle track color")
                                    .clicked()
                                {
                                    self.session
                                        .apply(Command::CycleTrackColor { track_id: track.id });
                                }

                                if self.renaming_track_id == Some(track.id) {
                                    let resp = ui.add(
                                        egui::TextEdit::singleline(&mut self.rename_buf)
                                            .desired_width(96.0),
                                    );
                                    if resp.lost_focus() {
                                        let trimmed = self.rename_buf.trim().to_string();
                                        if !trimmed.is_empty() {
                                            self.session.apply(Command::RenameTrack {
                                                track_id: track.id,
                                                name: trimmed,
                                            });
                                        }
                                        self.renaming_track_id = None;
                                    }
                                } else {
                                    let lbl = ui.add(
                                        egui::Label::new(
                                            RichText::new(&track.name).strong().color(theme::TEXT),
                                        )
                                        .truncate()
                                        .sense(Sense::click()),
                                    );
                                    if lbl.double_clicked() {
                                        self.renaming_track_id = Some(track.id);
                                        self.rename_buf = track.name.clone();
                                    } else if lbl.clicked() {
                                        self.selected_track_id = Some(track.id);
                                        self.selected_clip_idx = 0;
                                        self.device_target_master = false;
                                    }
                                }

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let s_btn = egui::Button::new(
                                            RichText::new("S").small().color(if track.soloed {
                                                theme::BG
                                            } else {
                                                theme::TEXT_MUTED
                                            }),
                                        )
                                        .fill(if track.soloed {
                                            theme::SOLO_CYAN
                                        } else {
                                            Color32::TRANSPARENT
                                        })
                                        .min_size(egui::vec2(20.0, 18.0));
                                        if ui.add(s_btn).clicked() {
                                            self.session.apply(Command::ToggleTrackSolo {
                                                track_id: track.id,
                                            });
                                        }

                                        let m_btn = egui::Button::new(
                                            RichText::new("M").small().color(if track.muted {
                                                theme::BG
                                            } else {
                                                theme::TEXT_MUTED
                                            }),
                                        )
                                        .fill(if track.muted {
                                            theme::MUTE_AMBER
                                        } else {
                                            Color32::TRANSPARENT
                                        })
                                        .min_size(egui::vec2(20.0, 18.0));
                                        if ui.add(m_btn).clicked() {
                                            self.session.apply(Command::ToggleTrackMute {
                                                track_id: track.id,
                                            });
                                        }
                                    },
                                );
                            });
                            // Compact live peak bar inside track sidebar card
                            let peak = self
                                .track_peaks
                                .get(idx)
                                .map(|(l, r)| l.max(*r))
                                .unwrap_or(0.0)
                                .clamp(0.0, 1.0);
                            let (bar_rect, _) = ui.allocate_exact_size(
                                egui::vec2(ui.available_width().max(40.0), 3.0),
                                Sense::hover(),
                            );
                            let p = ui.painter();
                            p.rect_filled(bar_rect, Rounding::same(1.0), theme::BG);
                            if peak > 0.005 {
                                let fill = egui::Rect::from_min_size(
                                    bar_rect.min,
                                    egui::vec2(bar_rect.width() * peak, bar_rect.height()),
                                );
                                p.rect_filled(fill, Rounding::same(1.0), t_col);
                            }
                        });
                    ui.add_space(4.0);
                }
            });

        ui.separator();
        ui.horizontal(|ui| {
            ui.menu_button("+ Track ▾", |ui| {
                for tpl in catalog::QUICK_TRACK_TEMPLATES {
                    if ui.button(tpl.label).clicked() {
                        self.add_track_from_template(
                            tpl.default_name.to_string(),
                            tpl.instrument.to_string(),
                        );
                        ui.close_menu();
                    }
                }
                ui.separator();
                for tpl in catalog::QUICK_RETURN_TEMPLATES {
                    if ui.button(tpl.label).clicked() {
                        self.session.apply(Command::AddReturnTrack {
                            name: tpl.default_name.to_string(),
                            effect_kind: tpl.instrument.to_string(),
                        });
                        ui.close_menu();
                    }
                }
            });
            if let Some(tid) = self.selected_track_id {
                if ui
                    .button("Dup")
                    .on_hover_text("Duplicate selected track")
                    .clicked()
                {
                    self.session
                        .apply(Command::DuplicateTrack { track_id: tid });
                }
                if ui
                    .add_enabled(
                        self.session.project.tracks.len() > 1,
                        egui::Button::new("Del"),
                    )
                    .clicked()
                {
                    self.session.apply(Command::RemoveTrack { track_id: tid });
                    self.ensure_valid_selection();
                }
            }
        });
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_shortcuts(ctx);

        let current_beat = self.current_beat();
        let is_playing = self.engine.is_playing();
        let cpu_load_pct = self.engine.cpu_load_pct();
        let transport_action = egui::TopBottomPanel::top("transport")
            .exact_height(46.0)
            .show(ctx, |ui| {
                ui.add_space(4.0);
                transport::show(
                    ui,
                    &mut self.session,
                    &mut self.view,
                    TransportState {
                        is_playing,
                        metronome_enabled: self.metronome_enabled,
                        current_beat,
                        meter_l: self.master_peaks.0,
                        meter_r: self.master_peaks.1,
                        master_lufs: self.master_lufs,
                        cpu_load_pct,
                        midi_active: self.engine.is_midi_active(),
                        keys_mode: self.keys_mode,
                        renaming_project: &mut self.renaming_project,
                        project_name_buf: &mut self.project_name_buf,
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
                        ui.label(RichText::new(text).small().color(theme::TEXT_MUTED));
                    });
            } else {
                self.status_message = None;
            }
        }

        if self.view != MainView::Mixer {
            egui::SidePanel::left("tracks")
                .exact_width(196.0)
                .resizable(false)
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
                        paint_state: &mut self.step_paint_state,
                        show_step_expr: &mut self.show_step_expr,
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
                    },
                ) {
                    match dev_action {
                        DeviceAction::AutomateParam {
                            track_id,
                            node_idx,
                            param_id,
                        } => {
                            self.selected_track_id = Some(track_id);
                            self.auto_target_key = format!("node.{node_idx}.{param_id}");
                            self.seq_mode = SeqEditMode::Automation;
                            self.view = MainView::Sequencer;
                        }
                        DeviceAction::AuditionTrack(tid) => {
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
            if prev_frame > 0 {
                fresh.seek_frame(prev_frame);
            }
            self.engine = fresh;
            self.set_status("Audio engine restarted with updated settings.");
        }

        shortcuts_modal::show(ctx, &mut self.show_shortcuts);

        if ctx.input(|i| i.pointer.any_released()) {
            self.session.end_gesture();
            self.step_paint_state = None;
        }

        self.sync_engine(ctx);
    }
}

fn sanitize_filename(name: &str) -> String {
    let out: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if out.is_empty() {
        "summoner_session".to_string()
    } else {
        out
    }
}

// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Top transport bar with File menu, Undo/Redo, 3-view switcher, metronome, and stereo meters.

use crate::catalog;
use crate::command::Command;
use crate::session::Session;
use crate::session_starter::{FactoryDemo, SessionTemplate};
use crate::theme;
use egui::{Color32, RichText, Rounding, Sense, Ui};

/// Top-level workspace view selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainView {
    Sequencer,
    Mixer,
    Devices,
}

/// Discrete actions returned by the transport bar for `App` to execute.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TransportAction {
    PlayToggle,
    StopAndRewind,
    SeekToBeat(f64),
    MetronomeToggle,
    SetMetronomeGain(f32),
    SetCountInBars(u32),
    ToggleTheme,
    TapTempo,
    ToggleKeys,
    ToggleRecord,
    AudioSettings,
    Shortcuts,
    LuaScripts,
    AssetManager,
    HistoryDoctor,
    Open,
    OpenRecent(usize),
    ReloadFromDisk,
    Save,
    SaveAs,
    ExportWav,
    ExportStems,
    ExportOptions,
    ExportMidi,
    ExportClapPlugin,
    ExportMusicXml,
    ImportMusicXml,
    ExportAaf,
    ImportAaf,
    ExportAdmBwf,
    ExportWaveformPng,
    ExportSpectrogramPng,
    ExportPianoRollPng,
    ExportLayoutPdf,
    ImportAudioClip,
    ImportMidi,
    NewSession,
    NewTemplate(SessionTemplate),
    LoadDemo(FactoryDemo),
    Undo,
    Redo,
}

/// Telemetry & transport flags passed into the top bar each frame.
pub struct TransportState<'a> {
    pub is_playing: bool,
    pub metronome_enabled: bool,
    pub metronome_gain: f32,
    pub count_in_bars: u32,
    pub theme_mode: theme::ThemeMode,
    pub current_beat: f64,
    pub meter_l: f32,
    pub meter_r: f32,
    pub master_lufs: f32,
    pub cpu_load_pct: f32,
    pub midi_active: bool,
    pub keys_mode: bool,
    pub record_armed: bool,
    pub renaming_project: &'a mut bool,
    pub project_name_buf: &'a mut String,
    pub recent_files: &'a [std::path::PathBuf],
}

/// Render the top transport bar. Returns any triggered action.
pub fn show(
    ui: &mut Ui,
    session: &mut Session,
    view: &mut MainView,
    state: TransportState<'_>,
) -> Option<TransportAction> {
    let pal = theme::palette(ui.ctx());
    let mut action = None;

    ui.horizontal(|ui| {
        // Left: File menu + Undo/Redo + Project name
        ui.menu_button(RichText::new("File").strong().color(pal.text), |ui| {
            if ui.button("New Session").clicked() {
                action = Some(TransportAction::NewSession);
                ui.close_menu();
            }
            ui.menu_button("New Template >", |ui| {
                for &tpl in SessionTemplate::ALL {
                    if ui.button(tpl.label()).clicked() {
                        action = Some(TransportAction::NewTemplate(tpl));
                        ui.close_menu();
                    }
                }
            });
            ui.menu_button("Factory Demos >", |ui| {
                for &demo in FactoryDemo::ALL {
                    if ui.button(demo.label()).clicked() {
                        action = Some(TransportAction::LoadDemo(demo));
                        ui.close_menu();
                    }
                }
            });
            if ui.button("Open...  (Ctrl+O)").clicked() {
                action = Some(TransportAction::Open);
                ui.close_menu();
            }
            if !state.recent_files.is_empty() {
                ui.menu_button("Recent >", |ui| {
                    for (ri, path) in state.recent_files.iter().enumerate() {
                        let label = path
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("session.toml");
                        if ui
                            .button(label)
                            .on_hover_text(path.display().to_string())
                            .clicked()
                        {
                            action = Some(TransportAction::OpenRecent(ri));
                            ui.close_menu();
                        }
                    }
                });
            }
            if ui
                .add_enabled(
                    session.path.is_some(),
                    egui::Button::new("Reload From Disk"),
                )
                .clicked()
            {
                action = Some(TransportAction::ReloadFromDisk);
                ui.close_menu();
            }
            ui.separator();
            if ui.button("Save  (Ctrl+S)").clicked() {
                action = Some(TransportAction::Save);
                ui.close_menu();
            }
            if ui.button("Save As...").clicked() {
                action = Some(TransportAction::SaveAs);
                ui.close_menu();
            }
            ui.separator();
            if ui.button("Export Audio / WAV...  (Ctrl+E)").clicked() {
                action = Some(TransportAction::ExportWav);
                ui.close_menu();
            }
            if ui.button("Export Stems...").clicked() {
                action = Some(TransportAction::ExportStems);
                ui.close_menu();
            }
            if ui.button("Export Options...").clicked() {
                action = Some(TransportAction::ExportOptions);
                ui.close_menu();
            }
            if ui.button("Export MIDI (.mid)...").clicked() {
                action = Some(TransportAction::ExportMidi);
                ui.close_menu();
            }
            if ui
                .button("Export CLAP Plugin...")
                .on_hover_text(
                    "Generate standalone Rust CLAP plugin crate from current session (matches summon export-clap)",
                )
                .clicked()
            {
                action = Some(TransportAction::ExportClapPlugin);
                ui.close_menu();
            }
            ui.menu_button("Export Score & Media >", |ui| {
                if ui.button("MusicXML Score (.musicxml)...").clicked() {
                    action = Some(TransportAction::ExportMusicXml);
                    ui.close_menu();
                }
                if ui.button("AAF / OMF Session (.aaf.xml)...").clicked() {
                    action = Some(TransportAction::ExportAaf);
                    ui.close_menu();
                }
                if ui
                    .button("Dolby Atmos ADM-BWF (.adm.wav)...")
                    .on_hover_text("Spatial ADM-BWF WAV export (matches summon export-adm)")
                    .clicked()
                {
                    action = Some(TransportAction::ExportAdmBwf);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Waveform Image (.png)...").clicked() {
                    action = Some(TransportAction::ExportWaveformPng);
                    ui.close_menu();
                }
                if ui.button("Spectrogram Image (.png)...").clicked() {
                    action = Some(TransportAction::ExportSpectrogramPng);
                    ui.close_menu();
                }
                if ui.button("Piano Roll Image (.png)...").clicked() {
                    action = Some(TransportAction::ExportPianoRollPng);
                    ui.close_menu();
                }
                if ui.button("Project Layout (.pdf)...").clicked() {
                    action = Some(TransportAction::ExportLayoutPdf);
                    ui.close_menu();
                }
            });
            ui.separator();
            if ui.button("Import Audio Clip...").clicked() {
                action = Some(TransportAction::ImportAudioClip);
                ui.close_menu();
            }
            if ui.button("Import MIDI (.mid)...").clicked() {
                action = Some(TransportAction::ImportMidi);
                ui.close_menu();
            }
            ui.menu_button("Import Score / AAF >", |ui| {
                if ui.button("Import MusicXML (.musicxml)...").clicked() {
                    action = Some(TransportAction::ImportMusicXml);
                    ui.close_menu();
                }
                if ui.button("Import AAF Session (.aaf.xml)...").clicked() {
                    action = Some(TransportAction::ImportAaf);
                    ui.close_menu();
                }
            });
        });

        let undo_btn = ui.add_enabled(session.can_undo(), egui::Button::new("Undo"));
        let undo_tip = if session.can_undo() {
            format!("Undo (Ctrl+Z) — {} step(s)", session.undo_count())
        } else {
            "Undo (Ctrl+Z)".to_string()
        };
        if undo_btn.on_hover_text(undo_tip).clicked() {
            action = Some(TransportAction::Undo);
        }
        let redo_btn = ui.add_enabled(session.can_redo(), egui::Button::new("Redo"));
        let redo_tip = if session.can_redo() {
            format!("Redo (Ctrl+Y) — {} step(s)", session.redo_count())
        } else {
            "Redo (Ctrl+Y)".to_string()
        };
        if redo_btn.on_hover_text(redo_tip).clicked() {
            action = Some(TransportAction::Redo);
        }

        ui.separator();
        if *state.renaming_project {
            let resp = ui.add(
                egui::TextEdit::singleline(state.project_name_buf)
                    .desired_width(130.0)
                    .hint_text("Project name"),
            );
            if resp.lost_focus() {
                let name = state.project_name_buf.trim().to_string();
                if !name.is_empty() {
                    session.apply(Command::RenameProject(name));
                }
                *state.renaming_project = false;
            }
        } else {
            let title = if session.dirty {
                format!("{} *", session.project.name)
            } else {
                session.project.name.clone()
            };
            let title_resp = ui
                .add(
                    egui::Label::new(RichText::new(title).strong().color(pal.text))
                        .sense(Sense::click()),
                )
                .on_hover_text("Double-click to rename project");
            if title_resp.double_clicked() {
                *state.renaming_project = true;
                *state.project_name_buf = session.project.name.clone();
            }
        }
        ui.menu_button(
            RichText::new("i").small().strong().color(pal.text_muted),
            |ui| {
                let bpm = session.project.transport.bpm.max(1.0);
                let total_secs = (session.total_beats() * 60.0 / bpm).round() as u64;
                let mins = total_secs / 60;
                let secs = total_secs % 60;
                let total_tracks = session.project.tracks.len();
                let buses = session
                    .project
                    .tracks
                    .iter()
                    .filter(|t| t.is_bus_track)
                    .count();
                let returns = session
                    .project
                    .tracks
                    .iter()
                    .filter(|t| t.is_return_track)
                    .count();
                let clips: usize = session
                    .project
                    .tracks
                    .iter()
                    .map(|t| t.all_sequences().len() + t.audio_clips.len())
                    .sum();
                let devices: usize = session
                    .project
                    .tracks
                    .iter()
                    .map(|t| t.nodes.len())
                    .sum::<usize>()
                    + session.project.master_nodes.len();
                ui.set_min_width(180.0);
                ui.label(RichText::new(&session.project.name).strong());
                ui.separator();
                ui.label(format!(
                    "Duration: {mins:02}:{secs:02}  ({:.0} b)",
                    session.total_beats()
                ));
                ui.label(format!(
                    "Tracks: {total_tracks} ({buses} bus, {returns} ret)"
                ));
                ui.label(format!("Clips: {clips}  |  Devices: {devices}"));
                ui.label(format!(
                    "Auto Lanes: {}  |  Macros: {}",
                    session.project.automation_lanes.len(),
                    session.project.macro_bindings.len()
                ));
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Rate:").small().color(pal.text_muted));
                    for (sr, lbl) in [(44_100u32, "44.1k"), (48_000, "48k"), (96_000, "96k")] {
                        if ui
                            .selectable_label(session.project.transport.sample_rate == sr, lbl)
                            .clicked()
                        {
                            session.apply(Command::SetSampleRate(sr));
                        }
                    }
                    ui.label(
                        RichText::new(format!("|  {}", session.project.transport.time_signature))
                            .small()
                            .color(pal.text_muted),
                    );
                });
                ui.separator();
                if ui.button("History & Project Doctor (F4)...").clicked() {
                    action = Some(TransportAction::HistoryDoctor);
                    ui.close_menu();
                }
                ui.separator();
                ui.label(
                    RichText::new("Metadata")
                        .small()
                        .strong()
                        .color(pal.text_muted),
                );
                let meta = session.project.meta.clone().unwrap_or_default();
                let mut genre = meta.genre.clone().unwrap_or_default();
                let mut key = meta.key.clone().unwrap_or_default();
                let mut notes = meta.notes.clone().unwrap_or_default();
                let mut tags = meta.tags.clone();
                let mut meta_dirty = false;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Genre").small().color(pal.text_muted));
                    if ui
                        .add(egui::TextEdit::singleline(&mut genre).desired_width(130.0))
                        .changed()
                    {
                        meta_dirty = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Key  ").small().color(pal.text_muted));
                    if ui
                        .add(egui::TextEdit::singleline(&mut key).desired_width(130.0))
                        .changed()
                    {
                        meta_dirty = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Notes").small().color(pal.text_muted));
                    if ui
                        .add(egui::TextEdit::singleline(&mut notes).desired_width(130.0))
                        .changed()
                    {
                        meta_dirty = true;
                    }
                });
                if !tags.is_empty() {
                    let mut remove_idx: Option<usize> = None;
                    ui.horizontal_wrapped(|ui| {
                        for (idx, tag) in tags.iter().enumerate() {
                            if ui
                                .small_button(format!("{tag} ×"))
                                .on_hover_text("Remove tag")
                                .clicked()
                            {
                                remove_idx = Some(idx);
                            }
                        }
                    });
                    if let Some(idx) = remove_idx {
                        tags.remove(idx);
                        meta_dirty = true;
                    }
                }
                let tag_buf_id = egui::Id::new("project_meta_new_tag");
                let mut tag_buf: String = ui
                    .data_mut(|d| d.get_temp::<String>(tag_buf_id))
                    .unwrap_or_default();
                ui.horizontal(|ui| {
                    let te = ui.add(
                        egui::TextEdit::singleline(&mut tag_buf)
                            .desired_width(105.0)
                            .hint_text("+ Tag"),
                    );
                    let enter_pressed =
                        te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let add_clicked = ui.small_button("+").on_hover_text("Add tag").clicked();
                    if (enter_pressed || add_clicked) && !tag_buf.trim().is_empty() {
                        tags.push(tag_buf.trim().to_string());
                        tag_buf.clear();
                        meta_dirty = true;
                    }
                });
                ui.data_mut(|d| d.insert_temp(tag_buf_id, tag_buf));
                if meta_dirty {
                    session.apply(Command::SetProjectMetadata {
                        genre: Some(genre),
                        key: Some(key),
                        tags,
                        notes: Some(notes),
                    });
                }
            },
        )
        .response
        .on_hover_text("Project info & stats");

        ui.separator();

        // Center: Prominent 3-tab view switcher
        for (target, label, key_hint) in [
            (MainView::Sequencer, "Sequencer", "1"),
            (MainView::Mixer, "Mixer", "2"),
            (MainView::Devices, "Devices", "3"),
        ] {
            let active = *view == target;
            let fill = if active { pal.accent } else { pal.surface };
            let text_col = if active { pal.on_accent } else { pal.text };
            let btn = egui::Button::new(RichText::new(label).strong().color(text_col))
                .fill(fill)
                .min_size(egui::vec2(88.0, 26.0));
            if ui
                .add(btn)
                .on_hover_text(format!("{label} view ({key_hint})"))
                .clicked()
            {
                *view = target;
            }
        }

        // Right of Row 1: Theme, Shortcuts, Audio settings, MIDI badge
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let theme_icon = match state.theme_mode {
                theme::ThemeMode::Dark => "Light",
                theme::ThemeMode::Light => "Dark",
            };
            if ui
                .add(
                    egui::Button::new(RichText::new(theme_icon).small())
                        .min_size(egui::vec2(40.0, 24.0)),
                )
                .on_hover_text("Toggle Dark / Light theme")
                .clicked()
            {
                action = Some(TransportAction::ToggleTheme);
            }
            if ui
                .add(egui::Button::new("?").min_size(egui::vec2(24.0, 24.0)))
                .on_hover_text("Shortcuts & tips (F1)")
                .clicked()
            {
                action = Some(TransportAction::Shortcuts);
            }
            if ui
                .add(
                    egui::Button::new(RichText::new("Audio").small())
                        .min_size(egui::vec2(44.0, 24.0)),
                )
                .on_hover_text("Audio device & buffer settings")
                .clicked()
            {
                action = Some(TransportAction::AudioSettings);
            }
            if ui
                .add(
                    egui::Button::new(RichText::new("Scripts").small())
                        .min_size(egui::vec2(48.0, 24.0)),
                )
                .on_hover_text("Lua scripts & automation editor (F2)")
                .clicked()
            {
                action = Some(TransportAction::LuaScripts);
            }
            if ui
                .add(
                    egui::Button::new(RichText::new("History").small())
                        .min_size(egui::vec2(46.0, 24.0)),
                )
                .on_hover_text("Git session history, branches & project doctor (F4)")
                .clicked()
            {
                action = Some(TransportAction::HistoryDoctor);
            }
            if ui
                .add(
                    egui::Button::new(RichText::new("Assets").small())
                        .min_size(egui::vec2(44.0, 24.0)),
                )
                .on_hover_text("Sample packs & project assets manager (F3)")
                .clicked()
            {
                action = Some(TransportAction::AssetManager);
            }
            if state.midi_active {
                ui.label(RichText::new("MIDI").small().strong().color(pal.play_green))
                    .on_hover_text("Hardware MIDI input active");
            }
        });
    });

    ui.add_space(2.0);

    // Row 2: Transport deck (Rewind, Play, Rec, Keys, Loop, Click, LCD Bar:Beat, BPM, Tap, Sig, LED Meter)
    ui.horizontal(|ui| {
        if ui
            .add(egui::Button::new("|<").min_size(egui::vec2(28.0, 24.0)))
            .on_hover_text("Stop and rewind")
            .clicked()
        {
            action = Some(TransportAction::StopAndRewind);
        }

        let play_label = if state.is_playing { "Stop" } else { "Play" };
        let play_fill = if state.is_playing {
            pal.play_green
        } else {
            pal.card
        };
        let play_text = if state.is_playing {
            pal.on_accent
        } else {
            pal.text
        };
        let play_btn = egui::Button::new(RichText::new(play_label).strong().color(play_text))
            .fill(play_fill)
            .min_size(egui::vec2(62.0, 24.0));
        if ui
            .add(play_btn)
            .on_hover_text("Play / Stop (Space)")
            .clicked()
        {
            action = Some(TransportAction::PlayToggle);
        }

        let rec_btn = egui::Button::new(RichText::new("Rec").small().strong().color(
            if state.record_armed {
                pal.on_accent
            } else {
                Color32::from_rgb(0xef, 0x44, 0x44)
            },
        ))
        .fill(if state.record_armed {
            Color32::from_rgb(0xef, 0x44, 0x44)
        } else {
            pal.surface
        })
        .min_size(egui::vec2(42.0, 24.0));
        if ui
            .add(rec_btn)
            .on_hover_text("Arm live overdub recording into selected clip (R)")
            .clicked()
        {
            action = Some(TransportAction::ToggleRecord);
        }

        let keys_btn = egui::Button::new(RichText::new("Keys").small().color(if state.keys_mode {
            pal.on_accent
        } else {
            pal.text
        }))
        .fill(if state.keys_mode {
            pal.accent
        } else {
            pal.surface
        })
        .min_size(egui::vec2(40.0, 24.0));
        if ui
            .add(keys_btn)
            .on_hover_text("Computer keyboard piano (A-K, Z/X octave)")
            .clicked()
        {
            action = Some(TransportAction::ToggleKeys);
        }

        ui.separator();

        let loop_on = session.project.loop_enabled;
        let loop_btn = egui::Button::new(RichText::new("Loop").color(if loop_on {
            pal.on_accent
        } else {
            pal.text
        }))
        .fill(if loop_on { pal.accent } else { pal.surface });
        if ui.add(loop_btn).clicked() {
            session.apply(Command::SetLoopEnabled(!loop_on));
        }

        let has_punch =
            session.project.punch_in_beat.is_some() || session.project.punch_out_beat.is_some();
        let has_loc =
            session.project.locator_a_beat.is_some() || session.project.locator_b_beat.is_some();
        let loc_lbl = if has_punch {
            RichText::new("Loc/Punch*")
                .small()
                .strong()
                .color(Color32::from_rgb(0xef, 0x44, 0x44))
        } else if has_loc {
            RichText::new("Loc/Punch").small().color(pal.solo_cyan)
        } else {
            RichText::new("Loc/Punch").small().color(pal.text)
        };
        ui.menu_button(loc_lbl, |ui| {
            let q_beat = (state.current_beat.max(0.0) * 4.0).round() / 4.0;
            let loc_a = session.project.locator_a_beat;
            let loc_b = session.project.locator_b_beat;
            ui.label(RichText::new("Locators A / B").small().strong());
            ui.horizontal(|ui| {
                if ui.small_button("Set A").clicked() {
                    session.apply(Command::SetLocators {
                        locator_a: Some(q_beat),
                        locator_b: loc_b,
                    });
                }
                if ui
                    .add_enabled(loc_a.is_some(), egui::Button::new("Go A").small())
                    .clicked()
                {
                    if let Some(a) = loc_a {
                        action = Some(TransportAction::SeekToBeat(a));
                    }
                    ui.close_menu();
                }
                if let Some(a) = loc_a {
                    ui.label(RichText::new(format!("{a:.2}b")).monospace().small());
                }
            });
            ui.horizontal(|ui| {
                if ui.small_button("Set B").clicked() {
                    session.apply(Command::SetLocators {
                        locator_a: loc_a,
                        locator_b: Some(q_beat),
                    });
                }
                if ui
                    .add_enabled(loc_b.is_some(), egui::Button::new("Go B").small())
                    .clicked()
                {
                    if let Some(b) = loc_b {
                        action = Some(TransportAction::SeekToBeat(b));
                    }
                    ui.close_menu();
                }
                if let Some(b) = loc_b {
                    ui.label(RichText::new(format!("{b:.2}b")).monospace().small());
                }
            });
            ui.horizontal(|ui| {
                if let (Some(a), Some(b)) = (loc_a, loc_b) {
                    if b > a && ui.small_button("Loop A..B").clicked() {
                        session.apply(Command::SetLoopRange { start: a, end: b });
                        session.apply(Command::SetLoopEnabled(true));
                    }
                }
                if has_loc && ui.small_button("Clear A/B").clicked() {
                    session.apply(Command::SetLocators {
                        locator_a: None,
                        locator_b: None,
                    });
                }
            });
            ui.separator();
            let punch_in = session.project.punch_in_beat;
            let punch_out = session.project.punch_out_beat;
            ui.label(
                RichText::new("Punch In / Out (Overdub Gate)")
                    .small()
                    .strong(),
            );
            ui.horizontal(|ui| {
                if ui.small_button("In Here").clicked() {
                    session.apply(Command::SetPunchRange {
                        punch_in: Some(q_beat),
                        punch_out,
                    });
                }
                if ui.small_button("Out Here").clicked() {
                    session.apply(Command::SetPunchRange {
                        punch_in,
                        punch_out: Some(q_beat),
                    });
                }
                if ui.small_button("= Loop").clicked() {
                    session.apply(Command::SetPunchRange {
                        punch_in: Some(session.project.loop_start_beat),
                        punch_out: Some(session.project.loop_end_beat),
                    });
                }
                if has_punch && ui.small_button("Clear").clicked() {
                    session.apply(Command::SetPunchRange {
                        punch_in: None,
                        punch_out: None,
                    });
                }
            });
            if punch_in.is_some() || punch_out.is_some() {
                ui.horizontal(|ui| {
                    let mut pi = punch_in.unwrap_or(0.0);
                    let mut po = punch_out.unwrap_or((pi + 4.0).max(4.0));
                    let pi_r = ui.add(
                        egui::DragValue::new(&mut pi)
                            .range(0.0..=512.0)
                            .speed(0.5)
                            .prefix("In ")
                            .suffix("b"),
                    );
                    let po_r = ui.add(
                        egui::DragValue::new(&mut po)
                            .range(0.25..=512.0)
                            .speed(0.5)
                            .prefix("Out ")
                            .suffix("b"),
                    );
                    if pi_r.changed() || po_r.changed() {
                        session.apply(Command::SetPunchRange {
                            punch_in: Some(pi),
                            punch_out: Some(po),
                        });
                    }
                });
            }
        });

        let click_label = match state.count_in_bars {
            0 => "Click",
            1 => "Click (1b)",
            _ => "Click (2b)",
        };
        let click_btn = egui::Button::new(RichText::new(click_label).color(
            if state.metronome_enabled {
                pal.on_accent
            } else {
                pal.text
            },
        ))
        .fill(if state.metronome_enabled {
            pal.accent
        } else {
            pal.surface
        });
        if ui
            .add(click_btn)
            .on_hover_text("Toggle metronome click")
            .clicked()
        {
            action = Some(TransportAction::MetronomeToggle);
        }
        ui.menu_button("v", |ui| {
            ui.set_min_width(150.0);
            let mut gain_pct = state.metronome_gain * 100.0;
            if ui
                .add(
                    egui::Slider::new(&mut gain_pct, 0.0..=150.0)
                        .fixed_decimals(0)
                        .text("Gain")
                        .suffix("%"),
                )
                .changed()
            {
                action = Some(TransportAction::SetMetronomeGain(gain_pct / 100.0));
            }
            ui.separator();
            ui.label(RichText::new("Count-In (click preroll)").small());
            ui.horizontal(|ui| {
                for (bars, lbl) in [(0u32, "Off"), (1, "1b"), (2, "2b")] {
                    if ui
                        .selectable_label(state.count_in_bars == bars, lbl)
                        .on_hover_text("Play N bars of click overlay when starting playback")
                        .clicked()
                    {
                        action = Some(TransportAction::SetCountInBars(bars));
                    }
                }
            });
        })
        .response
        .on_hover_text("Metronome gain & count-in");

        ui.separator();

        let bpb = catalog::beats_per_bar(&session.project.transport.time_signature).max(0.5);
        let bar = (state.current_beat.max(0.0) / bpb).floor() as i64 + 1;
        let beat_in_bar = (state.current_beat.max(0.0) % bpb) + 1.0;
        // Recessed hardware LCD/LED position readout
        egui::Frame::none()
            .fill(Color32::from_rgb(10, 14, 18))
            .stroke(egui::Stroke::new(
                1.0_f32,
                if state.is_playing {
                    pal.play_green
                } else {
                    pal.border
                },
            ))
            .rounding(Rounding::same(4.0))
            .inner_margin(egui::Margin::symmetric(8.0, 2.0))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(format!("{bar:02}:{beat_in_bar:03.1}"))
                        .monospace()
                        .strong()
                        .color(if state.is_playing {
                            pal.play_green
                        } else {
                            pal.solo_cyan
                        }),
                );
            });

        let mut bpm = session.project.transport.bpm;
        let resp = ui.add(
            egui::DragValue::new(&mut bpm)
                .range(20.0..=300.0)
                .speed(0.5)
                .suffix(" BPM")
                .fixed_decimals(1),
        );
        if resp.changed() {
            session.apply(Command::SetBpm(bpm));
        }
        if ui
            .small_button("Tap")
            .on_hover_text("Tap tempo (click repeatedly)")
            .clicked()
        {
            action = Some(TransportAction::TapTempo);
        }

        let sig_now = session.project.transport.time_signature.clone();
        egui::ComboBox::from_id_source("transport_time_sig")
            .selected_text(&sig_now)
            .width(46.0)
            .show_ui(ui, |ui| {
                for &sig in catalog::TIME_SIGNATURES {
                    if ui.selectable_label(sig_now == sig, sig).clicked() {
                        session.apply(Command::SetTimeSignature(sig.to_string()));
                    }
                }
            });

        // Right-aligned live stereo LED meter
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let peak_max = state.meter_l.max(state.meter_r);
            let peak_db = if peak_max <= 0.0001 {
                "-inf".to_string()
            } else {
                format!("{:+.1}", 20.0 * peak_max.log10())
            };
            let lufs_str = if state.master_lufs <= -69.5 {
                "-inf".to_string()
            } else {
                format!("{:.1}", state.master_lufs)
            };
            let meter_resp = draw_stereo_meter(ui, state.meter_l, state.meter_r, 128.0, 16.0);
            let k_info = if let Some(ks) =
                catalog::parse_k_system_scale(session.project.k_system_scale.as_deref())
            {
                let label = session.project.k_system_scale.as_deref().unwrap_or("K");
                if state.master_lufs <= -69.5 {
                    format!("  |  {label}: -inf dBr")
                } else {
                    let hr = catalog::k_system_headroom(state.master_lufs, ks);
                    format!("  |  {label}: {hr:+.1} dBr")
                }
            } else {
                String::new()
            };
            meter_resp.on_hover_text(format!(
                "Peak: {peak_db} dB  |  {lufs_str} LUFS{k_info}  |  CPU: {:.1}%",
                state.cpu_load_pct
            ));
        });
    });

    action
}

fn draw_stereo_meter(
    ui: &mut Ui,
    peak_l: f32,
    peak_r: f32,
    width: f32,
    height: f32,
) -> egui::Response {
    let pal = theme::palette(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    let p = ui.painter();
    // Recessed dark LED trough
    p.rect_filled(rect, Rounding::same(3.5), Color32::from_rgb(8, 11, 15));
    p.rect_stroke(
        rect,
        Rounding::same(3.5),
        egui::Stroke::new(
            1.0_f32,
            if peak_l >= 0.99 || peak_r >= 0.99 {
                pal.meter_red
            } else {
                pal.border
            },
        ),
    );

    const SEGS: usize = 16;
    let gap = 1.5_f32;
    let bar_h = ((rect.height() - 5.0) * 0.5).max(3.0);
    let seg_w = ((rect.width() - 4.0 - gap * (SEGS as f32 - 1.0)) / SEGS as f32).max(2.0);
    for (ch, peak) in [peak_l, peak_r].into_iter().enumerate() {
        let clamped = peak.clamp(0.0, 1.0);
        let active = (clamped * SEGS as f32).ceil() as usize;
        let y = rect.top() + 2.0 + ch as f32 * (bar_h + 1.0);
        for s in 0..SEGS {
            let x = rect.left() + 2.0 + s as f32 * (seg_w + gap);
            let srect = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(seg_w, bar_h));
            if s < active {
                let frac = (s + 1) as f32 / SEGS as f32;
                let col = if frac > 0.88 {
                    pal.meter_red
                } else if frac > 0.68 {
                    pal.meter_yellow
                } else {
                    pal.meter_green
                };
                p.rect_filled(
                    srect.expand(0.6),
                    Rounding::same(1.5),
                    Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 55),
                );
                p.rect_filled(srect, Rounding::same(1.0), col);
            } else {
                p.rect_filled(
                    srect,
                    Rounding::same(1.0),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 16),
                );
            }
        }
    }
    resp
}

// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Keyboard shortcuts, laptop-piano input, and filename sanitization separated from `app.rs`.

use crate::app::App;
use crate::command::Command;
use crate::transport::{MainView, TransportAction};
use egui::Key;

impl App {
    pub(super) fn handle_keys_piano(&mut self, ctx: &egui::Context) {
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
                let played = {
                    let tr = &self.session.project.tracks[t_idx];
                    if tr.scale_lock {
                        crate::catalog::snap_note_to_scale(
                            note as f64,
                            tr.root_note,
                            &tr.scale_type,
                        )
                        .round()
                        .clamp(0.0, 127.0) as u8
                    } else {
                        note
                    }
                };
                self.engine.audition_note(t_idx, played, 0.85, true);
                self.held_keys.push((key, played));
                if self.record_armed && self.engine.is_playing() {
                    let beat = self.current_beat();
                    crate::session_clips::record_live_note_into_clip(
                        &mut self.session,
                        tid,
                        self.selected_clip_idx,
                        beat,
                        played,
                        0.85,
                    );
                }
            }
        }
    }

    pub(super) fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.show_audio_settings = false;
            self.show_shortcuts = false;
            self.show_export_options = false;
            self.show_lua_scripts = false;
            self.show_asset_manager = false;
            self.show_history_doctor = false;
            if let Some(id) = ctx.memory(|m| m.focused()) {
                ctx.memory_mut(|m| m.surrender_focus(id));
            }
        }
        if ctx.wants_keyboard_input() {
            return;
        }
        if self.keys_mode {
            self.handle_keys_piano(ctx);
        }
        let mut actions = Vec::new();
        let mut new_view = None;
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Tab)) {
            new_view = Some(match self.view {
                MainView::Sequencer => MainView::Mixer,
                MainView::Mixer => MainView::Devices,
                MainView::Devices => MainView::Sequencer,
            });
        }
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
            if i.key_pressed(Key::F2) {
                actions.push(TransportAction::LuaScripts);
            }
            if i.key_pressed(Key::F3) {
                actions.push(TransportAction::AssetManager);
            }
            if i.key_pressed(Key::F4) {
                actions.push(TransportAction::HistoryDoctor);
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
                if i.key_pressed(Key::R) {
                    actions.push(TransportAction::ToggleRecord);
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
                    if i.modifiers.shift {
                        actions.push(TransportAction::SaveAs);
                    } else {
                        actions.push(TransportAction::Save);
                    }
                } else if i.key_pressed(Key::O) {
                    actions.push(TransportAction::Open);
                } else if i.key_pressed(Key::N) {
                    actions.push(TransportAction::NewSession);
                } else if i.key_pressed(Key::E) {
                    actions.push(TransportAction::ExportWav);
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
}

pub(super) fn sanitize_filename(name: &str) -> String {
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

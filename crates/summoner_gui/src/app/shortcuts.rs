use super::*;

impl SummonerApp {
    pub(super) fn handle_frame_prelude_and_shortcuts(&mut self, ctx: &egui::Context) {
        if self.high_contrast_mode {
            crate::theme::apply_high_contrast_theme(ctx, self.font_size);
        } else {
            match self.colorblind_mode {
                crate::views::theme_customizer::ColorblindMode::Protanopia => {
                    crate::theme::apply_protanopia_theme(ctx, self.font_size);
                }
                crate::views::theme_customizer::ColorblindMode::Deuteranopia => {
                    crate::theme::apply_deuteranopia_theme(ctx, self.font_size);
                }
                crate::views::theme_customizer::ColorblindMode::Tritanopia => {
                    crate::theme::apply_tritanopia_theme(ctx, self.font_size);
                }
                crate::views::theme_customizer::ColorblindMode::None => {
                    if self.dark_theme {
                        crate::theme::apply_summoner_theme(ctx, self.font_size);
                    } else {
                        crate::theme::apply_light_theme(ctx, self.font_size);
                    }
                }
            }
        }
        if (self.ui_scale - 1.0).abs() > 0.001 {
            crate::theme::set_ui_scale(ctx, self.ui_scale);
        }

        if self.reduce_motion {
            ctx.style_mut(|s| s.animation_time = 0.0);
        } else {
            ctx.style_mut(|s| s.animation_time = 0.15);
        }

        // Handle dropped files (step 320)
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for file in dropped {
            if let Some(path) = file.path {
                if path.extension().is_some_and(|e| e == "toml") {
                    self.load_session_from_path(path);
                } else if path.extension().is_some_and(|e| e == "wav" || e == "flac") {
                    let id = path
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| "asset".to_string());
                    self.project
                        .assets
                        .push(summoner_project::schema::AssetConfig {
                            id,
                            hash: "dropped_hash".to_string(),
                            path: path.to_string_lossy().to_string(),
                            auto_slice: false,
                            slice_threshold: 0.15,
                        });
                    self.status_message = Some(format!("Added asset: {}", path.display()));
                }
            }
        }

        // Dynamically update window title with project name & BPM
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
            "Summoner -- {} @ {:.1} BPM",
            self.project.name, self.project.transport.bpm
        )));

        let is_ctrl = ctx.input(|i| i.modifiers.command || i.modifiers.ctrl);
        let is_shift = ctx.input(|i| i.modifiers.shift);

        // Ctrl+K / Cmd+K Command Palette hotkey
        if is_ctrl && ctx.input(|i| i.key_pressed(egui::Key::K)) {
            self.command_palette.open();
        }

        // T hotkey Tap Tempo (Step 578)
        if !is_ctrl && !ctx.wants_keyboard_input() && ctx.input(|i| i.key_pressed(egui::Key::T)) {
            self.tap_tempo();
        }

        // Ctrl+B Patch Browser hotkey (Step 465)
        if is_ctrl && ctx.input(|i| i.key_pressed(egui::Key::B)) {
            self.show_patch_browser = !self.show_patch_browser;
        }

        // Ctrl+S Save Session hotkey
        if is_ctrl && ctx.input(|i| i.key_pressed(egui::Key::S)) {
            self.save_session();
        }

        // Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y Undo and Redo
        // PianoRoll handles its own local pattern undo/redo stack to avoid double-undoing.
        let in_piano_roll = matches!(self.current_view, ViewMode::PianoRoll(_));
        if !in_piano_roll && is_ctrl && ctx.input(|i| i.key_pressed(egui::Key::Z)) {
            if is_shift {
                self.handle_redo();
            } else {
                self.handle_undo();
            }
        }
        if !in_piano_roll && is_ctrl && ctx.input(|i| i.key_pressed(egui::Key::Y)) {
            self.handle_redo();
        }

        // Ctrl+Shift+E Stems Export hotkey
        if is_ctrl && is_shift && ctx.input(|i| i.key_pressed(egui::Key::E)) {
            self.current_view = ViewMode::ModernStudio;
            self.award_winning_view.open_stems_export_modal();
        }

        let wants_kb = ctx.wants_keyboard_input();

        // --- Tier 33 Keyboard Shortcuts (Steps 801-819) ---
        // 801. S key on selected track: toggle solo
        if !wants_kb && !is_ctrl && !is_shift && ctx.input(|i| i.key_pressed(egui::Key::S)) {
            let selected_id = self.selected_track_id;
            if let Some(tid) = selected_id {
                if let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == tid) {
                    track.soloed = !track.soloed;
                    self.status_message = Some(format!(
                        "Track '{}' solo: {}",
                        track.name,
                        if track.soloed { "ON" } else { "OFF" }
                    ));
                }
            }
        }

        // 802. M key on selected track: toggle mute
        if !wants_kb && !is_ctrl && !is_shift && ctx.input(|i| i.key_pressed(egui::Key::M)) {
            let selected_id = self.selected_track_id;
            if let Some(tid) = selected_id {
                if let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == tid) {
                    track.muted = !track.muted;
                    self.status_message = Some(format!(
                        "Track '{}' mute: {}",
                        track.name,
                        if track.muted { "ON" } else { "OFF" }
                    ));
                }
            }
        }

        // 803. R key on selected track: toggle record arm
        if !wants_kb && !is_ctrl && !is_shift && ctx.input(|i| i.key_pressed(egui::Key::R)) {
            let selected_id = self.selected_track_id;
            if let Some(tid) = selected_id {
                if let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == tid) {
                    track.record_armed = !track.record_armed;
                    self.status_message = Some(format!(
                        "Track '{}' record arm: {}",
                        track.name,
                        if track.record_armed {
                            "ARMED"
                        } else {
                            "DISARMED"
                        }
                    ));
                }
            }
        }

        // 804. Up/Down arrow keys: adjust selected track gain (+/- 0.05)
        if !wants_kb && !is_ctrl && !is_shift && ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
            let selected_id = self.selected_track_id;
            if let Some(tid) = selected_id {
                if let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == tid) {
                    track.gain = (track.gain + 0.05).min(2.0);
                    self.status_message =
                        Some(format!("Track '{}' gain: {:.2}", track.name, track.gain));
                }
            }
        }
        if !wants_kb && !is_ctrl && !is_shift && ctx.input(|i| i.key_pressed(egui::Key::ArrowDown))
        {
            let selected_id = self.selected_track_id;
            if let Some(tid) = selected_id {
                if let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == tid) {
                    track.gain = (track.gain - 0.05).max(0.0);
                    self.status_message =
                        Some(format!("Track '{}' gain: {:.2}", track.name, track.gain));
                }
            }
        }

        // 805. Tab / Shift+Tab: cycle track selection
        if !wants_kb
            && !is_ctrl
            && ctx.input(|i| i.key_pressed(egui::Key::Tab))
            && !self.project.tracks.is_empty()
        {
            let current_idx = self
                .project
                .tracks
                .iter()
                .position(|t| Some(t.id) == self.selected_track_id)
                .unwrap_or(0);
            let next_idx = if is_shift {
                if current_idx == 0 {
                    self.project.tracks.len() - 1
                } else {
                    current_idx - 1
                }
            } else {
                (current_idx + 1) % self.project.tracks.len()
            };
            let new_id = self.project.tracks[next_idx].id;
            self.selected_track_id = Some(new_id);
            self.status_message = Some(format!(
                "Selected track: {}",
                self.project.tracks[next_idx].name
            ));
        }

        // 806. Ctrl+0: reset zoom
        if is_ctrl && !is_shift && ctx.input(|i| i.key_pressed(egui::Key::Num0)) {
            self.pixels_per_beat = 40.0;
            self.node_graph_state.zoom = 1.0;
            self.status_message = Some("Zoom reset to default".to_string());
        }

        // 807. Ctrl+Shift+R: render WAV
        if is_ctrl && is_shift && ctx.input(|i| i.key_pressed(egui::Key::R)) {
            self.export_wav();
        }

        // 809. Ctrl+T: add new track
        if is_ctrl && !is_shift && ctx.input(|i| i.key_pressed(egui::Key::T)) {
            let next_id = self.project.tracks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            let name = format!("Track {}", next_id);
            self.project
                .tracks
                .push(summoner_project::schema::TrackConfig {
                    id: next_id,
                    name: name.clone(),
                    channels: 2,
                    gain: 1.0,
                    pan: 0.0,
                    muted: false,
                    soloed: false,
                    send_level: 0.0,
                    nodes: Vec::new(),
                    sequence: None,
                    clips: Vec::new(),
                    connections: Vec::new(),
                    tuning_edo: None,
                    tuning_root_hz: None,
                    tuning_scl_path: None,
                    record_armed: false,
                    send_to_master: true,
                    ..Default::default()
                });
            self.selected_track_id = Some(next_id);
            self.oscilloscope_buffers
                .insert(next_id, Arc::new(Oscilloscope::new()));
            self.status_message = Some(format!("Added new track: {}", name));
        }

        // 810. Ctrl+Delete: delete selected track
        if is_ctrl && ctx.input(|i| i.key_pressed(egui::Key::Delete)) {
            if self.project.tracks.len() > 1 {
                if let Some(tid) = self.selected_track_id {
                    if let Some(idx) = self.project.tracks.iter().position(|t| t.id == tid) {
                        let removed = self.project.tracks.remove(idx);
                        self.oscilloscope_buffers.remove(&tid);
                        let next_idx = idx.min(self.project.tracks.len().saturating_sub(1));
                        self.selected_track_id = self.project.tracks.get(next_idx).map(|t| t.id);
                        self.status_message = Some(format!("Deleted track: {}", removed.name));
                    }
                }
            } else {
                self.status_message = Some("Cannot delete the only track".to_string());
            }
        }

        // 811. Ctrl+Shift+D: duplicate selected track
        if is_ctrl && is_shift && ctx.input(|i| i.key_pressed(egui::Key::D)) {
            if let Some(tid) = self.selected_track_id {
                if let Some(track) = self.project.tracks.iter().find(|t| t.id == tid).cloned() {
                    let next_id = self.project.tracks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
                    let mut dup = track;
                    dup.id = next_id;
                    dup.name = format!("{} (Copy)", dup.name);
                    self.project.tracks.push(dup.clone());
                    self.selected_track_id = Some(next_id);
                    self.oscilloscope_buffers
                        .insert(next_id, Arc::new(Oscilloscope::new()));
                    self.status_message = Some(format!("Duplicated track: {}", dup.name));
                }
            }
        }

        // 812. Ctrl+Up / Ctrl+Down: move selected track up/down
        if is_ctrl && ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
            if let Some(tid) = self.selected_track_id {
                if let Some(idx) = self.project.tracks.iter().position(|t| t.id == tid) {
                    if idx > 0 {
                        self.project.tracks.swap(idx, idx - 1);
                        self.status_message = Some("Moved track up".to_string());
                    }
                }
            }
        }
        if is_ctrl && ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
            if let Some(tid) = self.selected_track_id {
                if let Some(idx) = self.project.tracks.iter().position(|t| t.id == tid) {
                    if idx + 1 < self.project.tracks.len() {
                        self.project.tracks.swap(idx, idx + 1);
                        self.status_message = Some("Moved track down".to_string());
                    }
                }
            }
        }

        // 813. L key: toggle loop
        if !wants_kb && !is_ctrl && !is_shift && ctx.input(|i| i.key_pressed(egui::Key::L)) {
            self.project.loop_enabled = !self.project.loop_enabled;
            self.status_message = Some(format!(
                "Looping: {}",
                if self.project.loop_enabled {
                    "Enabled"
                } else {
                    "Disabled"
                }
            ));
        }

        // 814. Ctrl+[ and Ctrl+]: set loop start and loop end
        if is_ctrl && ctx.input(|i| i.key_pressed(egui::Key::OpenBracket)) {
            self.project.loop_start_beat = self.playhead_beat;
            self.status_message = Some(format!("Loop start set to beat {:.2}", self.playhead_beat));
        }
        if is_ctrl && ctx.input(|i| i.key_pressed(egui::Key::CloseBracket)) {
            self.project.loop_end_beat = self.playhead_beat;
            self.status_message = Some(format!("Loop end set to beat {:.2}", self.playhead_beat));
        }

        // 815. Home and End keys: jump to song start or end
        if !wants_kb && ctx.input(|i| i.key_pressed(egui::Key::Home)) {
            self.playhead_beat = 0.0;
            self.current_beat = 0.0;
            self.status_message = Some("Jumped to song start".to_string());
        }
        if !wants_kb && ctx.input(|i| i.key_pressed(egui::Key::End)) {
            let max_beat = self
                .project
                .tracks
                .iter()
                .flat_map(|t| t.clips.iter())
                .map(|c| c.start_beat + c.steps.len() as f64 * 0.25)
                .fold(16.0f64, f64::max);
            self.playhead_beat = max_beat;
            self.current_beat = max_beat;
            self.status_message = Some(format!("Jumped to song end (beat {:.1})", max_beat));
        }

        // 816. Ctrl+G: Go to bar number modal
        if is_ctrl && !is_shift && ctx.input(|i| i.key_pressed(egui::Key::G)) {
            self.show_go_to_bar_modal = !self.show_go_to_bar_modal;
        }

        // 817. Ctrl+Shift+H: toggle half speed playback
        if is_ctrl && is_shift && ctx.input(|i| i.key_pressed(egui::Key::H)) {
            self.half_speed_playback = !self.half_speed_playback;
            self.status_message = Some(format!(
                "Half-speed playback: {}",
                if self.half_speed_playback {
                    "ON"
                } else {
                    "OFF"
                }
            ));
        }

        // 818. Ctrl+Shift+M: toggle metronome click
        if is_ctrl && is_shift && ctx.input(|i| i.key_pressed(egui::Key::M)) {
            self.metronome_enabled = !self.metronome_enabled;
            if let Some(ref engine) = self.audio_engine {
                engine.set_metronome_enabled(self.metronome_enabled);
            }
            self.status_message = Some(format!(
                "Metronome: {}",
                if self.metronome_enabled { "ON" } else { "OFF" }
            ));
        }

        // 819. Ctrl+Shift+K: toggle virtual MIDI keyboard input panel
        if is_ctrl && is_shift && ctx.input(|i| i.key_pressed(egui::Key::K)) {
            self.show_virtual_keyboard = !self.show_virtual_keyboard;
            self.status_message = Some(format!(
                "Virtual Keyboard: {}",
                if self.show_virtual_keyboard {
                    "Shown"
                } else {
                    "Hidden"
                }
            ));
        }

        // Ctrl+,: Toggle Preferences Window
        if is_ctrl && ctx.input(|i| i.key_pressed(egui::Key::Comma)) {
            self.show_preferences_window = !self.show_preferences_window;
        }

        // Ctrl+C: Copy
        if is_ctrl && !is_shift && ctx.input(|i| i.key_pressed(egui::Key::C)) {
            self.handle_copy(ctx);
        }

        // Ctrl+X: Cut
        if is_ctrl && !is_shift && ctx.input(|i| i.key_pressed(egui::Key::X)) {
            self.handle_cut(ctx);
        }

        // Ctrl+V: Paste
        if is_ctrl && !is_shift && ctx.input(|i| i.key_pressed(egui::Key::V)) {
            self.handle_paste(ctx);
        }
    }
}

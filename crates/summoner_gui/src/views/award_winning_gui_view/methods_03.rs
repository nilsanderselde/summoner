use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub(super) fn show_piano_roll_canvas(&mut self, ui: &mut egui::Ui) {
        let is_pro = self.top_bar_state.is_pro_mode;
        let pitch_names = self.piano_roll_tuning.pitch_names();
        let num_pitches = pitch_names.len();
        let cur_track_id = self
            .tracks
            .get(self.selected_track_idx)
            .map(|t| t.id)
            .unwrap_or(1);
        let cur_track_name = self
            .tracks
            .get(self.selected_track_idx)
            .map(|t| t.name.clone())
            .unwrap_or_else(|| "Track 1".to_string());

        // 0. Piano Roll Top Toolbar (Two-Tier: Novice vs Pro)
        ui.horizontal(|ui| {
            ui.label(RichText::new("🎹 Piano Roll").font(FontId::proportional(12.0)).strong().color(Color32::from_rgb(241, 245, 249)));
            ui.add_space(6.0);

            // Track Selector ComboBox
            let mut track_to_select = None;
            egui::ComboBox::from_id_source("piano_roll_track_selector")
                .selected_text(RichText::new(format!("🎚 {}", cur_track_name)).font(FontId::proportional(10.5)).color(Color32::from_rgb(56, 189, 248)))
                .show_ui(ui, |ui| {
                    for (t_idx, tr) in self.tracks.iter().enumerate() {
                        let is_sel = t_idx == self.selected_track_idx;
                        if ui.selectable_label(is_sel, format!("{}: {}", tr.id, tr.name)).clicked() {
                            track_to_select = Some(t_idx);
                        }
                    }
                });
            if let Some(t_idx) = track_to_select {
                self.select_track_for_piano_roll(t_idx);
            }

            ui.add_space(4.0);

            // 1-Click Pro View Launchers (Full 4-Way Pro Parity)
            if ui.button(RichText::new("📋 Arranger").font(FontId::proportional(10.0)).color(Color32::from_rgb(200, 215, 235))).clicked() {
                self.top_bar_state.active_tab = crate::views::modern_top_bar::ModernViewTab::Arranger;
            }
            if ui.button(RichText::new("∿ Modular").font(FontId::proportional(10.0)).color(Color32::from_rgb(200, 215, 235))).clicked() {
                self.top_bar_state.active_tab = crate::views::modern_top_bar::ModernViewTab::Modular;
            }
            if ui.button(RichText::new("🎚 Mixer").font(FontId::proportional(10.0)).color(Color32::from_rgb(200, 215, 235))).clicked() {
                self.top_bar_state.active_tab = crate::views::modern_top_bar::ModernViewTab::Mixer;
            }
            if ui.button(RichText::new("🎭 Stage").font(FontId::proportional(10.0)).color(Color32::from_rgb(200, 215, 235))).clicked() {
                self.top_bar_state.active_tab = crate::views::modern_top_bar::ModernViewTab::Performance;
            }

            ui.add_space(4.0);

            // 1-Click Live Parameter Automation Launcher
            let mut pr_auto_param_req: Option<String> = None;
            egui::ComboBox::from_id_source("piano_roll_auto_selector")
                .selected_text(RichText::new("📈 Auto ▾").font(FontId::proportional(10.0)).color(Color32::from_rgb(234, 179, 8)))
                .show_ui(ui, |ui| {
                    if ui.selectable_label(false, "📈 Cutoff (Filter)").clicked() {
                        pr_auto_param_req = Some("cutoff".to_string());
                    }
                    if ui.selectable_label(false, "📈 Pitch Bend").clicked() {
                        pr_auto_param_req = Some("pitch".to_string());
                    }
                    if ui.selectable_label(false, "📈 Modulation Wheel").clicked() {
                        pr_auto_param_req = Some("mod".to_string());
                    }
                    if ui.selectable_label(false, "📈 Note Velocity").clicked() {
                        pr_auto_param_req = Some("velocity".to_string());
                    }
                    if ui.selectable_label(false, "📈 Volume Gain").clicked() {
                        pr_auto_param_req = Some("gain".to_string());
                    }
                    if ui.selectable_label(false, "📈 Stereo Pan").clicked() {
                        pr_auto_param_req = Some("pan".to_string());
                    }
                    if ui.selectable_label(false, "📈 Phase Invert (Ø)").clicked() {
                        pr_auto_param_req = Some("phase".to_string());
                    }
                    if ui.selectable_label(false, "📈 Input Trim (dB)").clicked() {
                        pr_auto_param_req = Some("trim".to_string());
                    }
                    let registry = crate::dsp_node_ui::DspNodeRegistry::new();
                    if !self.device_rack_state.chain_devices.is_empty() {
                        for (slot_idx, dev) in self.device_rack_state.chain_devices.iter().enumerate() {
                            if let Some(desc) = registry.get(&dev.kind) {
                                if !desc.params.is_empty() {
                                    ui.separator();
                                    ui.label(RichText::new(format!("{} {}. {}", desc.category.icon(), slot_idx + 1, dev.display_name)).font(FontId::proportional(9.0)).color(Color32::from_rgb(56, 189, 248)));
                                    for p in &desc.params {
                                        if ui.selectable_label(false, format!("📈 {}", p.name)).clicked() {
                                            pr_auto_param_req = Some(format!("node_{}_{}", slot_idx, p.id));
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        let cur_kind = self.device_rack_state.selected_node_kind.as_deref()
                            .or(self.inspector_state.selected_node_kind.as_deref())
                            .unwrap_or("AetherSynth");
                        if let Some(desc) = registry.get(cur_kind) {
                            if !desc.params.is_empty() {
                                ui.separator();
                                ui.label(RichText::new(format!("{} {}", desc.category.icon(), desc.display_name)).font(FontId::proportional(9.0)).color(Color32::from_rgb(56, 189, 248)));
                                for p in &desc.params {
                                    if ui.selectable_label(false, format!("📈 {}", p.name)).clicked() {
                                        pr_auto_param_req = Some(p.id.clone());
                                    }
                                }
                            }
                        }
                    }

                    // Master Bus Automation Options
                    ui.separator();
                    ui.label(RichText::new("👑 Master Bus").font(FontId::proportional(9.0)).color(Color32::from_rgb(245, 158, 11)));
                    if ui.selectable_label(false, "👑 Master Volume Gain").clicked() {
                        pr_auto_param_req = Some("master_gain".to_string());
                    }
                    if ui.selectable_label(false, "👑 Master Trim (dB)").clicked() {
                        pr_auto_param_req = Some("master_trim".to_string());
                    }
                    if ui.selectable_label(false, "👑 Master Mono Audition").clicked() {
                        pr_auto_param_req = Some("master_mono".to_string());
                    }
                    if ui.selectable_label(false, "👑 Master Mute").clicked() {
                        pr_auto_param_req = Some("master_mute".to_string());
                    }
                    if !self.master_chain_devices.is_empty() {
                        for (m_slot, dev) in self.master_chain_devices.iter().enumerate() {
                            if let Some(desc) = registry.get(&dev.kind) {
                                if !desc.params.is_empty() {
                                    ui.label(RichText::new(format!("👑 {}. {}", m_slot + 1, dev.display_name)).font(FontId::proportional(8.5)).color(Color32::from_rgb(251, 191, 36)));
                                    for p in &desc.params {
                                        if ui.selectable_label(false, format!("📈 {}", p.name)).clicked() {
                                            pr_auto_param_req = Some(format!("master_node_{}_{}", m_slot, p.id));
                                        }
                                    }
                                }
                            }
                        }
                    }
                });
            if let Some(param) = pr_auto_param_req {
                self.open_track_automation_editor(cur_track_id, &param);
            }

            ui.add_space(4.0);

            // Audition sound toggle
            let aud_col = if self.is_piano_roll_audition_enabled { Color32::from_rgb(56, 189, 248) } else { Color32::from_rgb(100, 116, 139) };
            let aud_txt = if self.is_piano_roll_audition_enabled { "🔊 Audition" } else { "🔇 Muted" };
            if ui.button(RichText::new(aud_txt).font(FontId::proportional(10.0)).color(aud_col)).on_hover_text("Toggle live keyboard note auditioning audio").clicked() {
                self.toggle_piano_roll_audition();
            }

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);

            // Lower lane mode selector
            let v_col = if self.piano_roll_lane_mode == PianoRollLaneMode::Velocity { Color32::from_rgb(56, 189, 248) } else { Color32::from_rgb(148, 163, 184) };
            let g_col = if self.piano_roll_lane_mode == PianoRollLaneMode::Gate { Color32::from_rgb(34, 197, 94) } else { Color32::from_rgb(148, 163, 184) };
            let p_col = if self.piano_roll_lane_mode == PianoRollLaneMode::PitchBend { Color32::from_rgb(245, 158, 11) } else { Color32::from_rgb(148, 163, 184) };
            if ui.selectable_label(self.piano_roll_lane_mode == PianoRollLaneMode::Velocity, RichText::new("Vel").font(FontId::proportional(10.0)).color(v_col)).clicked() {
                self.piano_roll_lane_mode = PianoRollLaneMode::Velocity;
            }
            if ui.selectable_label(self.piano_roll_lane_mode == PianoRollLaneMode::Gate, RichText::new("Gate").font(FontId::proportional(10.0)).color(g_col)).clicked() {
                self.piano_roll_lane_mode = PianoRollLaneMode::Gate;
            }
            if ui.selectable_label(self.piano_roll_lane_mode == PianoRollLaneMode::PitchBend, RichText::new("Pitch").font(FontId::proportional(10.0)).color(p_col)).clicked() {
                self.piano_roll_lane_mode = PianoRollLaneMode::PitchBend;
            }
            if ui.button(RichText::new("📈 Auto").font(FontId::proportional(10.0)).color(Color32::from_rgb(234, 179, 8)))
                .on_hover_text("Open live parameter automation lane for the active lower lane parameter (Velocity, Gate, or Pitch)")
                .clicked()
            {
                let lane_param = match self.piano_roll_lane_mode {
                    PianoRollLaneMode::Velocity => "velocity",
                    PianoRollLaneMode::Gate => "gate",
                    PianoRollLaneMode::PitchBend => "pitch",
                };
                self.open_track_automation_editor(cur_track_id, lane_param);
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let note_count = self.piano_roll_notes.len();
                ui.label(RichText::new(format!("{} Notes", note_count)).font(FontId::proportional(9.5)).color(Color32::from_rgb(100, 116, 139)));
            });
        });
        ui.add_space(3.0);

        if is_pro {
            ui.horizontal(|ui| {
                // Tuning System Selector
                egui::ComboBox::from_id_source("piano_roll_tuning_selector")
                    .selected_text(
                        RichText::new(format!("∿ {}", self.piano_roll_tuning.name()))
                            .font(FontId::proportional(10.5))
                            .color(Color32::from_rgb(56, 189, 248)),
                    )
                    .show_ui(ui, |ui| {
                        for &t in &[
                            PianoRollTuningSystem::Edo12,
                            PianoRollTuningSystem::Edo19,
                            PianoRollTuningSystem::Edo31,
                            PianoRollTuningSystem::BohlenPierce,
                        ] {
                            let is_sel = self.piano_roll_tuning == t;
                            if ui.selectable_label(is_sel, t.name()).clicked() {
                                self.piano_roll_tuning = t;
                            }
                        }
                    });

                ui.add_space(4.0);

                // Snap Grid Selector
                egui::ComboBox::from_id_source("piano_roll_snap_selector")
                    .selected_text(
                        RichText::new(format!("⊞ Snap: {}", self.piano_roll_snap.name()))
                            .font(FontId::proportional(10.5))
                            .color(Color32::from_rgb(200, 215, 235)),
                    )
                    .show_ui(ui, |ui| {
                        for &s in &[
                            PianoRollSnapResolution::BeatQuarter,
                            PianoRollSnapResolution::BeatEighth,
                            PianoRollSnapResolution::BeatSixteenth,
                            PianoRollSnapResolution::BeatThirtySecond,
                            PianoRollSnapResolution::Free,
                        ] {
                            let is_sel = self.piano_roll_snap == s;
                            if ui.selectable_label(is_sel, s.name()).clicked() {
                                self.piano_roll_snap = s;
                            }
                        }
                    });

                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);

                // Surgical Note Operations
                if ui
                    .button(
                        RichText::new("⇥ Quantize")
                            .font(FontId::proportional(10.0))
                            .color(Color32::from_rgb(200, 215, 235)),
                    )
                    .on_hover_text("Quantize notes to active snap grid")
                    .clicked()
                {
                    self.quantize_piano_roll_notes();
                }

                if ui
                    .button(
                        RichText::new("▲ +1")
                            .font(FontId::proportional(10.0))
                            .color(Color32::from_rgb(200, 215, 235)),
                    )
                    .on_hover_text("Transpose +1 pitch step")
                    .clicked()
                {
                    self.transpose_selected_piano_roll_note(1);
                }

                if ui
                    .button(
                        RichText::new("▼ -1")
                            .font(FontId::proportional(10.0))
                            .color(Color32::from_rgb(200, 215, 235)),
                    )
                    .on_hover_text("Transpose -1 pitch step")
                    .clicked()
                {
                    self.transpose_selected_piano_roll_note(-1);
                }

                let oct_steps = match self.piano_roll_tuning {
                    PianoRollTuningSystem::Edo12 => 12,
                    PianoRollTuningSystem::Edo19 => 19,
                    PianoRollTuningSystem::Edo31 => 31,
                    PianoRollTuningSystem::BohlenPierce => 13,
                };

                if ui
                    .button(
                        RichText::new("▲▲ +Oct")
                            .font(FontId::proportional(10.0))
                            .color(Color32::from_rgb(200, 215, 235)),
                    )
                    .on_hover_text("Transpose +1 Octave / Tritave")
                    .clicked()
                {
                    self.transpose_selected_piano_roll_note(oct_steps);
                }

                if ui
                    .button(
                        RichText::new("▼▼ -Oct")
                            .font(FontId::proportional(10.0))
                            .color(Color32::from_rgb(200, 215, 235)),
                    )
                    .on_hover_text("Transpose -1 Octave / Tritave")
                    .clicked()
                {
                    self.transpose_selected_piano_roll_note(-oct_steps);
                }

                if ui
                    .button(
                        RichText::new("🎲 Humanize")
                            .font(FontId::proportional(10.0))
                            .color(Color32::from_rgb(200, 215, 235)),
                    )
                    .on_hover_text("Apply subtle micro-timing and velocity humanization")
                    .clicked()
                {
                    for (idx, n) in self.piano_roll_notes.iter_mut().enumerate() {
                        let jitter_t = ((idx * 7 + 3) % 5) as f32 * 0.01 - 0.02;
                        n.start_beat = (n.start_beat + jitter_t).max(0.0);
                        let jitter_v = ((idx * 11 + 5) % 9) as f32 * 0.02 - 0.08;
                        n.velocity = (n.velocity + jitter_v).clamp(0.2, 1.0);
                    }
                }

                if ui
                    .button(
                        RichText::new("⧉ Duplicate")
                            .font(FontId::proportional(10.0))
                            .color(Color32::from_rgb(200, 215, 235)),
                    )
                    .on_hover_text("Duplicate selected note")
                    .clicked()
                {
                    self.duplicate_selected_piano_roll_note();
                }

                if ui
                    .button(
                        RichText::new("✕ Delete")
                            .font(FontId::proportional(10.0))
                            .color(Color32::from_rgb(244, 63, 94)),
                    )
                    .clicked()
                {
                    if let Some(sel_id) = self.selected_note_id {
                        self.piano_roll_notes.retain(|n| n.id != sel_id);
                        self.selected_note_id = None;
                    }
                }

                if ui
                    .button(
                        RichText::new("⊘ Clear")
                            .font(FontId::proportional(10.0))
                            .color(Color32::from_rgb(244, 63, 94)),
                    )
                    .on_hover_text("Clear all notes from piano roll")
                    .clicked()
                {
                    self.clear_piano_roll_notes();
                }
            });
        } else {
            ui.horizontal(|ui| {
                egui::Frame::none()
                    .fill(Color32::from_rgb(20, 28, 44))
                    .rounding(Rounding::same(3.0))
                    .inner_margin(egui::Margin::symmetric(6.0, 3.0))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("12-TET Standard • 1/4 Beat Snap")
                                .font(FontId::proportional(9.5))
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                    });
                ui.add_space(4.0);
                if ui
                    .button(
                        RichText::new("⇥ Quantize")
                            .font(FontId::proportional(10.0))
                            .color(Color32::from_rgb(200, 215, 235)),
                    )
                    .clicked()
                {
                    self.quantize_piano_roll_notes();
                }
            });
        }
        ui.add_space(4.0);

        let min_row_h = if num_pitches > 24 {
            14.0
        } else if num_pitches > 16 {
            18.0
        } else {
            22.0
        };
        let roll_area_h = (num_pitches as f32 * min_row_h).max(220.0);
        let pitch_row_h = roll_area_h / num_pitches as f32;
        let ruler_h = 24.0;
        let vel_lane_h = 32.0;
        let canvas_height = ruler_h + roll_area_h + vel_lane_h;

        egui::Frame::none()
            .fill(Color32::from_rgb(10, 14, 24))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(28, 40, 60)))
            .rounding(Rounding::same(6.0))
            .show(ui, |ui| {
                ui.set_height(canvas_height);
                let (resp, painter) = ui.allocate_painter(
                    Vec2::new(ui.available_width(), canvas_height),
                    egui::Sense::click_and_drag(),
                );
                let rect = resp.rect;

                let key_w = if is_pro { 78.0 } else { 64.0 };
                let grid_w = (rect.width() - key_w).max(200.0);
                let ppb = grid_w / 18.0;

                // 1. Timeline Header Ruler (Measures 1..17)
                let ruler_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), ruler_h));
                painter.rect_filled(ruler_rect, 0.0, Color32::from_rgb(14, 20, 32));
                painter.line_segment(
                    [ruler_rect.left_bottom(), ruler_rect.right_bottom()],
                    Stroke::new(1.0_f32, Color32::from_rgb(36, 50, 74)),
                );

                for bar in 1..=17 {
                    let bar_x = rect.left() + key_w + ((bar - 1) as f32 * 4.0 * ppb);
                    painter.line_segment(
                        [
                            egui::pos2(bar_x, ruler_rect.top()),
                            egui::pos2(bar_x, ruler_rect.bottom()),
                        ],
                        Stroke::new(1.0_f32, Color32::from_rgb(50, 65, 90)),
                    );
                    painter.text(
                        egui::pos2(bar_x + 4.0, ruler_rect.top() + 4.0),
                        egui::Align2::LEFT_TOP,
                        format!("{}", bar),
                        FontId::proportional(9.0),
                        Color32::from_rgb(148, 163, 184),
                    );
                }

                let pointer_pos = resp
                    .interact_pointer_pos()
                    .or_else(|| ui.input(|i| i.pointer.latest_pos()));
                let is_click = resp.clicked() || ui.input(|i| i.pointer.primary_clicked());
                let is_down = ui.input(|i| i.pointer.primary_down());
                let is_secondary_click = ui.input(|i| i.pointer.secondary_clicked());
                let is_delete_pressed = ui.input(|i| {
                    i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace)
                });

                // Ruler playhead scrubbing
                if let Some(pos) = pointer_pos {
                    if (is_click || is_down || resp.dragged()) && pos.y <= rect.top() + ruler_h {
                        let beat = ((pos.x - (rect.left() + key_w)) / ppb).max(0.0);
                        self.playhead_beat = beat;
                    }
                }

                // Delete selected note shortcut
                if is_delete_pressed {
                    if let Some(sel_id) = self.selected_note_id {
                        self.piano_roll_notes.retain(|n| n.id != sel_id);
                        self.selected_note_id = None;
                    }
                }

                // Interactive Pointer Handling (Keyboard, Velocity Lane, Grid Notes, Resizing)
                if let Some(pos) = pointer_pos {
                    if pos.x <= rect.left() + key_w
                        && pos.y > rect.top() + ruler_h
                        && pos.y < rect.bottom() - vel_lane_h
                    {
                        // 2A. Interactive Piano Keyboard Clicking / Auditioning
                        let p_idx = (((pos.y - (rect.top() + ruler_h)) / pitch_row_h) as usize)
                            .min(num_pitches - 1);
                        if is_down || is_click {
                            let freq_hz = self.piano_roll_tuning.pitch_to_hz(p_idx, num_pitches);
                            self.auditioned_pitch_idx = Some(p_idx);
                            self.last_auditioned_pitch_hz = freq_hz;
                            self.last_auditioned_gate = if self.is_piano_roll_audition_enabled {
                                1.0
                            } else {
                                0.0
                            };
                            self.inspector_state.target_name =
                                format!("Pitch {} ({:.1} Hz)", pitch_names[p_idx], freq_hz);
                            self.inspector_state.scale_ratio_num = (num_pitches - p_idx) as i32;
                            self.inspector_state.root_ratio = freq_hz;
                            self.inspector_state.octave_offset = if p_idx < 1 { 5 } else { 4 };
                        }
                    } else if pos.x <= rect.left() + key_w && pos.y >= rect.bottom() - vel_lane_h {
                        // 2D. Interactive Lane Mode Badge Cycling & Secondary Click Automation
                        if resp.secondary_clicked() {
                            let lane_param = match self.piano_roll_lane_mode {
                                PianoRollLaneMode::Velocity => "velocity",
                                PianoRollLaneMode::Gate => "gate",
                                PianoRollLaneMode::PitchBend => "pitch",
                            };
                            self.open_track_automation_editor(cur_track_id, lane_param);
                        } else if is_click {
                            self.piano_roll_lane_mode = match self.piano_roll_lane_mode {
                                PianoRollLaneMode::Velocity => PianoRollLaneMode::Gate,
                                PianoRollLaneMode::Gate => PianoRollLaneMode::PitchBend,
                                PianoRollLaneMode::PitchBend => PianoRollLaneMode::Velocity,
                            };
                        }
                    } else if pos.y >= rect.bottom() - vel_lane_h && pos.x > rect.left() + key_w {
                        // 2B. Interactive Bottom Lane Dragging (Velocity / Gate Length / Pitch Bend)
                        if is_down || is_click || resp.dragged() {
                            let mut closest_idx = None;
                            let mut min_dist = f32::MAX;
                            for (idx, note) in self.piano_roll_notes.iter().enumerate() {
                                let stick_x = rect.left() + key_w + note.start_beat * ppb + 2.0;
                                let dist = (pos.x - stick_x).abs();
                                if dist < min_dist {
                                    min_dist = dist;
                                    closest_idx = Some(idx);
                                }
                            }
                            let norm_y = ((rect.bottom() - 2.0 - pos.y) / (vel_lane_h * 0.85))
                                .clamp(0.05, 1.0);
                            if min_dist < (ppb * 1.5).max(14.0) {
                                if let Some(idx) = closest_idx {
                                    match self.piano_roll_lane_mode {
                                        PianoRollLaneMode::Velocity => {
                                            self.piano_roll_notes[idx].velocity = norm_y;
                                        }
                                        PianoRollLaneMode::Gate => {
                                            let step = self.piano_roll_snap.step_beats().max(0.125);
                                            let raw_len = (norm_y * 4.0).max(0.125);
                                            self.piano_roll_notes[idx].length_beats = if self
                                                .piano_roll_snap
                                                != PianoRollSnapResolution::Free
                                            {
                                                (raw_len / step).round() * step
                                            } else {
                                                raw_len
                                            };
                                        }
                                        PianoRollLaneMode::PitchBend => {
                                            let track_id = self
                                                .tracks
                                                .get(self.selected_track_idx)
                                                .map(|t| t.id)
                                                .unwrap_or(1);
                                            self.open_track_automation_editor(track_id, "pitch");
                                        }
                                    }
                                    self.selected_note_id = Some(self.piano_roll_notes[idx].id);
                                }
                            } else if let Some(sel_id) = self.selected_note_id {
                                if let Some(note) =
                                    self.piano_roll_notes.iter_mut().find(|n| n.id == sel_id)
                                {
                                    match self.piano_roll_lane_mode {
                                        PianoRollLaneMode::Velocity => {
                                            note.velocity = norm_y;
                                        }
                                        PianoRollLaneMode::Gate => {
                                            let step = self.piano_roll_snap.step_beats().max(0.125);
                                            let raw_len = (norm_y * 4.0).max(0.125);
                                            note.length_beats = if self.piano_roll_snap
                                                != PianoRollSnapResolution::Free
                                            {
                                                (raw_len / step).round() * step
                                            } else {
                                                raw_len
                                            };
                                        }
                                        PianoRollLaneMode::PitchBend => {
                                            let track_id = self
                                                .tracks
                                                .get(self.selected_track_idx)
                                                .map(|t| t.id)
                                                .unwrap_or(1);
                                            self.open_track_automation_editor(track_id, "pitch");
                                        }
                                    }
                                }
                            }
                        }
                    } else if pos.x > rect.left() + key_w
                        && pos.y > rect.top() + ruler_h
                        && pos.y < rect.bottom() - vel_lane_h
                    {
                        // 2C. Grid Note Interaction: Resizing, Selection, Creation, Deletion
                        // If actively resizing a note, update its length
                        if let Some(resizing_id) = self.piano_roll_resizing_note_id {
                            if is_down || resp.dragged() {
                                if let Some(note) = self
                                    .piano_roll_notes
                                    .iter_mut()
                                    .find(|n| n.id == resizing_id)
                                {
                                    let note_x = rect.left() + key_w + note.start_beat * ppb;
                                    let raw_len = ((pos.x - note_x) / ppb).max(0.125);
                                    let snapped_len =
                                        if self.piano_roll_snap != PianoRollSnapResolution::Free {
                                            self.piano_roll_snap
                                                .snap(raw_len)
                                                .max(self.piano_roll_snap.step_beats().max(0.125))
                                        } else {
                                            raw_len
                                        };
                                    note.length_beats = snapped_len;
                                }
                            }
                        } else if is_click || is_secondary_click {
                            let mut resize_hit_id = None;
                            let mut body_hit_idx = None;

                            for (idx, note) in self.piano_roll_notes.iter().enumerate() {
                                let clamped_p = note.pitch_idx.min(num_pitches - 1);
                                let note_y =
                                    rect.top() + ruler_h + clamped_p as f32 * pitch_row_h + 1.5;
                                let note_h = pitch_row_h - 3.0;
                                let note_x = rect.left() + key_w + note.start_beat * ppb;
                                let note_w = (note.length_beats * ppb).max(8.0);
                                let n_rect = Rect::from_min_size(
                                    egui::pos2(note_x, note_y),
                                    Vec2::new(note_w, note_h),
                                );
                                if n_rect.contains(pos) {
                                    if pos.x >= n_rect.right() - 6.0 && !is_secondary_click {
                                        resize_hit_id = Some(note.id);
                                    } else {
                                        body_hit_idx = Some(idx);
                                    }
                                    break;
                                }
                            }

                            if let Some(r_id) = resize_hit_id {
                                self.piano_roll_resizing_note_id = Some(r_id);
                                self.selected_note_id = Some(r_id);
                            } else if let Some(idx) = body_hit_idx {
                                if is_secondary_click {
                                    self.piano_roll_notes.remove(idx);
                                    self.selected_note_id = None;
                                } else {
                                    let note = &self.piano_roll_notes[idx];
                                    self.selected_note_id = Some(note.id);
                                    let clamped_p = note.pitch_idx.min(num_pitches - 1);
                                    let freq_hz =
                                        self.piano_roll_tuning.pitch_to_hz(clamped_p, num_pitches);
                                    self.last_auditioned_pitch_hz = freq_hz;
                                    self.last_auditioned_gate =
                                        if self.is_piano_roll_audition_enabled {
                                            1.0
                                        } else {
                                            0.0
                                        };
                                    self.inspector_state.target_name = format!(
                                        "Note {} ({:.1} Hz)",
                                        pitch_names[clamped_p], freq_hz
                                    );
                                    self.inspector_state.scale_ratio_num =
                                        (num_pitches - clamped_p) as i32;
                                    self.inspector_state.root_ratio = freq_hz;
                                    self.inspector_state.octave_offset =
                                        if clamped_p < 1 { 5 } else { 4 };
                                }
                            } else if is_click {
                                // Clicked empty cell: create new note
                                let p_idx = (((pos.y - (rect.top() + ruler_h)) / pitch_row_h)
                                    as usize)
                                    .min(num_pitches - 1);
                                let raw_b = ((pos.x - (rect.left() + key_w)) / ppb).max(0.0);
                                let start_b = self.piano_roll_snap.snap(raw_b);
                                let snap_len = self.piano_roll_snap.step_beats().max(0.5);
                                let new_id = self.next_note_id;
                                self.next_note_id += 1;
                                self.piano_roll_notes.push(PianoRollNote {
                                    id: new_id,
                                    pitch_idx: p_idx,
                                    start_beat: start_b,
                                    length_beats: snap_len,
                                    velocity: 0.85,
                                });
                                self.selected_note_id = Some(new_id);
                                let freq_hz =
                                    self.piano_roll_tuning.pitch_to_hz(p_idx, num_pitches);
                                self.last_auditioned_pitch_hz = freq_hz;
                                self.last_auditioned_gate = if self.is_piano_roll_audition_enabled {
                                    1.0
                                } else {
                                    0.0
                                };
                                self.inspector_state.target_name =
                                    format!("Note {} ({:.1} Hz)", pitch_names[p_idx], freq_hz);
                                self.inspector_state.scale_ratio_num = (num_pitches - p_idx) as i32;
                                self.inspector_state.root_ratio = freq_hz;
                                self.inspector_state.octave_offset = if p_idx < 1 { 5 } else { 4 };
                            }
                        }
                    }
                }
                if !is_down && !is_click {
                    self.auditioned_pitch_idx = None;
                    self.last_auditioned_gate = 0.0;
                    self.piano_roll_resizing_note_id = None;
                }

                // 2. Render Pitch Rows & Piano Keys
                for (p_idx, p_name) in pitch_names.iter().enumerate() {
                    let py = rect.top() + ruler_h + p_idx as f32 * pitch_row_h;
                    let is_accidental = p_name.contains('#') || p_name.contains('b');
                    let is_tonic = p_name.starts_with("A4")
                        || p_name.starts_with("C4")
                        || p_name.starts_with("C5");
                    let is_auditioned = self.auditioned_pitch_idx == Some(p_idx);

                    // Key Label Header
                    let key_rect = Rect::from_min_size(
                        egui::pos2(rect.left(), py),
                        Vec2::new(key_w, pitch_row_h),
                    );
                    let key_bg = if is_auditioned {
                        Color32::from_rgb(14, 116, 144) // Active pressed ocean cyan
                    } else if is_tonic {
                        Color32::from_rgb(24, 38, 56)
                    } else if is_accidental {
                        Color32::from_rgb(12, 16, 24)
                    } else {
                        Color32::from_rgb(18, 24, 34)
                    };
                    painter.rect_filled(key_rect, 1.0, key_bg);
                    let border_col = if is_auditioned {
                        Color32::from_rgb(56, 189, 248)
                    } else {
                        Color32::from_rgb(28, 40, 60)
                    };
                    painter.rect_stroke(
                        key_rect,
                        1.0,
                        Stroke::new(if is_auditioned { 1.5_f32 } else { 0.5_f32 }, border_col),
                    );
                    let key_text_col = if is_auditioned {
                        Color32::WHITE
                    } else if is_tonic {
                        Color32::from_rgb(56, 189, 248)
                    } else {
                        Color32::from_rgb(148, 163, 184)
                    };
                    let key_display = if is_pro && key_w >= 75.0 && num_pitches <= 24 {
                        let hz = self.piano_roll_tuning.pitch_to_hz(p_idx, num_pitches);
                        format!("{} {:.0}Hz", p_name, hz)
                    } else {
                        p_name.clone()
                    };
                    painter.text(
                        egui::pos2(key_rect.left() + 6.0, key_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        key_display,
                        FontId::proportional(8.5),
                        key_text_col,
                    );

                    // Grid Lane
                    let lane_rect = Rect::from_min_size(
                        egui::pos2(rect.left() + key_w, py),
                        Vec2::new(grid_w, pitch_row_h),
                    );
                    let lane_bg = if is_accidental {
                        Color32::from_rgb(8, 12, 18)
                    } else {
                        Color32::from_rgb(12, 16, 26)
                    };
                    painter.rect_filled(lane_rect, 0.0, lane_bg);
                    painter.line_segment(
                        [lane_rect.left_bottom(), lane_rect.right_bottom()],
                        Stroke::new(0.5_f32, Color32::from_rgb(20, 28, 42)),
                    );

                    // Beat grid vertical lines
                    for bar in 1..=17 {
                        let bar_x = rect.left() + key_w + ((bar - 1) as f32 * 4.0 * ppb);
                        painter.line_segment(
                            [
                                egui::pos2(bar_x, lane_rect.top()),
                                egui::pos2(bar_x, lane_rect.bottom()),
                            ],
                            Stroke::new(0.5_f32, Color32::from_rgb(24, 34, 50)),
                        );
                    }
                }

                // 3. Velocity / Gate / Pitch Lane Background & Separator
                let vel_sep_y = rect.bottom() - vel_lane_h;
                painter.line_segment(
                    [
                        egui::pos2(rect.left(), vel_sep_y),
                        egui::pos2(rect.right(), vel_sep_y),
                    ],
                    Stroke::new(1.0_f32, Color32::from_rgb(36, 50, 74)),
                );
                painter.rect_filled(
                    Rect::from_min_size(
                        egui::pos2(rect.left(), vel_sep_y),
                        Vec2::new(rect.width(), vel_lane_h),
                    ),
                    0.0,
                    Color32::from_rgb(12, 16, 26),
                );

                // 3B. Bottom-Left Mode Badge
                let lane_badge_rect = Rect::from_min_size(
                    egui::pos2(rect.left() + 2.0, vel_sep_y + 4.0),
                    Vec2::new(key_w - 4.0, vel_lane_h - 8.0),
                );
                painter.rect_filled(lane_badge_rect, 3.0, Color32::from_rgb(18, 24, 36));
                painter.rect_stroke(
                    lane_badge_rect,
                    3.0,
                    Stroke::new(1.0_f32, Color32::from_rgb(36, 50, 74)),
                );
                let (badge_col, badge_txt) = match self.piano_roll_lane_mode {
                    PianoRollLaneMode::Velocity => (Color32::from_rgb(56, 189, 248), "VELOCITY"),
                    PianoRollLaneMode::Gate => (Color32::from_rgb(34, 197, 94), "GATE LEN"),
                    PianoRollLaneMode::PitchBend => (Color32::from_rgb(245, 158, 11), "PITCH BEND"),
                };
                painter.text(
                    lane_badge_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    badge_txt,
                    FontId::proportional(8.5),
                    badge_col,
                );

                // 4. MIDI Note Blocks & Multi-Lane Sticks
                for note in &self.piano_roll_notes {
                    let is_sel = self.selected_note_id == Some(note.id);
                    let clamped_p = note.pitch_idx.min(num_pitches - 1);
                    let note_y = rect.top() + ruler_h + clamped_p as f32 * pitch_row_h + 1.5;
                    let note_h = pitch_row_h - 3.0;
                    let note_x = rect.left() + key_w + note.start_beat * ppb;
                    let note_w = (note.length_beats * ppb).max(8.0);
                    let note_rect =
                        Rect::from_min_size(egui::pos2(note_x, note_y), Vec2::new(note_w, note_h));

                    // Glowing note fill
                    let fill_alpha = if is_sel {
                        (note.velocity * 220.0 + 35.0).min(255.0) as u8
                    } else {
                        (note.velocity * 180.0 + 20.0).min(240.0) as u8
                    };
                    let fill_col = Color32::from_rgba_unmultiplied(56, 189, 248, fill_alpha);
                    painter.rect_filled(note_rect, 2.0, fill_col);

                    if is_sel {
                        // High-contrast selection aura
                        painter.rect_stroke(
                            note_rect.expand(1.5),
                            3.0,
                            Stroke::new(
                                1.0_f32,
                                Color32::from_rgba_unmultiplied(56, 189, 248, 120),
                            ),
                        );
                        painter.rect_stroke(note_rect, 2.0, Stroke::new(1.8_f32, Color32::WHITE));
                    } else {
                        painter.rect_stroke(
                            note_rect,
                            2.0,
                            Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)),
                        );
                    }

                    // Interactive note resize handle indicator on right edge
                    if is_sel || note_w >= 14.0 {
                        let handle_w = 4.0;
                        let handle_rect = Rect::from_min_size(
                            egui::pos2(note_rect.right() - handle_w, note_rect.top() + 1.0),
                            Vec2::new(handle_w, note_h - 2.0),
                        );
                        painter.rect_filled(
                            handle_rect,
                            1.0,
                            if is_sel {
                                Color32::WHITE
                            } else {
                                Color32::from_rgba_unmultiplied(255, 255, 255, 120)
                            },
                        );
                    }

                    // Note Pitch Label inside block
                    if note_w >= 22.0 && clamped_p < num_pitches {
                        painter.text(
                            egui::pos2(note_rect.left() + 4.0, note_rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            &pitch_names[clamped_p],
                            FontId::proportional(8.5),
                            if is_sel {
                                Color32::WHITE
                            } else {
                                Color32::from_rgb(220, 240, 255)
                            },
                        );
                    }

                    // Bottom lane stick based on piano_roll_lane_mode
                    let (lane_val_norm, readout_text, stick_col) = match self.piano_roll_lane_mode {
                        PianoRollLaneMode::Velocity => (
                            note.velocity,
                            format!("{:.0}%", note.velocity * 100.0),
                            if is_sel {
                                Color32::WHITE
                            } else {
                                Color32::from_rgb(56, 189, 248)
                            },
                        ),
                        PianoRollLaneMode::Gate => (
                            (note.length_beats / 4.0).clamp(0.05, 1.0),
                            format!("{:.2}b", note.length_beats),
                            if is_sel {
                                Color32::WHITE
                            } else {
                                Color32::from_rgb(34, 197, 94)
                            },
                        ),
                        PianoRollLaneMode::PitchBend => (
                            0.5_f32,
                            "0st".to_string(),
                            if is_sel {
                                Color32::WHITE
                            } else {
                                Color32::from_rgb(245, 158, 11)
                            },
                        ),
                    };
                    let v_height = vel_lane_h * lane_val_norm * 0.85;
                    let stick_x = note_x + 2.0;
                    let cap_y = rect.bottom() - 2.0 - v_height;
                    painter.line_segment(
                        [
                            egui::pos2(stick_x, rect.bottom() - 2.0),
                            egui::pos2(stick_x, cap_y),
                        ],
                        Stroke::new(if is_sel { 2.0_f32 } else { 1.5_f32 }, stick_col),
                    );
                    painter.circle_filled(
                        egui::pos2(stick_x, cap_y),
                        if is_sel { 3.5 } else { 2.5 },
                        stick_col,
                    );
                    if is_sel {
                        painter.text(
                            egui::pos2(stick_x + 6.0, cap_y),
                            egui::Align2::LEFT_CENTER,
                            readout_text,
                            FontId::proportional(8.0),
                            stick_col,
                        );
                    }
                }

                // 5. Playhead Line (Spans entire height with diamond marker)
                let playhead_x = rect.left() + key_w + (self.playhead_beat * ppb);
                painter.line_segment(
                    [
                        egui::pos2(playhead_x, rect.top()),
                        egui::pos2(playhead_x, rect.bottom()),
                    ],
                    Stroke::new(3.0_f32, Color32::from_rgba_unmultiplied(56, 189, 248, 70)),
                );
                painter.line_segment(
                    [
                        egui::pos2(playhead_x, rect.top()),
                        egui::pos2(playhead_x, rect.bottom()),
                    ],
                    Stroke::new(1.5_f32, Color32::from_rgb(56, 189, 248)),
                );
                let marker_rect = Rect::from_center_size(
                    egui::pos2(playhead_x, rect.top() + 6.0),
                    Vec2::new(8.0, 12.0),
                );
                painter.rect_filled(marker_rect, 2.0, Color32::from_rgb(56, 189, 248));
            });
    }
}

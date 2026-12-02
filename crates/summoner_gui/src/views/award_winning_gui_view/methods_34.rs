use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub(super) fn show_stage_canvas(&mut self, ui: &mut egui::Ui) {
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

        // 0. Stage Pro Top Toolbar (Two-Tier UX: Novice vs Pro)
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("🎭 Stage")
                    .font(FontId::proportional(12.0))
                    .strong()
                    .color(Color32::from_rgb(56, 189, 248)),
            );
            ui.add_space(6.0);

            // Track Selector ComboBox
            let mut track_to_select = None;
            egui::ComboBox::from_id_source("stage_track_selector")
                .selected_text(
                    RichText::new(format!("🎚 {}", cur_track_name))
                        .font(FontId::proportional(10.5))
                        .color(Color32::from_rgb(56, 189, 248)),
                )
                .show_ui(ui, |ui| {
                    for (t_idx, tr) in self.tracks.iter().enumerate() {
                        let is_sel = t_idx == self.selected_track_idx;
                        if ui
                            .selectable_label(is_sel, format!("{}: {}", tr.id, tr.name))
                            .clicked()
                        {
                            track_to_select = Some(t_idx);
                        }
                    }
                });
            if let Some(t_idx) = track_to_select {
                self.select_track_for_stage(t_idx);
            }

            ui.add_space(4.0);

            // 1-Click Pro View Switchers
            if ui
                .button(
                    RichText::new("📋 Arranger")
                        .font(FontId::proportional(10.0))
                        .color(Color32::from_rgb(200, 215, 235)),
                )
                .clicked()
            {
                self.top_bar_state.active_tab =
                    crate::views::modern_top_bar::ModernViewTab::Arranger;
            }
            if ui
                .button(
                    RichText::new("🎹 Piano Roll")
                        .font(FontId::proportional(10.0))
                        .color(Color32::from_rgb(200, 215, 235)),
                )
                .clicked()
            {
                self.top_bar_state.active_tab =
                    crate::views::modern_top_bar::ModernViewTab::PianoRoll;
            }
            if ui
                .button(
                    RichText::new("∿ Modular")
                        .font(FontId::proportional(10.0))
                        .color(Color32::from_rgb(200, 215, 235)),
                )
                .clicked()
            {
                self.top_bar_state.active_tab =
                    crate::views::modern_top_bar::ModernViewTab::Modular;
            }
            if ui
                .button(
                    RichText::new("🎚 Mixer")
                        .font(FontId::proportional(10.0))
                        .color(Color32::from_rgb(200, 215, 235)),
                )
                .clicked()
            {
                self.top_bar_state.active_tab = crate::views::modern_top_bar::ModernViewTab::Mixer;
            }

            ui.add_space(4.0);

            // 1-Click Live Parameter Automation Launcher
            let mut stg_auto_param_req: Option<String> = None;
            egui::ComboBox::from_id_source("stage_auto_selector")
                .selected_text(
                    RichText::new("📈 Auto ▾")
                        .font(FontId::proportional(10.0))
                        .color(Color32::from_rgb(234, 179, 8)),
                )
                .show_ui(ui, |ui| {
                    if ui.selectable_label(false, "📈 Gain (Volume)").clicked() {
                        stg_auto_param_req = Some("gain".to_string());
                    }
                    if ui.selectable_label(false, "📈 Stereo Pan").clicked() {
                        stg_auto_param_req = Some("pan".to_string());
                    }
                    if ui.selectable_label(false, "📈 Mute Gate").clicked() {
                        stg_auto_param_req = Some("mute".to_string());
                    }
                    if ui.selectable_label(false, "📈 Solo Audition").clicked() {
                        stg_auto_param_req = Some("solo".to_string());
                    }
                    if ui.selectable_label(false, "📈 Phase Invert (Ø)").clicked() {
                        stg_auto_param_req = Some("phase".to_string());
                    }
                    if ui.selectable_label(false, "📈 Input Trim (dB)").clicked() {
                        stg_auto_param_req = Some("trim".to_string());
                    }
                    if ui.selectable_label(false, "📈 Filter Cutoff").clicked() {
                        stg_auto_param_req = Some("cutoff".to_string());
                    }
                    if ui.selectable_label(false, "📈 Resonance").clicked() {
                        stg_auto_param_req = Some("resonance".to_string());
                    }
                    if ui.selectable_label(false, "📈 Decay Time").clicked() {
                        stg_auto_param_req = Some("decay".to_string());
                    }
                    if ui.selectable_label(false, "📈 Drive / Saturator").clicked() {
                        stg_auto_param_req = Some("drive".to_string());
                    }
                    let registry = crate::dsp_node_ui::DspNodeRegistry::new();
                    if !self.device_rack_state.chain_devices.is_empty() {
                        for (slot_idx, dev) in
                            self.device_rack_state.chain_devices.iter().enumerate()
                        {
                            if let Some(desc) = registry.get(&dev.kind) {
                                if !desc.params.is_empty() {
                                    ui.separator();
                                    ui.label(
                                        RichText::new(format!(
                                            "{} {}. {}",
                                            desc.category.icon(),
                                            slot_idx + 1,
                                            dev.display_name
                                        ))
                                        .font(FontId::proportional(9.0))
                                        .color(Color32::from_rgb(56, 189, 248)),
                                    );
                                    for p in &desc.params {
                                        if ui
                                            .selectable_label(false, format!("📈 {}", p.name))
                                            .clicked()
                                        {
                                            stg_auto_param_req =
                                                Some(format!("node_{}_{}", slot_idx, p.id));
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        let cur_kind = self
                            .device_rack_state
                            .selected_node_kind
                            .as_deref()
                            .or(self.inspector_state.selected_node_kind.as_deref())
                            .unwrap_or("AetherSynth");
                        if let Some(desc) = registry.get(cur_kind) {
                            if !desc.params.is_empty() {
                                ui.separator();
                                ui.label(
                                    RichText::new(format!(
                                        "{} {}",
                                        desc.category.icon(),
                                        desc.display_name
                                    ))
                                    .font(FontId::proportional(9.0))
                                    .color(Color32::from_rgb(56, 189, 248)),
                                );
                                for p in &desc.params {
                                    if ui
                                        .selectable_label(false, format!("📈 {}", p.name))
                                        .clicked()
                                    {
                                        stg_auto_param_req = Some(p.id.clone());
                                    }
                                }
                            }
                        }
                    }

                    // Master Bus Automation Options
                    ui.separator();
                    ui.label(
                        RichText::new("👑 Master Bus")
                            .font(FontId::proportional(9.0))
                            .color(Color32::from_rgb(245, 158, 11)),
                    );
                    if ui
                        .selectable_label(false, "👑 Master Volume Gain")
                        .clicked()
                    {
                        stg_auto_param_req = Some("master_gain".to_string());
                    }
                    if ui.selectable_label(false, "👑 Master Trim (dB)").clicked() {
                        stg_auto_param_req = Some("master_trim".to_string());
                    }
                    if ui
                        .selectable_label(false, "👑 Master Mono Audition")
                        .clicked()
                    {
                        stg_auto_param_req = Some("master_mono".to_string());
                    }
                    if ui.selectable_label(false, "👑 Master Mute").clicked() {
                        stg_auto_param_req = Some("master_mute".to_string());
                    }
                    if !self.master_chain_devices.is_empty() {
                        for (m_slot, dev) in self.master_chain_devices.iter().enumerate() {
                            if let Some(desc) = registry.get(&dev.kind) {
                                if !desc.params.is_empty() {
                                    ui.label(
                                        RichText::new(format!(
                                            "👑 {}. {}",
                                            m_slot + 1,
                                            dev.display_name
                                        ))
                                        .font(FontId::proportional(8.5))
                                        .color(Color32::from_rgb(251, 191, 36)),
                                    );
                                    for p in &desc.params {
                                        if ui
                                            .selectable_label(false, format!("📈 {}", p.name))
                                            .clicked()
                                        {
                                            stg_auto_param_req =
                                                Some(format!("master_node_{}_{}", m_slot, p.id));
                                        }
                                    }
                                }
                            }
                        }
                    }
                });
            if let Some(param) = stg_auto_param_req {
                self.open_track_automation_editor(cur_track_id, &param);
            }

            ui.add_space(4.0);

            // Launch Quantization Selector
            egui::ComboBox::from_id_source("stage_quantize_selector")
                .selected_text(
                    RichText::new(format!("🧲 {}", self.stage_quantize.name()))
                        .font(FontId::proportional(10.0))
                        .color(Color32::from_rgb(168, 85, 247)),
                )
                .show_ui(ui, |ui| {
                    for q in [
                        StageLaunchQuantize::Bar1,
                        StageLaunchQuantize::BarHalf,
                        StageLaunchQuantize::Beat1,
                        StageLaunchQuantize::Instant,
                    ] {
                        if ui
                            .selectable_label(self.stage_quantize == q, q.name())
                            .clicked()
                        {
                            self.stage_quantize = q;
                        }
                    }
                });

            ui.add_space(4.0);

            // Tap Tempo Button & BPM Display
            let tap_btn = egui::Button::new(
                RichText::new(format!("⏱ TAP ({:.1} BPM)", self.top_bar_state.bpm))
                    .font(FontId::proportional(10.0))
                    .color(Color32::from_rgb(16, 185, 129)),
            )
            .fill(Color32::from_rgb(16, 40, 32));
            if ui.add(tap_btn).clicked() {
                self.tap_tempo();
            }

            ui.add_space(4.0);

            // Stop All Clips Killswitch
            let stop_btn = egui::Button::new(
                RichText::new("⏹ Stop All")
                    .font(FontId::proportional(10.0))
                    .color(Color32::from_rgb(251, 146, 60)),
            )
            .fill(Color32::from_rgb(45, 25, 20));
            if ui.add(stop_btn).clicked() {
                self.stop_all_clips();
            }

            ui.add_space(4.0);

            // Panic Button (Right-aligned for fast emergency access)
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let panic_bg = if self.panic_triggered {
                    Color32::from_rgb(220, 38, 38)
                } else {
                    Color32::from_rgb(140, 24, 24)
                };
                let panic_btn = egui::Button::new(
                    RichText::new("🚨 PANIC (ESC)")
                        .font(FontId::proportional(10.0))
                        .color(Color32::WHITE),
                )
                .fill(panic_bg);
                if ui.add(panic_btn).clicked() {
                    self.trigger_panic();
                }
            });
        });

        // ESC hotkey for Panic
        let esc_pressed = ui.input(|i| i.key_pressed(egui::Key::Escape));
        if esc_pressed {
            self.trigger_panic();
        }

        ui.add_space(4.0);

        let canvas_height = (self.tracks.len() as f32 * 36.0 + 36.0).max(280.0);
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

                let pointer_pos = resp
                    .interact_pointer_pos()
                    .or_else(|| ui.input(|i| i.pointer.latest_pos()));
                let is_click = resp.clicked()
                    || ui.input(|i| {
                        i.pointer.primary_clicked() || (i.pointer.primary_down() && !resp.dragged())
                    });
                let is_sec_click =
                    resp.secondary_clicked() || ui.input(|i| i.pointer.secondary_clicked());

                // Matrix Grid: Tracks x 4 Scenes + Stop Row
                let scene_names = ["1 Intro", "2 Verse", "3 Drop", "4 Outro"];
                let hdr_h = 20.0;
                let stop_h = 18.0;
                let grid_top = rect.top() + hdr_h + 6.0;
                let track_count = self.tracks.len();
                let col_w = (rect.width() - 80.0) / track_count.max(1) as f32;
                let row_h = (canvas_height - hdr_h - stop_h - 16.0) / scene_names.len() as f32;

                // Scene Launch Buttons (Leftmost column)
                let mut scene_action = None;
                for (s_idx, s_name) in scene_names.iter().enumerate() {
                    let sy = grid_top + s_idx as f32 * row_h;
                    let sc_rect = Rect::from_min_size(
                        egui::pos2(rect.left() + 8.0, sy + 2.0),
                        Vec2::new(64.0, row_h - 4.0),
                    );
                    let is_active_scene = self.active_scene_idx == Some(s_idx);

                    if let Some(pos) = pointer_pos {
                        if sc_rect.contains(pos) && is_click {
                            if is_active_scene {
                                scene_action = Some(None);
                            } else {
                                scene_action = Some(Some(s_idx));
                            }
                        }
                    }

                    let sc_bg = if is_active_scene {
                        Color32::from_rgb(16, 50, 40)
                    } else {
                        Color32::from_rgb(20, 28, 44)
                    };
                    painter.rect_filled(sc_rect, 3.0, sc_bg);
                    let sc_border = if is_active_scene {
                        Color32::from_rgb(16, 185, 129)
                    } else {
                        Color32::from_rgb(56, 189, 248)
                    };
                    painter.rect_stroke(sc_rect, 3.0, Stroke::new(1.2_f32, sc_border));
                    painter.text(
                        egui::pos2(sc_rect.left() + 6.0, sc_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        *s_name,
                        FontId::proportional(9.0),
                        sc_border,
                    );
                    let launch_icon = if is_active_scene { "■" } else { "▶" };
                    painter.text(
                        egui::pos2(sc_rect.right() - 8.0, sc_rect.center().y),
                        egui::Align2::RIGHT_CENTER,
                        launch_icon,
                        FontId::proportional(8.0),
                        if is_active_scene {
                            Color32::from_rgb(16, 185, 129)
                        } else {
                            Color32::from_rgb(100, 116, 139)
                        },
                    );
                }

                // Global Stop Row button in left column
                let left_stop_rect = Rect::from_min_size(
                    egui::pos2(
                        rect.left() + 8.0,
                        grid_top + scene_names.len() as f32 * row_h + 3.0,
                    ),
                    Vec2::new(64.0, stop_h - 2.0),
                );
                let mut do_stop_all = false;
                if let Some(pos) = pointer_pos {
                    if left_stop_rect.contains(pos) && is_click {
                        do_stop_all = true;
                    }
                }
                painter.rect_filled(left_stop_rect, 2.0, Color32::from_rgb(32, 20, 20));
                painter.rect_stroke(
                    left_stop_rect,
                    2.0,
                    Stroke::new(1.0_f32, Color32::from_rgb(239, 68, 68)),
                );
                painter.text(
                    left_stop_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "⏹ Stop All",
                    FontId::proportional(8.5),
                    Color32::from_rgb(252, 165, 165),
                );

                // Canvas Panic button in top-right of stage grid header (hotkey: ESC)
                let canvas_panic_rect = Rect::from_min_size(
                    egui::pos2(rect.right() - 84.0, rect.top() + 2.0),
                    Vec2::new(80.0, 18.0),
                );
                let mut do_canvas_panic = false;
                if let Some(pos) = pointer_pos {
                    if canvas_panic_rect.contains(pos) && is_click {
                        do_canvas_panic = true;
                    }
                }
                let cp_bg = if self.panic_triggered {
                    Color32::from_rgb(220, 38, 38)
                } else {
                    Color32::from_rgb(140, 24, 24)
                };
                painter.rect_filled(canvas_panic_rect, 2.0, cp_bg);
                painter.rect_stroke(
                    canvas_panic_rect,
                    2.0,
                    Stroke::new(1.0_f32, Color32::from_rgb(239, 68, 68)),
                );
                painter.text(
                    canvas_panic_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "🚨 PANIC",
                    FontId::proportional(8.5),
                    Color32::WHITE,
                );

                // Grid Column Track Headers, Pads, and per-track Stop buttons
                let mut pad_track_selected = None;
                let mut clip_to_toggle = None;
                let mut track_to_stop = None;
                let is_pro = self.top_bar_state.is_pro_mode;
                let mut stg_nav_tab = None;
                let mut stg_node_to_select: Option<usize> = None;
                let mut stg_open_auto_track: Option<u64> = None;
                let mut stg_open_auto_track_param: Option<(u64, String)> = None;

                for (t_idx, track) in self.tracks.iter().enumerate() {
                    let col_x = rect.left() + 80.0 + t_idx as f32 * col_w;
                    let col = Color32::from_rgb(
                        track.color_rgb[0],
                        track.color_rgb[1],
                        track.color_rgb[2],
                    );

                    // Track Header
                    let hdr_rect = Rect::from_min_size(
                        egui::pos2(col_x + 2.0, grid_top - hdr_h - 2.0),
                        Vec2::new(col_w - 4.0, hdr_h),
                    );
                    let is_sel = t_idx == self.selected_track_idx;
                    let hdr_bg = if is_sel {
                        Color32::from_rgb(28, 42, 65)
                    } else {
                        Color32::from_rgb(16, 22, 34)
                    };
                    let border_col = if is_sel {
                        Color32::from_rgb(56, 189, 248)
                    } else {
                        Color32::from_rgb(28, 38, 56)
                    };
                    painter.rect_filled(hdr_rect, 2.0, hdr_bg);
                    painter.rect_stroke(hdr_rect, 2.0, Stroke::new(1.0_f32, border_col));

                    if is_pro && col_w >= 82.0 {
                        let dev_disp = track.primary_device_name();
                        let dev_short = if dev_disp.len() > 5 {
                            format!("{}..", &dev_disp[..4])
                        } else {
                            dev_disp.to_string()
                        };

                        let btn_sz = Vec2::new(9.0, 11.0);
                        let auto_rect = Rect::from_min_size(
                            egui::pos2(hdr_rect.right() - 11.0, hdr_rect.center().y - 5.5),
                            btn_sz,
                        );
                        let mix_rect = Rect::from_min_size(
                            egui::pos2(auto_rect.left() - 10.0, hdr_rect.center().y - 5.5),
                            btn_sz,
                        );
                        let mod_rect = Rect::from_min_size(
                            egui::pos2(mix_rect.left() - 10.0, hdr_rect.center().y - 5.5),
                            btn_sz,
                        );
                        let p_rect = Rect::from_min_size(
                            egui::pos2(mod_rect.left() - 10.0, hdr_rect.center().y - 5.5),
                            btn_sz,
                        );
                        let arr_rect = Rect::from_min_size(
                            egui::pos2(p_rect.left() - 10.0, hdr_rect.center().y - 5.5),
                            btn_sz,
                        );

                        let chip_w = 26.0_f32;
                        let chip_rect = Rect::from_min_size(
                            egui::pos2(arr_rect.left() - chip_w - 2.0, hdr_rect.center().y - 5.5),
                            Vec2::new(chip_w, 11.0),
                        );
                        let has_chip = col_w >= 98.0;

                        if has_chip {
                            painter.rect_filled(chip_rect, 2.0, Color32::from_rgb(20, 28, 44));
                            painter.rect_stroke(
                                chip_rect,
                                2.0,
                                Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)),
                            );
                            painter.text(
                                chip_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                format!("🎛{}", dev_short),
                                FontId::proportional(6.0),
                                Color32::from_rgb(220, 230, 245),
                            );
                        }

                        let text_right = if has_chip {
                            chip_rect.left() - 2.0
                        } else {
                            arr_rect.left() - 2.0
                        };
                        let name_disp = if text_right - (hdr_rect.left() + 4.0) < 20.0 {
                            if track.name.len() > 3 {
                                format!("{}..", &track.name[..2])
                            } else {
                                track.name.clone()
                            }
                        } else {
                            track.name.clone()
                        };
                        painter.text(
                            egui::pos2(hdr_rect.left() + 4.0, hdr_rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            &name_disp,
                            FontId::proportional(8.5),
                            col,
                        );

                        painter.rect_filled(arr_rect, 2.0, Color32::from_rgb(22, 30, 46));
                        painter.text(
                            arr_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "📋",
                            FontId::proportional(6.5),
                            Color32::from_rgb(200, 215, 235),
                        );

                        painter.rect_filled(p_rect, 2.0, Color32::from_rgb(22, 30, 46));
                        painter.text(
                            p_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "🎹",
                            FontId::proportional(6.5),
                            Color32::from_rgb(168, 85, 247),
                        );

                        painter.rect_filled(mod_rect, 2.0, Color32::from_rgb(22, 30, 46));
                        painter.text(
                            mod_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "∿",
                            FontId::proportional(7.0),
                            Color32::from_rgb(56, 189, 248),
                        );

                        painter.rect_filled(mix_rect, 2.0, Color32::from_rgb(22, 30, 46));
                        painter.text(
                            mix_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "🎚",
                            FontId::proportional(6.5),
                            Color32::from_rgb(34, 197, 94),
                        );

                        painter.rect_filled(auto_rect, 2.0, Color32::from_rgb(22, 30, 46));
                        painter.text(
                            auto_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "📈",
                            FontId::proportional(6.5),
                            Color32::from_rgb(245, 158, 11),
                        );

                        if let Some(pos) = pointer_pos {
                            if is_click || is_sec_click {
                                if arr_rect.contains(pos) && is_click {
                                    pad_track_selected = Some(t_idx);
                                    stg_nav_tab =
                                        Some(crate::views::modern_top_bar::ModernViewTab::Arranger);
                                } else if p_rect.contains(pos) && is_click {
                                    pad_track_selected = Some(t_idx);
                                    stg_nav_tab = Some(
                                        crate::views::modern_top_bar::ModernViewTab::PianoRoll,
                                    );
                                } else if mod_rect.contains(pos) && is_click {
                                    pad_track_selected = Some(t_idx);
                                    stg_nav_tab =
                                        Some(crate::views::modern_top_bar::ModernViewTab::Modular);
                                } else if mix_rect.contains(pos) && is_click {
                                    pad_track_selected = Some(t_idx);
                                    stg_nav_tab =
                                        Some(crate::views::modern_top_bar::ModernViewTab::Mixer);
                                } else if auto_rect.contains(pos) && is_click {
                                    pad_track_selected = Some(t_idx);
                                    stg_open_auto_track = Some(track.id);
                                } else if has_chip && chip_rect.contains(pos) {
                                    pad_track_selected = Some(t_idx);
                                    stg_node_to_select = Some(0);
                                    if is_sec_click {
                                        stg_open_auto_track_param =
                                            Some((track.id, "node_0_cutoff".to_string()));
                                    }
                                } else if hdr_rect.contains(pos) {
                                    pad_track_selected = Some(t_idx);
                                }
                            }
                        }
                    } else {
                        painter.text(
                            hdr_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            &track.name,
                            FontId::proportional(9.0),
                            col,
                        );

                        if let Some(pos) = pointer_pos {
                            if hdr_rect.contains(pos) && is_click {
                                pad_track_selected = Some(t_idx);
                            }
                        }
                    }

                    // Scene clip pads
                    for (s_idx, _) in scene_names.iter().enumerate() {
                        let row_y = grid_top + s_idx as f32 * row_h;
                        let pad_rect = Rect::from_min_size(
                            egui::pos2(col_x + 2.0, row_y + 2.0),
                            Vec2::new(col_w - 4.0, row_h - 4.0),
                        );
                        let is_playing = track.active_clip_idx == Some(s_idx)
                            || (self.active_scene_idx == Some(s_idx)
                                && self.top_bar_state.is_playing);

                        if let Some(pos) = pointer_pos {
                            if pad_rect.contains(pos) && is_click {
                                pad_track_selected = Some(t_idx);
                                clip_to_toggle = Some((t_idx, s_idx));
                            }
                        }

                        let pad_bg = if is_playing {
                            Color32::from_rgba_unmultiplied(
                                track.color_rgb[0],
                                track.color_rgb[1],
                                track.color_rgb[2],
                                75,
                            )
                        } else {
                            Color32::from_rgb(14, 18, 28)
                        };
                        painter.rect_filled(pad_rect, 3.0, pad_bg);
                        painter.rect_stroke(
                            pad_rect,
                            3.0,
                            Stroke::new(
                                if is_playing { 1.5_f32 } else { 1.0_f32 },
                                if is_playing {
                                    col
                                } else {
                                    Color32::from_rgb(28, 38, 56)
                                },
                            ),
                        );

                        let pad_label = if is_playing { "▶ Clip" } else { "⬚" };
                        let label_col = if is_playing {
                            col
                        } else {
                            Color32::from_rgb(100, 116, 139)
                        };
                        painter.text(
                            pad_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            pad_label,
                            FontId::proportional(9.0),
                            label_col,
                        );
                    }

                    // Per-Track Stop Button
                    let tr_stop_rect = Rect::from_min_size(
                        egui::pos2(
                            col_x + 2.0,
                            grid_top + scene_names.len() as f32 * row_h + 3.0,
                        ),
                        Vec2::new(col_w - 4.0, stop_h - 2.0),
                    );
                    let has_active_clip = track.active_clip_idx.is_some();
                    if let Some(pos) = pointer_pos {
                        if tr_stop_rect.contains(pos) && is_click {
                            track_to_stop = Some(t_idx);
                        }
                    }
                    let tr_stop_bg = if has_active_clip {
                        Color32::from_rgb(45, 25, 20)
                    } else {
                        Color32::from_rgb(16, 20, 30)
                    };
                    let tr_stop_border = if has_active_clip {
                        Color32::from_rgb(251, 146, 60)
                    } else {
                        Color32::from_rgb(28, 38, 56)
                    };
                    let tr_stop_label_col = if has_active_clip {
                        Color32::from_rgb(251, 146, 60)
                    } else {
                        Color32::from_rgb(100, 116, 139)
                    };
                    painter.rect_filled(tr_stop_rect, 2.0, tr_stop_bg);
                    painter.rect_stroke(tr_stop_rect, 2.0, Stroke::new(1.0_f32, tr_stop_border));
                    painter.text(
                        tr_stop_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "■ Stop",
                        FontId::proportional(8.5),
                        tr_stop_label_col,
                    );
                }

                if do_canvas_panic {
                    self.trigger_panic();
                } else if do_stop_all {
                    self.stop_all_clips();
                } else if let Some(action) = scene_action {
                    match action {
                        Some(s_idx) => {
                            self.launch_scene(s_idx);
                        }
                        None => {
                            self.stop_scene();
                        }
                    }
                } else if let Some((t_idx, s_idx)) = clip_to_toggle {
                    self.launch_track_clip(t_idx, s_idx);
                }

                if let Some(t_idx) = track_to_stop {
                    self.stop_track_clip(t_idx);
                }

                if let Some(s_idx) = pad_track_selected {
                    self.select_track_for_stage(s_idx);
                }
                if let Some(slot) = stg_node_to_select {
                    self.select_track_node(slot);
                }
                if let Some(tab) = stg_nav_tab {
                    self.top_bar_state.active_tab = tab;
                }
                if let Some(tid) = stg_open_auto_track {
                    let cur_kind = self
                        .device_rack_state
                        .selected_node_kind
                        .as_deref()
                        .or(self.inspector_state.selected_node_kind.as_deref())
                        .unwrap_or("AetherSynth");
                    let registry = crate::dsp_node_ui::DspNodeRegistry::new();
                    let param_to_open = registry
                        .get(cur_kind)
                        .and_then(|desc| desc.params.first().map(|p| p.id.clone()))
                        .unwrap_or_else(|| "gain".to_string());
                    self.open_track_automation_editor(tid, &param_to_open);
                }
                if let Some((tid, p)) = stg_open_auto_track_param {
                    self.open_track_automation_editor(tid, &p);
                }
            });
    }
}

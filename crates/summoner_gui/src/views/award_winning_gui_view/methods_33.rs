use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub(super) fn show_mixer_canvas(&mut self, ui: &mut egui::Ui) {
        let bar_h = 28.0;
        let canvas_height = (self.tracks.len() as f32 * 36.0 + 36.0 + bar_h).max(300.0);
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

                let num_ch = self.tracks.len();
                let master_w = 68.0;
                let ch_area_w = rect.width() - master_w - 12.0;
                let strip_w = (ch_area_w / num_ch as f32).max(44.0);
                let is_pro = self.top_bar_state.is_pro_mode;

                // Mixer interactions: Mute, Solo, Volume Fader, Pan Pot, 1-Click Pro View Launchers, Track Selection
                let pointer_pos = resp
                    .interact_pointer_pos()
                    .or_else(|| ui.input(|i| i.pointer.latest_pos()));
                let is_sec_click =
                    resp.secondary_clicked() || ui.input(|i| i.pointer.secondary_clicked());
                let is_interacting = resp.clicked()
                    || resp.dragged()
                    || is_sec_click
                    || ui.input(|i| i.pointer.primary_down() || i.pointer.primary_clicked());
                let is_click = resp.clicked()
                    || ui.input(|i| {
                        i.pointer.primary_clicked() || (i.pointer.primary_down() && !resp.dragged())
                    });
                let is_double = resp.double_clicked();
                let drag_delta = resp.drag_delta();

                let mut track_to_open_auto: Option<u64> = None;
                let mut track_to_open_auto_param: Option<(u64, String)> = None;
                let mut master_to_open_auto = false;
                let mut master_device_to_open_auto: Option<(usize, String)> = None;

                // 1. Top Bar inside Mixer: Title, 1-Click Pro View Switchers, Quick Utilities
                painter.rect_filled(
                    Rect::from_min_size(rect.min, Vec2::new(rect.width(), bar_h)),
                    0.0,
                    Color32::from_rgb(14, 20, 32),
                );
                painter.text(
                    egui::pos2(rect.left() + 12.0, rect.top() + 7.0),
                    egui::Align2::LEFT_TOP,
                    "CONSOLE MIXER (PRO CHANNEL STRIPS & MASTER BUS)",
                    FontId::proportional(11.0),
                    Color32::from_rgb(56, 189, 248),
                );

                let arr_header_rect = Rect::from_min_size(
                    egui::pos2(rect.left() + 320.0, rect.top() + 4.0),
                    Vec2::new(75.0, 20.0),
                );
                let pno_header_rect = Rect::from_min_size(
                    egui::pos2(arr_header_rect.right() + 4.0, rect.top() + 4.0),
                    Vec2::new(85.0, 20.0),
                );
                let mod_header_rect = Rect::from_min_size(
                    egui::pos2(pno_header_rect.right() + 4.0, rect.top() + 4.0),
                    Vec2::new(75.0, 20.0),
                );
                let stg_header_rect = Rect::from_min_size(
                    egui::pos2(mod_header_rect.right() + 4.0, rect.top() + 4.0),
                    Vec2::new(65.0, 20.0),
                );

                let unity_all_rect = Rect::from_min_size(
                    egui::pos2(stg_header_rect.right() + 8.0, rect.top() + 4.0),
                    Vec2::new(70.0, 20.0),
                );
                let mute_all_rect = Rect::from_min_size(
                    egui::pos2(unity_all_rect.right() + 4.0, rect.top() + 4.0),
                    Vec2::new(65.0, 20.0),
                );
                let auto_header_rect = Rect::from_min_size(
                    egui::pos2(mute_all_rect.right() + 4.0, rect.top() + 4.0),
                    Vec2::new(60.0, 20.0),
                );

                let arr_hov = pointer_pos
                    .map(|p| arr_header_rect.contains(p))
                    .unwrap_or(false);
                let pno_hov = pointer_pos
                    .map(|p| pno_header_rect.contains(p))
                    .unwrap_or(false);
                let mod_hov = pointer_pos
                    .map(|p| mod_header_rect.contains(p))
                    .unwrap_or(false);
                let stg_hov = pointer_pos
                    .map(|p| stg_header_rect.contains(p))
                    .unwrap_or(false);
                let unity_hov = pointer_pos
                    .map(|p| unity_all_rect.contains(p))
                    .unwrap_or(false);
                let mute_hov = pointer_pos
                    .map(|p| mute_all_rect.contains(p))
                    .unwrap_or(false);
                let auto_hov = pointer_pos
                    .map(|p| auto_header_rect.contains(p))
                    .unwrap_or(false);

                let draw_nav_btn =
                    |p: &egui::Painter, r: Rect, label: &str, is_hov: bool, text_col: Color32| {
                        let bg = if is_hov {
                            Color32::from_rgb(32, 44, 68)
                        } else {
                            Color32::from_rgb(20, 28, 44)
                        };
                        p.rect_filled(r, 3.0, bg);
                        p.rect_stroke(
                            r,
                            3.0,
                            Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)),
                        );
                        p.text(
                            r.center(),
                            egui::Align2::CENTER_CENTER,
                            label,
                            FontId::proportional(9.0),
                            text_col,
                        );
                    };

                draw_nav_btn(
                    &painter,
                    arr_header_rect,
                    "Arranger",
                    arr_hov,
                    Color32::from_rgb(200, 215, 235),
                );
                draw_nav_btn(
                    &painter,
                    pno_header_rect,
                    "Piano Roll",
                    pno_hov,
                    Color32::from_rgb(200, 215, 235),
                );
                draw_nav_btn(
                    &painter,
                    mod_header_rect,
                    "∿ Modular",
                    mod_hov,
                    Color32::from_rgb(200, 215, 235),
                );
                draw_nav_btn(
                    &painter,
                    stg_header_rect,
                    "Stage",
                    stg_hov,
                    Color32::from_rgb(200, 215, 235),
                );
                draw_nav_btn(
                    &painter,
                    unity_all_rect,
                    "↺ Unity All",
                    unity_hov,
                    Color32::from_rgb(168, 85, 247),
                );
                draw_nav_btn(
                    &painter,
                    mute_all_rect,
                    "Mute All",
                    mute_hov,
                    Color32::from_rgb(239, 68, 68),
                );
                draw_nav_btn(
                    &painter,
                    auto_header_rect,
                    "Auto",
                    auto_hov,
                    Color32::from_rgb(245, 158, 11),
                );

                if let Some(pos) = pointer_pos {
                    if is_click {
                        if arr_header_rect.contains(pos) {
                            self.top_bar_state.active_tab =
                                crate::views::modern_top_bar::ModernViewTab::Arranger;
                        } else if pno_header_rect.contains(pos) {
                            self.top_bar_state.active_tab =
                                crate::views::modern_top_bar::ModernViewTab::PianoRoll;
                        } else if mod_header_rect.contains(pos) {
                            self.top_bar_state.active_tab =
                                crate::views::modern_top_bar::ModernViewTab::Modular;
                        } else if stg_header_rect.contains(pos) {
                            self.top_bar_state.active_tab =
                                crate::views::modern_top_bar::ModernViewTab::Performance;
                        } else if unity_all_rect.contains(pos) {
                            self.reset_all_channel_faders();
                        } else if mute_all_rect.contains(pos) {
                            self.toggle_all_tracks_mute();
                        } else if auto_header_rect.contains(pos) {
                            if let Some(tr) = self.tracks.get(self.selected_track_idx) {
                                track_to_open_auto = Some(tr.id);
                            }
                        }
                    }
                }

                let top_offset = rect.top() + bar_h + 4.0;
                let strip_h = (canvas_height - bar_h - 8.0).max(180.0);

                if let Some(pos) = pointer_pos {
                    if is_interacting {
                        let mut selected_idx = None;
                        let mut node_to_select: Option<usize> = None;
                        let mut nav_to_tab: Option<crate::views::modern_top_bar::ModernViewTab> =
                            None;
                        let mut phase_to_toggle: Option<u64> = None;
                        for (idx, track) in self.tracks.iter_mut().enumerate() {
                            let sx = rect.left() + idx as f32 * strip_w;
                            let strip_rect = Rect::from_min_size(
                                egui::pos2(sx, top_offset),
                                Vec2::new(strip_w - 4.0, strip_h),
                            );
                            if strip_rect.contains(pos) {
                                let pan_y = strip_rect.top() + 32.0;
                                let pan_center = egui::pos2(strip_rect.center().x, pan_y);
                                let (m_rect, s_rect, phase_rect) = if is_pro {
                                    let btn_w = (strip_rect.width() - 14.0) / 3.0;
                                    let m = Rect::from_min_size(
                                        egui::pos2(strip_rect.left() + 4.0, pan_y + 14.0),
                                        Vec2::new(btn_w, 16.0),
                                    );
                                    let s = Rect::from_min_size(
                                        egui::pos2(m.right() + 2.0, pan_y + 14.0),
                                        Vec2::new(btn_w, 16.0),
                                    );
                                    let p = Rect::from_min_size(
                                        egui::pos2(s.right() + 2.0, pan_y + 14.0),
                                        Vec2::new(btn_w, 16.0),
                                    );
                                    (m, s, Some(p))
                                } else {
                                    let btn_w = (strip_rect.width() - 10.0) / 2.0;
                                    let m = Rect::from_min_size(
                                        egui::pos2(strip_rect.left() + 4.0, pan_y + 14.0),
                                        Vec2::new(btn_w, 16.0),
                                    );
                                    let s = Rect::from_min_size(
                                        egui::pos2(m.right() + 2.0, pan_y + 14.0),
                                        Vec2::new(btn_w, 16.0),
                                    );
                                    (m, s, None)
                                };
                                let fader_top = s_rect.bottom() + 10.0;
                                let fader_bot = strip_rect.bottom() - 20.0;

                                // 1-Click Pro View Launchers hit testing
                                let pro_nav_y = strip_rect.top() + 20.0;
                                let btn_sz = Vec2::new(8.0, 10.0);
                                let arr_btn = Rect::from_min_size(
                                    egui::pos2(strip_rect.left() + 2.0, pro_nav_y),
                                    btn_sz,
                                );
                                let p_btn = Rect::from_min_size(
                                    egui::pos2(arr_btn.right() + 1.0, pro_nav_y),
                                    btn_sz,
                                );
                                let mod_btn = Rect::from_min_size(
                                    egui::pos2(p_btn.right() + 1.0, pro_nav_y),
                                    btn_sz,
                                );
                                let stg_btn = Rect::from_min_size(
                                    egui::pos2(mod_btn.right() + 1.0, pro_nav_y),
                                    btn_sz,
                                );
                                let auto_btn = Rect::from_min_size(
                                    egui::pos2(stg_btn.right() + 1.0, pro_nav_y),
                                    btn_sz,
                                );

                                if is_pro && arr_btn.contains(pos) && is_click {
                                    selected_idx = Some(idx);
                                    nav_to_tab =
                                        Some(crate::views::modern_top_bar::ModernViewTab::Arranger);
                                } else if is_pro && p_btn.contains(pos) && is_click {
                                    selected_idx = Some(idx);
                                    nav_to_tab = Some(
                                        crate::views::modern_top_bar::ModernViewTab::PianoRoll,
                                    );
                                } else if is_pro && mod_btn.contains(pos) && is_click {
                                    selected_idx = Some(idx);
                                    nav_to_tab =
                                        Some(crate::views::modern_top_bar::ModernViewTab::Modular);
                                } else if is_pro && stg_btn.contains(pos) && is_click {
                                    selected_idx = Some(idx);
                                    nav_to_tab = Some(
                                        crate::views::modern_top_bar::ModernViewTab::Performance,
                                    );
                                } else if is_pro && auto_btn.contains(pos) && is_click {
                                    selected_idx = Some(idx);
                                    track_to_open_auto = Some(track.id);
                                } else if pos.distance(pan_center) <= 10.0 {
                                    // Interactive Pan Pot Dragging, Clicking & Double-Click Reset
                                    if is_sec_click {
                                        track_to_open_auto_param =
                                            Some((track.id, "pan".to_string()));
                                    } else if is_double {
                                        track.pan = 0.0;
                                    } else if resp.dragged() {
                                        let speed = if ui.input(|i| i.modifiers.shift) {
                                            0.003
                                        } else {
                                            0.015
                                        };
                                        track.pan = (track.pan
                                            + (drag_delta.x - drag_delta.y) * speed)
                                            .clamp(-1.0, 1.0);
                                    } else if is_click {
                                        let offset =
                                            ((pos.x - pan_center.x) / 8.0).clamp(-1.0, 1.0);
                                        track.pan = offset;
                                    }
                                    selected_idx = Some(idx);
                                } else if m_rect.contains(pos) {
                                    if is_sec_click {
                                        track_to_open_auto_param =
                                            Some((track.id, "mute".to_string()));
                                    } else if is_click {
                                        track.is_muted = !track.is_muted;
                                    }
                                    selected_idx = Some(idx);
                                } else if s_rect.contains(pos) {
                                    if is_sec_click {
                                        track_to_open_auto_param =
                                            Some((track.id, "solo".to_string()));
                                    } else if is_click {
                                        track.is_soloed = !track.is_soloed;
                                    }
                                    selected_idx = Some(idx);
                                } else if is_pro
                                    && phase_rect.map(|pr| pr.contains(pos)).unwrap_or(false)
                                {
                                    if is_sec_click {
                                        track_to_open_auto_param =
                                            Some((track.id, "phase".to_string()));
                                    } else if is_click {
                                        phase_to_toggle = Some(track.id);
                                    }
                                    selected_idx = Some(idx);
                                } else if is_pro
                                    && Rect::from_min_size(
                                        egui::pos2(strip_rect.left() + 4.0, s_rect.bottom() + 3.0),
                                        Vec2::new(strip_rect.width() - 8.0, 12.0),
                                    )
                                    .contains(pos)
                                    && (is_click || is_sec_click)
                                {
                                    selected_idx = Some(idx);
                                    node_to_select = Some(0);
                                    if is_sec_click || is_double {
                                        track_to_open_auto_param =
                                            Some((track.id, "node_0_cutoff".to_string()));
                                    }
                                } else if is_pro
                                    && Rect::from_min_size(
                                        egui::pos2(strip_rect.left() + 4.0, s_rect.bottom() + 16.0),
                                        Vec2::new(strip_rect.width() - 8.0, 12.0),
                                    )
                                    .contains(pos)
                                    && (is_click || is_sec_click)
                                {
                                    selected_idx = Some(idx);
                                    if track.device_count() >= 2 {
                                        node_to_select = Some(1);
                                        if is_sec_click || is_double {
                                            track_to_open_auto_param =
                                                Some((track.id, "node_1_cutoff".to_string()));
                                        }
                                    } else if is_click {
                                        self.modular_add_modal_open = true;
                                    }
                                } else if pos.y >= fader_top - 6.0 && pos.y <= fader_bot + 6.0 {
                                    if is_sec_click {
                                        track_to_open_auto_param =
                                            Some((track.id, "gain".to_string()));
                                    } else if is_double {
                                        track.gain = 1.0; // Double click resets to 0.0 dB unity
                                    } else {
                                        let norm = ((fader_bot - pos.y) / (fader_bot - fader_top))
                                            .clamp(0.0, 1.0);
                                        track.gain = norm * 1.5;
                                    }
                                    selected_idx = Some(idx);
                                } else if is_click {
                                    selected_idx = Some(idx);
                                }
                            }
                        }
                        if let Some(tab) = nav_to_tab {
                            self.top_bar_state.active_tab = tab;
                        }
                        if let Some(t_id) = phase_to_toggle {
                            self.toggle_track_phase_invert(t_id);
                        }
                        if let Some(s_idx) = selected_idx {
                            self.select_track_for_mixer(s_idx);
                        }
                        if let Some(slot) = node_to_select {
                            self.select_track_node(slot);
                        }
                    }
                }

                // Draw Track Channel Strips 1..8
                for (idx, track) in self.tracks.iter().enumerate() {
                    let sx = rect.left() + idx as f32 * strip_w;
                    let strip_rect = Rect::from_min_size(
                        egui::pos2(sx, top_offset),
                        Vec2::new(strip_w - 4.0, strip_h),
                    );
                    let is_sel = idx == self.selected_track_idx;
                    let bg = if is_sel {
                        Color32::from_rgb(18, 26, 42)
                    } else {
                        Color32::from_rgb(12, 16, 26)
                    };
                    painter.rect_filled(strip_rect, 4.0, bg);
                    painter.rect_stroke(
                        strip_rect,
                        4.0,
                        Stroke::new(
                            1.0_f32,
                            if is_sel {
                                Color32::from_rgb(56, 189, 248)
                            } else {
                                Color32::from_rgb(28, 38, 56)
                            },
                        ),
                    );

                    // Header color pill + Name
                    let col = Color32::from_rgb(
                        track.color_rgb[0],
                        track.color_rgb[1],
                        track.color_rgb[2],
                    );
                    painter.rect_filled(
                        Rect::from_min_size(
                            egui::pos2(strip_rect.left() + 4.0, strip_rect.top() + 4.0),
                            Vec2::new(strip_rect.width() - 8.0, 4.0),
                        ),
                        2.0,
                        col,
                    );
                    painter.text(
                        egui::pos2(strip_rect.center().x, strip_rect.top() + 11.0),
                        egui::Align2::CENTER_TOP,
                        format!("{}. {}", idx + 1, track.name),
                        FontId::proportional(9.5),
                        Color32::from_rgb(241, 245, 249),
                    );

                    // 1-Click Pro View Launchers [L] [P] [~] [S] [A] in Pro Mode
                    if is_pro {
                        let pro_nav_y = strip_rect.top() + 20.0;
                        let btn_sz = Vec2::new(8.0, 10.0);
                        let arr_btn = Rect::from_min_size(
                            egui::pos2(strip_rect.left() + 2.0, pro_nav_y),
                            btn_sz,
                        );
                        let p_btn = Rect::from_min_size(
                            egui::pos2(arr_btn.right() + 1.0, pro_nav_y),
                            btn_sz,
                        );
                        let mod_btn =
                            Rect::from_min_size(egui::pos2(p_btn.right() + 1.0, pro_nav_y), btn_sz);
                        let stg_btn = Rect::from_min_size(
                            egui::pos2(mod_btn.right() + 1.0, pro_nav_y),
                            btn_sz,
                        );
                        let auto_btn = Rect::from_min_size(
                            egui::pos2(stg_btn.right() + 1.0, pro_nav_y),
                            btn_sz,
                        );

                        painter.rect_filled(arr_btn, 2.0, Color32::from_rgb(22, 30, 46));
                        painter.text(
                            arr_btn.center(),
                            egui::Align2::CENTER_CENTER,
                            "L",
                            FontId::proportional(6.5),
                            Color32::from_rgb(200, 215, 235),
                        );

                        painter.rect_filled(p_btn, 2.0, Color32::from_rgb(22, 30, 46));
                        painter.text(
                            p_btn.center(),
                            egui::Align2::CENTER_CENTER,
                            "P",
                            FontId::proportional(6.5),
                            Color32::from_rgb(168, 85, 247),
                        );

                        painter.rect_filled(mod_btn, 2.0, Color32::from_rgb(22, 30, 46));
                        painter.text(
                            mod_btn.center(),
                            egui::Align2::CENTER_CENTER,
                            "~",
                            FontId::proportional(7.0),
                            Color32::from_rgb(56, 189, 248),
                        );

                        painter.rect_filled(stg_btn, 2.0, Color32::from_rgb(22, 30, 46));
                        painter.text(
                            stg_btn.center(),
                            egui::Align2::CENTER_CENTER,
                            "S",
                            FontId::proportional(6.5),
                            Color32::from_rgb(234, 179, 8),
                        );

                        painter.rect_filled(auto_btn, 2.0, Color32::from_rgb(22, 30, 46));
                        painter.text(
                            auto_btn.center(),
                            egui::Align2::CENTER_CENTER,
                            "A",
                            FontId::proportional(6.5),
                            Color32::from_rgb(245, 158, 11),
                        );
                    }

                    // Tactile Rotary Pan Pot with 12 o'clock center tick and angle needle
                    let pan_y = strip_rect.top() + 32.0;
                    let pan_center = egui::pos2(strip_rect.center().x, pan_y);
                    painter.circle_filled(pan_center, 8.0, Color32::from_rgb(18, 24, 36));
                    painter.circle_stroke(
                        pan_center,
                        8.0,
                        Stroke::new(1.0_f32, Color32::from_rgb(45, 60, 85)),
                    );

                    // 12 o'clock center tick
                    painter.line_segment(
                        [
                            egui::pos2(pan_center.x, pan_center.y - 8.0),
                            egui::pos2(pan_center.x, pan_center.y - 5.0),
                        ],
                        Stroke::new(1.0_f32, Color32::from_rgb(148, 163, 184)),
                    );

                    // Dynamic angle needle
                    let pan_angle =
                        track.pan * 135.0_f32.to_radians() - std::f32::consts::FRAC_PI_2;
                    let needle_col = if track.pan.abs() < 0.05 {
                        Color32::from_rgb(200, 215, 235)
                    } else if track.pan < 0.0 {
                        Color32::from_rgb(245, 158, 11) // Warm amber for Left
                    } else {
                        Color32::from_rgb(56, 189, 248) // Radiant cyan for Right
                    };
                    let nx = pan_center.x + pan_angle.cos() * 6.5;
                    let ny = pan_center.y + pan_angle.sin() * 6.5;
                    painter.line_segment(
                        [pan_center, egui::pos2(nx, ny)],
                        Stroke::new(1.5_f32, needle_col),
                    );
                    painter.circle_filled(pan_center, 2.0, needle_col);

                    // Mute / Solo / Phase Invert Buttons
                    let (m_rect, s_rect, phase_rect) = if is_pro {
                        let btn_w = (strip_rect.width() - 14.0) / 3.0;
                        let m = Rect::from_min_size(
                            egui::pos2(strip_rect.left() + 4.0, pan_y + 14.0),
                            Vec2::new(btn_w, 16.0),
                        );
                        let s = Rect::from_min_size(
                            egui::pos2(m.right() + 2.0, pan_y + 14.0),
                            Vec2::new(btn_w, 16.0),
                        );
                        let p = Rect::from_min_size(
                            egui::pos2(s.right() + 2.0, pan_y + 14.0),
                            Vec2::new(btn_w, 16.0),
                        );
                        (m, s, Some(p))
                    } else {
                        let btn_w = (strip_rect.width() - 10.0) / 2.0;
                        let m = Rect::from_min_size(
                            egui::pos2(strip_rect.left() + 4.0, pan_y + 14.0),
                            Vec2::new(btn_w, 16.0),
                        );
                        let s = Rect::from_min_size(
                            egui::pos2(m.right() + 2.0, pan_y + 14.0),
                            Vec2::new(btn_w, 16.0),
                        );
                        (m, s, None)
                    };
                    painter.rect_filled(
                        m_rect,
                        2.0,
                        if track.is_muted {
                            Color32::from_rgb(239, 68, 68)
                        } else {
                            Color32::from_rgb(24, 34, 50)
                        },
                    );
                    painter.text(
                        m_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "M",
                        FontId::proportional(8.0),
                        Color32::WHITE,
                    );
                    painter.rect_filled(
                        s_rect,
                        2.0,
                        if track.is_soloed {
                            Color32::from_rgb(234, 179, 8)
                        } else {
                            Color32::from_rgb(24, 34, 50)
                        },
                    );
                    painter.text(
                        s_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "S",
                        FontId::proportional(8.0),
                        Color32::WHITE,
                    );
                    if let Some(p_r) = phase_rect {
                        let is_inv = self.is_track_phase_inverted(track.id);
                        painter.rect_filled(
                            p_r,
                            2.0,
                            if is_inv {
                                Color32::from_rgb(245, 158, 11)
                            } else {
                                Color32::from_rgb(24, 34, 50)
                            },
                        );
                        painter.text(
                            p_r.center(),
                            egui::Align2::CENTER_CENTER,
                            "Ø",
                            FontId::proportional(8.5),
                            if is_inv {
                                Color32::from_rgb(10, 14, 24)
                            } else {
                                Color32::WHITE
                            },
                        );
                    }

                    // DSP Multi-Slot Insert Chips in Pro Mode
                    let fader_top = if is_pro {
                        let inserts_top = s_rect.bottom() + 3.0;
                        let chip0_rect = Rect::from_min_size(
                            egui::pos2(strip_rect.left() + 4.0, inserts_top),
                            Vec2::new(strip_rect.width() - 8.0, 12.0),
                        );
                        let chip1_rect = Rect::from_min_size(
                            egui::pos2(strip_rect.left() + 4.0, inserts_top + 13.0),
                            Vec2::new(strip_rect.width() - 8.0, 12.0),
                        );

                        let d0_disp = track
                            .device_name_at(0)
                            .unwrap_or_else(|| track.primary_device_name());
                        let d0_short = if d0_disp.len() > 6 {
                            format!("{}..", &d0_disp[..5])
                        } else {
                            d0_disp.to_string()
                        };
                        let is_d0_sel = is_sel && self.selected_node_idx == 0;
                        painter.rect_filled(
                            chip0_rect,
                            2.0,
                            if is_d0_sel {
                                Color32::from_rgb(28, 44, 72)
                            } else {
                                Color32::from_rgb(18, 24, 38)
                            },
                        );
                        painter.rect_stroke(
                            chip0_rect,
                            2.0,
                            Stroke::new(
                                1.0_f32,
                                if is_d0_sel {
                                    Color32::from_rgb(56, 189, 248)
                                } else {
                                    Color32::from_rgb(38, 52, 75)
                                },
                            ),
                        );
                        painter.text(
                            chip0_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            d0_short.to_string(),
                            FontId::proportional(7.5),
                            Color32::from_rgb(220, 230, 245),
                        );

                        if track.device_count() >= 2 {
                            let d1_disp = track.device_name_at(1).unwrap_or("Effect");
                            let d1_short = if d1_disp.len() > 6 {
                                format!("{}..", &d1_disp[..5])
                            } else {
                                d1_disp.to_string()
                            };
                            let is_d1_sel = is_sel && self.selected_node_idx == 1;
                            painter.rect_filled(
                                chip1_rect,
                                2.0,
                                if is_d1_sel {
                                    Color32::from_rgb(28, 44, 72)
                                } else {
                                    Color32::from_rgb(18, 24, 38)
                                },
                            );
                            painter.rect_stroke(
                                chip1_rect,
                                2.0,
                                Stroke::new(
                                    1.0_f32,
                                    if is_d1_sel {
                                        Color32::from_rgb(56, 189, 248)
                                    } else {
                                        Color32::from_rgb(38, 52, 75)
                                    },
                                ),
                            );
                            painter.text(
                                chip1_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                d1_short.to_string(),
                                FontId::proportional(7.5),
                                Color32::from_rgb(220, 230, 245),
                            );
                        } else {
                            painter.rect_filled(chip1_rect, 2.0, Color32::from_rgb(14, 18, 28));
                            painter.rect_stroke(
                                chip1_rect,
                                2.0,
                                Stroke::new(1.0_f32, Color32::from_rgb(32, 42, 60)),
                            );
                            painter.text(
                                chip1_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                "+ FX",
                                FontId::proportional(7.5),
                                Color32::from_rgb(100, 116, 139),
                            );
                        }

                        inserts_top + 26.0 + 4.0
                    } else {
                        s_rect.bottom() + 10.0
                    };
                    let fader_bot = strip_rect.bottom() - 20.0;
                    let fader_x = strip_rect.left() + strip_rect.width() * 0.35;
                    painter.line_segment(
                        [
                            egui::pos2(fader_x, fader_top),
                            egui::pos2(fader_x, fader_bot),
                        ],
                        Stroke::new(2.0_f32, Color32::from_rgb(8, 12, 18)),
                    );
                    let thumb_y =
                        fader_bot - (track.gain / 1.5).clamp(0.0, 1.0) * (fader_bot - fader_top);
                    let thumb_r =
                        Rect::from_center_size(egui::pos2(fader_x, thumb_y), Vec2::new(18.0, 8.0));
                    painter.rect_filled(thumb_r, 2.0, col);
                    painter.rect_stroke(thumb_r, 2.0, Stroke::new(1.0_f32, Color32::WHITE));

                    // Stereo Peak Meter Ladder
                    let meter_x = strip_rect.right() - 14.0;
                    let meter_w = 8.0;
                    let meter_rect = Rect::from_min_size(
                        egui::pos2(meter_x, fader_top),
                        Vec2::new(meter_w, fader_bot - fader_top),
                    );
                    painter.rect_filled(meter_rect, 1.0, Color32::from_rgb(6, 10, 16));
                    let fill_m_h =
                        (meter_rect.height() * (track.gain / 1.5).clamp(0.0, 1.0)).max(2.0);
                    let fill_m_rect = Rect::from_min_max(
                        egui::pos2(meter_rect.left(), meter_rect.bottom() - fill_m_h),
                        meter_rect.right_bottom(),
                    );
                    painter.rect_filled(fill_m_rect, 1.0, col);

                    // dB readout
                    painter.text(
                        egui::pos2(strip_rect.center().x, strip_rect.bottom() - 10.0),
                        egui::Align2::CENTER_CENTER,
                        format!("{:.1}dB", (track.gain - 1.0) * 12.0),
                        FontId::proportional(8.0),
                        Color32::from_rgb(148, 163, 184),
                    );
                }

                // Master Bus Strip on the Right
                let m_x = rect.right() - master_w - 4.0;
                let m_strip =
                    Rect::from_min_size(egui::pos2(m_x, top_offset), Vec2::new(master_w, strip_h));
                painter.rect_filled(m_strip, 4.0, Color32::from_rgb(16, 24, 38));
                let m_stroke_col = if self.inspecting_master {
                    Color32::from_rgb(251, 191, 36)
                } else {
                    Color32::from_rgb(56, 189, 248)
                };
                let m_stroke_w = if self.inspecting_master {
                    2.0_f32
                } else {
                    1.5_f32
                };
                painter.rect_stroke(m_strip, 4.0, Stroke::new(m_stroke_w, m_stroke_col));
                painter.text(
                    egui::pos2(m_strip.center().x, m_strip.top() + 6.0),
                    egui::Align2::CENTER_TOP,
                    "MASTER",
                    FontId::proportional(11.0),
                    m_stroke_col,
                );

                // Master Mute & Mono Audition Buttons Side-by-Side
                let btn_w = (m_strip.width() - 15.0) / 2.0;
                let m_mute_rect = Rect::from_min_size(
                    egui::pos2(m_strip.left() + 5.0, m_strip.top() + 18.0),
                    Vec2::new(btn_w, 11.0),
                );
                let m_mono_rect = Rect::from_min_size(
                    egui::pos2(m_mute_rect.right() + 4.0, m_strip.top() + 18.0),
                    Vec2::new(btn_w, 11.0),
                );

                let m_mute_bg = if self.is_master_muted {
                    Color32::from_rgb(239, 68, 68)
                } else {
                    Color32::from_rgb(24, 34, 52)
                };
                painter.rect_filled(m_mute_rect, 2.0, m_mute_bg);
                painter.text(
                    m_mute_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    if self.is_master_muted {
                        "MUTED"
                    } else {
                        "MUTE"
                    },
                    FontId::proportional(7.0),
                    Color32::WHITE,
                );

                let m_mono_bg = if self.is_master_mono {
                    Color32::from_rgb(56, 189, 248)
                } else {
                    Color32::from_rgb(24, 34, 52)
                };
                let m_mono_fg = if self.is_master_mono {
                    Color32::from_rgb(10, 14, 24)
                } else {
                    Color32::from_rgb(148, 163, 184)
                };
                painter.rect_filled(m_mono_rect, 2.0, m_mono_bg);
                painter.text(
                    m_mono_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    if self.is_master_mono { "MONO" } else { "ST" },
                    FontId::proportional(7.0),
                    m_mono_fg,
                );

                let m_fader_top = if is_pro {
                    m_strip.top() + 61.0
                } else {
                    m_strip.top() + 32.0
                };
                let m_fader_bot = m_strip.bottom() - 24.0;
                let m_fader_x = m_strip.left() + m_strip.width() * 0.35;

                let m_chip0 = Rect::from_min_size(
                    egui::pos2(m_strip.left() + 4.0, m_strip.top() + 32.0),
                    Vec2::new(m_strip.width() - 8.0, 12.0),
                );
                let m_chip1 = Rect::from_min_size(
                    egui::pos2(m_strip.left() + 4.0, m_strip.top() + 45.0),
                    Vec2::new(m_strip.width() - 8.0, 12.0),
                );

                let m_unity_rect = Rect::from_min_size(
                    egui::pos2(m_strip.left() + 5.0, m_fader_bot + 1.0),
                    Vec2::new(btn_w, 10.0),
                );
                let m_auto_rect = Rect::from_min_size(
                    egui::pos2(m_unity_rect.right() + 4.0, m_fader_bot + 1.0),
                    Vec2::new(btn_w, 10.0),
                );

                if let Some(pos) = pointer_pos {
                    if is_interacting && m_strip.contains(pos) {
                        if m_mute_rect.contains(pos) {
                            if is_sec_click {
                                self.open_master_mute_automation_editor();
                            } else if is_click {
                                self.toggle_master_mute();
                            }
                        } else if m_mono_rect.contains(pos) {
                            if is_sec_click {
                                self.open_master_mono_automation_editor();
                            } else if is_click {
                                self.toggle_master_mono();
                            }
                        } else if m_unity_rect.contains(pos) {
                            if is_sec_click {
                                self.open_master_trim_automation_editor();
                            } else if is_click {
                                self.reset_master_gain();
                            }
                        } else if m_auto_rect.contains(pos) && (is_click || is_sec_click) {
                            master_to_open_auto = true;
                        } else if is_pro && m_chip0.contains(pos) && (is_click || is_sec_click) {
                            self.select_master_node(0);
                            if is_sec_click || is_double {
                                master_device_to_open_auto = Some((0, "cutoff".to_string()));
                            }
                        } else if is_pro && m_chip1.contains(pos) && (is_click || is_sec_click) {
                            if self.master_chain_devices.len() >= 2 {
                                self.select_master_node(1);
                                if is_sec_click || is_double {
                                    master_device_to_open_auto = Some((1, "threshold".to_string()));
                                }
                            } else if is_click {
                                self.modular_add_modal_open = true;
                            }
                        } else if pos.y >= m_fader_top - 6.0 && pos.y <= m_fader_bot + 6.0 {
                            if is_sec_click {
                                self.open_master_automation_editor();
                            } else if is_double {
                                self.reset_master_gain();
                            } else {
                                let norm = ((m_fader_bot - pos.y) / (m_fader_bot - m_fader_top))
                                    .clamp(0.0, 1.0);
                                self.top_bar_state.master_gain = norm * 2.0;
                                self.is_master_muted = false;
                            }
                        } else if is_click {
                            self.select_master();
                        }
                    }
                }

                // Draw Master Inserts in Pro Mode
                if is_pro {
                    let m_dev0_name = self
                        .master_chain_devices
                        .first()
                        .map(|d| d.display_name.as_str())
                        .unwrap_or("Master EQ");
                    let m_dev0_short = if m_dev0_name.chars().count() > 6 {
                        let pfx: String = m_dev0_name.chars().take(5).collect();
                        format!("{}..", pfx)
                    } else {
                        m_dev0_name.to_string()
                    };
                    let is_m0_sel = self.selected_master_chain_idx == 0;
                    painter.rect_filled(
                        m_chip0,
                        2.0,
                        if is_m0_sel {
                            Color32::from_rgb(28, 44, 72)
                        } else {
                            Color32::from_rgb(18, 24, 38)
                        },
                    );
                    painter.rect_stroke(
                        m_chip0,
                        2.0,
                        Stroke::new(
                            1.0_f32,
                            if is_m0_sel {
                                Color32::from_rgb(56, 189, 248)
                            } else {
                                Color32::from_rgb(38, 52, 75)
                            },
                        ),
                    );
                    painter.text(
                        m_chip0.center(),
                        egui::Align2::CENTER_CENTER,
                        m_dev0_short.to_string(),
                        FontId::proportional(7.5),
                        Color32::from_rgb(220, 230, 245),
                    );

                    if self.master_chain_devices.len() >= 2 {
                        let m_dev1_name = self
                            .master_chain_devices
                            .get(1)
                            .map(|d| d.display_name.as_str())
                            .unwrap_or("Limiter");
                        let m_dev1_short = if m_dev1_name.chars().count() > 6 {
                            let pfx: String = m_dev1_name.chars().take(5).collect();
                            format!("{}..", pfx)
                        } else {
                            m_dev1_name.to_string()
                        };
                        let is_m1_sel = self.selected_master_chain_idx == 1;
                        painter.rect_filled(
                            m_chip1,
                            2.0,
                            if is_m1_sel {
                                Color32::from_rgb(28, 44, 72)
                            } else {
                                Color32::from_rgb(18, 24, 38)
                            },
                        );
                        painter.rect_stroke(
                            m_chip1,
                            2.0,
                            Stroke::new(
                                1.0_f32,
                                if is_m1_sel {
                                    Color32::from_rgb(56, 189, 248)
                                } else {
                                    Color32::from_rgb(38, 52, 75)
                                },
                            ),
                        );
                        painter.text(
                            m_chip1.center(),
                            egui::Align2::CENTER_CENTER,
                            m_dev1_short.to_string(),
                            FontId::proportional(7.5),
                            Color32::from_rgb(220, 230, 245),
                        );
                    } else {
                        painter.rect_filled(m_chip1, 2.0, Color32::from_rgb(14, 18, 28));
                        painter.rect_stroke(
                            m_chip1,
                            2.0,
                            Stroke::new(1.0_f32, Color32::from_rgb(32, 42, 60)),
                        );
                        painter.text(
                            m_chip1.center(),
                            egui::Align2::CENTER_CENTER,
                            "+ FX",
                            FontId::proportional(7.5),
                            Color32::from_rgb(100, 116, 139),
                        );
                    }
                }

                // Draw Master fader slot & thumb
                painter.line_segment(
                    [
                        egui::pos2(m_fader_x, m_fader_top),
                        egui::pos2(m_fader_x, m_fader_bot),
                    ],
                    Stroke::new(2.5_f32, Color32::from_rgb(8, 12, 18)),
                );
                let m_norm = (self.top_bar_state.master_gain / 2.0).clamp(0.0, 1.0);
                let m_thumb_y = m_fader_bot - m_norm * (m_fader_bot - m_fader_top);
                let m_thumb_r =
                    Rect::from_center_size(egui::pos2(m_fader_x, m_thumb_y), Vec2::new(20.0, 9.0));
                painter.rect_filled(m_thumb_r, 2.0, Color32::from_rgb(56, 189, 248));
                painter.rect_stroke(m_thumb_r, 2.0, Stroke::new(1.0_f32, Color32::WHITE));

                // Master Unity Reset & Auto Buttons [0dB] [Auto]
                painter.rect_filled(m_unity_rect, 2.0, Color32::from_rgb(22, 30, 46));
                painter.text(
                    m_unity_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "0dB",
                    FontId::proportional(7.0),
                    Color32::from_rgb(168, 85, 247),
                );

                painter.rect_filled(m_auto_rect, 2.0, Color32::from_rgb(22, 30, 46));
                painter.text(
                    m_auto_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "Auto",
                    FontId::proportional(7.0),
                    Color32::from_rgb(245, 158, 11),
                );

                // Dual Stereo Master VU Meter
                let m_meter_x = m_strip.right() - 18.0;
                let m_meter_rect = Rect::from_min_size(
                    egui::pos2(m_meter_x, m_fader_top),
                    Vec2::new(12.0, m_fader_bot - m_fader_top),
                );
                painter.rect_filled(m_meter_rect, 1.0, Color32::from_rgb(6, 10, 16));
                let m_fill_h = (m_meter_rect.height() * m_norm).max(2.0);
                let m_fill_rect = Rect::from_min_max(
                    egui::pos2(m_meter_rect.left(), m_meter_rect.bottom() - m_fill_h),
                    m_meter_rect.right_bottom(),
                );
                painter.rect_filled(
                    m_fill_rect,
                    1.0,
                    if self.is_master_muted {
                        Color32::from_rgb(100, 116, 139)
                    } else {
                        Color32::from_rgb(16, 185, 129)
                    },
                );

                let m_db = if self.top_bar_state.master_gain > 0.001 {
                    (self.top_bar_state.master_gain - 1.0) * 12.0
                } else {
                    -96.0
                };
                let m_txt = if self.is_master_muted {
                    "-∞ dB".to_string()
                } else {
                    format!("{:.1}dB", m_db)
                };
                painter.text(
                    egui::pos2(m_strip.center().x, m_strip.bottom() - 10.0),
                    egui::Align2::CENTER_CENTER,
                    m_txt,
                    FontId::proportional(8.0),
                    Color32::from_rgb(56, 189, 248),
                );

                // Handle pending automation window requests from mixer strip
                if let Some(tid) = track_to_open_auto {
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
                if let Some((tid, p)) = track_to_open_auto_param {
                    self.open_track_automation_editor(tid, &p);
                }
                if master_to_open_auto {
                    self.open_master_automation_editor();
                }
                if let Some((m_slot, p)) = master_device_to_open_auto {
                    self.open_master_device_automation_editor(m_slot, &p);
                }
            });
    }
}

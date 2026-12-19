use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub(super) fn show_arranger_canvas(&mut self, ui: &mut egui::Ui) {
        self.show_arranger_toolbar(ui);

        let rack_reserve = if self.device_rack_state.is_minimized {
            56.0
        } else {
            225.0
        };
        let min_canvas_h = (self.tracks.len() as f32 * 38.0 + 40.0).max(260.0);
        let canvas_height = (ui.available_height() - rack_reserve).max(min_canvas_h);
        let dark_mode = ui.visuals().dark_mode;
        let canvas_bg = if dark_mode {
            Color32::from_rgb(10, 14, 24)
        } else {
            Color32::from_rgb(245, 247, 250)
        };
        let canvas_stroke = if dark_mode {
            Color32::from_rgb(28, 40, 60)
        } else {
            Color32::from_rgb(203, 213, 225)
        };
        egui::Frame::none()
            .fill(canvas_bg)
            .stroke(Stroke::new(1.0_f32, canvas_stroke))
            .rounding(Rounding::same(6.0))
            .show(ui, |ui| {
                ui.set_height(canvas_height);
                let (resp, painter) = ui.allocate_painter(
                    Vec2::new(ui.available_width(), canvas_height),
                    egui::Sense::click_and_drag(),
                );
                let rect = resp.rect;

                let is_pro = self.top_bar_state.is_pro_mode;
                let header_w = if is_pro { 214.0 } else { 140.0 };
                let track_area_w = (rect.width() - header_w).max(200.0);
                let ppb = track_area_w / 18.0; // 18 measures visible

                // 1. Timeline Header Ruler (Measures 1..17)
                let ruler_h = 28.0;
                let ruler_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), ruler_h));
                let ruler_bg = if dark_mode {
                    Color32::from_rgb(14, 20, 32)
                } else {
                    Color32::from_rgb(226, 232, 240)
                };
                let ruler_border = if dark_mode {
                    Color32::from_rgb(36, 50, 74)
                } else {
                    Color32::from_rgb(203, 213, 225)
                };
                painter.rect_filled(ruler_rect, 0.0, ruler_bg);
                painter.line_segment(
                    [ruler_rect.left_bottom(), ruler_rect.right_bottom()],
                    Stroke::new(1.0_f32, ruler_border),
                );

                // Loop Bracket
                let loop_x1 = rect.left() + header_w + self.loop_start_beat * ppb;
                let loop_x2 = rect.left() + header_w + self.loop_end_beat * ppb;
                let loop_rect = Rect::from_min_max(
                    egui::pos2(loop_x1, ruler_rect.top() + 2.0),
                    egui::pos2(loop_x2, ruler_rect.bottom() - 2.0),
                );
                painter.rect_filled(
                    loop_rect,
                    2.0,
                    Color32::from_rgba_unmultiplied(56, 189, 248, 40),
                );
                painter.line_segment(
                    [loop_rect.left_top(), loop_rect.left_bottom()],
                    Stroke::new(2.0_f32, Color32::from_rgb(56, 189, 248)),
                );
                painter.line_segment(
                    [loop_rect.right_top(), loop_rect.right_bottom()],
                    Stroke::new(2.0_f32, Color32::from_rgb(56, 189, 248)),
                );

                let bar_div_col = if dark_mode {
                    Color32::from_rgb(50, 65, 90)
                } else {
                    Color32::from_rgb(180, 192, 208)
                };
                let bar_num_col = if dark_mode {
                    Color32::from_rgb(148, 163, 184)
                } else {
                    Color32::from_rgb(71, 85, 105)
                };
                for bar in 1..=17 {
                    let bar_x = rect.left() + header_w + ((bar - 1) as f32 * 4.0 * ppb);
                    painter.line_segment(
                        [
                            egui::pos2(bar_x, ruler_rect.top()),
                            egui::pos2(bar_x, ruler_rect.bottom()),
                        ],
                        Stroke::new(1.0_f32, bar_div_col),
                    );
                    painter.text(
                        egui::pos2(bar_x + 4.0, ruler_rect.top() + 6.0),
                        egui::Align2::LEFT_TOP,
                        format!("{}", bar),
                        FontId::proportional(10.0),
                        bar_num_col,
                    );
                }

                // Arranger Tools Selector (Pointer / Slice / Fade)
                let tool_btn_w = 40.0;
                let tool_btn_h = 20.0;
                let t_pointer = Rect::from_min_size(
                    egui::pos2(rect.left() + 4.0, ruler_rect.top() + 4.0),
                    Vec2::new(tool_btn_w, tool_btn_h),
                );
                let t_slice = Rect::from_min_size(
                    egui::pos2(rect.left() + 48.0, ruler_rect.top() + 4.0),
                    Vec2::new(tool_btn_w, tool_btn_h),
                );
                let t_fade = Rect::from_min_size(
                    egui::pos2(rect.left() + 92.0, ruler_rect.top() + 4.0),
                    Vec2::new(tool_btn_w + 2.0, tool_btn_h),
                );

                let tool_idle_bg = if dark_mode {
                    Color32::from_rgb(20, 28, 44)
                } else {
                    Color32::from_rgb(203, 213, 225)
                };
                let tool_idle_fg = if dark_mode {
                    Color32::WHITE
                } else {
                    Color32::from_rgb(30, 41, 59)
                };
                let p_active = self.arranger_tool_mode == ArrangerToolMode::Pointer;
                let s_active = self.arranger_tool_mode == ArrangerToolMode::Slice;
                let f_active = self.arranger_tool_mode == ArrangerToolMode::Fade;
                let p_bg = if p_active {
                    Color32::from_rgb(26, 140, 255)
                } else {
                    tool_idle_bg
                };
                let s_bg = if s_active {
                    Color32::from_rgb(236, 72, 153)
                } else {
                    tool_idle_bg
                };
                let f_bg = if f_active {
                    Color32::from_rgb(16, 185, 129)
                } else {
                    tool_idle_bg
                };

                painter.rect_filled(t_pointer, 3.0, p_bg);
                painter.text(
                    t_pointer.center(),
                    egui::Align2::CENTER_CENTER,
                    "Sel",
                    FontId::proportional(9.5),
                    if p_active {
                        Color32::WHITE
                    } else {
                        tool_idle_fg
                    },
                );

                painter.rect_filled(t_slice, 3.0, s_bg);
                painter.text(
                    t_slice.center(),
                    egui::Align2::CENTER_CENTER,
                    "Cut",
                    FontId::proportional(9.5),
                    if s_active {
                        Color32::WHITE
                    } else {
                        tool_idle_fg
                    },
                );

                painter.rect_filled(t_fade, 3.0, f_bg);
                painter.text(
                    t_fade.center(),
                    egui::Align2::CENTER_CENTER,
                    "Fade",
                    FontId::proportional(9.5),
                    if f_active {
                        Color32::WHITE
                    } else {
                        tool_idle_fg
                    },
                );

                let s_key_pressed = ui.input(|i| i.key_pressed(egui::Key::S) && !i.modifiers.ctrl);

                // Interaction handling (Scrubbing playhead, selecting track, adjusting track gain)
                let pointer_pos = resp
                    .interact_pointer_pos()
                    .or_else(|| ui.input(|i| i.pointer.latest_pos()));
                let is_interacting = resp.clicked()
                    || resp.dragged()
                    || ui.input(|i| i.pointer.primary_down() || i.pointer.primary_clicked());
                let is_click = resp.clicked()
                    || ui.input(|i| {
                        i.pointer.primary_clicked() || (i.pointer.primary_down() && !resp.dragged())
                    });
                let is_sec_click =
                    resp.secondary_clicked() || ui.input(|i| i.pointer.secondary_clicked());
                let is_double = resp.double_clicked()
                    || ui.input(|i| {
                        i.pointer
                            .button_double_clicked(egui::PointerButton::Primary)
                    });

                if let Some(pos) = pointer_pos {
                    if is_click {
                        if t_pointer.contains(pos) {
                            self.arranger_tool_mode = ArrangerToolMode::Pointer;
                        } else if t_slice.contains(pos) {
                            self.arranger_tool_mode = ArrangerToolMode::Slice;
                        } else if t_fade.contains(pos) {
                            self.arranger_tool_mode = ArrangerToolMode::Fade;
                        }
                    }

                    if is_interacting || is_sec_click {
                        if pos.y <= rect.top() + ruler_h && pos.x >= rect.left() + header_w {
                            let beat = ((pos.x - (rect.left() + header_w)) / ppb).max(0.0);
                            self.playhead_beat = beat;
                        } else if pos.y > rect.top() + ruler_h {
                            let mut selected_idx = None;
                            let mut node_to_select: Option<usize> = None;
                            let mut track_to_open_auto = None;
                            let mut track_to_open_auto_param: Option<(u64, String)> = None;
                            let row_h = 32.0;
                            for (idx, track) in self.tracks.iter_mut().enumerate() {
                                let row_top = rect.top() + ruler_h + (idx as f32 * (row_h + 2.0));
                                let head_rect = Rect::from_min_size(
                                    egui::pos2(rect.left(), row_top),
                                    Vec2::new(header_w, row_h),
                                );
                                let lane_rect = Rect::from_min_size(
                                    egui::pos2(rect.left() + header_w, row_top),
                                    Vec2::new(track_area_w, row_h),
                                );

                                let pill_rect = if is_pro {
                                    Rect::from_min_size(
                                        egui::pos2(
                                            head_rect.left() + 124.0,
                                            head_rect.center().y - 4.0,
                                        ),
                                        Vec2::new(24.0, 8.0),
                                    )
                                } else {
                                    Rect::from_min_size(
                                        egui::pos2(
                                            head_rect.left() + 72.0,
                                            head_rect.center().y - 4.0,
                                        ),
                                        Vec2::new(45.0, 8.0),
                                    )
                                };

                                let m_rect = Rect::from_min_size(
                                    egui::pos2(head_rect.left() + 70.0, head_rect.center().y - 8.0),
                                    Vec2::new(16.0, 16.0),
                                );
                                let s_rect = Rect::from_min_size(
                                    egui::pos2(head_rect.left() + 88.0, head_rect.center().y - 8.0),
                                    Vec2::new(16.0, 16.0),
                                );
                                let a_rect = Rect::from_min_size(
                                    egui::pos2(
                                        head_rect.left() + 106.0,
                                        head_rect.center().y - 8.0,
                                    ),
                                    Vec2::new(16.0, 16.0),
                                );
                                let p_rect = Rect::from_min_size(
                                    egui::pos2(
                                        head_rect.left() + 150.0,
                                        head_rect.center().y - 7.0,
                                    ),
                                    Vec2::new(10.0, 14.0),
                                );
                                let mod_rect = Rect::from_min_size(
                                    egui::pos2(
                                        head_rect.left() + 162.0,
                                        head_rect.center().y - 7.0,
                                    ),
                                    Vec2::new(10.0, 14.0),
                                );
                                let mix_rect = Rect::from_min_size(
                                    egui::pos2(
                                        head_rect.left() + 174.0,
                                        head_rect.center().y - 7.0,
                                    ),
                                    Vec2::new(10.0, 14.0),
                                );
                                let stg_rect = Rect::from_min_size(
                                    egui::pos2(
                                        head_rect.left() + 186.0,
                                        head_rect.center().y - 7.0,
                                    ),
                                    Vec2::new(10.0, 14.0),
                                );
                                let auto_rect = Rect::from_min_size(
                                    egui::pos2(
                                        head_rect.left() + 198.0,
                                        head_rect.center().y - 7.0,
                                    ),
                                    Vec2::new(10.0, 14.0),
                                );

                                if is_pro && m_rect.contains(pos) && is_click {
                                    track.is_muted = !track.is_muted;
                                    selected_idx = Some(idx);
                                } else if is_pro && s_rect.contains(pos) && is_click {
                                    track.is_soloed = !track.is_soloed;
                                    selected_idx = Some(idx);
                                } else if is_pro && a_rect.contains(pos) && is_click {
                                    track.is_armed = !track.is_armed;
                                    selected_idx = Some(idx);
                                } else if is_pro && p_rect.contains(pos) && is_click {
                                    selected_idx = Some(idx);
                                    self.selected_track_idx = idx;
                                    self.top_bar_state.active_tab =
                                        crate::views::modern_top_bar::ModernViewTab::PianoRoll;
                                } else if is_pro && mod_rect.contains(pos) && is_click {
                                    selected_idx = Some(idx);
                                    self.selected_track_idx = idx;
                                    self.top_bar_state.active_tab =
                                        crate::views::modern_top_bar::ModernViewTab::Modular;
                                } else if is_pro && mix_rect.contains(pos) && is_click {
                                    selected_idx = Some(idx);
                                    self.selected_track_idx = idx;
                                    self.top_bar_state.active_tab =
                                        crate::views::modern_top_bar::ModernViewTab::Mixer;
                                } else if is_pro && stg_rect.contains(pos) && is_click {
                                    selected_idx = Some(idx);
                                    self.selected_track_idx = idx;
                                    self.top_bar_state.active_tab =
                                        crate::views::modern_top_bar::ModernViewTab::Performance;
                                } else if is_pro && auto_rect.contains(pos) && is_click {
                                    selected_idx = Some(idx);
                                    self.selected_track_idx = idx;
                                    track_to_open_auto = Some(track.id);
                                } else if is_pro
                                    && Rect::from_min_size(
                                        egui::pos2(head_rect.left() + 18.0, head_rect.top() + 18.0),
                                        Vec2::new(52.0, 10.0),
                                    )
                                    .contains(pos)
                                    && (is_click || is_sec_click)
                                {
                                    selected_idx = Some(idx);
                                    let rel_x = pos.x - (head_rect.left() + 18.0);
                                    let d_count = track.device_count().max(1);
                                    if d_count == 1 {
                                        if rel_x <= 38.0 {
                                            node_to_select = Some(0);
                                            if is_sec_click {
                                                track_to_open_auto = Some(track.id);
                                            }
                                        } else {
                                            self.modular_add_modal_open = true;
                                        }
                                    } else {
                                        if rel_x <= 22.0 {
                                            node_to_select = Some(0);
                                            if is_sec_click {
                                                track_to_open_auto_param =
                                                    Some((track.id, "node_0_cutoff".to_string()));
                                            }
                                        } else if rel_x <= 44.0 {
                                            node_to_select = Some(1);
                                            if is_sec_click {
                                                track_to_open_auto_param =
                                                    Some((track.id, "node_1_cutoff".to_string()));
                                            }
                                        } else {
                                            self.modular_add_modal_open = true;
                                        }
                                    }
                                } else if pill_rect.expand(4.0).contains(pos) {
                                    if is_double {
                                        track.gain = 1.0;
                                    } else {
                                        let new_gain =
                                            ((pos.x - pill_rect.left()) / pill_rect.width() * 1.5)
                                                .clamp(0.0, 1.5);
                                        track.gain = new_gain;
                                    }
                                    selected_idx = Some(idx);
                                } else if (head_rect.contains(pos) || lane_rect.contains(pos))
                                    && is_click
                                {
                                    selected_idx = Some(idx);
                                }
                            }
                            if let Some(s_idx) = selected_idx {
                                self.select_track_for_arranger(s_idx);
                            }
                            if let Some(slot) = node_to_select {
                                self.select_track_node(slot);
                            }
                            if let Some((tid, param)) = track_to_open_auto_param {
                                self.open_track_automation_editor(tid, &param);
                            } else if let Some(tid) = track_to_open_auto {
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
                        }
                    }
                }

                // 2. Track Lanes
                let row_h = 32.0;
                let mut split_action: Option<(usize, usize, f32)> = None;
                let mut clip_to_select: Option<(usize, usize)> = None;
                let mut clip_double_clicked: Option<(usize, usize, bool)> = None;
                let mut clip_drag_action: Option<(usize, usize, f32)> = None;

                for (idx, track) in self.tracks.iter_mut().enumerate() {
                    track.ensure_clips();
                    let row_top = rect.top() + ruler_h + (idx as f32 * (row_h + 2.0));
                    let is_sel = idx == self.selected_track_idx;

                    // Track Header
                    let head_rect = Rect::from_min_size(
                        egui::pos2(rect.left(), row_top),
                        Vec2::new(header_w, row_h),
                    );
                    let head_bg = if dark_mode {
                        if is_sel {
                            Color32::from_rgb(20, 28, 44)
                        } else {
                            Color32::from_rgb(14, 18, 28)
                        }
                    } else if is_sel {
                        Color32::from_rgb(219, 234, 254)
                    } else {
                        Color32::from_rgb(238, 242, 247)
                    };
                    let head_stroke = if dark_mode {
                        Color32::from_rgb(28, 38, 56)
                    } else {
                        Color32::from_rgb(203, 213, 225)
                    };
                    painter.rect_filled(head_rect, 2.0, head_bg);
                    painter.rect_stroke(head_rect, 2.0, Stroke::new(1.0_f32, head_stroke));

                    // Track Index & Name
                    let col = Color32::from_rgb(
                        track.color_rgb[0],
                        track.color_rgb[1],
                        track.color_rgb[2],
                    );
                    painter.text(
                        egui::pos2(head_rect.left() + 4.0, head_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        format!("{}", idx + 1),
                        FontId::proportional(10.0),
                        Color32::from_rgb(100, 116, 139),
                    );
                    let name_str = if is_pro && track.name.chars().count() > 6 {
                        let prefix: String = track.name.chars().take(5).collect();
                        format!("{}..", prefix)
                    } else {
                        track.name.clone()
                    };
                    let name_pos = if is_pro {
                        egui::pos2(head_rect.left() + 18.0, head_rect.top() + 6.0)
                    } else {
                        egui::pos2(head_rect.left() + 18.0, head_rect.center().y)
                    };
                    painter.text(
                        name_pos,
                        if is_pro {
                            egui::Align2::LEFT_TOP
                        } else {
                            egui::Align2::LEFT_CENTER
                        },
                        &name_str,
                        FontId::proportional(10.0),
                        if dark_mode {
                            Color32::from_rgb(241, 245, 249)
                        } else {
                            Color32::from_rgb(15, 23, 42)
                        },
                    );

                    if is_pro {
                        let d_count = track.device_count().max(1);
                        if d_count == 1 {
                            let dev_chip_rect = Rect::from_min_size(
                                egui::pos2(head_rect.left() + 18.0, head_rect.top() + 18.0),
                                Vec2::new(38.0, 10.0),
                            );
                            let d_name = track.primary_device_name();
                            let d_short = if d_name.chars().count() > 5 {
                                let pfx: String = d_name.chars().take(4).collect();
                                format!("{}..", pfx)
                            } else {
                                d_name.to_string()
                            };
                            let is_dev_sel = is_sel && self.selected_node_idx == 0;
                            let chip_bg = if is_dev_sel {
                                Color32::from_rgb(28, 44, 68)
                            } else {
                                Color32::from_rgb(18, 24, 38)
                            };
                            let chip_stroke = if is_dev_sel {
                                Color32::from_rgb(0, 229, 255)
                            } else {
                                Color32::from_rgb(56, 189, 248)
                            };
                            painter.rect_filled(dev_chip_rect, 2.0, chip_bg);
                            painter.rect_stroke(
                                dev_chip_rect,
                                2.0,
                                Stroke::new(0.8_f32, chip_stroke),
                            );
                            painter.text(
                                dev_chip_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                d_short.clone(),
                                FontId::proportional(6.5),
                                if is_dev_sel {
                                    Color32::from_rgb(0, 229, 255)
                                } else {
                                    Color32::from_rgb(186, 230, 253)
                                },
                            );

                            let add_rect = Rect::from_min_size(
                                egui::pos2(head_rect.left() + 58.0, head_rect.top() + 18.0),
                                Vec2::new(10.0, 10.0),
                            );
                            painter.rect_filled(add_rect, 2.0, Color32::from_rgb(20, 28, 44));
                            painter.rect_stroke(
                                add_rect,
                                2.0,
                                Stroke::new(0.8_f32, Color32::from_rgb(70, 90, 120)),
                            );
                            painter.text(
                                add_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                "+",
                                FontId::proportional(7.0),
                                Color32::from_rgb(148, 163, 184),
                            );
                        } else {
                            for d_i in 0..2 {
                                let dev_name = track.device_name_at(d_i).unwrap_or("FX");
                                let d_short = if dev_name.chars().count() > 3 {
                                    let pfx: String = dev_name.chars().take(2).collect();
                                    format!("{}..", pfx)
                                } else {
                                    dev_name.to_string()
                                };
                                let chip_x = head_rect.left() + 18.0 + d_i as f32 * 23.0;
                                let dev_chip_rect = Rect::from_min_size(
                                    egui::pos2(chip_x, head_rect.top() + 18.0),
                                    Vec2::new(21.0, 10.0),
                                );
                                let is_dev_sel = is_sel && self.selected_node_idx == d_i;
                                let chip_bg = if is_dev_sel {
                                    Color32::from_rgb(28, 44, 68)
                                } else {
                                    Color32::from_rgb(18, 24, 38)
                                };
                                let chip_stroke = if is_dev_sel {
                                    Color32::from_rgb(0, 229, 255)
                                } else {
                                    Color32::from_rgb(56, 189, 248)
                                };
                                painter.rect_filled(dev_chip_rect, 2.0, chip_bg);
                                painter.rect_stroke(
                                    dev_chip_rect,
                                    2.0,
                                    Stroke::new(0.8_f32, chip_stroke),
                                );
                                painter.text(
                                    dev_chip_rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    d_short,
                                    FontId::proportional(6.0),
                                    if is_dev_sel {
                                        Color32::from_rgb(0, 229, 255)
                                    } else {
                                        Color32::from_rgb(186, 230, 253)
                                    },
                                );
                            }
                            let add_rect = Rect::from_min_size(
                                egui::pos2(head_rect.left() + 64.0, head_rect.top() + 18.0),
                                Vec2::new(8.0, 10.0),
                            );
                            painter.rect_filled(add_rect, 2.0, Color32::from_rgb(20, 28, 44));
                            painter.rect_stroke(
                                add_rect,
                                2.0,
                                Stroke::new(0.8_f32, Color32::from_rgb(70, 90, 120)),
                            );
                            painter.text(
                                add_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                "+",
                                FontId::proportional(6.5),
                                Color32::from_rgb(148, 163, 184),
                            );
                        }

                        let m_rect = Rect::from_min_size(
                            egui::pos2(head_rect.left() + 70.0, head_rect.center().y - 8.0),
                            Vec2::new(16.0, 16.0),
                        );
                        let s_rect = Rect::from_min_size(
                            egui::pos2(head_rect.left() + 88.0, head_rect.center().y - 8.0),
                            Vec2::new(16.0, 16.0),
                        );
                        let a_rect = Rect::from_min_size(
                            egui::pos2(head_rect.left() + 106.0, head_rect.center().y - 8.0),
                            Vec2::new(16.0, 16.0),
                        );
                        let p_rect = Rect::from_min_size(
                            egui::pos2(head_rect.left() + 150.0, head_rect.center().y - 7.0),
                            Vec2::new(10.0, 14.0),
                        );
                        let mod_rect = Rect::from_min_size(
                            egui::pos2(head_rect.left() + 162.0, head_rect.center().y - 7.0),
                            Vec2::new(10.0, 14.0),
                        );
                        let mix_rect = Rect::from_min_size(
                            egui::pos2(head_rect.left() + 174.0, head_rect.center().y - 7.0),
                            Vec2::new(10.0, 14.0),
                        );
                        let stg_rect = Rect::from_min_size(
                            egui::pos2(head_rect.left() + 186.0, head_rect.center().y - 7.0),
                            Vec2::new(10.0, 14.0),
                        );
                        let auto_rect = Rect::from_min_size(
                            egui::pos2(head_rect.left() + 198.0, head_rect.center().y - 7.0),
                            Vec2::new(10.0, 14.0),
                        );

                        let inactive_btn_bg = if dark_mode {
                            Color32::from_rgb(24, 34, 52)
                        } else {
                            Color32::from_rgb(203, 213, 225)
                        };
                        let inactive_btn_fg = if dark_mode {
                            Color32::WHITE
                        } else {
                            Color32::from_rgb(30, 41, 59)
                        };

                        // Mute button
                        let m_bg = if track.is_muted {
                            Color32::from_rgb(239, 68, 68)
                        } else {
                            inactive_btn_bg
                        };
                        painter.rect_filled(m_rect, 2.0, m_bg);
                        painter.text(
                            m_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "M",
                            FontId::proportional(8.5),
                            if track.is_muted {
                                Color32::WHITE
                            } else {
                                inactive_btn_fg
                            },
                        );

                        // Solo button
                        let s_bg = if track.is_soloed {
                            Color32::from_rgb(234, 179, 8)
                        } else {
                            inactive_btn_bg
                        };
                        painter.rect_filled(s_rect, 2.0, s_bg);
                        painter.text(
                            s_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "S",
                            FontId::proportional(8.5),
                            if track.is_soloed {
                                Color32::from_rgb(15, 23, 42)
                            } else {
                                inactive_btn_fg
                            },
                        );

                        // Arm button
                        let a_bg = if track.is_armed {
                            Color32::from_rgb(220, 38, 38)
                        } else {
                            inactive_btn_bg
                        };
                        painter.rect_filled(a_rect, 2.0, a_bg);
                        painter.text(
                            a_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "R",
                            FontId::proportional(8.5),
                            if track.is_armed {
                                Color32::WHITE
                            } else {
                                inactive_btn_fg
                            },
                        );

                        // 1-Click Pro View Launchers [P] [~] [X] [S] [A]
                        let launch_bg = if dark_mode {
                            Color32::from_rgb(18, 26, 42)
                        } else {
                            Color32::from_rgb(226, 232, 240)
                        };
                        let (p_fg, mod_fg, mix_fg, stg_fg, auto_fg) = if dark_mode {
                            (
                                Color32::from_rgb(168, 85, 247),
                                Color32::from_rgb(56, 189, 248),
                                Color32::from_rgb(34, 197, 94),
                                Color32::from_rgb(234, 179, 8),
                                Color32::from_rgb(245, 158, 11),
                            )
                        } else {
                            (
                                Color32::from_rgb(126, 34, 206),
                                Color32::from_rgb(2, 132, 199),
                                Color32::from_rgb(21, 128, 61),
                                Color32::from_rgb(161, 98, 7),
                                Color32::from_rgb(180, 83, 9),
                            )
                        };

                        painter.rect_filled(p_rect, 2.0, launch_bg);
                        painter.text(
                            p_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "P",
                            FontId::proportional(7.5),
                            p_fg,
                        );

                        painter.rect_filled(mod_rect, 2.0, launch_bg);
                        painter.text(
                            mod_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "~",
                            FontId::proportional(8.5),
                            mod_fg,
                        );

                        painter.rect_filled(mix_rect, 2.0, launch_bg);
                        painter.text(
                            mix_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "X",
                            FontId::proportional(7.5),
                            mix_fg,
                        );

                        painter.rect_filled(stg_rect, 2.0, launch_bg);
                        painter.text(
                            stg_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "S",
                            FontId::proportional(7.5),
                            stg_fg,
                        );

                        painter.rect_filled(auto_rect, 2.0, launch_bg);
                        painter.text(
                            auto_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "A",
                            FontId::proportional(7.5),
                            auto_fg,
                        );
                    }

                    // Colored Volume Slider Pill
                    let pill_rect = if is_pro {
                        Rect::from_min_size(
                            egui::pos2(head_rect.left() + 124.0, head_rect.center().y - 4.0),
                            Vec2::new(24.0, 8.0),
                        )
                    } else {
                        Rect::from_min_size(
                            egui::pos2(head_rect.left() + 72.0, head_rect.center().y - 4.0),
                            Vec2::new(45.0, 8.0),
                        )
                    };
                    let pill_bg = if dark_mode {
                        Color32::from_rgb(8, 12, 20)
                    } else {
                        Color32::from_rgb(203, 213, 225)
                    };
                    painter.rect_filled(pill_rect, 4.0, pill_bg);
                    let fill_w = pill_rect.width() * (track.gain / 1.5).clamp(0.0, 1.0);
                    painter.rect_filled(
                        Rect::from_min_size(pill_rect.min, Vec2::new(fill_w, pill_rect.height())),
                        4.0,
                        col,
                    );

                    // Track Timeline Lane
                    let lane_rect = Rect::from_min_size(
                        egui::pos2(rect.left() + header_w, row_top),
                        Vec2::new(track_area_w, row_h),
                    );
                    let lane_bg = if dark_mode {
                        if is_sel {
                            Color32::from_rgb(16, 24, 38)
                        } else {
                            Color32::from_rgb(10, 14, 22)
                        }
                    } else if is_sel {
                        Color32::from_rgb(232, 241, 252)
                    } else {
                        Color32::from_rgb(248, 250, 252)
                    };
                    painter.rect_filled(lane_rect, 2.0, lane_bg);

                    // Bar divider lines across lane
                    let lane_div = if dark_mode {
                        Color32::from_rgb(24, 32, 48)
                    } else {
                        Color32::from_rgb(214, 222, 232)
                    };
                    for bar in 1..=17 {
                        let bar_x = rect.left() + header_w + ((bar - 1) as f32 * 4.0 * ppb);
                        painter.line_segment(
                            [
                                egui::pos2(bar_x, lane_rect.top()),
                                egui::pos2(bar_x, lane_rect.bottom()),
                            ],
                            Stroke::new(0.5_f32, lane_div),
                        );
                    }

                    // Render Clips on this track
                    for clip in &mut track.clips {
                        let clip_x = rect.left() + header_w + (clip.start_beat * ppb);
                        let clip_w = (clip.length_beats * ppb).max(18.0);
                        let clip_rect = Rect::from_min_size(
                            egui::pos2(clip_x, lane_rect.top() + 2.0),
                            Vec2::new(clip_w, lane_rect.height() - 4.0),
                        );

                        let is_this_clip_sel =
                            self.selected_clip == Some((idx, clip.id)) || clip.is_selected;

                        // Slicing, selection, double-click, and dragging interactions
                        if let Some(pos) = pointer_pos {
                            if clip_rect.contains(pos) {
                                if (self.arranger_tool_mode == ArrangerToolMode::Slice
                                    || ui.input(|i| i.modifiers.ctrl))
                                    && is_click
                                {
                                    let click_beat =
                                        ((pos.x - (rect.left() + header_w)) / ppb).max(0.0);
                                    split_action = Some((idx, clip.id, click_beat));
                                } else if s_key_pressed {
                                    split_action = Some((idx, clip.id, self.playhead_beat));
                                } else if is_double {
                                    clip_double_clicked = Some((idx, clip.id, track.is_audio));
                                } else if is_click {
                                    clip_to_select = Some((idx, clip.id));
                                }

                                // Draggable Fade handles interaction
                                let fade_in_h = egui::pos2(
                                    clip_rect.left()
                                        + (clip.fade_in * ppb).min(clip_rect.width() * 0.5),
                                    clip_rect.top() + 4.0,
                                );
                                let fade_out_h = egui::pos2(
                                    clip_rect.right()
                                        - (clip.fade_out * ppb).min(clip_rect.width() * 0.5),
                                    clip_rect.top() + 4.0,
                                );

                                if pos.distance(fade_in_h) < 10.0 && resp.dragged() {
                                    let delta_b = resp.drag_delta().x / ppb;
                                    clip.fade_in = (clip.fade_in + delta_b)
                                        .clamp(0.0, clip.length_beats * 0.5);
                                } else if pos.distance(fade_out_h) < 10.0 && resp.dragged() {
                                    let delta_b = -resp.drag_delta().x / ppb;
                                    clip.fade_out = (clip.fade_out + delta_b)
                                        .clamp(0.0, clip.length_beats * 0.5);
                                } else if self.arranger_tool_mode == ArrangerToolMode::Pointer
                                    && resp.dragged()
                                {
                                    let delta_b = resp.drag_delta().x / ppb;
                                    clip_drag_action = Some((idx, clip.id, delta_b));
                                }
                            }
                        }

                        // Clip fill with soft color glow & selected highlight
                        let fill_alpha = if dark_mode {
                            if is_this_clip_sel {
                                70
                            } else {
                                40
                            }
                        } else if is_this_clip_sel {
                            85
                        } else {
                            55
                        };
                        painter.rect_filled(
                            clip_rect,
                            4.0,
                            Color32::from_rgba_unmultiplied(
                                track.color_rgb[0],
                                track.color_rgb[1],
                                track.color_rgb[2],
                                fill_alpha,
                            ),
                        );
                        let stroke_col = if is_this_clip_sel {
                            Color32::from_rgb(250, 204, 21)
                        } else {
                            col
                        };
                        let stroke_w = if is_this_clip_sel { 2.0_f32 } else { 1.2_f32 };
                        painter.rect_stroke(clip_rect, 4.0, Stroke::new(stroke_w, stroke_col));

                        if is_this_clip_sel {
                            let sel_badge = Rect::from_min_size(
                                egui::pos2(clip_rect.right() - 28.0, clip_rect.top() + 3.0),
                                Vec2::new(24.0, 11.0),
                            );
                            painter.rect_filled(sel_badge, 2.0, Color32::from_rgb(250, 204, 21));
                            painter.text(
                                sel_badge.center(),
                                egui::Align2::CENTER_CENTER,
                                "SEL",
                                FontId::proportional(8.0),
                                Color32::BLACK,
                            );
                        }

                        // Fade In Polygon & Curve
                        if clip.fade_in > 0.0 {
                            let fade_w = (clip.fade_in * ppb).min(clip_rect.width() * 0.5);
                            let pts = vec![
                                clip_rect.left_bottom(),
                                clip_rect.left_top(),
                                egui::pos2(clip_rect.left() + fade_w, clip_rect.top()),
                            ];
                            painter.add(egui::Shape::convex_polygon(
                                pts,
                                Color32::from_rgba_unmultiplied(255, 255, 255, 30),
                                Stroke::new(1.0_f32, Color32::WHITE),
                            ));
                        }

                        // Fade Out Polygon & Curve
                        if clip.fade_out > 0.0 {
                            let fade_w = (clip.fade_out * ppb).min(clip_rect.width() * 0.5);
                            let pts = vec![
                                egui::pos2(clip_rect.right() - fade_w, clip_rect.top()),
                                clip_rect.right_top(),
                                clip_rect.right_bottom(),
                            ];
                            painter.add(egui::Shape::convex_polygon(
                                pts,
                                Color32::from_rgba_unmultiplied(255, 255, 255, 30),
                                Stroke::new(1.0_f32, Color32::WHITE),
                            ));
                        }

                        // Fade Handle points
                        let fade_in_pos = egui::pos2(
                            clip_rect.left() + (clip.fade_in * ppb).min(clip_rect.width() * 0.5),
                            clip_rect.top() + 4.0,
                        );
                        let fade_out_pos = egui::pos2(
                            clip_rect.right() - (clip.fade_out * ppb).min(clip_rect.width() * 0.5),
                            clip_rect.top() + 4.0,
                        );
                        painter.circle_filled(fade_in_pos, 2.5, Color32::WHITE);
                        painter.circle_filled(fade_out_pos, 2.5, Color32::WHITE);

                        // Clip content (waveform spikes or MIDI note blocks)
                        if track.is_audio {
                            let num_spikes = (clip_rect.width() / 4.0) as usize;
                            for s in 0..num_spikes {
                                let sx = clip_rect.left() + s as f32 * 4.0 + 2.0;
                                let norm = s as f32 / num_spikes.max(1) as f32;
                                let amp =
                                    (norm * 12.0 * std::f32::consts::PI).sin().abs() * 0.70 + 0.15;
                                let h = (clip_rect.height() - 6.0) * amp;
                                let sy1 = clip_rect.center().y - h * 0.5;
                                let sy2 = clip_rect.center().y + h * 0.5;
                                painter.line_segment(
                                    [egui::pos2(sx, sy1), egui::pos2(sx, sy2)],
                                    Stroke::new(1.8_f32, col),
                                );
                            }
                        } else {
                            let num_steps = 12;
                            for step in 0..num_steps {
                                let st = step as f32 / num_steps as f32;
                                let nx = clip_rect.left() + st * (clip_rect.width() - 14.0) + 4.0;
                                let note_y = clip_rect.top() + 15.0 + (step % 4) as f32 * 3.0;
                                let note_rect = Rect::from_min_size(
                                    egui::pos2(nx, note_y),
                                    Vec2::new(10.0, 2.5),
                                );
                                painter.rect_filled(note_rect, 1.0, col);
                            }
                        }

                        // Clip Name Label
                        painter.text(
                            egui::pos2(clip_rect.left() + 6.0, clip_rect.top() + 3.0),
                            egui::Align2::LEFT_TOP,
                            &clip.name,
                            FontId::proportional(10.0),
                            if dark_mode {
                                Color32::from_rgb(241, 245, 249)
                            } else {
                                Color32::from_rgb(15, 23, 42)
                            },
                        );
                    }

                    // Crossfades between overlapping clips on this track
                    for (o_start, o_end, _c1, _c2) in track.detect_crossfades() {
                        let xf_x1 = rect.left() + header_w + (o_start * ppb);
                        let xf_x2 = rect.left() + header_w + (o_end * ppb);
                        let xf_rect = Rect::from_min_max(
                            egui::pos2(xf_x1, lane_rect.top() + 2.0),
                            egui::pos2(xf_x2, lane_rect.bottom() - 2.0),
                        );
                        painter.rect_filled(
                            xf_rect,
                            2.0,
                            Color32::from_rgba_unmultiplied(16, 185, 129, 60),
                        );
                        painter.line_segment(
                            [xf_rect.left_top(), xf_rect.right_bottom()],
                            Stroke::new(1.2_f32, Color32::from_rgb(16, 185, 129)),
                        );
                        painter.line_segment(
                            [xf_rect.left_bottom(), xf_rect.right_top()],
                            Stroke::new(1.2_f32, Color32::from_rgb(16, 185, 129)),
                        );
                        if xf_rect.width() > 24.0 {
                            painter.text(
                                xf_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                format!("XFade {:.1}b", o_end - o_start),
                                FontId::proportional(8.5),
                                Color32::from_rgb(200, 255, 235),
                            );
                        }
                    }
                }

                // Apply split action if triggered
                if let Some((t_idx, c_id, split_beat)) = split_action {
                    if let Some(track) = self.tracks.get_mut(t_idx) {
                        track.split_clip_at_beat(c_id, split_beat);
                    }
                }

                // Apply clip selection, double-click, and drag movement
                if let Some((t_idx, c_id)) = clip_to_select {
                    self.select_clip(t_idx, c_id);
                }
                if let Some((t_idx, c_id, is_audio)) = clip_double_clicked {
                    self.select_clip(t_idx, c_id);
                    if !is_audio {
                        self.top_bar_state.active_tab =
                            crate::views::modern_top_bar::ModernViewTab::PianoRoll;
                    }
                }
                if let Some((t_idx, c_id, delta_b)) = clip_drag_action {
                    if let Some(track) = self.tracks.get_mut(t_idx) {
                        track.move_clip(c_id, delta_b);
                    }
                }
                if resp.drag_stopped() {
                    if let Some((t_idx, c_id)) = self.selected_clip {
                        let snap = self.arranger_snap_grid;
                        if let Some(track) = self.tracks.get_mut(t_idx) {
                            if let Some(c) = track.clips.iter_mut().find(|c| c.id == c_id) {
                                c.start_beat = snap.snap(c.start_beat);
                            }
                        }
                    }
                }

                // Keyboard shortcuts for Arranger clip operations
                if ui.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::D)) {
                    self.duplicate_selected_clip();
                }
                if ui.input(|i| {
                    (i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace))
                        && !i.modifiers.ctrl
                }) {
                    self.delete_selected_clip();
                }
                if ui.input(|i| i.key_pressed(egui::Key::Q) && !i.modifiers.ctrl) {
                    self.quantize_selected_clip();
                }
                if ui.input(|i| i.key_pressed(egui::Key::L) && !i.modifiers.ctrl) {
                    self.set_loop_to_selected_clip();
                }

                // 3. Bright Glowing Cyan Playhead Line (Spans entire height)
                let playhead_x = rect.left() + header_w + (self.playhead_beat * ppb);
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
                // Top Playhead Diamond/Pill Marker
                let marker_rect = Rect::from_center_size(
                    egui::pos2(playhead_x, rect.top() + 6.0),
                    Vec2::new(8.0, 12.0),
                );
                painter.rect_filled(marker_rect, 2.0, Color32::from_rgb(56, 189, 248));
            });
    }
}

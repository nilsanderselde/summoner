use super::*;

impl AwardWinningGuiView {
    pub fn sync_multiband_compressor_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let lm_hz = self.multiband_compressor_view.low_mid_freq_hz;
        let mh_hz = self.multiband_compressor_view.mid_high_freq_hz;
        let low_th = self.multiband_compressor_view.low_band.threshold_db;
        let high_th = self.multiband_compressor_view.high_band.threshold_db;

        self.device_rack_state
            .node_param_values
            .insert("mb_comp_low_mid_hz".to_string(), lm_hz);
        self.device_rack_state
            .node_param_values
            .insert("mb_comp_mid_high_hz".to_string(), mh_hz);
        self.device_rack_state
            .node_param_values
            .insert("mb_comp_low_thresh_db".to_string(), low_th);
        self.device_rack_state
            .node_param_values
            .insert("mb_comp_high_thresh_db".to_string(), high_th);

        self.inspector_state
            .node_param_values
            .insert("mb_comp_low_mid_hz".to_string(), lm_hz);
        self.inspector_state
            .node_param_values
            .insert("mb_comp_mid_high_hz".to_string(), mh_hz);
        self.inspector_state
            .node_param_values
            .insert("mb_comp_low_thresh_db".to_string(), low_th);
        self.inspector_state
            .node_param_values
            .insert("mb_comp_high_thresh_db".to_string(), high_th);

        if let Some(ref bus) = self.live_param_bus {
            let pid_lm = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_mh = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_lt = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_ht = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_lm).is_some() {
                bus.set(pid_lm, lm_hz);
            }
            if bus.get(pid_mh).is_some() {
                bus.set(pid_mh, mh_hz);
            }
            if bus.get(pid_lt).is_some() {
                bus.set(pid_lt, low_th);
            }
            if bus.get(pid_ht).is_some() {
                bus.set(pid_ht, high_th);
            }
        }
    }

    pub(super) fn render_patch_cords_canvas(&mut self, ui: &mut egui::Ui, available_h: f32) {
        let (resp, painter) = ui.allocate_painter(
            Vec2::new(ui.available_width(), available_h),
            egui::Sense::click_and_drag(),
        );
        let rect = resp.rect;

        // 1. Cybernetic Modular Background Grid
        let grid_spacing = 24.0;
        let mut gx = rect.left();
        while gx < rect.right() {
            let mut gy = rect.top();
            while gy < rect.bottom() {
                painter.circle_filled(egui::pos2(gx, gy), 1.0, Color32::from_rgb(24, 34, 52));
                gy += grid_spacing;
            }
            gx += grid_spacing;
        }

        let pointer_pos = resp.interact_pointer_pos();
        let clicked = resp.clicked();

        // Helper to locate socket position by (node_id, port_id)
        let find_socket_pos =
            |node_id: &str, port_id: &str, nodes: &[ModularNodeInstance]| -> Option<egui::Pos2> {
                for n in nodes {
                    if n.id == node_id {
                        for p in &n.ports {
                            if p.id == port_id {
                                return Some(egui::pos2(
                                    rect.left() + n.pos.0 + p.rel_pos.0,
                                    rect.top() + n.pos.1 + p.rel_pos.1,
                                ));
                            }
                        }
                    }
                }
                None
            };

        // Check cord attenuverter puck interactions first
        let mut clicked_cord_puck = None;
        let mut dragged_cord_puck = None;
        let mut clicked_knob = None;
        let mut dragged_knob = None;

        for (c_idx, cord) in self.patch_cords.iter().enumerate() {
            if let (Some(src_pt), Some(dst_pt)) = (
                find_socket_pos(&cord.from_node_id, &cord.from_port_id, &self.modular_nodes),
                find_socket_pos(&cord.to_node_id, &cord.to_port_id, &self.modular_nodes),
            ) {
                let sag = ((dst_pt.x - src_pt.x).abs() * 0.2 + (dst_pt.y - src_pt.y).abs() * 0.15)
                    .clamp(20.0, 60.0);
                let c1 = egui::pos2(src_pt.x + 30.0, src_pt.y + sag);
                let c2 = egui::pos2(dst_pt.x - 30.0, dst_pt.y + sag);
                let mid_pt = egui::pos2(
                    0.125 * src_pt.x + 0.375 * c1.x + 0.375 * c2.x + 0.125 * dst_pt.x,
                    0.125 * src_pt.y + 0.375 * c1.y + 0.375 * c2.y + 0.125 * dst_pt.y,
                );

                if let Some(pos) = pointer_pos {
                    if pos.distance(mid_pt) <= 14.0 {
                        if resp.double_clicked() {
                            clicked_cord_puck = Some((c_idx, false, true));
                        } else if clicked || resp.secondary_clicked() {
                            clicked_cord_puck = Some((c_idx, resp.secondary_clicked(), false));
                        } else if resp.dragged() {
                            dragged_cord_puck = Some(c_idx);
                        }
                    }
                }
            }
        }

        let drag_delta = resp.drag_delta();
        if let Some((c_idx, is_sec, is_double)) = clicked_cord_puck {
            if is_double {
                self.patch_cords[c_idx].intensity = 1.0;
            } else if is_sec {
                self.patch_cords[c_idx].intensity = -self.patch_cords[c_idx].intensity;
            }
            self.selected_patch_cord_idx = Some(c_idx);
            self.selected_modular_node_id = None;
            self.inspector_state.target_name = format!(
                "Cable: {}:{} ➔ {}:{}",
                self.patch_cords[c_idx].from_node_id,
                self.patch_cords[c_idx].from_port_id,
                self.patch_cords[c_idx].to_node_id,
                self.patch_cords[c_idx].to_port_id
            );
        } else if let Some(c_idx) = dragged_cord_puck {
            let delta_y = drag_delta.y;
            let speed = if ui.input(|i| i.modifiers.shift) {
                0.003
            } else {
                0.015
            };
            self.patch_cords[c_idx].intensity =
                (self.patch_cords[c_idx].intensity - delta_y * speed).clamp(-1.0, 1.0);
            self.selected_patch_cord_idx = Some(c_idx);
            self.selected_modular_node_id = None;
        }

        let mut node_selected = None;
        let mut clicked_socket = None;
        let mut clicked_knob_auto = None;
        let mut node_to_delete = None;
        let mut node_to_bypass = None;
        let mut node_to_duplicate = None;
        let mut node_to_inspect = None;
        let mut node_to_auto = None;

        if clicked_cord_puck.is_none() && dragged_cord_puck.is_none() {
            for node in &self.modular_nodes {
                let n_rect = Rect::from_min_size(
                    egui::pos2(rect.left() + node.pos.0, rect.top() + node.pos.1),
                    Vec2::new(node.size.0, node.size.1),
                );

                // Check parameter knob clicks and drags
                for param in &node.params {
                    let k_pos = egui::pos2(
                        n_rect.left() + param.rel_pos.0,
                        n_rect.top() + param.rel_pos.1,
                    );
                    if let Some(pos) = pointer_pos {
                        if pos.distance(k_pos) <= 13.0 {
                            if resp.double_clicked() {
                                clicked_knob = Some((node.id.clone(), param.id.clone(), true));
                            } else if resp.secondary_clicked() {
                                clicked_knob_auto = Some((node.id.clone(), param.id.clone()));
                            } else if clicked {
                                clicked_knob = Some((node.id.clone(), param.id.clone(), false));
                            } else if resp.dragged() {
                                dragged_knob = Some((node.id.clone(), param.id.clone()));
                            }
                        }
                    }
                }

                // Check socket clicks
                if clicked_knob.is_none() && dragged_knob.is_none() {
                    for port in &node.ports {
                        let s_pos = egui::pos2(
                            n_rect.left() + port.rel_pos.0,
                            n_rect.top() + port.rel_pos.1,
                        );
                        if let Some(pos) = pointer_pos {
                            if pos.distance(s_pos) <= 8.0 && clicked {
                                clicked_socket =
                                    Some((node.id.clone(), port.id.clone(), port.kind));
                            }
                        }
                    }
                }

                // Check header action button clicks
                if clicked_knob.is_none()
                    && dragged_knob.is_none()
                    && clicked_socket.is_none()
                    && clicked
                {
                    if let Some(pos) = pointer_pos {
                        let del_rect = Rect::from_min_size(
                            egui::pos2(n_rect.right() - 16.0, n_rect.top() + 4.0),
                            Vec2::new(13.0, 14.0),
                        );
                        let byp_rect = Rect::from_min_size(
                            egui::pos2(del_rect.left() - 20.0, n_rect.top() + 4.0),
                            Vec2::new(18.0, 14.0),
                        );
                        let dup_rect = Rect::from_min_size(
                            egui::pos2(byp_rect.left() - 16.0, n_rect.top() + 4.0),
                            Vec2::new(14.0, 14.0),
                        );
                        let insp_rect = Rect::from_min_size(
                            egui::pos2(dup_rect.left() - 16.0, n_rect.top() + 4.0),
                            Vec2::new(14.0, 14.0),
                        );
                        let auto_rect = Rect::from_min_size(
                            egui::pos2(insp_rect.left() - 16.0, n_rect.top() + 4.0),
                            Vec2::new(14.0, 14.0),
                        );

                        if del_rect.contains(pos) {
                            node_to_delete = Some(node.id.clone());
                        } else if byp_rect.contains(pos) {
                            node_to_bypass = Some(node.id.clone());
                        } else if dup_rect.contains(pos) {
                            node_to_duplicate = Some(node.id.clone());
                        } else if insp_rect.contains(pos) {
                            node_to_inspect = Some(node.id.clone());
                        } else if auto_rect.contains(pos) {
                            node_to_auto = Some(node.id.clone());
                        } else if n_rect.contains(pos) {
                            node_selected = Some((
                                node.id.clone(),
                                node.kind_id.clone(),
                                node.display_name.clone(),
                            ));
                        }
                    }
                } else if clicked_knob.is_none()
                    && dragged_knob.is_none()
                    && clicked_socket.is_none()
                    && resp.dragged()
                    && self.selected_modular_node_id.is_none()
                {
                    if let Some(pos) = pointer_pos {
                        if n_rect.contains(pos) {
                            node_selected = Some((
                                node.id.clone(),
                                node.kind_id.clone(),
                                node.display_name.clone(),
                            ));
                        }
                    }
                }
            }
        }

        let is_dragging_knob = dragged_knob.is_some();
        if let Some((n_id, p_id)) = dragged_knob {
            let delta_y = drag_delta.y;
            if let Some(node) = self.modular_nodes.iter_mut().find(|n| n.id == n_id) {
                if let Some(param) = node.params.iter_mut().find(|p| p.id == p_id) {
                    let range = param.max - param.min;
                    let speed = if ui.input(|i| i.modifiers.shift) {
                        0.002
                    } else {
                        0.01
                    };
                    param.value =
                        (param.value - delta_y * range * speed).clamp(param.min, param.max);
                    if self.selected_modular_node_id.as_deref() == Some(&n_id) {
                        self.inspector_state
                            .node_param_values
                            .insert(param.id.clone(), param.value);
                        self.device_rack_state
                            .node_param_values
                            .insert(param.id.clone(), param.value);
                    }
                }
            }
            if let Some(node) = self.modular_nodes.iter().find(|n| n.id == n_id) {
                node_selected = Some((
                    node.id.clone(),
                    node.kind_id.clone(),
                    node.display_name.clone(),
                ));
            }
        } else if let Some((n_id, p_id, is_double)) = clicked_knob {
            if is_double {
                if let Some(def_val) = self.reset_modular_node_param(&n_id, &p_id) {
                    if self.selected_modular_node_id.as_deref() == Some(&n_id) {
                        self.inspector_state
                            .node_param_values
                            .insert(p_id.clone(), def_val);
                        self.device_rack_state
                            .node_param_values
                            .insert(p_id.clone(), def_val);
                    }
                }
            }
            if let Some(node) = self.modular_nodes.iter().find(|n| n.id == n_id) {
                node_selected = Some((
                    node.id.clone(),
                    node.kind_id.clone(),
                    node.display_name.clone(),
                ));
            }
        }

        // Tactile node drag-to-reposition
        if resp.dragged()
            && self.pending_cord_source.is_none()
            && dragged_cord_puck.is_none()
            && !is_dragging_knob
            && (drag_delta.x.abs() > 0.0 || drag_delta.y.abs() > 0.0)
        {
            if let Some(ref sel_id) = self.selected_modular_node_id {
                if let Some(node) = self.modular_nodes.iter_mut().find(|n| &n.id == sel_id) {
                    node.pos.0 = (node.pos.0 + drag_delta.x)
                        .clamp(0.0, (rect.width() - node.size.0).max(0.0));
                    node.pos.1 = (node.pos.1 + drag_delta.y)
                        .clamp(0.0, (available_h - node.size.1).max(0.0));
                }
            }
        }

        // Execute header button actions
        if let Some(id) = node_to_delete {
            self.remove_modular_node(&id);
        } else if let Some(id) = node_to_bypass {
            self.toggle_bypass_modular_node(&id);
        } else if let Some(id) = node_to_duplicate {
            self.duplicate_modular_node(&id);
        } else if let Some(id) = node_to_inspect {
            self.select_modular_node(&id);
            self.inspector_state.is_collapsed = false;
        } else if let Some(id) = node_to_auto {
            self.select_modular_node(&id);
            let first_p_id = self
                .modular_nodes
                .iter()
                .find(|n| n.id == id)
                .and_then(|node| node.params.first().map(|p| p.id.clone()));
            if let Some(p_id) = first_p_id {
                self.open_modular_automation_editor(&id, &p_id);
            }
        }

        if let Some((n_id, p_id)) = clicked_knob_auto {
            self.select_modular_node(&n_id);
            self.open_modular_automation_editor(&n_id, &p_id);
        }

        // Right-click on empty canvas opens the Modular DSP Catalog
        if resp.secondary_clicked() {
            if let Some(pos) = pointer_pos {
                let hit_node = self.modular_nodes.iter().any(|n| {
                    let nr = Rect::from_min_size(
                        egui::pos2(rect.left() + n.pos.0, rect.top() + n.pos.1),
                        Vec2::new(n.size.0, n.size.1),
                    );
                    nr.contains(pos)
                });
                if !hit_node {
                    self.modular_add_modal_open = true;
                }
            }
        }

        // Handle socket connection logic
        if let Some((node_id, port_id, port_kind)) = clicked_socket {
            if port_kind.is_output() {
                if self.pending_cord_source == Some((node_id.clone(), port_id.clone())) {
                    self.pending_cord_source = None;
                } else {
                    self.pending_cord_source = Some((node_id, port_id));
                }
            } else {
                // It is an input
                if let Some((src_node, src_port)) = self.pending_cord_source.take() {
                    if src_node != node_id {
                        let is_audio = !port_kind.is_modulation();
                        if let Some(pos) = self.patch_cords.iter().position(|c| {
                            c.from_node_id == src_node
                                && c.from_port_id == src_port
                                && c.to_node_id == node_id
                                && c.to_port_id == port_id
                        }) {
                            self.patch_cords.remove(pos);
                            self.disconnect_patch_cord_in_graph(
                                &src_node, &src_port, &node_id, &port_id,
                            );
                        } else {
                            self.patch_cords.push(ModularPatchCord {
                                from_node_id: src_node.clone(),
                                from_port_id: src_port.clone(),
                                to_node_id: node_id.clone(),
                                to_port_id: port_id.clone(),
                                is_audio,
                                intensity: 1.0,
                            });
                            self.connect_patch_cord_in_graph(
                                &src_node, &src_port, &node_id, &port_id,
                            );
                            self.selected_patch_cord_idx = Some(self.patch_cords.len() - 1);
                        }
                    }
                } else {
                    // Disconnect existing cable to this input socket
                    let cords_to_remove: Vec<ModularPatchCord> = self
                        .patch_cords
                        .iter()
                        .filter(|c| c.to_node_id == node_id && c.to_port_id == port_id)
                        .cloned()
                        .collect();
                    for c in cords_to_remove {
                        self.disconnect_patch_cord_in_graph(
                            &c.from_node_id,
                            &c.from_port_id,
                            &c.to_node_id,
                            &c.to_port_id,
                        );
                    }
                    self.patch_cords
                        .retain(|c| !(c.to_node_id == node_id && c.to_port_id == port_id));
                }
            }
        } else if clicked
            && pointer_pos.is_some()
            && node_selected.is_none()
            && clicked_cord_puck.is_none()
        {
            // Clicked on empty space: cancel pending cord and deselect cord
            self.pending_cord_source = None;
            self.selected_patch_cord_idx = None;
        }

        if let Some((node_id, _kind_id, _display_name)) = node_selected {
            self.select_modular_node(&node_id);
        }

        // Keyboard shortcuts for modular canvas: Delete/Backspace removes selected cord
        if ui.input(|i| i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace)) {
            if let Some(sel_c) = self.selected_patch_cord_idx {
                self.remove_patch_cord_by_index(sel_c);
            }
        }

        // 2. Render Nodes
        for node in &self.modular_nodes {
            let n_rect = Rect::from_min_size(
                egui::pos2(rect.left() + node.pos.0, rect.top() + node.pos.1),
                Vec2::new(node.size.0, node.size.1),
            );
            let is_sel = self.selected_modular_node_id.as_deref() == Some(&node.id);
            let (cr, cg, cb) = node.category.color_rgb();
            let cat_col = if node.bypassed {
                Color32::from_rgb(100, 116, 139)
            } else {
                Color32::from_rgb(cr, cg, cb)
            };

            // Background chassis
            let bg_color = if node.bypassed {
                Color32::from_rgb(10, 14, 22)
            } else if is_sel {
                Color32::from_rgb(18, 26, 42)
            } else {
                Color32::from_rgb(16, 24, 38)
            };
            painter.rect_filled(n_rect, 4.0, bg_color);
            if is_sel {
                painter.rect_stroke(
                    n_rect.expand(2.0),
                    5.0,
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(cr, cg, cb, 60)),
                );
                painter.rect_stroke(n_rect, 4.0, Stroke::new(1.8_f32, cat_col));
            } else {
                painter.rect_stroke(
                    n_rect,
                    4.0,
                    Stroke::new(
                        1.0_f32,
                        Color32::from_rgba_unmultiplied(
                            cr,
                            cg,
                            cb,
                            if node.bypassed { 60 } else { 140 },
                        ),
                    ),
                );
            }

            // Header text
            let header_title = if node.bypassed {
                format!("{} {} [BYP]", node.category.icon(), node.display_name)
            } else {
                format!("{} {}", node.category.icon(), node.display_name)
            };
            painter.text(
                egui::pos2(n_rect.left() + 8.0, n_rect.top() + 6.0),
                egui::Align2::LEFT_TOP,
                header_title,
                FontId::proportional(11.0),
                if node.bypassed {
                    Color32::from_rgb(148, 163, 184)
                } else {
                    Color32::from_rgb(241, 245, 249)
                },
            );

            // Action buttons on header
            let del_rect = Rect::from_min_size(
                egui::pos2(n_rect.right() - 16.0, n_rect.top() + 4.0),
                Vec2::new(13.0, 14.0),
            );
            let byp_rect = Rect::from_min_size(
                egui::pos2(del_rect.left() - 20.0, n_rect.top() + 4.0),
                Vec2::new(18.0, 14.0),
            );
            let dup_rect = Rect::from_min_size(
                egui::pos2(byp_rect.left() - 16.0, n_rect.top() + 4.0),
                Vec2::new(14.0, 14.0),
            );
            let insp_rect = Rect::from_min_size(
                egui::pos2(dup_rect.left() - 16.0, n_rect.top() + 4.0),
                Vec2::new(14.0, 14.0),
            );
            let auto_rect = Rect::from_min_size(
                egui::pos2(insp_rect.left() - 16.0, n_rect.top() + 4.0),
                Vec2::new(14.0, 14.0),
            );

            let del_hovered = pointer_pos.map(|p| del_rect.contains(p)).unwrap_or(false);
            let byp_hovered = pointer_pos.map(|p| byp_rect.contains(p)).unwrap_or(false);
            let dup_hovered = pointer_pos.map(|p| dup_rect.contains(p)).unwrap_or(false);
            let insp_hovered = pointer_pos.map(|p| insp_rect.contains(p)).unwrap_or(false);
            let auto_hovered = pointer_pos.map(|p| auto_rect.contains(p)).unwrap_or(false);

            // Auto button (∿)
            painter.rect_filled(
                auto_rect,
                2.0,
                if auto_hovered {
                    Color32::from_rgb(168, 85, 247)
                } else {
                    Color32::from_rgb(24, 34, 52)
                },
            );
            painter.text(
                auto_rect.center(),
                egui::Align2::CENTER_CENTER,
                "∿",
                FontId::proportional(9.0),
                Color32::from_rgb(241, 245, 249),
            );

            // Inspector button (🔎)
            painter.rect_filled(
                insp_rect,
                2.0,
                if insp_hovered {
                    Color32::from_rgb(14, 165, 233)
                } else {
                    Color32::from_rgb(24, 34, 52)
                },
            );
            painter.text(
                insp_rect.center(),
                egui::Align2::CENTER_CENTER,
                "🔎",
                FontId::proportional(8.0),
                Color32::from_rgb(241, 245, 249),
            );

            // Duplicate button (⧉)
            painter.rect_filled(
                dup_rect,
                2.0,
                if dup_hovered {
                    Color32::from_rgb(56, 189, 248)
                } else {
                    Color32::from_rgb(24, 34, 52)
                },
            );
            painter.text(
                dup_rect.center(),
                egui::Align2::CENTER_CENTER,
                "⧉",
                FontId::proportional(9.0),
                Color32::from_rgb(241, 245, 249),
            );

            // Bypass button (ON/OFF)
            painter.rect_filled(
                byp_rect,
                2.0,
                if node.bypassed {
                    Color32::from_rgb(245, 158, 11)
                } else if byp_hovered {
                    Color32::from_rgb(38, 54, 82)
                } else {
                    Color32::from_rgb(24, 34, 52)
                },
            );
            let byp_text = if node.bypassed { "OFF" } else { "ON" };
            painter.text(
                byp_rect.center(),
                egui::Align2::CENTER_CENTER,
                byp_text,
                FontId::proportional(8.0),
                if node.bypassed {
                    Color32::BLACK
                } else {
                    Color32::from_rgb(148, 163, 184)
                },
            );

            // Delete button (✕)
            painter.rect_filled(
                del_rect,
                2.0,
                if del_hovered {
                    Color32::from_rgb(220, 38, 38)
                } else {
                    Color32::from_rgb(24, 34, 52)
                },
            );
            painter.text(
                del_rect.center(),
                egui::Align2::CENTER_CENTER,
                "✕",
                FontId::proportional(9.0),
                Color32::from_rgb(241, 245, 249),
            );

            // Tactile parameter knobs on node faceplate
            for param in &node.params {
                let k_pos = egui::pos2(
                    n_rect.left() + param.rel_pos.0,
                    n_rect.top() + param.rel_pos.1,
                );
                let is_hovered = pointer_pos
                    .map(|p| p.distance(k_pos) <= 12.0)
                    .unwrap_or(false);
                let norm = if (param.max - param.min).abs() > 0.0001 {
                    ((param.value - param.min) / (param.max - param.min)).clamp(0.0, 1.0)
                } else {
                    0.5
                };

                // Outer metallic bezel ring
                let bezel_stroke = if is_hovered {
                    Stroke::new(1.4_f32, Color32::from_rgb(148, 163, 184))
                } else {
                    Stroke::new(1.0_f32, Color32::from_rgb(51, 65, 85))
                };
                painter.circle_stroke(k_pos, 10.5, bezel_stroke);

                // Inner chassis cavity
                painter.circle_filled(k_pos, 9.5, Color32::from_rgb(15, 23, 42));

                // Colored value arc indicator
                let start_ang = -std::f32::consts::PI * 0.75;
                let arc_sweep = std::f32::consts::PI * 1.5 * norm;
                let steps = (norm * 14.0).ceil() as usize;
                if steps > 0 {
                    let mut prev_pt = egui::pos2(
                        k_pos.x + start_ang.sin() * 8.5,
                        k_pos.y - start_ang.cos() * 8.5,
                    );
                    for s in 1..=steps {
                        let t = s as f32 / 14.0;
                        let ang = start_ang + std::f32::consts::PI * 1.5 * t.min(norm);
                        let cur_pt =
                            egui::pos2(k_pos.x + ang.sin() * 8.5, k_pos.y - ang.cos() * 8.5);
                        painter.line_segment([prev_pt, cur_pt], Stroke::new(1.6_f32, cat_col));
                        prev_pt = cur_pt;
                    }
                }

                // Needle pointer line
                let needle_ang = start_ang + arc_sweep;
                let pointer_end = egui::pos2(
                    k_pos.x + needle_ang.sin() * 6.8,
                    k_pos.y - needle_ang.cos() * 6.8,
                );
                let pointer_start = egui::pos2(
                    k_pos.x + needle_ang.sin() * 2.0,
                    k_pos.y - needle_ang.cos() * 2.0,
                );
                painter.line_segment(
                    [pointer_start, pointer_end],
                    Stroke::new(1.6_f32, Color32::WHITE),
                );

                // Parameter Name Label (above knob)
                painter.text(
                    egui::pos2(k_pos.x, k_pos.y - 14.0),
                    egui::Align2::CENTER_CENTER,
                    &param.name,
                    FontId::proportional(8.0),
                    if node.bypassed {
                        Color32::from_rgb(100, 116, 139)
                    } else {
                        Color32::from_rgb(148, 163, 184)
                    },
                );

                // Formatted Value Readout (below knob)
                let val_str = if param.value.abs() >= 1000.0 {
                    format!("{:.1}k{}", param.value / 1000.0, param.unit)
                } else if param.value.abs() < 1.0 && param.value.abs() > 0.0 {
                    format!("{:.2}{}", param.value, param.unit)
                } else {
                    format!("{:.1}{}", param.value, param.unit)
                };
                painter.text(
                    egui::pos2(k_pos.x, k_pos.y + 13.0),
                    egui::Align2::CENTER_CENTER,
                    val_str,
                    FontId::proportional(7.5),
                    if node.bypassed {
                        Color32::from_rgb(71, 85, 105)
                    } else {
                        Color32::from_rgb(203, 213, 225)
                    },
                );
            }

            // Sockets
            for port in &node.ports {
                let s_pos = egui::pos2(
                    n_rect.left() + port.rel_pos.0,
                    n_rect.top() + port.rel_pos.1,
                );
                let (pr, pg, pb) = port.kind.color_rgb();
                let port_col = if node.bypassed {
                    Color32::from_rgb(71, 85, 105)
                } else {
                    Color32::from_rgb(pr, pg, pb)
                };

                // Outer metallic ring
                painter.circle_stroke(
                    s_pos,
                    6.0,
                    Stroke::new(1.5_f32, Color32::from_rgb(45, 60, 85)),
                );
                // Inner socket hole
                painter.circle_filled(s_pos, 4.0, Color32::from_rgb(6, 10, 18));
                // LED pin
                painter.circle_filled(s_pos, 2.2, port_col);

                // Port label
                let text_pos = if port.kind.is_output() {
                    egui::pos2(s_pos.x - 10.0, s_pos.y)
                } else {
                    egui::pos2(s_pos.x + 10.0, s_pos.y)
                };
                let align = if port.kind.is_output() {
                    egui::Align2::RIGHT_CENTER
                } else {
                    egui::Align2::LEFT_CENTER
                };
                painter.text(
                    text_pos,
                    align,
                    &port.name,
                    FontId::proportional(9.0),
                    if node.bypassed {
                        Color32::from_rgb(100, 116, 139)
                    } else {
                        Color32::from_rgb(148, 163, 184)
                    },
                );
            }
        }

        // 3. Render Patch Cords (Bézier curves with gravity sag, glow, and attenuverter pucks)
        for (c_idx, cord) in self.patch_cords.iter().enumerate() {
            if let (Some(src_pt), Some(dst_pt)) = (
                find_socket_pos(&cord.from_node_id, &cord.from_port_id, &self.modular_nodes),
                find_socket_pos(&cord.to_node_id, &cord.to_port_id, &self.modular_nodes),
            ) {
                let sag = ((dst_pt.x - src_pt.x).abs() * 0.2 + (dst_pt.y - src_pt.y).abs() * 0.15)
                    .clamp(20.0, 60.0);
                let c1 = egui::pos2(src_pt.x + 30.0, src_pt.y + sag);
                let c2 = egui::pos2(dst_pt.x - 30.0, dst_pt.y + sag);
                let mid_pt = egui::pos2(
                    0.125 * src_pt.x + 0.375 * c1.x + 0.375 * c2.x + 0.125 * dst_pt.x,
                    0.125 * src_pt.y + 0.375 * c1.y + 0.375 * c2.y + 0.125 * dst_pt.y,
                );

                let is_cord_sel = self.selected_patch_cord_idx == Some(c_idx);

                let color = if cord.is_audio {
                    Color32::from_rgb(56, 189, 248) // Cyan for audio
                } else if cord.intensity < -0.01 {
                    Color32::from_rgb(236, 72, 153) // Magenta for inverted modulation
                } else if cord.intensity.abs() < 0.01 {
                    Color32::from_rgb(100, 116, 139) // Slate for muted
                } else {
                    Color32::from_rgb(245, 158, 11) // Amber for positive modulation
                };

                // Glow shadow
                let shadow_col = Color32::from_rgba_unmultiplied(
                    color.r(),
                    color.g(),
                    color.b(),
                    if is_cord_sel {
                        120
                    } else {
                        ((cord.intensity.abs() * 65.0).clamp(15.0, 70.0)) as u8
                    },
                );
                let b_glow = egui::epaint::CubicBezierShape::from_points_stroke(
                    [src_pt, c1, c2, dst_pt],
                    false,
                    Color32::TRANSPARENT,
                    Stroke::new(if is_cord_sel { 4.5_f32 } else { 3.2_f32 }, shadow_col),
                );
                painter.add(b_glow);

                // Core cable
                let core_w = if is_cord_sel {
                    2.4_f32
                } else {
                    (1.2 + 1.2 * cord.intensity.abs()).clamp(1.0, 2.6)
                };
                let b_core = egui::epaint::CubicBezierShape::from_points_stroke(
                    [src_pt, c1, c2, dst_pt],
                    false,
                    Color32::TRANSPARENT,
                    Stroke::new(core_w, if is_cord_sel { Color32::WHITE } else { color }),
                );
                painter.add(b_core);

                // Active animated signal pulse along the cord
                if cord.intensity.abs() > 0.02 {
                    let pulse_t = (self.playhead_beat * 0.25).fract();
                    let pulse_pt = egui::pos2(
                        (1.0 - pulse_t) * (1.0 - pulse_t) * (1.0 - pulse_t) * src_pt.x
                            + 3.0 * (1.0 - pulse_t) * (1.0 - pulse_t) * pulse_t * c1.x
                            + 3.0 * (1.0 - pulse_t) * pulse_t * pulse_t * c2.x
                            + pulse_t * pulse_t * pulse_t * dst_pt.x,
                        (1.0 - pulse_t) * (1.0 - pulse_t) * (1.0 - pulse_t) * src_pt.y
                            + 3.0 * (1.0 - pulse_t) * (1.0 - pulse_t) * pulse_t * c1.y
                            + 3.0 * (1.0 - pulse_t) * pulse_t * pulse_t * c2.y
                            + pulse_t * pulse_t * pulse_t * dst_pt.y,
                    );
                    let p_scale = cord.intensity.abs().clamp(0.4, 1.0);
                    painter.circle_filled(pulse_pt, 2.8 * p_scale, Color32::WHITE);
                    painter.circle_stroke(pulse_pt, 4.0 * p_scale, Stroke::new(1.0_f32, color));
                }

                // Attenuverter / Attenuator Puck at mid_pt
                let puck_radius = if is_cord_sel { 9.0 } else { 7.5 };
                let is_puck_hovered = pointer_pos
                    .map(|p| p.distance(mid_pt) <= 14.0)
                    .unwrap_or(false);

                if is_cord_sel {
                    painter.circle_stroke(
                        mid_pt,
                        puck_radius + 4.0,
                        Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(56, 189, 248, 140)),
                    );
                    painter.circle_stroke(
                        mid_pt,
                        puck_radius + 1.5,
                        Stroke::new(1.8_f32, Color32::WHITE),
                    );
                } else if is_puck_hovered {
                    painter.circle_stroke(
                        mid_pt,
                        puck_radius + 2.0,
                        Stroke::new(1.0_f32, Color32::from_rgb(148, 163, 184)),
                    );
                }

                let puck_bg = if is_cord_sel {
                    Color32::from_rgb(28, 42, 68)
                } else if is_puck_hovered {
                    Color32::from_rgb(24, 34, 52)
                } else {
                    Color32::from_rgb(14, 20, 32)
                };
                painter.circle_filled(mid_pt, puck_radius, puck_bg);
                painter.circle_stroke(mid_pt, puck_radius, Stroke::new(1.2_f32, color));

                let text = if cord.intensity < -0.05 {
                    format!("-{:.0}%", cord.intensity.abs() * 100.0)
                } else if cord.intensity > 0.05 {
                    format!("{:.0}%", cord.intensity * 100.0)
                } else {
                    "0%".to_string()
                };
                let text_col = if cord.intensity < -0.05 {
                    Color32::from_rgb(244, 114, 182)
                } else if cord.intensity > 0.05 {
                    Color32::from_rgb(241, 245, 249)
                } else {
                    Color32::from_rgb(100, 116, 139)
                };
                painter.text(
                    mid_pt,
                    egui::Align2::CENTER_CENTER,
                    text,
                    FontId::proportional(7.5),
                    text_col,
                );
            }
        }

        // 4. Pending cord preview while dragging
        if let Some((src_n, src_p)) = &self.pending_cord_source {
            if let Some(src_pt) = find_socket_pos(src_n, src_p, &self.modular_nodes) {
                if let Some(cur_pos) = pointer_pos {
                    let sag = ((cur_pos.x - src_pt.x).abs() * 0.2
                        + (cur_pos.y - src_pt.y).abs() * 0.15)
                        .clamp(20.0, 50.0);
                    let c1 = egui::pos2(src_pt.x + 25.0, src_pt.y + sag);
                    let c2 = egui::pos2(cur_pos.x - 25.0, cur_pos.y + sag);

                    let b_pending = egui::epaint::CubicBezierShape::from_points_stroke(
                        [src_pt, c1, c2, cur_pos],
                        false,
                        Color32::TRANSPARENT,
                        Stroke::new(2.0_f32, Color32::from_rgb(56, 189, 248)),
                    );
                    painter.add(b_pending);
                    painter.circle_filled(cur_pos, 3.5, Color32::from_rgb(56, 189, 248));
                }
            }
        }
    }
}

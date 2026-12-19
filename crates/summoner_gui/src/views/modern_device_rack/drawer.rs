#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::widgets::draw_rotary_dial;
#[cfg(feature = "gui")]
use super::*;

pub(super) fn show_pro_parameter_drawer(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    opt_desc: Option<&crate::dsp_node_ui::DspNodeDescriptor>,
    oscilloscope_data: Option<&[f32]>,
    cat_accent: Color32,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) {
    ui.horizontal(|ui| {
        // Left Visualizer Column: CRT Mini Oscilloscope + Filter Curve
        egui::Frame::none()
            .fill(Color32::from_rgb(10, 14, 24))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(36, 50, 74)))
            .rounding(Rounding::same(4.0))
            .inner_margin(egui::Margin::symmetric(6.0, 6.0))
            .show(ui, |ui| {
                ui.set_width(170.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Scope & Curve")
                                .font(FontId::proportional(10.0))
                                .strong()
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new("〰")
                                    .font(FontId::proportional(10.0))
                                    .color(Color32::from_rgb(16, 185, 129)),
                            );
                        });
                    });
                    ui.add_space(2.0);

                    // CRT Mini Scope
                    let (osc_resp, osc_painter) =
                        ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::hover());
                    let osc_rect = osc_resp.rect;
                    osc_painter.rect_filled(osc_rect, 2.0, Color32::from_rgb(4, 7, 12));
                    for g_y in 1..3 {
                        let gy = osc_rect.top() + (osc_rect.height() * (g_y as f32 / 3.0));
                        osc_painter.line_segment(
                            [
                                egui::pos2(osc_rect.left(), gy),
                                egui::pos2(osc_rect.right(), gy),
                            ],
                            Stroke::new(0.5_f32, Color32::from_rgb(15, 25, 35)),
                        );
                    }
                    let points_count = 50;
                    let mut prev_pt = None;
                    for i in 0..points_count {
                        let norm_x = i as f32 / (points_count - 1) as f32;
                        let px = osc_rect.left() + norm_x * osc_rect.width();
                        let sample = if let Some(buf) = oscilloscope_data {
                            let idx = (norm_x * (buf.len() as f32 - 1.0)) as usize;
                            buf.get(idx).copied().unwrap_or(0.0)
                        } else {
                            (norm_x * 8.0 * std::f32::consts::PI).sin() * 0.45
                        };
                        let py = osc_rect.center().y - (sample * (osc_rect.height() * 0.42));
                        let current_pt = egui::pos2(px, py);
                        if let Some(last) = prev_pt {
                            osc_painter.line_segment(
                                [last, current_pt],
                                Stroke::new(1.5_f32, Color32::from_rgb(16, 185, 129)),
                            );
                        }
                        prev_pt = Some(current_pt);
                    }

                    ui.add_space(4.0);

                    let dev_kind = state
                        .chain_devices
                        .get(state.selected_chain_idx)
                        .map(|d| d.kind.as_str())
                        .or(state.selected_node_kind.as_deref())
                        .unwrap_or("AetherSynth");
                    let flags = DrawerFlags::from_kind(dev_kind);
                    let matched_hud =
                        drawer_01::show_drawer_01(ui, state, &flags, param_bus, track_id)
                            || drawer_02::show_drawer_02(ui, state, &flags, param_bus, track_id)
                            || drawer_03::show_drawer_03(ui, state, &flags, param_bus, track_id)
                            || drawer_04::show_drawer_04(ui, state, &flags, param_bus, track_id)
                            || drawer_05::show_drawer_05(ui, state, &flags, param_bus, track_id)
                            || drawer_06::show_drawer_06(ui, state, &flags, param_bus, track_id)
                            || drawer_07::show_drawer_07(ui, state, &flags, param_bus, track_id)
                            || drawer_08::show_drawer_08(ui, state, &flags, param_bus, track_id)
                            || drawer_09::show_drawer_09(ui, state, &flags, param_bus, track_id)
                            || drawer_10::show_drawer_10(ui, state, &flags, param_bus, track_id)
                            || drawer_11::show_drawer_11(ui, state, &flags, param_bus, track_id)
                            || drawer_11b::show_drawer_11b(ui, state, &flags, param_bus, track_id)
                            || drawer_12::show_drawer_12(ui, state, &flags, param_bus, track_id)
                            || drawer_12b::show_drawer_12b(ui, state, &flags, param_bus, track_id)
                            || drawer_13::show_drawer_13(ui, state, &flags, param_bus, track_id)
                            || drawer_13b::show_drawer_13b(ui, state, &flags, param_bus, track_id)
                            || drawer_14::show_drawer_14(ui, state, &flags, param_bus, track_id)
                            || drawer_14b::show_drawer_14b(ui, state, &flags, param_bus, track_id)
                            || drawer_15::show_drawer_15(ui, state, &flags, param_bus, track_id);
                    if !matched_hud {
                        // Filter Curve Mini View (slot-addressed)
                        let (filt_resp, filt_painter) = ui.allocate_painter(
                            Vec2::new(158.0, 68.0),
                            egui::Sense::click_and_drag(),
                        );
                        let filt_rect = filt_resp.rect;
                        filt_painter.rect_filled(filt_rect, 2.0, Color32::from_rgb(8, 12, 20));
                        if filt_resp.dragged() {
                            if let Some(pos) = filt_resp.interact_pointer_pos() {
                                let nx = ((pos.x - filt_rect.left()) / filt_rect.width())
                                    .clamp(0.05, 0.95);
                                let ny = (1.0 - ((pos.y - filt_rect.top()) / filt_rect.height()))
                                    .clamp(0.05, 0.95);
                                state.filter_nodes[1] = (nx, ny);
                                state.cutoff = nx;
                                state.resonance = ny;
                                state.node_param_values.insert("cutoff".to_string(), nx);
                                state.node_param_values.insert("resonance".to_string(), ny);
                                if let Some(bus) = param_bus {
                                    let pid_cut = summoner_core::param_bus::ParamId(
                                        track_id as u32 * 1000
                                            + state.selected_chain_idx as u32 * 20,
                                    );
                                    if bus.get(pid_cut).is_some() {
                                        bus.set(pid_cut, nx);
                                    }
                                    let pid_res = summoner_core::param_bus::ParamId(
                                        track_id as u32 * 1000
                                            + state.selected_chain_idx as u32 * 20
                                            + 1,
                                    );
                                    if bus.get(pid_res).is_some() {
                                        bus.set(pid_res, ny);
                                    }
                                }
                            }
                        }
                        let steps = 30;
                        let mut curve_pts = Vec::with_capacity(steps);
                        for i in 0..steps {
                            let t = i as f32 / (steps - 1) as f32;
                            let px = filt_rect.left() + t * filt_rect.width();
                            let cutoff_norm = state.filter_nodes[1].0;
                            let q = state.filter_nodes[1].1;
                            let gain = if t <= cutoff_norm {
                                1.0 + (t / cutoff_norm) * (q - 0.5) * 0.6
                            } else {
                                let roll = (t - cutoff_norm) / (1.0 - cutoff_norm).max(0.01);
                                (1.0 + (q - 0.5) * 0.6) * (-roll * 3.5).exp()
                            };
                            let py = filt_rect.bottom()
                                - (gain * filt_rect.height() * 0.70)
                                    .clamp(2.0, filt_rect.height() - 2.0);
                            curve_pts.push(egui::pos2(px, py));
                        }
                        for w in curve_pts.windows(2) {
                            filt_painter.line_segment(
                                [w[0], w[1]],
                                Stroke::new(1.5_f32, Color32::from_rgb(56, 189, 248)),
                            );
                        }
                        for &(nx, ny) in &state.filter_nodes {
                            let px = filt_rect.left() + nx * filt_rect.width();
                            let py = filt_rect.top() + (1.0 - ny) * filt_rect.height();
                            filt_painter.circle_filled(
                                egui::pos2(px, py),
                                3.5,
                                Color32::from_rgb(56, 189, 248),
                            );
                        }
                    }
                });
            });

        ui.add_space(8.0);

        // Main Parameters Drawer (Scrollable Grid of Cards)
        egui::ScrollArea::horizontal()
            .id_source("pro_device_rack_scroll_area")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if let Some(desc) = opt_desc {
                    let chunks: Vec<&[crate::dsp_node_ui::DspParamSchema]> =
                        desc.params.chunks(2).collect();
                    for (chunk_idx, chunk) in chunks.iter().enumerate() {
                        ui.vertical(|ui| {
                            ui.set_width(128.0);
                            for (item_idx, p) in chunk.iter().enumerate() {
                                let p_i = chunk_idx * 2 + item_idx;
                                egui::Frame::none()
                                    .fill(Color32::from_rgb(18, 24, 36))
                                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(36, 50, 74)))
                                    .rounding(Rounding::same(4.0))
                                    .inner_margin(egui::Margin::symmetric(6.0, 5.0))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            let name_lbl = ui.label(
                                                RichText::new(&p.name)
                                                    .font(FontId::proportional(9.5))
                                                    .strong()
                                                    .color(Color32::from_rgb(226, 232, 240)),
                                            );
                                            if name_lbl.secondary_clicked() {
                                                state.requested_automation_param =
                                                    Some(p.id.clone());
                                            }
                                            if ui
                                                .button(
                                                    RichText::new("📈")
                                                        .font(FontId::proportional(8.5))
                                                        .color(Color32::from_rgb(234, 179, 8)),
                                                )
                                                .on_hover_text(format!(
                                                    "Open Live Bézier Automation Lane for {}",
                                                    p.name
                                                ))
                                                .clicked()
                                            {
                                                state.requested_automation_param =
                                                    Some(p.id.clone());
                                            }
                                            if p.macro_role != crate::dsp_node_ui::MacroRole::None {
                                                let (role_label, role_col) = match p.macro_role {
                                                    crate::dsp_node_ui::MacroRole::Tone => {
                                                        ("T", Color32::from_rgb(56, 189, 248))
                                                    }
                                                    crate::dsp_node_ui::MacroRole::Space => {
                                                        ("S", Color32::from_rgb(99, 102, 241))
                                                    }
                                                    crate::dsp_node_ui::MacroRole::Punch => {
                                                        ("P", Color32::from_rgb(239, 68, 68))
                                                    }
                                                    crate::dsp_node_ui::MacroRole::Character => {
                                                        ("C", Color32::from_rgb(245, 158, 11))
                                                    }
                                                    _ => ("", Color32::WHITE),
                                                };
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        egui::Frame::none()
                                                            .fill(Color32::from_rgba_unmultiplied(
                                                                role_col.r(),
                                                                role_col.g(),
                                                                role_col.b(),
                                                                40,
                                                            ))
                                                            .rounding(Rounding::same(2.0))
                                                            .inner_margin(egui::Margin::symmetric(
                                                                3.0, 1.0,
                                                            ))
                                                            .show(ui, |ui| {
                                                                ui.label(
                                                                    RichText::new(role_label)
                                                                        .font(FontId::proportional(
                                                                            8.0,
                                                                        ))
                                                                        .strong()
                                                                        .color(role_col),
                                                                );
                                                            });
                                                    },
                                                );
                                            }
                                        });

                                        let default_norm = match &p.widget {
                                            crate::dsp_node_ui::DspWidgetKind::RotaryKnob {
                                                min,
                                                max,
                                                default,
                                                ..
                                            }
                                            | crate::dsp_node_ui::DspWidgetKind::VerticalFader {
                                                min,
                                                max,
                                                default,
                                                ..
                                            } => ((*default - *min) / (*max - *min).max(1e-5))
                                                .clamp(0.0, 1.0),
                                            crate::dsp_node_ui::DspWidgetKind::Toggle {
                                                default,
                                            } => {
                                                if *default {
                                                    1.0
                                                } else {
                                                    0.0
                                                }
                                            }
                                            crate::dsp_node_ui::DspWidgetKind::EnumChoice {
                                                default_idx,
                                                ..
                                            } => *default_idx as f32,
                                            _ => 0.5,
                                        };
                                        let mut val = *state
                                            .node_param_values
                                            .entry(p.id.clone())
                                            .or_insert(default_norm);
                                        let mut req_automation = false;

                                        match &p.widget {
                                            crate::dsp_node_ui::DspWidgetKind::RotaryKnob {
                                                min,
                                                max,
                                                unit,
                                                is_logarithmic,
                                                ..
                                            } => {
                                                let actual_val = *min + val * (*max - *min);
                                                ui.horizontal(|ui| {
                                                    let dial_resp = draw_rotary_dial(
                                                        ui,
                                                        "",
                                                        &mut val,
                                                        cat_accent,
                                                        default_norm,
                                                    );
                                                    if dial_resp.secondary_clicked() {
                                                        req_automation = true;
                                                    }
                                                    ui.vertical(|ui| {
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{:.1} {}",
                                                                actual_val, unit
                                                            ))
                                                            .font(FontId::proportional(8.5))
                                                            .color(Color32::from_rgb(56, 189, 248)),
                                                        );
                                                        let slider = if *is_logarithmic {
                                                            egui::Slider::new(&mut val, 0.0..=1.0)
                                                                .logarithmic(true)
                                                                .show_value(false)
                                                        } else {
                                                            egui::Slider::new(&mut val, 0.0..=1.0)
                                                                .show_value(false)
                                                        };
                                                        let slider_resp = ui.add(slider);
                                                        if slider_resp.secondary_clicked() {
                                                            req_automation = true;
                                                        }
                                                        if slider_resp.double_clicked() {
                                                            val = default_norm;
                                                        }
                                                    });
                                                });
                                            }
                                            crate::dsp_node_ui::DspWidgetKind::VerticalFader {
                                                min,
                                                max,
                                                unit,
                                                ..
                                            } => {
                                                let actual_val = *min + val * (*max - *min);
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "{:.1} {}",
                                                            actual_val, unit
                                                        ))
                                                        .font(FontId::proportional(8.5))
                                                        .color(Color32::from_rgb(56, 189, 248)),
                                                    );
                                                    let slider_resp = ui.add(
                                                        egui::Slider::new(&mut val, 0.0..=1.0)
                                                            .show_value(false),
                                                    );
                                                    if slider_resp.secondary_clicked() {
                                                        req_automation = true;
                                                    }
                                                    if slider_resp.double_clicked() {
                                                        val = default_norm;
                                                    }
                                                });
                                            }
                                            crate::dsp_node_ui::DspWidgetKind::Toggle {
                                                ..
                                            } => {
                                                let mut b = val >= 0.5;
                                                let tog_text = if b { "ON" } else { "OFF" };
                                                let tog_col = if b {
                                                    Color32::from_rgb(34, 197, 94)
                                                } else {
                                                    Color32::from_rgb(148, 163, 184)
                                                };
                                                let tog_btn = ui.button(
                                                    RichText::new(tog_text)
                                                        .font(FontId::proportional(9.0))
                                                        .color(tog_col),
                                                );
                                                if tog_btn.clicked() {
                                                    b = !b;
                                                    val = if b { 1.0 } else { 0.0 };
                                                }
                                                if tog_btn.secondary_clicked() {
                                                    req_automation = true;
                                                }
                                            }
                                            crate::dsp_node_ui::DspWidgetKind::EnumChoice {
                                                choices,
                                                ..
                                            } => {
                                                let idx = (val as usize)
                                                    .min(choices.len().saturating_sub(1));
                                                let cur_choice =
                                                    choices.get(idx).cloned().unwrap_or_default();
                                                egui::ComboBox::from_id_source(format!(
                                                    "pro_rack_combo_{}_{}",
                                                    desc.kind_id, p.id
                                                ))
                                                .selected_text(
                                                    RichText::new(&cur_choice)
                                                        .font(FontId::proportional(9.0))
                                                        .color(cat_accent),
                                                )
                                                .show_ui(ui, |ui| {
                                                    for (c_i, choice) in choices.iter().enumerate()
                                                    {
                                                        ui.selectable_value(
                                                            &mut val, c_i as f32, choice,
                                                        );
                                                    }
                                                });
                                            }
                                            _ => {
                                                let slider_resp = ui.add(
                                                    egui::Slider::new(&mut val, 0.0..=1.0)
                                                        .show_value(false),
                                                );
                                                if slider_resp.secondary_clicked() {
                                                    req_automation = true;
                                                }
                                                if slider_resp.double_clicked() {
                                                    val = default_norm;
                                                }
                                            }
                                        }

                                        state.node_param_values.insert(p.id.clone(), val);
                                        if req_automation {
                                            state.request_automation(&p.id);
                                        }

                                        if let Some(bus) = param_bus {
                                            let pid_pro = summoner_core::param_bus::ParamId(
                                                track_id as u32 * 1000 + 500 + p_i as u32,
                                            );
                                            if bus.get(pid_pro).is_some() {
                                                bus.set(pid_pro, val);
                                            }
                                            let pid_multi = summoner_core::param_bus::ParamId(
                                                track_id as u32 * 1000
                                                    + (state.selected_chain_idx as u32 * 20)
                                                    + p_i as u32,
                                            );
                                            if bus.get(pid_multi).is_some() {
                                                bus.set(pid_multi, val);
                                            }
                                            let pid_compat = summoner_core::param_bus::ParamId(
                                                track_id as u32 * 1000 + p_i as u32,
                                            );
                                            if bus.get(pid_compat).is_some() {
                                                bus.set(pid_compat, val);
                                            }
                                        }

                                        // Synchronize standard dial values if modified
                                        match p.id.as_str() {
                                            "cutoff" => {
                                                state.cutoff = val;
                                                if let Some(bus) = param_bus {
                                                    let pid = summoner_core::param_bus::ParamId(
                                                        track_id as u32 * 1000,
                                                    );
                                                    if bus.get(pid).is_some() {
                                                        bus.set(pid, val);
                                                    }
                                                }
                                            }
                                            "resonance" => {
                                                state.resonance = val;
                                                if let Some(bus) = param_bus {
                                                    let pid = summoner_core::param_bus::ParamId(
                                                        track_id as u32 * 1000 + 1,
                                                    );
                                                    if bus.get(pid).is_some() {
                                                        bus.set(pid, val);
                                                    }
                                                }
                                            }
                                            "decay" => {
                                                state.decay = val;
                                                if let Some(bus) = param_bus {
                                                    let pid = summoner_core::param_bus::ParamId(
                                                        track_id as u32 * 1000 + 2,
                                                    );
                                                    if bus.get(pid).is_some() {
                                                        bus.set(pid, val);
                                                    }
                                                }
                                            }
                                            "env_decay" => {
                                                state.env_decay = val;
                                                if let Some(bus) = param_bus {
                                                    let pid = summoner_core::param_bus::ParamId(
                                                        track_id as u32 * 1000 + 3,
                                                    );
                                                    if bus.get(pid).is_some() {
                                                        bus.set(pid, val);
                                                    }
                                                }
                                            }
                                            "mod_amt" => {
                                                state.mod_amt = val;
                                                if let Some(bus) = param_bus {
                                                    let pid = summoner_core::param_bus::ParamId(
                                                        track_id as u32 * 1000 + 4,
                                                    );
                                                    if bus.get(pid).is_some() {
                                                        bus.set(pid, val);
                                                    }
                                                }
                                            }
                                            "drive" => {
                                                state.drive = val;
                                                if let Some(bus) = param_bus {
                                                    let pid = summoner_core::param_bus::ParamId(
                                                        track_id as u32 * 1000 + 5,
                                                    );
                                                    if bus.get(pid).is_some() {
                                                        bus.set(pid, val);
                                                    }
                                                }
                                            }
                                            "osc_mix" => {
                                                state.osc_mix = val;
                                                if let Some(bus) = param_bus {
                                                    let pid = summoner_core::param_bus::ParamId(
                                                        track_id as u32 * 1000 + 6,
                                                    );
                                                    if bus.get(pid).is_some() {
                                                        bus.set(pid, val);
                                                    }
                                                }
                                            }
                                            "shape" => {
                                                state.shape = val;
                                                if let Some(bus) = param_bus {
                                                    let pid = summoner_core::param_bus::ParamId(
                                                        track_id as u32 * 1000 + 7,
                                                    );
                                                    if bus.get(pid).is_some() {
                                                        bus.set(pid, val);
                                                    }
                                                }
                                            }
                                            "volume" => {
                                                state.volume = val;
                                                if let Some(bus) = param_bus {
                                                    let pid = summoner_core::param_bus::ParamId(
                                                        track_id as u32 * 1000 + 200,
                                                    );
                                                    if bus.get(pid).is_some() {
                                                        bus.set(pid, val);
                                                    }
                                                }
                                            }
                                            "lfo_speed" => {
                                                state.lfo_speed = val;
                                                if let Some(bus) = param_bus {
                                                    let pid = summoner_core::param_bus::ParamId(
                                                        track_id as u32 * 1000 + 8,
                                                    );
                                                    if bus.get(pid).is_some() {
                                                        bus.set(pid, val);
                                                    }
                                                }
                                            }
                                            "lfo_depth" => {
                                                state.lfo_depth = val;
                                                if let Some(bus) = param_bus {
                                                    let pid = summoner_core::param_bus::ParamId(
                                                        track_id as u32 * 1000 + 9,
                                                    );
                                                    if bus.get(pid).is_some() {
                                                        bus.set(pid, val);
                                                    }
                                                }
                                            }
                                            _ => {}
                                        }
                                    });
                                ui.add_space(4.0);
                            }
                        });
                        ui.add_space(4.0);
                    }
                } else {
                    ui.label(
                        RichText::new("No descriptor for selected module")
                            .font(FontId::proportional(11.0))
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                }
            });
    });
}

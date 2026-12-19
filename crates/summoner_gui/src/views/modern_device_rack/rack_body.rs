#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
#[allow(clippy::too_many_arguments)]
pub(super) fn show_rack_chain_and_body(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    registry: &crate::dsp_node_ui::DspNodeRegistry,
    _cur_selection: &str,
    opt_desc: Option<&crate::dsp_node_ui::DspNodeDescriptor>,
    oscilloscope_data: Option<&[f32]>,
    cat_accent: Color32,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) {
    // 1b. Track DSP Device Chain Bar (Multi-node processing chain)
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("CHAIN:")
                .font(FontId::proportional(10.0))
                .strong()
                .color(ui.visuals().weak_text_color()),
        );
        ui.add_space(2.0);

        let mut dev_to_select = None;
        let mut dev_to_toggle_bypass = None;
        let mut dev_to_remove = None;
        let mut dev_move_left = None;
        let mut dev_move_right = None;

        for (d_i, dev) in state.chain_devices.iter().enumerate() {
            let is_sel = d_i == state.selected_chain_idx;
            let d_desc = registry.get(&dev.kind);
            let (dr, dg, db) = d_desc
                .map(|d| d.category.color_rgb())
                .unwrap_or((56, 189, 248));
            let d_accent = Color32::from_rgb(dr, dg, db);

            let border_col = if is_sel {
                d_accent
            } else {
                ui.visuals().widgets.noninteractive.bg_stroke.color
            };
            let bg_col = if is_sel {
                crate::theme::tinted_surface(ui, d_accent)
            } else {
                ui.visuals().faint_bg_color
            };

            egui::Frame::none()
                .fill(bg_col)
                .stroke(Stroke::new(
                    if is_sel { 1.5_f32 } else { 1.0_f32 },
                    border_col,
                ))
                .rounding(Rounding::same(4.0))
                .inner_margin(egui::Margin::symmetric(5.0, 2.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let byp_col = if !dev.is_bypassed {
                            crate::theme::readable_accent(ui, Color32::from_rgb(34, 197, 94))
                        } else {
                            ui.visuals().weak_text_color()
                        };
                        if ui
                            .button(
                                RichText::new(if dev.is_bypassed { "OFF" } else { "ON" })
                                    .font(FontId::proportional(9.5))
                                    .strong()
                                    .color(byp_col),
                            )
                            .on_hover_text(if dev.is_bypassed {
                                "Device Bypassed (Click to Enable)"
                            } else {
                                "Device Active (Click to Bypass)"
                            })
                            .clicked()
                        {
                            dev_to_toggle_bypass = Some(d_i);
                        }
                        let badge_text = format!("{}. {}", d_i + 1, dev.display_name);
                        let badge_resp = ui.selectable_label(
                            is_sel,
                            RichText::new(badge_text)
                                .font(FontId::proportional(9.5))
                                .strong()
                                .color(if is_sel {
                                    ui.visuals().strong_text_color()
                                } else {
                                    ui.visuals().text_color()
                                }),
                        );
                        if badge_resp.clicked() {
                            dev_to_select = Some(d_i);
                        }
                    });
                });
            ui.add_space(2.0);
        }

        if let Some(idx) = dev_to_select {
            state.select_device(idx);
        }
        if let Some(idx) = dev_to_toggle_bypass {
            state.toggle_device_bypass(idx);
        }

        // Move / Remove controls for active device
        if state.chain_devices.len() > 1 {
            if state.selected_chain_idx > 0
                && ui
                    .small_button(
                        RichText::new("◀")
                            .font(FontId::proportional(9.0))
                            .color(Color32::from_rgb(148, 163, 184)),
                    )
                    .on_hover_text("Move device earlier in processing chain")
                    .clicked()
            {
                dev_move_left = Some(state.selected_chain_idx);
            }
            if state.selected_chain_idx + 1 < state.chain_devices.len()
                && ui
                    .small_button(
                        RichText::new("▶")
                            .font(FontId::proportional(9.0))
                            .color(Color32::from_rgb(148, 163, 184)),
                    )
                    .on_hover_text("Move device later in processing chain")
                    .clicked()
            {
                dev_move_right = Some(state.selected_chain_idx);
            }
            if ui
                .small_button(
                    RichText::new("✕")
                        .font(FontId::proportional(9.0))
                        .color(Color32::from_rgb(239, 68, 68)),
                )
                .on_hover_text("Remove selected device from chain")
                .clicked()
            {
                dev_to_remove = Some(state.selected_chain_idx);
            }
        }

        if let Some(idx) = dev_move_left {
            state.move_device(idx, idx - 1);
        }
        if let Some(idx) = dev_move_right {
            state.move_device(idx, idx + 1);
        }
        if let Some(idx) = dev_to_remove {
            state.remove_device(idx);
        }

        ui.add_space(4.0);

        // [+ Add Device] dropdown menu across all DSP categories
        let mut module_to_add: Option<String> = None;
        egui::ComboBox::from_id_source("add_device_to_chain_combo")
            .selected_text(
                RichText::new("+ Add Device")
                    .font(FontId::proportional(9.5))
                    .color(crate::theme::primary_text(ui)),
            )
            .show_ui(ui, |ui| {
                for cat in [
                    crate::dsp_node_ui::DspCategory::Oscillator,
                    crate::dsp_node_ui::DspCategory::FilterEq,
                    crate::dsp_node_ui::DspCategory::Modulation,
                    crate::dsp_node_ui::DspCategory::DynamicsMaster,
                    crate::dsp_node_ui::DspCategory::DistortionSaturation,
                    crate::dsp_node_ui::DspCategory::TimeSpace,
                    crate::dsp_node_ui::DspCategory::SpatialSurround,
                    crate::dsp_node_ui::DspCategory::AcousticPhysicalModel,
                    crate::dsp_node_ui::DspCategory::SpectralResynthesis,
                    crate::dsp_node_ui::DspCategory::NeuralAi,
                    crate::dsp_node_ui::DspCategory::SamplerSlicer,
                ] {
                    let cat_nodes = registry.list_by_category(cat);
                    if !cat_nodes.is_empty() {
                        ui.label(
                            RichText::new(format!(
                                "{} {} ({})",
                                cat.icon(),
                                cat.name(),
                                cat_nodes.len()
                            ))
                            .font(FontId::proportional(9.0))
                            .strong()
                            .color(Color32::from_rgb(148, 163, 184)),
                        );
                        for desc in cat_nodes {
                            if ui
                                .selectable_label(
                                    false,
                                    format!("  {} {}", desc.category.icon(), desc.display_name),
                                )
                                .clicked()
                            {
                                module_to_add = Some(desc.kind_id.clone());
                            }
                        }
                        ui.separator();
                    }
                }
            });

        if let Some(kind_id) = module_to_add {
            if let Some(desc) = registry.get(&kind_id) {
                state.add_device(&desc.kind_id, &desc.display_name);
                state.node_param_values.clear();
                for (p_i, schema) in desc.params.iter().enumerate() {
                    let def = match &schema.widget {
                        crate::dsp_node_ui::DspWidgetKind::RotaryKnob { default, .. }
                        | crate::dsp_node_ui::DspWidgetKind::VerticalFader { default, .. } => {
                            *default
                        }
                        _ => 0.5,
                    };
                    state.node_param_values.insert(schema.id.clone(), def);
                    if let Some(bus) = param_bus {
                        let pid = summoner_core::param_bus::ParamId(
                            track_id as u32 * 1000 + 500 + p_i as u32,
                        );
                        if bus.get(pid).is_some() {
                            bus.set(pid, def);
                        }
                    }
                }
            }
        }
    });

    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);

    if !state.is_enabled {
        ui.centered_and_justified(|ui| {
            ui.label(
                RichText::new("DEVICE BYPASSED — Click ON/OFF to Enable")
                    .font(FontId::proportional(13.0))
                    .color(Color32::from_rgb(148, 163, 184)),
            );
        });
        return;
    }

    // Check if expanded Pro Parameters drawer is active
    if state.is_expanded_params {
        drawer::show_pro_parameter_drawer(
            ui,
            state,
            opt_desc,
            oscilloscope_data,
            cat_accent,
            param_bus,
            track_id,
        );
        return;
    }

    // 2. Chassis Main Body (5 distinct modular sections)
    ui.horizontal(|ui| {
        // Section 1: Rotary Knobs Grid (2 rows x 3 cols)
        egui::Frame::none()
            .fill(Color32::from_rgb(18, 24, 36))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(36, 50, 74)))
            .rounding(Rounding::same(4.0))
            .inner_margin(egui::Margin::symmetric(8.0, 6.0))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    if let Some(desc) = opt_desc {
                        let knob_params: Vec<&crate::dsp_node_ui::DspParamSchema> = desc
                            .params
                            .iter()
                            .filter(|p| {
                                matches!(
                                    p.widget,
                                    crate::dsp_node_ui::DspWidgetKind::RotaryKnob { .. }
                                        | crate::dsp_node_ui::DspWidgetKind::VerticalFader { .. }
                                )
                            })
                            .collect();

                        // Top Row: first 3 parameters
                        ui.horizontal(|ui| {
                            for i in 0..3 {
                                if let Some(&p) = knob_params.get(i) {
                                    let default_norm = match &p.widget {
                                        crate::dsp_node_ui::DspWidgetKind::RotaryKnob {
                                            min,
                                            max,
                                            default,
                                            ..
                                        } => ((*default - *min) / (*max - *min).max(1e-5))
                                            .clamp(0.0, 1.0),
                                        crate::dsp_node_ui::DspWidgetKind::VerticalFader {
                                            min,
                                            max,
                                            default,
                                            ..
                                        } => ((*default - *min) / (*max - *min).max(1e-5))
                                            .clamp(0.0, 1.0),
                                        _ => 0.5,
                                    };
                                    let mut val = *state
                                        .node_param_values
                                        .entry(p.id.clone())
                                        .or_insert(default_norm);
                                    let color = if i == 0 {
                                        Color32::from_rgb(56, 189, 248)
                                    } else {
                                        cat_accent
                                    };
                                    let resp = widgets::draw_rotary_dial(
                                        ui,
                                        &p.name,
                                        &mut val,
                                        color,
                                        default_norm,
                                    );
                                    if resp.changed() || resp.dragged() || resp.double_clicked() {
                                        state.node_param_values.insert(p.id.clone(), val);
                                        if let Some(bus) = param_bus {
                                            let pid = summoner_core::param_bus::ParamId(
                                                track_id as u32 * 1000 + i as u32,
                                            );
                                            if bus.get(pid).is_some() {
                                                bus.set(pid, val);
                                            }
                                            let slot_pid = summoner_core::param_bus::ParamId(
                                                track_id as u32 * 1000
                                                    + (state.selected_chain_idx as u32 * 20)
                                                    + i as u32,
                                            );
                                            if bus.get(slot_pid).is_some() {
                                                bus.set(slot_pid, val);
                                            }
                                        }
                                    }
                                    if resp.secondary_clicked() {
                                        state.request_automation(&p.id);
                                    }
                                } else {
                                    // Blank indicator for unoccupied slot
                                    let mut dummy = 0.5;
                                    widgets::draw_rotary_dial(
                                        ui,
                                        "---",
                                        &mut dummy,
                                        Color32::from_rgb(45, 55, 75),
                                        0.5,
                                    );
                                }
                                if i < 2 {
                                    ui.add_space(4.0);
                                }
                            }
                        });
                        ui.add_space(4.0);
                        // Bottom Row: next 3 parameters (indices 3..6)
                        ui.horizontal(|ui| {
                            for i in 3..6 {
                                if let Some(&p) = knob_params.get(i) {
                                    let default_norm = match &p.widget {
                                        crate::dsp_node_ui::DspWidgetKind::RotaryKnob {
                                            min,
                                            max,
                                            default,
                                            ..
                                        } => ((*default - *min) / (*max - *min).max(1e-5))
                                            .clamp(0.0, 1.0),
                                        crate::dsp_node_ui::DspWidgetKind::VerticalFader {
                                            min,
                                            max,
                                            default,
                                            ..
                                        } => ((*default - *min) / (*max - *min).max(1e-5))
                                            .clamp(0.0, 1.0),
                                        _ => 0.5,
                                    };
                                    let mut val = *state
                                        .node_param_values
                                        .entry(p.id.clone())
                                        .or_insert(default_norm);
                                    let color = if i == 3 {
                                        Color32::from_rgb(56, 189, 248)
                                    } else {
                                        cat_accent
                                    };
                                    let resp = widgets::draw_rotary_dial(
                                        ui,
                                        &p.name,
                                        &mut val,
                                        color,
                                        default_norm,
                                    );
                                    if resp.changed() || resp.dragged() || resp.double_clicked() {
                                        state.node_param_values.insert(p.id.clone(), val);
                                        if let Some(bus) = param_bus {
                                            let pid = summoner_core::param_bus::ParamId(
                                                track_id as u32 * 1000 + i as u32,
                                            );
                                            if bus.get(pid).is_some() {
                                                bus.set(pid, val);
                                            }
                                            let slot_pid = summoner_core::param_bus::ParamId(
                                                track_id as u32 * 1000
                                                    + (state.selected_chain_idx as u32 * 20)
                                                    + i as u32,
                                            );
                                            if bus.get(slot_pid).is_some() {
                                                bus.set(slot_pid, val);
                                            }
                                        }
                                    }
                                    if resp.secondary_clicked() {
                                        state.request_automation(&p.id);
                                    }
                                } else {
                                    let mut dummy = 0.5;
                                    widgets::draw_rotary_dial(
                                        ui,
                                        "---",
                                        &mut dummy,
                                        Color32::from_rgb(45, 55, 75),
                                        0.5,
                                    );
                                }
                                if i < 5 {
                                    ui.add_space(4.0);
                                }
                            }
                        });
                    } else {
                        // Default / Fallback knobs
                        ui.horizontal(|ui| {
                            let r1 = widgets::draw_rotary_dial(
                                ui,
                                "Cutoff",
                                &mut state.cutoff,
                                Color32::from_rgb(56, 189, 248),
                                0.65,
                            );
                            if r1.secondary_clicked() {
                                state.requested_automation_param = Some("cutoff".to_string());
                            }
                            if let Some(bus) = param_bus {
                                if r1.changed() || r1.dragged() || r1.double_clicked() {
                                    let pid =
                                        summoner_core::param_bus::ParamId(track_id as u32 * 1000);
                                    if bus.get(pid).is_some() {
                                        bus.set(pid, state.cutoff);
                                    }
                                }
                            }
                            ui.add_space(4.0);
                            let r2 = widgets::draw_rotary_dial(
                                ui,
                                "Reso",
                                &mut state.resonance,
                                Color32::from_rgb(245, 158, 11),
                                0.45,
                            );
                            if r2.secondary_clicked() {
                                state.requested_automation_param = Some("resonance".to_string());
                            }
                            if let Some(bus) = param_bus {
                                if r2.changed() || r2.dragged() || r2.double_clicked() {
                                    let pid = summoner_core::param_bus::ParamId(
                                        track_id as u32 * 1000 + 1,
                                    );
                                    if bus.get(pid).is_some() {
                                        bus.set(pid, state.resonance);
                                    }
                                }
                            }
                            ui.add_space(4.0);
                            let r3 = widgets::draw_rotary_dial(
                                ui,
                                "Decay",
                                &mut state.decay,
                                Color32::from_rgb(245, 158, 11),
                                0.50,
                            );
                            if r3.secondary_clicked() {
                                state.requested_automation_param = Some("decay".to_string());
                            }
                            if let Some(bus) = param_bus {
                                if r3.changed() || r3.dragged() || r3.double_clicked() {
                                    let pid = summoner_core::param_bus::ParamId(
                                        track_id as u32 * 1000 + 2,
                                    );
                                    if bus.get(pid).is_some() {
                                        bus.set(pid, state.decay);
                                    }
                                }
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let r4 = widgets::draw_rotary_dial(
                                ui,
                                "Amt",
                                &mut state.env_decay,
                                Color32::from_rgb(56, 189, 248),
                                0.35,
                            );
                            if r4.secondary_clicked() {
                                state.requested_automation_param = Some("env_decay".to_string());
                            }
                            if let Some(bus) = param_bus {
                                if r4.changed() || r4.dragged() || r4.double_clicked() {
                                    let pid = summoner_core::param_bus::ParamId(
                                        track_id as u32 * 1000 + 3,
                                    );
                                    if bus.get(pid).is_some() {
                                        bus.set(pid, state.env_decay);
                                    }
                                }
                            }
                            ui.add_space(4.0);
                            let r5 = widgets::draw_rotary_dial(
                                ui,
                                "Mod",
                                &mut state.mod_amt,
                                Color32::from_rgb(245, 158, 11),
                                0.60,
                            );
                            if r5.secondary_clicked() {
                                state.requested_automation_param = Some("mod_amt".to_string());
                            }
                            if let Some(bus) = param_bus {
                                if r5.changed() || r5.dragged() || r5.double_clicked() {
                                    let pid = summoner_core::param_bus::ParamId(
                                        track_id as u32 * 1000 + 4,
                                    );
                                    if bus.get(pid).is_some() {
                                        bus.set(pid, state.mod_amt);
                                    }
                                }
                            }
                            ui.add_space(4.0);
                            let r6 = widgets::draw_rotary_dial(
                                ui,
                                "Drive",
                                &mut state.drive,
                                Color32::from_rgb(245, 158, 11),
                                0.40,
                            );
                            if r6.secondary_clicked() {
                                state.requested_automation_param = Some("drive".to_string());
                            }
                            if let Some(bus) = param_bus {
                                if r6.changed() || r6.dragged() || r6.double_clicked() {
                                    let pid = summoner_core::param_bus::ParamId(
                                        track_id as u32 * 1000 + 5,
                                    );
                                    if bus.get(pid).is_some() {
                                        bus.set(pid, state.drive);
                                    }
                                }
                            }
                        });
                    }
                });
            });

        ui.add_space(6.0);

        // Section 2: Vertical Sliders (Osc Mix, Shape, Vol or dynamic reflection params 6..9)
        egui::Frame::none()
            .fill(Color32::from_rgb(18, 24, 36))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(36, 50, 74)))
            .rounding(Rounding::same(4.0))
            .inner_margin(egui::Margin::symmetric(8.0, 6.0))
            .show(ui, |ui| {
                let fader_params: Vec<&crate::dsp_node_ui::DspParamSchema> =
                    if let Some(desc) = opt_desc {
                        if desc.params.len() > 6 {
                            desc.params[6..].iter().take(3).collect()
                        } else {
                            Vec::new()
                        }
                    } else {
                        Vec::new()
                    };

                if !fader_params.is_empty() {
                    ui.horizontal(|ui| {
                        for (i, p) in fader_params.iter().enumerate() {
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
                                } => ((*default - *min) / (*max - *min).max(1e-5)).clamp(0.0, 1.0),
                                _ => 0.5,
                            };
                            let mut val = *state
                                .node_param_values
                                .entry(p.id.clone())
                                .or_insert(default_norm);
                            let resp =
                                widgets::draw_vertical_fader(ui, &p.name, &mut val, default_norm);
                            if resp.changed() || resp.dragged() || resp.double_clicked() {
                                state.node_param_values.insert(p.id.clone(), val);
                                if let Some(bus) = param_bus {
                                    let pid = summoner_core::param_bus::ParamId(
                                        track_id as u32 * 1000 + (6 + i) as u32,
                                    );
                                    if bus.get(pid).is_some() {
                                        bus.set(pid, val);
                                    }
                                    let slot_pid = summoner_core::param_bus::ParamId(
                                        track_id as u32 * 1000
                                            + (state.selected_chain_idx as u32 * 20)
                                            + (6 + i) as u32,
                                    );
                                    if bus.get(slot_pid).is_some() {
                                        bus.set(slot_pid, val);
                                    }
                                }
                            }
                            if resp.secondary_clicked() {
                                state.request_automation(&p.id);
                            }
                            if i + 1 < fader_params.len() {
                                ui.add_space(4.0);
                            }
                        }
                        for i in fader_params.len()..3 {
                            ui.add_space(4.0);
                            if i == 1 {
                                let resp = widgets::draw_vertical_fader(
                                    ui,
                                    "Shape",
                                    &mut state.shape,
                                    0.50,
                                );
                                if resp.secondary_clicked() {
                                    state.requested_automation_param = Some("shape".to_string());
                                }
                                if let Some(bus) = param_bus {
                                    if resp.changed() || resp.dragged() || resp.double_clicked() {
                                        let pid = summoner_core::param_bus::ParamId(
                                            track_id as u32 * 1000 + 7,
                                        );
                                        if bus.get(pid).is_some() {
                                            bus.set(pid, state.shape);
                                        }
                                    }
                                }
                            } else {
                                let resp = widgets::draw_vertical_fader(
                                    ui,
                                    "Vol",
                                    &mut state.volume,
                                    0.85,
                                );
                                if resp.secondary_clicked() {
                                    state.requested_automation_param = Some("volume".to_string());
                                }
                                if let Some(bus) = param_bus {
                                    if resp.changed() || resp.dragged() || resp.double_clicked() {
                                        let pid = summoner_core::param_bus::ParamId(
                                            track_id as u32 * 1000 + 200,
                                        );
                                        if bus.get(pid).is_some() {
                                            bus.set(pid, state.volume);
                                        }
                                    }
                                }
                            }
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        let r1 =
                            widgets::draw_vertical_fader(ui, "Osc Mix", &mut state.osc_mix, 0.75);
                        if r1.secondary_clicked() {
                            state.requested_automation_param = Some("osc_mix".to_string());
                        }
                        if let Some(bus) = param_bus {
                            if r1.changed() || r1.dragged() || r1.double_clicked() {
                                let pid =
                                    summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 6);
                                if bus.get(pid).is_some() {
                                    bus.set(pid, state.osc_mix);
                                }
                            }
                        }
                        ui.add_space(4.0);
                        let r2 = widgets::draw_vertical_fader(ui, "Shape", &mut state.shape, 0.50);
                        if r2.secondary_clicked() {
                            state.requested_automation_param = Some("shape".to_string());
                        }
                        if let Some(bus) = param_bus {
                            if r2.changed() || r2.dragged() || r2.double_clicked() {
                                let pid =
                                    summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 7);
                                if bus.get(pid).is_some() {
                                    bus.set(pid, state.shape);
                                }
                            }
                        }
                        ui.add_space(4.0);
                        let r3 = widgets::draw_vertical_fader(ui, "Vol", &mut state.volume, 0.85);
                        if r3.secondary_clicked() {
                            state.requested_automation_param = Some("volume".to_string());
                        }
                        if let Some(bus) = param_bus {
                            if r3.changed() || r3.dragged() || r3.double_clicked() {
                                let pid =
                                    summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 200);
                                if bus.get(pid).is_some() {
                                    bus.set(pid, state.volume);
                                }
                            }
                        }
                    });
                }
            });

        ui.add_space(6.0);

        // Section 3: Real-Time CRT Oscilloscope Screen
        egui::Frame::none()
            .fill(Color32::from_rgb(8, 12, 20))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(36, 50, 74)))
            .rounding(Rounding::same(4.0))
            .inner_margin(egui::Margin::symmetric(6.0, 6.0))
            .show(ui, |ui| {
                ui.set_width(170.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Oscilloscope")
                                .font(FontId::proportional(10.0))
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new("~")
                                    .font(FontId::proportional(10.0))
                                    .color(Color32::from_rgb(16, 185, 129)),
                            );
                        });
                    });
                    ui.add_space(2.0);

                    let (osc_resp, osc_painter) =
                        ui.allocate_painter(Vec2::new(158.0, 96.0), egui::Sense::hover());
                    let osc_rect = osc_resp.rect;
                    osc_painter.rect_filled(osc_rect, 2.0, Color32::from_rgb(4, 7, 12));

                    // Draw subtle CRT grid
                    for g_y in 1..4 {
                        let gy = osc_rect.top() + (osc_rect.height() * (g_y as f32 / 4.0));
                        osc_painter.line_segment(
                            [
                                egui::pos2(osc_rect.left(), gy),
                                egui::pos2(osc_rect.right(), gy),
                            ],
                            Stroke::new(0.5_f32, Color32::from_rgb(15, 25, 35)),
                        );
                    }

                    // Draw Neon Phosphor Green Wave
                    let points_count = 60;
                    let mut prev_pt = None;
                    for i in 0..points_count {
                        let norm_x = i as f32 / (points_count - 1) as f32;
                        let px = osc_rect.left() + norm_x * osc_rect.width();

                        let sample = if let Some(buf) = oscilloscope_data {
                            let idx = (norm_x * (buf.len() as f32 - 1.0)) as usize;
                            buf.get(idx).copied().unwrap_or(0.0)
                        } else {
                            // Synthesize nice aesthetic wave
                            (norm_x * 8.0 * std::f32::consts::PI).sin() * 0.45
                                + (norm_x * 16.0 * std::f32::consts::PI).sin() * 0.25
                        };

                        let py = osc_rect.center().y - (sample * (osc_rect.height() * 0.42));
                        let current_pt = egui::pos2(px, py);

                        if let Some(last) = prev_pt {
                            // Glow shadow
                            osc_painter.line_segment(
                                [last, current_pt],
                                Stroke::new(
                                    2.5_f32,
                                    Color32::from_rgba_unmultiplied(16, 185, 129, 60),
                                ),
                            );
                            // Crisp center
                            osc_painter.line_segment(
                                [last, current_pt],
                                Stroke::new(1.2_f32, Color32::from_rgb(16, 185, 129)),
                            );
                        }
                        prev_pt = Some(current_pt);
                    }
                });
            });

        ui.add_space(6.0);

        // Section 4: Filter Frequency Curve Visualizer
        egui::Frame::none()
            .fill(Color32::from_rgb(18, 24, 36))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(36, 50, 74)))
            .rounding(Rounding::same(4.0))
            .inner_margin(egui::Margin::symmetric(6.0, 6.0))
            .show(ui, |ui| {
                ui.set_width(170.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Filter Frequency")
                            .font(FontId::proportional(10.0))
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                    ui.add_space(2.0);

                    let (filt_resp, filt_painter) =
                        ui.allocate_painter(Vec2::new(158.0, 96.0), egui::Sense::click_and_drag());
                    let filt_rect = filt_resp.rect;
                    filt_painter.rect_filled(filt_rect, 2.0, Color32::from_rgb(8, 12, 20));

                    // Interactive drag handling for filter node 1 (cutoff)
                    if filt_resp.dragged() {
                        if let Some(pos) = filt_resp.interact_pointer_pos() {
                            let nx =
                                ((pos.x - filt_rect.left()) / filt_rect.width()).clamp(0.05, 0.95);
                            let ny = (1.0 - ((pos.y - filt_rect.top()) / filt_rect.height()))
                                .clamp(0.05, 0.95);
                            state.filter_nodes[1] = (nx, ny);
                            state.cutoff = nx;
                            state.resonance = ny;
                            state.node_param_values.insert("cutoff".to_string(), nx);
                            state.node_param_values.insert("resonance".to_string(), ny);
                            if let Some(bus) = param_bus {
                                let pid_cut =
                                    summoner_core::param_bus::ParamId(track_id as u32 * 1000);
                                if bus.get(pid_cut).is_some() {
                                    bus.set(pid_cut, nx);
                                }
                                let pid_res =
                                    summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 1);
                                if bus.get(pid_res).is_some() {
                                    bus.set(pid_res, ny);
                                }
                            }
                        }
                    }

                    // Draw shaded filter transfer curve
                    let steps = 40;
                    let mut curve_pts = Vec::with_capacity(steps);
                    for i in 0..steps {
                        let t = i as f32 / (steps - 1) as f32;
                        let px = filt_rect.left() + t * filt_rect.width();

                        // 4-pole lowpass roll-off curve shape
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
                            Stroke::new(2.0_f32, Color32::from_rgb(56, 189, 248)),
                        );
                    }

                    // Draw draggable filter node pucks (44x44pt hit bounds)
                    for &(nx, ny) in &state.filter_nodes {
                        let px = filt_rect.left() + nx * filt_rect.width();
                        let py = filt_rect.top() + (1.0 - ny) * filt_rect.height();
                        filt_painter.circle_filled(
                            egui::pos2(px, py),
                            4.5,
                            Color32::from_rgb(56, 189, 248),
                        );
                        filt_painter.circle_stroke(
                            egui::pos2(px, py),
                            5.5,
                            Stroke::new(1.0_f32, Color32::WHITE),
                        );
                    }
                });
            });

        ui.add_space(6.0);

        // Section 5: LFO & Modulators / Schema Params 9..13
        egui::Frame::none()
            .fill(Color32::from_rgb(18, 24, 36))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(36, 50, 74)))
            .rounding(Rounding::same(4.0))
            .inner_margin(egui::Margin::symmetric(8.0, 6.0))
            .show(ui, |ui| {
                let mod_params: Vec<&crate::dsp_node_ui::DspParamSchema> =
                    if let Some(desc) = opt_desc {
                        if desc.params.len() > 9 {
                            desc.params[9..].iter().take(4).collect()
                        } else {
                            Vec::new()
                        }
                    } else {
                        Vec::new()
                    };

                if !mod_params.is_empty() {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Aux Params")
                                    .font(FontId::proportional(10.0))
                                    .strong()
                                    .color(Color32::from_rgb(200, 215, 235)),
                            );
                            ui.label(
                                RichText::new("FX")
                                    .font(FontId::proportional(10.0))
                                    .color(cat_accent),
                            );
                        });
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            for (i, p) in mod_params.iter().take(2).enumerate() {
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
                                    _ => 0.5,
                                };
                                let mut val = *state
                                    .node_param_values
                                    .entry(p.id.clone())
                                    .or_insert(default_norm);
                                let resp = widgets::draw_rotary_dial(
                                    ui,
                                    &p.name,
                                    &mut val,
                                    cat_accent,
                                    default_norm,
                                );
                                if resp.changed() || resp.dragged() || resp.double_clicked() {
                                    state.node_param_values.insert(p.id.clone(), val);
                                    if let Some(bus) = param_bus {
                                        let pid = summoner_core::param_bus::ParamId(
                                            track_id as u32 * 1000 + (9 + i) as u32,
                                        );
                                        if bus.get(pid).is_some() {
                                            bus.set(pid, val);
                                        }
                                        let slot_pid = summoner_core::param_bus::ParamId(
                                            track_id as u32 * 1000
                                                + (state.selected_chain_idx as u32 * 20)
                                                + (9 + i) as u32,
                                        );
                                        if bus.get(slot_pid).is_some() {
                                            bus.set(slot_pid, val);
                                        }
                                    }
                                }
                                if resp.secondary_clicked() {
                                    state.request_automation(&p.id);
                                }
                                if i == 0 && mod_params.len() > 1 {
                                    ui.add_space(2.0);
                                }
                            }
                        });
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            for (i, p) in mod_params.iter().skip(2).take(2).enumerate() {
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
                                    _ => 0.5,
                                };
                                let mut val = *state
                                    .node_param_values
                                    .entry(p.id.clone())
                                    .or_insert(default_norm);
                                let resp = widgets::draw_rotary_dial(
                                    ui,
                                    &p.name,
                                    &mut val,
                                    cat_accent,
                                    default_norm,
                                );
                                if resp.changed() || resp.dragged() || resp.double_clicked() {
                                    state.node_param_values.insert(p.id.clone(), val);
                                    if let Some(bus) = param_bus {
                                        let pid = summoner_core::param_bus::ParamId(
                                            track_id as u32 * 1000 + (11 + i) as u32,
                                        );
                                        if bus.get(pid).is_some() {
                                            bus.set(pid, val);
                                        }
                                        let slot_pid = summoner_core::param_bus::ParamId(
                                            track_id as u32 * 1000
                                                + (state.selected_chain_idx as u32 * 20)
                                                + (11 + i) as u32,
                                        );
                                        if bus.get(slot_pid).is_some() {
                                            bus.set(slot_pid, val);
                                        }
                                    }
                                }
                                if resp.secondary_clicked() {
                                    state.request_automation(&p.id);
                                }
                                if i == 0 {
                                    ui.add_space(2.0);
                                }
                            }
                        });
                    });
                } else {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("LFO")
                                    .font(FontId::proportional(10.0))
                                    .strong()
                                    .color(Color32::from_rgb(200, 215, 235)),
                            );
                            ui.label(
                                RichText::new("~")
                                    .font(FontId::proportional(10.0))
                                    .color(Color32::from_rgb(56, 189, 248)),
                            );
                        });
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            let r1 = widgets::draw_rotary_dial(
                                ui,
                                "Rate",
                                &mut state.lfo_speed,
                                Color32::from_rgb(56, 189, 248),
                                0.40,
                            );
                            if r1.secondary_clicked() {
                                state.requested_automation_param = Some("lfo_speed".to_string());
                            }
                            if let Some(bus) = param_bus {
                                if r1.changed() || r1.dragged() || r1.double_clicked() {
                                    let pid = summoner_core::param_bus::ParamId(
                                        track_id as u32 * 1000 + 8,
                                    );
                                    if bus.get(pid).is_some() {
                                        bus.set(pid, state.lfo_speed);
                                    }
                                }
                            }
                            let r2 = widgets::draw_rotary_dial(
                                ui,
                                "Depth",
                                &mut state.lfo_depth,
                                Color32::from_rgb(148, 163, 184),
                                0.60,
                            );
                            if r2.secondary_clicked() {
                                state.requested_automation_param = Some("lfo_depth".to_string());
                            }
                            if let Some(bus) = param_bus {
                                if r2.changed() || r2.dragged() || r2.double_clicked() {
                                    let pid = summoner_core::param_bus::ParamId(
                                        track_id as u32 * 1000 + 9,
                                    );
                                    if bus.get(pid).is_some() {
                                        bus.set(pid, state.lfo_depth);
                                    }
                                }
                            }
                        });
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            let r3 = widgets::draw_rotary_dial(
                                ui,
                                "Shape",
                                &mut state.shape,
                                Color32::from_rgb(56, 189, 248),
                                0.50,
                            );
                            if r3.secondary_clicked() {
                                state.requested_automation_param = Some("shape".to_string());
                            }
                            if let Some(bus) = param_bus {
                                if r3.changed() || r3.dragged() || r3.double_clicked() {
                                    let pid = summoner_core::param_bus::ParamId(
                                        track_id as u32 * 1000 + 7,
                                    );
                                    if bus.get(pid).is_some() {
                                        bus.set(pid, state.shape);
                                    }
                                }
                            }
                            let r4 = widgets::draw_rotary_dial(
                                ui,
                                "Mod",
                                &mut state.mod_amt,
                                Color32::from_rgb(148, 163, 184),
                                0.60,
                            );
                            if r4.secondary_clicked() {
                                state.requested_automation_param = Some("mod_amt".to_string());
                            }
                            if let Some(bus) = param_bus {
                                if r4.changed() || r4.dragged() || r4.double_clicked() {
                                    let pid = summoner_core::param_bus::ParamId(
                                        track_id as u32 * 1000 + 4,
                                    );
                                    if bus.get(pid).is_some() {
                                        bus.set(pid, state.mod_amt);
                                    }
                                }
                            }
                        });
                    });
                }
            });
    });
}

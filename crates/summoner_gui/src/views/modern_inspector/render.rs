use super::*;
use eframe::egui::{self, Color32, FontId, RichText, Rounding, Stroke};

#[cfg(feature = "gui")]
pub fn show_modern_inspector(ui: &mut egui::Ui, state: &mut ModernInspectorState) {
    show_modern_inspector_with_context(ui, state, None, 1);
}

#[cfg(feature = "gui")]
pub fn show_modern_inspector_with_context(
    ui: &mut egui::Ui,
    state: &mut ModernInspectorState,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) {
    if state.is_collapsed {
        if ui.button("◀").clicked() {
            state.is_collapsed = false;
        }
        return;
    }

    let panel_w = 240.0;
    ui.allocate_ui_with_layout(
        egui::vec2(panel_w + 20.0, ui.available_height()),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            egui::Frame::none()
                .fill(ui.visuals().panel_fill)
                .stroke(Stroke::new(
                    1.0_f32,
                    ui.visuals().widgets.noninteractive.bg_stroke.color,
                ))
                .rounding(Rounding::same(6.0))
                .inner_margin(egui::Margin::symmetric(10.0, 10.0))
                .show(ui, |ui| {
                    ui.set_width(panel_w);
                    ui.set_height(ui.available_height());

                    egui::ScrollArea::vertical()
                        .id_source("modern_inspector_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let inner_w = (panel_w - 14.0).max(180.0);
                            ui.set_width(inner_w);
                            ui.set_max_width(inner_w);
                            ui.spacing_mut().slider_width = (inner_w - 10.0).max(80.0);
                            ui.vertical(|ui| {
                                ui.set_max_width(inner_w);
                                // Header
            ui.horizontal(|ui| {
                ui.label(RichText::new("Inspector").font(FontId::proportional(12.0)).strong().color(ui.visuals().strong_text_color()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("▶").clicked() {
                        state.is_collapsed = true;
                    }
                });
            });

            ui.add_space(8.0);

            // Active Track Target Box
            egui::Frame::none()
                .fill(ui.visuals().faint_bg_color)
                .stroke(Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color))
                .rounding(Rounding::same(4.0))
                .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                .show(ui, |ui| {
                    ui.label(RichText::new(&state.target_name).font(FontId::proportional(12.0)).strong().color(crate::theme::primary_text(ui)));
                    let dev_count = state.chain_devices.len().max(1);
                    let dev_word = if dev_count == 1 { "device" } else { "devices" };
                    ui.label(
                        RichText::new(format!("{dev_count} {dev_word}  |  {}", state.scale_name))
                            .font(FontId::proportional(9.5))
                            .color(ui.visuals().weak_text_color()),
                    );
                });

            ui.add_space(12.0);

            // Properties Section
            ui.label(RichText::new("Properties").font(FontId::proportional(11.0)).strong().color(ui.visuals().text_color()));
            ui.add_space(4.0);

            // Gain Fader
            ui.horizontal(|ui| {
                ui.label(RichText::new("Gain Fader").font(FontId::proportional(10.0)).color(ui.visuals().weak_text_color()));
                if ui.small_button(RichText::new("").font(FontId::proportional(9.0))).on_hover_text("Open Live Bézier Automation Lane for Volume Gain").clicked() {
                    state.requested_automation_param = Some("gain".to_string());
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{:.1}dB", state.gain_db)).font(FontId::proportional(10.0)).color(crate::theme::primary_text(ui)));
                });
            });
            let gain_resp = ui.add(egui::Slider::new(&mut state.gain_db, -36.0..=12.0).show_value(false));
            if gain_resp.double_clicked() {
                state.gain_db = 0.0;
            }
            if gain_resp.secondary_clicked() {
                state.requested_automation_param = Some("gain".to_string());
            }
            if gain_resp.changed() || gain_resp.double_clicked() {
                if let Some(bus) = param_bus {
                    let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 200);
                    let gain_lin = ((state.gain_db / 12.0) + 1.0).clamp(0.0, 2.0);
                    if bus.get(pid).is_some() {
                        bus.set(pid, gain_lin);
                    }
                }
            }
            if gain_resp.hovered() {
                let _ = gain_resp.on_hover_text(format!(
                    "Gain Fader: {:.1} dB\n[Drag to adjust | Double-click for 0dB unity | Right-click to automate]",
                    state.gain_db
                ));
            }

            ui.add_space(6.0);

            // Pan Fader
            ui.horizontal(|ui| {
                ui.label(RichText::new("Pan").font(FontId::proportional(10.0)).color(ui.visuals().weak_text_color()));
                if ui.small_button(RichText::new("").font(FontId::proportional(9.0))).on_hover_text("Open Live Bézier Automation Lane for Stereo Pan").clicked() {
                    state.requested_automation_param = Some("pan".to_string());
                }
                let pan_text = if state.pan_val.abs() < 0.05 {
                    "C".to_string()
                } else if state.pan_val < 0.0 {
                    format!("L {:.0}%", state.pan_val.abs() * 100.0)
                } else {
                    format!("R {:.0}%", state.pan_val * 100.0)
                };
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(pan_text).font(FontId::proportional(10.0)).color(crate::theme::primary_text(ui)));
                });
            });
            let pan_resp = ui.add(egui::Slider::new(&mut state.pan_val, -1.0..=1.0).show_value(false));
            if pan_resp.double_clicked() {
                state.pan_val = 0.0;
            }
            if pan_resp.secondary_clicked() {
                state.requested_automation_param = Some("pan".to_string());
            }
            if pan_resp.changed() || pan_resp.double_clicked() {
                if let Some(bus) = param_bus {
                    let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 201);
                    if bus.get(pid).is_some() {
                        bus.set(pid, state.pan_val);
                    }
                }
            }
            if pan_resp.hovered() {
                let pan_display = if state.pan_val.abs() < 0.05 {
                    "C".to_string()
                } else if state.pan_val < 0.0 {
                    format!("L {:.0}%", state.pan_val.abs() * 100.0)
                } else {
                    format!("R {:.0}%", state.pan_val * 100.0)
                };
                let _ = pan_resp.on_hover_text(format!(
                    "Stereo Pan: {}\n[Drag to adjust | Double-click to center | Right-click to automate]",
                    pan_display
                ));
            }

            ui.add_space(8.0);

            // Quick Mute, Solo, Arm Buttons
            ui.horizontal(|ui| {
                let border = ui.visuals().widgets.noninteractive.bg_stroke.color;
                let inactive_bg = ui.visuals().widgets.inactive.bg_fill;
                let mute_btn = ui.add(
                    egui::Button::new(RichText::new("Mute").font(FontId::proportional(11.0)).color(if state.is_muted { crate::theme::accent_text(ui) } else { ui.visuals().text_color() }))
                        .fill(if state.is_muted { crate::theme::tinted_surface(ui, crate::theme::COLOR_ACCENT) } else { inactive_bg })
                        .stroke(Stroke::new(1.0_f32, if state.is_muted { crate::theme::COLOR_ACCENT } else { border }))
                        .rounding(Rounding::same(4.0))
                );
                if mute_btn.clicked() {
                    state.is_muted = !state.is_muted;
                    if let Some(bus) = param_bus {
                        let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 202);
                        if bus.get(pid).is_some() {
                            bus.set(pid, if state.is_muted { 1.0 } else { 0.0 });
                        }
                    }
                }
                if mute_btn.secondary_clicked() {
                    state.requested_automation_param = Some("mute".to_string());
                }

                let solo_btn = ui.add(
                    egui::Button::new(RichText::new("Solo").font(FontId::proportional(11.0)).color(if state.is_soloed { crate::theme::primary_text(ui) } else { ui.visuals().text_color() }))
                        .fill(if state.is_soloed { crate::theme::tinted_surface(ui, crate::theme::COLOR_PRIMARY) } else { inactive_bg })
                        .stroke(Stroke::new(1.0_f32, if state.is_soloed { crate::theme::COLOR_PRIMARY } else { border }))
                        .rounding(Rounding::same(4.0))
                );
                if solo_btn.clicked() {
                    state.is_soloed = !state.is_soloed;
                    if let Some(bus) = param_bus {
                        let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 203);
                        if bus.get(pid).is_some() {
                            bus.set(pid, if state.is_soloed { 1.0 } else { 0.0 });
                        }
                    }
                }
                if solo_btn.secondary_clicked() {
                    state.requested_automation_param = Some("solo".to_string());
                }

                let arm_btn = ui.add(
                    egui::Button::new(RichText::new("Arm").font(FontId::proportional(11.0)).strong().color(if state.is_armed { crate::theme::COLOR_DANGER } else { ui.visuals().text_color() }))
                        .fill(if state.is_armed { crate::theme::tinted_surface(ui, crate::theme::COLOR_DANGER) } else { inactive_bg })
                        .stroke(Stroke::new(1.0_f32, if state.is_armed { crate::theme::COLOR_DANGER } else { border }))
                        .rounding(Rounding::same(4.0))
                );
                if arm_btn.clicked() {
                    state.is_armed = !state.is_armed;
                }
            });

            ui.add_space(8.0);

            // Phase Invert ([Ø]) & Input Trim (-18.0 .. +18.0 dB)
            ui.horizontal(|ui| {
                ui.label(RichText::new("Input Trim").font(FontId::proportional(10.0)).color(ui.visuals().weak_text_color()));
                if ui.small_button(RichText::new("").font(FontId::proportional(9.0))).on_hover_text("Open Live Bézier Automation Lane for Input Trim").clicked() {
                    state.requested_automation_param = Some("trim".to_string());
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{:.1}dB", state.input_trim_db)).font(FontId::proportional(10.0)).color(crate::theme::primary_text(ui)));
                });
            });
            let trim_resp = ui.add(egui::Slider::new(&mut state.input_trim_db, -18.0..=18.0).show_value(false));
            if trim_resp.double_clicked() {
                state.input_trim_db = 0.0;
            }
            if trim_resp.secondary_clicked() {
                state.requested_automation_param = Some("trim".to_string());
            }
            if trim_resp.changed() || trim_resp.double_clicked() {
                if let Some(bus) = param_bus {
                    let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 205);
                    if bus.get(pid).is_some() {
                        bus.set(pid, state.input_trim_db);
                    }
                }
            }
            if trim_resp.hovered() {
                let _ = trim_resp.on_hover_text(format!(
                    "Input Trim: {:.1} dB\n[Drag to adjust | Double-click for 0.0dB | Right-click to automate]",
                    state.input_trim_db
                ));
            }

            ui.add_space(6.0);

            ui.horizontal(|ui| {
                let border = ui.visuals().widgets.noninteractive.bg_stroke.color;
                let phase_col = if state.phase_inverted { crate::theme::accent_text(ui) } else { ui.visuals().text_color() };
                let phase_bg = if state.phase_inverted { crate::theme::tinted_surface(ui, crate::theme::COLOR_ACCENT) } else { ui.visuals().widgets.inactive.bg_fill };
                let phase_btn = ui.add(
                    egui::Button::new(RichText::new(if state.phase_inverted { "Ø Phase Inverted" } else { "Ø Phase Normal" }).font(FontId::proportional(10.0)).color(phase_col))
                        .fill(phase_bg)
                        .stroke(Stroke::new(1.0_f32, if state.phase_inverted { crate::theme::COLOR_ACCENT } else { border }))
                        .rounding(Rounding::same(4.0))
                );
                if phase_btn.clicked() {
                    state.phase_inverted = !state.phase_inverted;
                    if let Some(bus) = param_bus {
                        let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 204);
                        if bus.get(pid).is_some() {
                            bus.set(pid, if state.phase_inverted { 1.0 } else { 0.0 });
                        }
                    }
                }
                if phase_btn.secondary_clicked() {
                    state.requested_automation_param = Some("phase".to_string());
                }
                let _ = phase_btn.on_hover_text("Toggle Audio Polarity Inversion (180° phase flip)\n[Click to toggle | Right-click to automate]");
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Voices")
                        .font(FontId::proportional(10.0))
                        .color(ui.visuals().weak_text_color()),
                );
                let border = ui.visuals().widgets.noninteractive.bg_stroke.color;
                for (mode, label, tip) in [
                    (
                        summoner_project::schema::VoiceMode::Poly,
                        "Poly",
                        "Overlapping notes ring independently",
                    ),
                    (
                        summoner_project::schema::VoiceMode::Mono,
                        "Mono",
                        "Overlapping notes choke prior note before retrigger",
                    ),
                    (
                        summoner_project::schema::VoiceMode::Legato,
                        "Legato",
                        "Overlapping notes glide/retune without retriggering envelopes",
                    ),
                ] {
                    let is_sel = state.voice_mode == mode;
                    let fill = if is_sel {
                        crate::theme::tinted_surface(ui, crate::theme::COLOR_PRIMARY)
                    } else {
                        ui.visuals().widgets.inactive.bg_fill
                    };
                    let txt_col = if is_sel {
                        crate::theme::primary_text(ui)
                    } else {
                        ui.visuals().text_color()
                    };
                    let btn = ui
                        .add(
                            egui::Button::new(
                                RichText::new(label)
                                    .font(FontId::proportional(9.5))
                                    .color(txt_col),
                            )
                            .fill(fill)
                            .stroke(Stroke::new(
                                1.0_f32,
                                if is_sel {
                                    crate::theme::COLOR_PRIMARY
                                } else {
                                    border
                                },
                            ))
                            .rounding(Rounding::same(3.0)),
                        )
                        .on_hover_text(tip);
                    if btn.clicked() && state.voice_mode != mode {
                        state.voice_mode = mode;
                        state.requested_voice_mode_change = Some(mode);
                    }
                }
            });

            ui.add_space(14.0);
            ui.separator();
            ui.add_space(6.0);

            // Microtonal Tuning Section
            ui.label(RichText::new("Microtonal Tuning").font(FontId::proportional(11.0)).strong().color(ui.visuals().text_color()));
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                ui.label(RichText::new("Scale").font(FontId::proportional(10.0)).color(ui.visuals().weak_text_color()));
                let scale_w = (ui.available_width() - 4.0).max(90.0);
                egui::ComboBox::from_id_source("inspector_scale_combo")
                    .width(scale_w)
                    .selected_text(RichText::new(&state.scale_name).font(FontId::proportional(10.0)).color(crate::theme::primary_text(ui)))
                    .show_ui(ui, |ui| {
                        for scale_opt in [
                            "12-EDO Major",
                            "12-EDO Natural Minor",
                            "Dorian",
                            "Phrygian",
                            "Lydian",
                            "Mixolydian",
                            "Harmonic Minor",
                            "Melodic Minor",
                            "A Minor Pentatonic",
                            "Whole Tone",
                            "19-EDO Equal",
                            "24-EDO Quarter-Tone",
                            "31-EDO Fokker",
                            "53-EDO Mercator",
                            "Bohlen-Pierce",
                            "Just Intonation 5-Limit",
                            "Pythagorean",
                            "Maqam Hijaz",
                            "Raga Bhairav",
                        ] {
                            ui.selectable_value(&mut state.scale_name, scale_opt.to_string(), scale_opt);
                        }
                    });
            });

            ui.add_space(8.0);

            // Interactive Microtonal Ratio Grid (explicit widths so ScrollArea max_rect never expands)
            let col_gap = 4.0;
            let col_w = ((inner_w - col_gap * 2.0) / 3.0).max(56.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = col_gap;
                ui.allocate_ui_with_layout(
                    egui::vec2(col_w, 42.0),
                    egui::Layout::top_down(egui::Align::Center),
                    |ui| {
                        egui::Frame::none()
                            .fill(ui.visuals().faint_bg_color)
                            .stroke(Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color))
                            .rounding(Rounding::same(4.0))
                            .inner_margin(egui::Margin::symmetric(4.0, 4.0))
                            .show(ui, |ui| {
                                ui.set_width((col_w - 8.0).max(40.0));
                                ui.vertical_centered(|ui| {
                                    ui.label(RichText::new("Ratio").font(FontId::proportional(9.0)).color(ui.visuals().weak_text_color()));
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 1.0;
                                        ui.add(egui::DragValue::new(&mut state.scale_ratio_num).speed(0.1).range(1..=64));
                                        ui.label(RichText::new(":").font(FontId::proportional(9.0)));
                                        ui.add(egui::DragValue::new(&mut state.scale_ratio_den).speed(0.1).range(1..=64));
                                    });
                                });
                            });
                    },
                );
                ui.allocate_ui_with_layout(
                    egui::vec2(col_w, 42.0),
                    egui::Layout::top_down(egui::Align::Center),
                    |ui| {
                        egui::Frame::none()
                            .fill(ui.visuals().faint_bg_color)
                            .stroke(Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color))
                            .rounding(Rounding::same(4.0))
                            .inner_margin(egui::Margin::symmetric(4.0, 4.0))
                            .show(ui, |ui| {
                                ui.set_width((col_w - 8.0).max(40.0));
                                ui.vertical_centered(|ui| {
                                    ui.label(RichText::new("Root").font(FontId::proportional(9.0)).color(ui.visuals().weak_text_color()));
                                    ui.add(egui::DragValue::new(&mut state.root_ratio).speed(0.05).range(0.1..=16.0).max_decimals(2));
                                });
                            });
                    },
                );
                ui.allocate_ui_with_layout(
                    egui::vec2(col_w, 42.0),
                    egui::Layout::top_down(egui::Align::Center),
                    |ui| {
                        egui::Frame::none()
                            .fill(ui.visuals().faint_bg_color)
                            .stroke(Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color))
                            .rounding(Rounding::same(4.0))
                            .inner_margin(egui::Margin::symmetric(4.0, 4.0))
                            .show(ui, |ui| {
                                ui.set_width((col_w - 8.0).max(40.0));
                                ui.vertical_centered(|ui| {
                                    ui.label(RichText::new("Octave").font(FontId::proportional(9.0)).color(ui.visuals().weak_text_color()));
                                    ui.add(egui::DragValue::new(&mut state.octave_offset).speed(0.05).range(-4..=4));
                                });
                            });
                    },
                );
            });

            // Surgical DSP Node Inspector Section
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);

            state.ensure_chain();
            let registry = crate::dsp_node_ui::DspNodeRegistry::new();

            ui.set_max_width(inner_w);
            ui.horizontal(|ui| {
                ui.set_max_width(inner_w);
                ui.label(RichText::new("DSP Params").font(FontId::proportional(11.0)).strong().color(ui.visuals().text_color()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(RichText::new("Auto").font(FontId::proportional(8.5)).color(crate::theme::accent_text(ui)))
                        .on_hover_text("Open Live Bézier Automation Lane for current DSP module primary parameter")
                        .clicked()
                    {
                        if let Some(ref node_kind) = state.selected_node_kind {
                            if let Some(desc) = registry.get(node_kind) {
                                if let Some(primary) = desc.params.first() {
                                    state.request_automation(&primary.id);
                                }
                            }
                        }
                    }

                    let is_bypassed = state.is_selected_bypassed();
                    let byp_text = if is_bypassed { "BYPASS" } else { "ACTIVE" };
                    let byp_col = if is_bypassed { Color32::from_rgb(239, 68, 68) } else { Color32::from_rgb(34, 197, 94) };
                    if ui.small_button(RichText::new(byp_text).font(FontId::proportional(8.5)).color(byp_col))
                        .on_hover_text("Toggle bypass state of inspected DSP device")
                        .clicked()
                    {
                        state.toggle_device_bypass(state.selected_chain_idx);
                    }
                });
            });
            ui.add_space(6.0);

            // Specialized Physical Modeling Instrument HUD Launchers
            let active_kind = state.selected_device_kind().unwrap_or_default().to_string();
            let _handled_hud = hud_launchers_a::show_hud_launchers_a(ui, state, &active_kind)
                || hud_launchers_b::show_hud_launchers_b(ui, state, &active_kind)
                || hud_launchers_c::show_hud_launchers_c(ui, state, &active_kind)
                || hud_launchers_d::show_hud_launchers_d(ui, state, &active_kind);

            // Track Multi-Node Device Chain Strip
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Chain ({}):", state.chain_devices.len())).font(FontId::proportional(10.0)).strong().color(ui.visuals().weak_text_color()));
                if state.chain_devices.len() > 1 {
                    if state.selected_chain_idx > 0 && ui.small_button(RichText::new("◀").font(FontId::proportional(8.5))).on_hover_text("Move device earlier in chain").clicked() {
                        let cur = state.selected_chain_idx;
                        state.move_device(cur, cur - 1);
                    }
                    if state.selected_chain_idx + 1 < state.chain_devices.len() && ui.small_button(RichText::new("▶").font(FontId::proportional(8.5))).on_hover_text("Move device later in chain").clicked() {
                        let cur = state.selected_chain_idx;
                        state.move_device(cur, cur + 1);
                    }
                    if ui.small_button(RichText::new("✕").font(FontId::proportional(8.5)).color(Color32::from_rgb(239, 68, 68))).on_hover_text("Remove selected device from chain").clicked() {
                        let cur = state.selected_chain_idx;
                        state.remove_device(cur);
                    }
                }
            });
            ui.add_space(3.0);

            // Horizontal Device Chain Pills
            let mut dev_to_select = None;
            let mut dev_to_toggle_bypass = None;
            ui.horizontal_wrapped(|ui| {
                for (d_i, dev) in state.chain_devices.iter().enumerate() {
                    let is_sel = d_i == state.selected_chain_idx;
                    let d_desc = registry.get(&dev.kind);
                    let (dr, dg, db) = d_desc.map(|d| d.category.color_rgb()).unwrap_or((56, 189, 248));
                    let d_accent = Color32::from_rgb(dr, dg, db);
                    let d_icon = d_desc.map(|d| d.category.icon()).unwrap_or("");

                    let border_col = if is_sel { d_accent } else { ui.visuals().widgets.noninteractive.bg_stroke.color };
                    let bg_col = if is_sel { crate::theme::tinted_surface(ui, d_accent) } else { ui.visuals().faint_bg_color };

                    egui::Frame::none()
                        .fill(bg_col)
                        .stroke(Stroke::new(if is_sel { 1.5_f32 } else { 1.0_f32 }, border_col))
                        .rounding(Rounding::same(4.0))
                        .inner_margin(egui::Margin::symmetric(4.0, 2.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let byp_col = if !dev.is_bypassed { Color32::from_rgb(34, 197, 94) } else { Color32::from_rgb(100, 116, 139) };
                                if ui.small_button(RichText::new(if !dev.is_bypassed { "ON" } else { "OFF" }).font(FontId::proportional(8.0)).color(byp_col)).on_hover_text(if dev.is_bypassed { "Device Bypassed" } else { "Device Active" }).clicked() {
                                    dev_to_toggle_bypass = Some(d_i);
                                }
                                let short_name: String = if dev.display_name.chars().count() > 22 {
                                    let mut s: String = dev.display_name.chars().take(21).collect();
                                    s.push('…');
                                    s
                                } else {
                                    dev.display_name.clone()
                                };
                                let badge_text = format!("{} {}. {}", d_icon, d_i + 1, short_name);
                                let badge_resp = ui
                                    .selectable_label(is_sel, RichText::new(badge_text).font(FontId::proportional(9.0)).strong().color(if is_sel { ui.visuals().strong_text_color() } else { ui.visuals().text_color() }))
                                    .on_hover_text(&dev.display_name);
                                if badge_resp.clicked() {
                                    dev_to_select = Some(d_i);
                                }
                            });
                        });
                    ui.add_space(2.0);
                }
            });

            if let Some(idx) = dev_to_select {
                state.select_device(idx);
            }
            if let Some(idx) = dev_to_toggle_bypass {
                state.toggle_device_bypass(idx);
            }

            ui.add_space(4.0);

            // [+ Add Device ▾] Dropdown Menu across DSP categories
            let mut module_to_add: Option<String> = None;
            ui.horizontal(|ui| {
                ui.label(RichText::new("Add:").font(FontId::proportional(10.0)).color(ui.visuals().weak_text_color()));
                let add_w = (ui.available_width() - 4.0).max(90.0);
                egui::ComboBox::from_id_source("inspector_add_device_combo")
                    .width(add_w)
                    .selected_text(RichText::new("+ Add Device").font(FontId::proportional(9.5)).color(crate::theme::primary_text(ui)))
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
                                ui.label(RichText::new(format!("{} {} ({})", cat.icon(), cat.name(), cat_nodes.len())).font(FontId::proportional(9.0)).strong().color(Color32::from_rgb(148, 163, 184)));
                                for desc in cat_nodes {
                                    if ui.selectable_label(false, format!("  {} {}", desc.category.icon(), desc.display_name)).clicked() {
                                        module_to_add = Some(desc.kind_id.clone());
                                    }
                                }
                                ui.separator();
                            }
                        }
                    });
            });

            if let Some(kind_id) = module_to_add {
                if let Some(desc) = registry.get(&kind_id) {
                    state.add_device(&desc.kind_id, &desc.display_name);
                    state.node_param_values.clear();
                    for (p_i, schema) in desc.params.iter().enumerate() {
                        let def = match &schema.widget {
                            crate::dsp_node_ui::DspWidgetKind::RotaryKnob { default, .. }
                            | crate::dsp_node_ui::DspWidgetKind::VerticalFader { default, .. } => *default,
                            _ => 0.5,
                        };
                        state.node_param_values.insert(schema.id.clone(), def);
                        if let Some(bus) = param_bus {
                            let pid_pro = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 500 + p_i as u32);
                            if bus.get(pid_pro).is_some() {
                                bus.set(pid_pro, def);
                            }
                            let pid_multi = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + p_i as u32);
                            if bus.get(pid_multi).is_some() {
                                bus.set(pid_multi, def);
                            }
                        }
                    }
                }
            }

            ui.add_space(6.0);

            // Module Type Swap Selector Dropdown
            let cur_selection = state.selected_node_kind.clone().unwrap_or_else(|| "AetherSynth".to_string());
            let cur_full_display = registry.get(&cur_selection).map(|d| format!("{} {}", d.category.icon(), d.display_name)).unwrap_or_else(|| cur_selection.clone());
            let cur_display: String = if cur_full_display.chars().count() > 22 {
                let mut s: String = cur_full_display.chars().take(21).collect();
                s.push('…');
                s
            } else {
                cur_full_display.clone()
            };

            ui.horizontal(|ui| {
                ui.label(RichText::new("Module:").font(FontId::proportional(10.0)).color(ui.visuals().weak_text_color()));
                let mod_w = (ui.available_width() - 4.0).max(90.0);
                egui::ComboBox::from_id_source("modern_inspector_node_selector")
                    .width(mod_w)
                    .selected_text(RichText::new(cur_display).font(FontId::proportional(10.0)).color(crate::theme::primary_text(ui)))
                    .show_ui(ui, |ui| {
                        for desc in registry.list_all() {
                            let is_sel = state.selected_node_kind.as_deref() == Some(&desc.kind_id);
                            let label = format!("{} {}", desc.category.icon(), desc.display_name);
                            if ui.selectable_label(is_sel, label).clicked() {
                                state.selected_node_kind = Some(desc.kind_id.clone());
                                state.target_name = desc.display_name.clone();
                                if let Some(dev) = state.chain_devices.get_mut(state.selected_chain_idx) {
                                    dev.kind = desc.kind_id.clone();
                                    dev.display_name = desc.display_name.clone();
                                }
                                for (p_i, schema) in desc.params.iter().enumerate() {
                                    let def = match &schema.widget {
                                        crate::dsp_node_ui::DspWidgetKind::RotaryKnob { default, .. }
                                        | crate::dsp_node_ui::DspWidgetKind::VerticalFader { default, .. } => *default,
                                        _ => 0.5,
                                    };
                                    state.node_param_values.insert(schema.id.clone(), def);
                                    if let Some(bus) = param_bus {
                                        let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 500 + p_i as u32);
                                        if bus.get(pid).is_some() {
                                            bus.set(pid, def);
                                        }
                                    }
                                }
                            }
                        }
                    });
            });

            ui.add_space(8.0);

            if let Some(ref node_kind) = state.selected_node_kind {
                if let Some(descriptor) = registry.get(node_kind) {
                    ui.allocate_ui_with_layout(
                        egui::vec2(inner_w, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_max_width(inner_w);
                            descriptor.render_pro_inspector(
                                ui,
                                &mut state.node_param_values,
                                param_bus,
                                track_id,
                                state.selected_chain_idx,
                            );
                        },
                    );
                }
            }
                            });
                        });
                });
        },
    );
}

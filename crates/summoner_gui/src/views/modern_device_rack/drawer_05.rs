#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_05(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_comb_resonator {
        // Spectral Comb Resonator Harmonic Teeth Mini Visualizer
        let (cb_resp, cb_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let cb_rect = cb_resp.rect;
        cb_painter.rect_filled(cb_rect, 2.0, Color32::from_rgb(12, 16, 26));

        let mut base_f = state
            .node_param_values
            .get("base_frequency_hz")
            .copied()
            .unwrap_or(440.0);
        let mut feedback = state
            .node_param_values
            .get("feedback_pct")
            .copied()
            .unwrap_or(85.0);

        if cb_resp.dragged() {
            if let Some(pos) = cb_resp.interact_pointer_pos() {
                let nx = ((pos.x - cb_rect.left()) / cb_rect.width()).clamp(0.02, 0.98);
                let ny = (1.0 - ((pos.y - cb_rect.top()) / cb_rect.height())).clamp(0.05, 0.98);
                base_f = 20.0 * 10.0_f32.powf(nx * (20000.0_f32 / 20.0).log10());
                feedback = ny * 99.0;
                state
                    .node_param_values
                    .insert("base_frequency_hz".to_string(), base_f);
                state
                    .node_param_values
                    .insert("feedback_pct".to_string(), feedback);
                if let Some(bus) = param_bus {
                    let pid_f = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_f).is_some() {
                        bus.set(pid_f, base_f);
                    }
                    let pid_fb = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_fb).is_some() {
                        bus.set(pid_fb, feedback);
                    }
                }
            }
        }

        // Draw mini comb response teeth curve
        let norm_fx = ((base_f / 20.0).log10() / (20000.0_f32 / 20.0).log10()).clamp(0.0, 1.0);
        let steps = 30;
        let mut prev_curve = None;
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let px = cb_rect.left() + 6.0 + t * (cb_rect.width() - 12.0);
            let tooth = (t * std::f32::consts::PI * 8.0 * (1.0 + norm_fx * 2.0))
                .sin()
                .abs();
            let py = cb_rect.bottom() - 8.0 - tooth * (feedback / 100.0) * 36.0;
            let pt = egui::pos2(px, py);
            if let Some(prev) = prev_curve {
                cb_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.4_f32, Color32::from_rgb(255, 215, 0)),
                );
            }
            prev_curve = Some(pt);
        }

        // Drag Puck
        let puck_px = cb_rect.left() + norm_fx * cb_rect.width();
        let puck_py = cb_rect.top() + (1.0 - feedback / 100.0) * cb_rect.height();
        cb_painter.circle_stroke(
            egui::pos2(puck_px, puck_py),
            4.5,
            Stroke::new(1.2_f32, Color32::from_rgb(255, 215, 0)),
        );
        cb_painter.circle_filled(
            egui::pos2(puck_px, puck_py),
            2.0,
            Color32::from_rgb(255, 255, 255),
        );

        // Readouts
        let f_label = if base_f >= 1000.0 {
            format!("{:.1}k", base_f / 1000.0)
        } else {
            format!("{:.0}Hz", base_f)
        };
        cb_painter.text(
            egui::pos2(cb_rect.left() + 4.0, cb_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("F0: {}", f_label),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 215, 0),
        );
        cb_painter.text(
            egui::pos2(cb_rect.right() - 4.0, cb_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("FB: {:.0}%", feedback),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );

        if cb_resp.hovered() {
            let _ = cb_resp.on_hover_text(format!("Spectral Comb Resonator HUD\nBase: {:.1} Hz | FB: {:.0}%\n[Drag horizontally: F0 pitch | Drag vertically: Feedback resonance]", base_f, feedback));
        }
    } else if flags.is_wavefront_reflection {
        // Neural Acoustic Wavefront Boundary Reflection & Impulse Decay Mini Visualizer
        let (wf_resp, wf_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let wf_rect = wf_resp.rect;
        wf_painter.rect_filled(wf_rect, 2.0, Color32::from_rgb(10, 14, 24));

        let mut scattering = state
            .node_param_values
            .get("surface_scattering_coeff")
            .copied()
            .unwrap_or(0.45);
        let mut absorption = state
            .node_param_values
            .get("boundary_absorption_alpha")
            .copied()
            .unwrap_or(0.20);

        if wf_resp.dragged() {
            if let Some(pos) = wf_resp.interact_pointer_pos() {
                scattering = ((pos.x - wf_rect.left()) / wf_rect.width()).clamp(0.0, 1.0);
                absorption = (1.0 - ((pos.y - wf_rect.top()) / wf_rect.height())).clamp(0.0, 1.0);
                state
                    .node_param_values
                    .insert("surface_scattering_coeff".to_string(), scattering);
                state
                    .node_param_values
                    .insert("boundary_absorption_alpha".to_string(), absorption);
                if let Some(bus) = param_bus {
                    let pid_scat = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_scat).is_some() {
                        bus.set(pid_scat, scattering);
                    }
                    let pid_abs = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_abs).is_some() {
                        bus.set(pid_abs, absorption);
                    }
                }
            }
        }

        // Boundary Line & Ray Reflection Display
        let origin_x = wf_rect.left() + 12.0;
        let origin_y = wf_rect.bottom() - 10.0;
        let boundary_x = wf_rect.left() + 70.0;

        // Wall boundary line
        wf_painter.line_segment(
            [
                egui::pos2(boundary_x, wf_rect.top() + 6.0),
                egui::pos2(boundary_x, wf_rect.bottom() - 6.0),
            ],
            Stroke::new(1.5_f32, Color32::from_rgb(100, 130, 170)),
        );

        // Incident ray
        wf_painter.line_segment(
            [
                egui::pos2(origin_x, origin_y),
                egui::pos2(boundary_x, wf_rect.center().y),
            ],
            Stroke::new(1.2_f32, Color32::from_rgb(0, 229, 255)),
        );

        // Reflected rays (specular + diffuse)
        let spec_alpha = ((1.0 - absorption) * 200.0).clamp(30.0, 255.0) as u8;
        wf_painter.line_segment(
            [
                egui::pos2(boundary_x, wf_rect.center().y),
                egui::pos2(origin_x + 10.0, wf_rect.top() + 10.0),
            ],
            Stroke::new(
                1.2_f32,
                Color32::from_rgba_unmultiplied(0, 255, 180, spec_alpha),
            ),
        );

        // Mini 6-tap impulse histogram on right side
        let hist_left = wf_rect.left() + 82.0;
        let hist_w = wf_rect.right() - hist_left - 6.0;
        let tap_w = hist_w / 6.0;
        for i in 0..6 {
            let t = i as f32;
            let decay = ((-0.25 * t * (1.0 + absorption)).exp() * (1.0 - absorption * 0.5))
                .clamp(0.05, 1.0);
            let bar_h = decay * 36.0;
            let bx = hist_left + i as f32 * tap_w + 1.0;
            let by = wf_rect.bottom() - 8.0 - bar_h;
            let col = if i < 2 {
                Color32::from_rgb(0, 229, 255)
            } else if i < 4 {
                Color32::from_rgb(0, 255, 180)
            } else {
                Color32::from_rgb(255, 180, 0)
            };
            wf_painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(bx, by),
                    egui::vec2((tap_w - 2.0).max(2.0), bar_h),
                ),
                1.0,
                col,
            );
        }

        // Drag Puck
        let puck_px = wf_rect.left() + scattering * (boundary_x - wf_rect.left() - 8.0) + 4.0;
        let puck_py = wf_rect.top() + (1.0 - absorption) * (wf_rect.height() - 16.0) + 8.0;
        wf_painter.circle_stroke(
            egui::pos2(puck_px, puck_py),
            4.5,
            Stroke::new(1.2_f32, Color32::from_rgb(0, 229, 255)),
        );
        wf_painter.circle_filled(egui::pos2(puck_px, puck_py), 2.0, Color32::WHITE);

        // Readouts
        wf_painter.text(
            egui::pos2(wf_rect.left() + 4.0, wf_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Scat: {:.0}%", scattering * 100.0),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );
        wf_painter.text(
            egui::pos2(wf_rect.right() - 4.0, wf_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Abs: {:.0}%", absorption * 100.0),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 255, 180),
        );

        if wf_resp.hovered() {
            let _ = wf_resp.on_hover_text(format!(
                "Wavefront Reflection HUD\nScattering: {:.0}% | Absorption: {:.0}%\n[Drag horizontally: Surface scattering | Drag vertically: Absorption alpha]",
                scattering * 100.0, absorption * 100.0
            ));
        }
    } else if flags.is_diffractive_propagation {
        // Neural Acoustic Continuous Latent Diffractive Wave Propagation Mini Visualizer
        let (df_resp, df_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let df_rect = df_resp.rect;
        df_painter.rect_filled(df_rect, 2.0, Color32::from_rgb(12, 16, 26));

        let mut angle = state
            .node_param_values
            .get("diffraction_angle_deg")
            .copied()
            .unwrap_or(75.0);
        let mut dist = state
            .node_param_values
            .get("source_distance_m")
            .copied()
            .unwrap_or(4.5);

        if df_resp.dragged() {
            if let Some(pos) = df_resp.interact_pointer_pos() {
                let nx = ((pos.x - df_rect.left()) / df_rect.width()).clamp(0.0, 1.0);
                let ny = (1.0 - ((pos.y - df_rect.top()) / df_rect.height())).clamp(0.0, 1.0);
                angle = nx * 180.0;
                dist = 0.5 + ny * (25.0 - 0.5);
                state
                    .node_param_values
                    .insert("diffraction_angle_deg".to_string(), angle);
                state
                    .node_param_values
                    .insert("source_distance_m".to_string(), dist);
                if let Some(bus) = param_bus {
                    let pid_ang = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_ang).is_some() {
                        bus.set(pid_ang, angle);
                    }
                    let pid_dst = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_dst).is_some() {
                        bus.set(pid_dst, dist);
                    }
                }
            }
        }

        // Obstacle Wedge & Diffracted Wavefront Arcs
        let wedge_tip = egui::pos2(df_rect.left() + 50.0, df_rect.center().y);
        df_painter.line_segment(
            [
                wedge_tip,
                egui::pos2(df_rect.left() + 75.0, df_rect.bottom() - 4.0),
            ],
            Stroke::new(2.5_f32, Color32::from_rgb(120, 140, 170)),
        );
        df_painter.line_segment(
            [
                wedge_tip,
                egui::pos2(df_rect.left() + 25.0, df_rect.bottom() - 4.0),
            ],
            Stroke::new(2.5_f32, Color32::from_rgb(120, 140, 170)),
        );

        // Arcs around wedge
        for r in [12.0, 24.0, 36.0] {
            df_painter.circle_stroke(
                wedge_tip,
                r,
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 70)),
            );
        }

        // Right side: 6-band attenuation spectrum bars
        let spec_left = df_rect.left() + 85.0;
        let spec_w = df_rect.right() - spec_left - 6.0;
        let bar_w = spec_w / 6.0;
        let bend = (angle / 180.0).clamp(0.0, 1.0);
        for i in 0..6 {
            let f_norm = i as f32 / 5.0;
            let att = (bend * (1.0 + f_norm * 2.0) * 0.7).clamp(0.05, 0.95);
            let bar_h = (1.0 - att) * 36.0;
            let bx = spec_left + i as f32 * bar_w + 1.0;
            let by = df_rect.bottom() - 8.0 - bar_h;
            let col = if i < 2 {
                Color32::from_rgb(0, 255, 180)
            } else if i < 4 {
                Color32::from_rgb(0, 229, 255)
            } else {
                Color32::from_rgb(255, 180, 0)
            };
            df_painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(bx, by),
                    egui::vec2((bar_w - 2.0).max(2.0), bar_h),
                ),
                1.0,
                col,
            );
        }

        // Source Puck
        let norm_ang = (angle / 180.0).clamp(0.0, 1.0);
        let norm_dist = ((dist - 0.5) / 24.5).clamp(0.0, 1.0);
        let puck_px = df_rect.left() + norm_ang * 45.0 + 6.0;
        let puck_py = df_rect.top() + (1.0 - norm_dist) * (df_rect.height() - 16.0) + 8.0;
        df_painter.circle_stroke(
            egui::pos2(puck_px, puck_py),
            4.5,
            Stroke::new(1.2_f32, Color32::from_rgb(255, 180, 0)),
        );
        df_painter.circle_filled(egui::pos2(puck_px, puck_py), 2.0, Color32::WHITE);

        // Readouts
        df_painter.text(
            egui::pos2(df_rect.left() + 4.0, df_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("{:.0}°", angle),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 180, 0),
        );
        df_painter.text(
            egui::pos2(df_rect.right() - 4.0, df_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("{:.1}m", dist),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );

        if df_resp.hovered() {
            let _ = df_resp.on_hover_text(format!(
                "Diffractive Wave Propagation HUD\nAngle: {:.1}° | Distance: {:.1}m\n[Drag horizontally: Diffraction angle | Drag vertically: Distance]",
                angle, dist
            ));
        }
    } else if flags.is_membrane_resonator {
        // Physical Modeling Acoustic Membrane Resonator Mini Visualizer
        let (mr_resp, mr_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let mr_rect = mr_resp.rect;
        mr_painter.rect_filled(mr_rect, 2.0, Color32::from_rgb(14, 18, 28));

        let mut strike_pos = state
            .node_param_values
            .get("radial_strike_pos")
            .copied()
            .unwrap_or(0.35);
        let mut tension = state
            .node_param_values
            .get("membrane_tension_n")
            .copied()
            .unwrap_or(450.0);

        if mr_resp.dragged() {
            if let Some(pos) = mr_resp.interact_pointer_pos() {
                let nx = ((pos.x - mr_rect.left()) / mr_rect.width()).clamp(0.0, 1.0);
                let ny = (1.0 - ((pos.y - mr_rect.top()) / mr_rect.height())).clamp(0.0, 1.0);
                strike_pos = nx;
                tension = 50.0 + ny * (2000.0 - 50.0);
                state
                    .node_param_values
                    .insert("radial_strike_pos".to_string(), strike_pos);
                state
                    .node_param_values
                    .insert("membrane_tension_n".to_string(), tension);
                if let Some(bus) = param_bus {
                    let pid_pos = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_pos).is_some() {
                        bus.set(pid_pos, strike_pos);
                    }
                    let pid_ten = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_ten).is_some() {
                        bus.set(pid_ten, tension);
                    }
                }
            }
        }

        // Circular Drumhead Rim & Concentric Modal Rings
        let center = egui::pos2(mr_rect.left() + 45.0, mr_rect.center().y);
        mr_painter.circle_stroke(
            center,
            26.0,
            Stroke::new(2.0_f32, Color32::from_rgb(180, 140, 80)),
        );
        mr_painter.circle_stroke(
            center,
            18.0,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 170, 0, 70)),
        );
        mr_painter.circle_stroke(
            center,
            10.0,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 170, 0, 120)),
        );

        // Strike Puck
        let puck_x = center.x + strike_pos * 24.0 * 0.707;
        let puck_y = center.y + strike_pos * 24.0 * 0.707;
        mr_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            4.5,
            Stroke::new(1.2_f32, Color32::from_rgb(255, 170, 0)),
        );
        mr_painter.circle_filled(egui::pos2(puck_x, puck_y), 2.0, Color32::WHITE);

        // Right side: Tension meter & frequency readout
        let meter_x = mr_rect.left() + 85.0;
        let meter_w = mr_rect.right() - meter_x - 6.0;
        let norm_t = ((tension - 50.0) / 1950.0).clamp(0.0, 1.0);
        mr_painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(meter_x, mr_rect.top() + 24.0),
                egui::pos2(meter_x + meter_w, mr_rect.top() + 32.0),
            ),
            2.0,
            Color32::from_rgb(24, 30, 44),
        );
        mr_painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(meter_x, mr_rect.top() + 24.0),
                egui::pos2(meter_x + meter_w * norm_t, mr_rect.top() + 32.0),
            ),
            2.0,
            Color32::from_rgb(255, 170, 0),
        );

        // Readouts
        mr_painter.text(
            egui::pos2(mr_rect.left() + 4.0, mr_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("r: {:.2}", strike_pos),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 170, 0),
        );
        mr_painter.text(
            egui::pos2(mr_rect.right() - 4.0, mr_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("{:.0} N/m", tension),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 215, 0),
        );
        let approx_f0 = (tension / 0.26).sqrt() * 2.4048 / (2.0 * std::f32::consts::PI * 0.178);
        mr_painter.text(
            egui::pos2(meter_x, mr_rect.bottom() - 14.0),
            egui::Align2::LEFT_TOP,
            format!("f0: {:.0} Hz", approx_f0),
            FontId::proportional(9.0),
            Color32::from_rgb(0, 255, 180),
        );

        if mr_resp.hovered() {
            let _ = mr_resp.on_hover_text(format!(
                "Membrane Resonator HUD\nStrike Radius: {:.2} r/R | Tension: {:.0} N/m (f0: {:.0} Hz)\n[Drag horizontally: Strike radius | Drag vertically: Skin tension]",
                strike_pos, tension, approx_f0
            ));
        }
    } else if flags.is_membrane_plate {
        // Physical Modeling Coupled Membrane & Plate Resonator Mini Visualizer
        let (mp_resp, mp_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let mp_rect = mp_resp.rect;
        mp_painter.rect_filled(mp_rect, 2.0, Color32::from_rgb(14, 20, 30));

        let mut thickness = state
            .node_param_values
            .get("plate_elastic_modulus")
            .copied()
            .unwrap_or(1.8);
        let mut membrane_tension = state
            .node_param_values
            .get("membrane_tension")
            .copied()
            .unwrap_or(0.75);

        if mp_resp.dragged() {
            if let Some(pos) = mp_resp.interact_pointer_pos() {
                let nx = ((pos.x - mp_rect.left()) / mp_rect.width()).clamp(0.0, 1.0);
                let ny = (1.0 - ((pos.y - mp_rect.top()) / mp_rect.height())).clamp(0.0, 1.0);
                thickness = 0.1 + nx * (5.0 - 0.1);
                membrane_tension = 0.1 + ny * (1.0 - 0.1);
                state
                    .node_param_values
                    .insert("plate_elastic_modulus".to_string(), thickness);
                state
                    .node_param_values
                    .insert("membrane_tension".to_string(), membrane_tension);
                if let Some(bus) = param_bus {
                    let pid_mod = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_mod).is_some() {
                        bus.set(pid_mod, thickness);
                    }
                    let pid_ten = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_ten).is_some() {
                        bus.set(pid_ten, membrane_tension);
                    }
                }
            }
        }

        // Plate & Membrane 2D Graphic
        let plate_box = egui::Rect::from_min_max(
            egui::pos2(mp_rect.left() + 10.0, mp_rect.top() + 16.0),
            egui::pos2(mp_rect.left() + 70.0, mp_rect.bottom() - 10.0),
        );
        mp_painter.rect_filled(plate_box, 2.0, Color32::from_rgb(28, 38, 54));
        mp_painter.rect_stroke(
            plate_box,
            2.0,
            Stroke::new(1.5_f32, Color32::from_rgb(0, 229, 255)),
        );

        // Modal nodal lines
        mp_painter.line_segment(
            [
                egui::pos2(plate_box.center().x, plate_box.top()),
                egui::pos2(plate_box.center().x, plate_box.bottom()),
            ],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 215, 0, 100)),
        );
        mp_painter.line_segment(
            [
                egui::pos2(plate_box.left(), plate_box.center().y),
                egui::pos2(plate_box.right(), plate_box.center().y),
            ],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 215, 0, 100)),
        );

        // 5 Modal Energy Bars on right
        let spec_left = mp_rect.left() + 82.0;
        let spec_w = mp_rect.right() - spec_left - 6.0;
        let bar_w = spec_w / 5.0;
        let ratios: [f32; 5] = [1.0, 1.6, 2.4, 3.1, 3.9];
        for (i, &r) in ratios.iter().enumerate() {
            let h = ((1.0 / r.sqrt()) * (thickness / 5.0 * 24.0 + membrane_tension * 12.0))
                .clamp(4.0, 36.0);
            let bx = spec_left + i as f32 * bar_w + 1.0;
            let by = mp_rect.bottom() - 8.0 - h;
            let col = if i == 0 {
                Color32::from_rgb(0, 255, 180)
            } else if i < 3 {
                Color32::from_rgb(0, 229, 255)
            } else {
                Color32::from_rgb(255, 180, 0)
            };
            mp_painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(bx, by),
                    egui::vec2((bar_w - 2.0).max(2.0), h),
                ),
                1.0,
                col,
            );
        }

        // Readouts
        mp_painter.text(
            egui::pos2(mp_rect.left() + 4.0, mp_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("E: {:.1} GPa", thickness),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );
        mp_painter.text(
            egui::pos2(mp_rect.right() - 4.0, mp_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("T: {:.0}%", membrane_tension * 100.0),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 180, 0),
        );

        if mp_resp.hovered() {
            let _ = mp_resp.on_hover_text(format!(
                "Membrane & Plate Resonator HUD\nPlate Stiffness: {:.1} GPa | Tension: {:.0}%\n[Drag horizontally: Plate stiffness | Drag vertically: Membrane tension]",
                thickness, membrane_tension * 100.0
            ));
        }
    } else if flags.is_idiophone {
        // Physical Modeling Struck Idiophone Resonator Bank Mini Visualizer
        let (id_resp, id_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let id_rect = id_resp.rect;
        id_painter.rect_filled(id_rect, 2.0, Color32::from_rgb(18, 16, 26));

        let mut hardness = state
            .node_param_values
            .get("mallet_hardness")
            .copied()
            .unwrap_or(0.35);
        let mut velocity = state
            .node_param_values
            .get("strike_velocity")
            .copied()
            .unwrap_or(0.80);

        if id_resp.dragged() {
            if let Some(pos) = id_resp.interact_pointer_pos() {
                let nx = ((pos.x - id_rect.left()) / id_rect.width()).clamp(0.0, 1.0);
                let ny = (1.0 - ((pos.y - id_rect.top()) / id_rect.height())).clamp(0.0, 1.0);
                hardness = nx;
                velocity = 0.05 + ny * 0.95;
                state
                    .node_param_values
                    .insert("mallet_hardness".to_string(), hardness);
                state
                    .node_param_values
                    .insert("strike_velocity".to_string(), velocity);
                if let Some(bus) = param_bus {
                    let pid_hard = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_hard).is_some() {
                        bus.set(pid_hard, hardness);
                    }
                    let pid_vel = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_vel).is_some() {
                        bus.set(pid_vel, velocity);
                    }
                }
            }
        }

        // Modal Spectrum Bars (8 modes)
        let bar_w = 8.0;
        let base_y = id_rect.bottom() - 14.0;
        for i in 0..8 {
            let bx = id_rect.left() + 6.0 + i as f32 * 11.0;
            let mode_mult = 1.0 / (1.0 + 0.45 * (i as f32) * (1.0 - 0.75 * hardness));
            let bar_h = (32.0 * mode_mult * velocity).clamp(3.0, 38.0);
            let bar_col = if i == 0 {
                Color32::from_rgb(255, 190, 40)
            } else if i == 1 || i == 2 {
                Color32::from_rgb(245, 158, 11)
            } else {
                Color32::from_rgb(180, 110, 30)
            };
            id_painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(bx, base_y - bar_h),
                    egui::pos2(bx + bar_w, base_y),
                ),
                1.5,
                bar_col,
            );
        }

        // Strike Mallet Puck Indicator on right side
        let puck_box = egui::Rect::from_min_max(
            egui::pos2(id_rect.left() + 100.0, id_rect.top() + 18.0),
            egui::pos2(id_rect.right() - 8.0, id_rect.bottom() - 14.0),
        );
        id_painter.rect_filled(puck_box, 2.0, Color32::from_rgb(26, 22, 38));
        id_painter.rect_stroke(
            puck_box,
            2.0,
            Stroke::new(1.0_f32, Color32::from_rgb(60, 50, 80)),
        );
        let px = puck_box.left() + hardness * puck_box.width();
        let py = puck_box.bottom() - ((velocity - 0.05) / 0.95) * puck_box.height();
        id_painter.circle_stroke(
            egui::pos2(px, py),
            4.5,
            Stroke::new(1.2_f32, Color32::from_rgb(255, 190, 40)),
        );
        id_painter.circle_filled(egui::pos2(px, py), 2.0, Color32::WHITE);

        // Readout
        id_painter.text(
            egui::pos2(id_rect.left() + 4.0, id_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Hard: {:.2} | Vel: {:.2}", hardness, velocity),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 190, 40),
        );

        if id_resp.hovered() {
            let _ = id_resp.on_hover_text(format!(
                "Idiophone Spectrum HUD\nMallet Hardness: {:.2} | Velocity: {:.2}\n[Drag: Hardness (X) vs Strike Velocity (Y)]",
                hardness, velocity
            ));
        }
    } else if flags.is_sonar_hydrophone {
        // Physical Modeling Underwater Sonar & Ocean Hydrophone Mini Visualizer
        let (so_resp, so_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let so_rect = so_resp.rect;
        so_painter.rect_filled(so_rect, 2.0, Color32::from_rgb(10, 22, 32));

        let mut depth = state
            .node_param_values
            .get("depth_m")
            .copied()
            .unwrap_or(250.0);
        let mut cav = state
            .node_param_values
            .get("cavitation_index")
            .copied()
            .unwrap_or(0.85);

        if so_resp.dragged() {
            if let Some(pos) = so_resp.interact_pointer_pos() {
                let nx = ((pos.x - so_rect.left()) / so_rect.width()).clamp(0.0, 1.0);
                let ny = (1.0 - ((pos.y - so_rect.top()) / so_rect.height())).clamp(0.0, 1.0);
                cav = 0.05 + nx * (5.0 - 0.05);
                depth = 1.0 + ny * (5000.0 - 1.0);
                state
                    .node_param_values
                    .insert("cavitation_index".to_string(), cav);
                state.node_param_values.insert("depth_m".to_string(), depth);
                if let Some(bus) = param_bus {
                    let pid_depth = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_depth).is_some() {
                        bus.set(pid_depth, depth);
                    }
                    let pid_cav = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 3,
                    );
                    if bus.get(pid_cav).is_some() {
                        bus.set(pid_cav, cav);
                    }
                }
            }
        }

        // Concentric Sonar Ping Waves & Thermocline Layer
        let ping_center = egui::pos2(so_rect.left() + 30.0, so_rect.center().y);
        so_painter.circle_stroke(
            ping_center,
            8.0,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 210, 255, 120)),
        );
        so_painter.circle_stroke(
            ping_center,
            16.0,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 210, 255, 70)),
        );
        so_painter.circle_stroke(
            ping_center,
            24.0,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 210, 255, 30)),
        );

        // Thermocline depth line
        let thermocline_y = so_rect.top() + 20.0 + (depth / 5000.0) * 36.0;
        so_painter.line_segment(
            [
                egui::pos2(so_rect.left() + 60.0, thermocline_y),
                egui::pos2(so_rect.right() - 8.0, thermocline_y),
            ],
            Stroke::new(1.2_f32, Color32::from_rgb(0, 255, 180)),
        );

        // Readout
        let sound_speed = 1448.96 + 4.591 * 12.5 + 0.0163 * depth;
        so_painter.text(
            egui::pos2(so_rect.left() + 4.0, so_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("z: {:.0}m | c: {:.0}m/s", depth, sound_speed),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 210, 255),
        );
        so_painter.text(
            egui::pos2(so_rect.right() - 4.0, so_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("σ: {:.2}", cav),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 107, 43),
        );

        if so_resp.hovered() {
            let _ = so_resp.on_hover_text(format!(
                "Underwater Sonar & Hydrophone HUD\nDepth: {:.0} m | Sound Speed: {:.0} m/s | Cavitation σ: {:.2}\n[Drag: Cavitation index (X) vs Depth (Y)]",
                depth, sound_speed, cav
            ));
        }
    } else if flags.is_hoa5_binaural {
        // Broadcast Mastering 5th-Order Ambisonics HOA5 Spherical Virtualizer Mini Visualizer
        let (hoa_resp, hoa_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let hoa_rect = hoa_resp.rect;
        hoa_painter.rect_filled(hoa_rect, 2.0, Color32::from_rgb(16, 12, 28));

        let mut az = state
            .node_param_values
            .get("azimuth_deg")
            .copied()
            .unwrap_or(45.0);
        let mut el = state
            .node_param_values
            .get("elevation_deg")
            .copied()
            .unwrap_or(20.0);
        let dist = state
            .node_param_values
            .get("distance_m")
            .copied()
            .unwrap_or(2.5);
        let focus = state
            .node_param_values
            .get("energy_focus")
            .copied()
            .unwrap_or(0.65);

        if hoa_resp.dragged() {
            if let Some(pos) = hoa_resp.interact_pointer_pos() {
                let nx = ((pos.x - hoa_rect.left()) / hoa_rect.width()).clamp(0.0, 1.0);
                let ny = (1.0 - ((pos.y - hoa_rect.top()) / hoa_rect.height())).clamp(0.0, 1.0);
                az = -180.0 + nx * 360.0;
                el = -90.0 + ny * 180.0;
                state
                    .node_param_values
                    .insert("azimuth_deg".to_string(), az);
                state
                    .node_param_values
                    .insert("elevation_deg".to_string(), el);
                if let Some(bus) = param_bus {
                    let pid_az = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_az).is_some() {
                        bus.set(pid_az, az);
                    }
                    let pid_el = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_el).is_some() {
                        bus.set(pid_el, el);
                    }
                }
            }
        }

        // Spherical harmonic concentric order rings (N=1..5)
        let center = egui::pos2(hoa_rect.left() + 38.0, hoa_rect.center().y);
        for order in 1..=5 {
            let r = order as f32 * 5.5;
            let alpha = 30 + order as u8 * 20;
            hoa_painter.circle_stroke(
                center,
                r,
                Stroke::new(
                    1.0_f32,
                    Color32::from_rgba_unmultiplied(157, 78, 221, alpha),
                ),
            );
        }

        // Crosshair axis lines
        hoa_painter.line_segment(
            [
                egui::pos2(center.x - 30.0, center.y),
                egui::pos2(center.x + 30.0, center.y),
            ],
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(157, 78, 221, 60)),
        );
        hoa_painter.line_segment(
            [
                egui::pos2(center.x, center.y - 30.0),
                egui::pos2(center.x, center.y + 30.0),
            ],
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(157, 78, 221, 60)),
        );

        // Sound Object trajectory vector & puck
        let az_rad = az.to_radians();
        let el_rad = el.to_radians();
        let puck_r = (el_rad.cos() * 26.0).clamp(3.0, 28.0);
        let puck_pos = egui::pos2(
            center.x + az_rad.sin() * puck_r,
            center.y - az_rad.cos() * puck_r * 0.7,
        );
        hoa_painter.line_segment(
            [center, puck_pos],
            Stroke::new(1.2_f32, Color32::from_rgb(200, 120, 255)),
        );
        hoa_painter.circle_filled(puck_pos, 4.0, Color32::from_rgb(220, 160, 255));
        hoa_painter.circle_stroke(
            puck_pos,
            6.0,
            Stroke::new(1.0_f32, Color32::from_rgb(157, 78, 221)),
        );

        // Readouts
        hoa_painter.text(
            egui::pos2(hoa_rect.right() - 6.0, hoa_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "HOA5 (36-CH)\naz: {:.0}° el: {:.0}°\nd: {:.1}m | rE: {:.2}",
                az, el, dist, focus
            ),
            FontId::proportional(8.0),
            Color32::from_rgb(180, 140, 240),
        );

        if hoa_resp.hovered() {
            let _ = hoa_resp.on_hover_text(format!(
                "5th-Order Ambisonics HOA5 HUD\nAzimuth: {:.1}° | Elevation: {:.1}° | Distance: {:.1}m\nEnergy Vector Focus: {:.2}\n[Drag: Azimuth (X) vs Elevation (Y)]",
                az, el, dist, focus
            ));
        }
    } else if flags.is_mpegh_3d {
        // Broadcast Mastering Immersive MPEG-H 3D Audio Object Spatializer Mini Visualizer
        let (mp_resp, mp_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let mp_rect = mp_resp.rect;
        mp_painter.rect_filled(mp_rect, 2.0, Color32::from_rgb(8, 24, 20));

        let mut az = state
            .node_param_values
            .get("azimuth_deg")
            .copied()
            .unwrap_or(35.0);
        let mut el = state
            .node_param_values
            .get("elevation_deg")
            .copied()
            .unwrap_or(20.0);
        let dist = state
            .node_param_values
            .get("distance_m")
            .copied()
            .unwrap_or(2.8);
        let spread = state
            .node_param_values
            .get("spread_divergence_pct")
            .copied()
            .unwrap_or(30.0);

        if mp_resp.dragged() {
            if let Some(pos) = mp_resp.interact_pointer_pos() {
                let nx = ((pos.x - mp_rect.left()) / mp_rect.width()).clamp(0.0, 1.0);
                let ny = (1.0 - ((pos.y - mp_rect.top()) / mp_rect.height())).clamp(0.0, 1.0);
                az = -180.0 + nx * 360.0;
                el = -90.0 + ny * 180.0;
                state
                    .node_param_values
                    .insert("azimuth_deg".to_string(), az);
                state
                    .node_param_values
                    .insert("elevation_deg".to_string(), el);
                if let Some(bus) = param_bus {
                    let pid_az = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_az).is_some() {
                        bus.set(pid_az, az);
                    }
                    let pid_el = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_el).is_some() {
                        bus.set(pid_el, el);
                    }
                }
            }
        }

        // 7.1.4 Bed speaker perimeter dots
        let center = egui::pos2(mp_rect.left() + 38.0, mp_rect.center().y);
        mp_painter.circle_stroke(
            center,
            26.0,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 255, 180, 50)),
        );
        // Speaker positions (L, R, C, Ls, Rs, Lb, Rb)
        let spk_angles = [-30.0_f32, 30.0, 0.0, -110.0, 110.0, -150.0, 150.0];
        for ang in spk_angles {
            let rad = ang.to_radians();
            let spk_p = egui::pos2(
                center.x + rad.sin() * 26.0,
                center.y - rad.cos() * 26.0 * 0.7,
            );
            mp_painter.circle_filled(spk_p, 1.8, Color32::from_rgb(0, 255, 180));
        }

        // Object position puck & spread aura
        let az_rad = az.to_radians();
        let el_rad = el.to_radians();
        let obj_r = (el_rad.cos() * 24.0).clamp(2.0, 26.0);
        let obj_pos = egui::pos2(
            center.x + az_rad.sin() * obj_r,
            center.y - az_rad.cos() * obj_r * 0.7,
        );
        let spread_r = 4.0 + (spread / 100.0) * 8.0;
        mp_painter.circle_stroke(
            obj_pos,
            spread_r,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 255, 180, 80)),
        );
        mp_painter.line_segment(
            [center, obj_pos],
            Stroke::new(1.2_f32, Color32::from_rgb(0, 255, 180)),
        );
        mp_painter.circle_filled(obj_pos, 3.8, Color32::from_rgb(180, 255, 220));

        // Readouts
        mp_painter.text(
            egui::pos2(mp_rect.right() - 6.0, mp_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "MPEG-H 3D\naz: {:.0}° el: {:.0}°\nd: {:.1}m | div: {:.0}%",
                az, el, dist, spread
            ),
            FontId::proportional(8.0),
            Color32::from_rgb(0, 255, 180),
        );

        if mp_resp.hovered() {
            let _ = mp_resp.on_hover_text(format!(
                "MPEG-H 3D Audio Spatializer HUD\nAzimuth: {:.1}° | Elevation: {:.1}° | Distance: {:.1}m\nSpread Divergence: {:.0}%\n[Drag: Azimuth (X) vs Elevation (Y)]",
                az, el, dist, spread
            ));
        }
    } else if flags.is_atmos_916 {
        // Broadcast Mastering Dolby Atmos 9.1.6 3D Room Raytracing Mini Visualizer
        let (at_resp, at_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let at_rect = at_resp.rect;
        at_painter.rect_filled(at_rect, 2.0, Color32::from_rgb(10, 16, 26));

        let mut sx = state
            .node_param_values
            .get("source_x_m")
            .copied()
            .unwrap_or(1.5);
        let mut sy = state
            .node_param_values
            .get("source_y_m")
            .copied()
            .unwrap_or(2.0);
        let sz = state
            .node_param_values
            .get("source_z_m")
            .copied()
            .unwrap_or(1.2);
        let rt60 = state
            .node_param_values
            .get("rt60_decay_s")
            .copied()
            .unwrap_or(0.35);

        if at_resp.dragged() {
            if let Some(pos) = at_resp.interact_pointer_pos() {
                let nx = ((pos.x - at_rect.left()) / at_rect.width()).clamp(0.0, 1.0);
                let ny = (1.0 - ((pos.y - at_rect.top()) / at_rect.height())).clamp(0.0, 1.0);
                sx = -8.0 + nx * 16.0;
                sy = -8.0 + ny * 16.0;
                let dist = (sx * sx + sy * sy + sz * sz).sqrt().max(0.01);
                let az = sx.atan2(sy).to_degrees();
                let el = (sz / dist).clamp(-1.0, 1.0).asin().to_degrees();

                state.node_param_values.insert("source_x_m".to_string(), sx);
                state.node_param_values.insert("source_y_m".to_string(), sy);
                state.node_param_values.insert("azimuth".to_string(), az);
                state.node_param_values.insert("elevation".to_string(), el);
                state.node_param_values.insert("distance".to_string(), dist);

                if let Some(bus) = param_bus {
                    let pid_x = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_y = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_x).is_some() {
                        bus.set(pid_x, sx);
                    }
                    if bus.get(pid_y).is_some() {
                        bus.set(pid_y, sy);
                    }
                }
            }
        }

        // Room Stage Boundary Box (Stage footprint)
        let room_min = egui::pos2(at_rect.left() + 10.0, at_rect.top() + 8.0);
        let room_max = egui::pos2(at_rect.left() + 74.0, at_rect.bottom() - 8.0);
        let room_rect = egui::Rect::from_min_max(room_min, room_max);
        at_painter.rect_stroke(
            room_rect,
            2.0,
            Stroke::new(1.0_f32, Color32::from_rgb(45, 65, 95)),
        );

        // 9.1.6 Bed speaker dots on stage perimeter
        let spk_pts = [
            room_rect.left_top(),
            room_rect.center_top(),
            room_rect.right_top(),
            room_rect.left_center(),
            room_rect.right_center(),
            room_rect.left_bottom(),
            room_rect.center_bottom(),
            room_rect.right_bottom(),
        ];
        for &sp in &spk_pts {
            at_painter.circle_filled(sp, 1.6, Color32::from_rgb(0, 229, 255));
        }

        // Object source puck inside stage
        let p_norm_x = ((sx + 8.0) / 16.0).clamp(0.0, 1.0);
        let p_norm_y = (1.0 - (sy + 8.0) / 16.0).clamp(0.0, 1.0);
        let puck_pos = egui::pos2(
            room_rect.left() + p_norm_x * room_rect.width(),
            room_rect.top() + p_norm_y * room_rect.height(),
        );

        // Raytrace rays radiating to room boundaries
        for sp in [
            &room_rect.left_top(),
            &room_rect.right_top(),
            &room_rect.right_bottom(),
            &room_rect.left_bottom(),
        ] {
            at_painter.line_segment(
                [puck_pos, *sp],
                Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(0, 255, 180, 50)),
            );
        }
        at_painter.circle_filled(puck_pos, 3.8, Color32::from_rgb(0, 255, 180));

        // Readouts
        at_painter.text(
            egui::pos2(at_rect.right() - 6.0, at_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "ATMOS (9.1.6)\nx: {:.1}m y: {:.1}m\nRT60: {:.2}s | 128 rays",
                sx, sy, rt60
            ),
            FontId::proportional(8.0),
            Color32::from_rgb(0, 255, 180),
        );

        if at_resp.hovered() {
            let _ = at_resp.on_hover_text(format!(
                "Dolby Atmos 9.1.6 3D Room Raytracer HUD\nX: {:.2}m | Y: {:.2}m | Z: {:.2}m\nRT60: {:.2}s\n[Drag: Stage Position (X vs Y)]",
                sx, sy, sz, rt60
            ));
        }
    } else {
        return false;
    }
    true
}

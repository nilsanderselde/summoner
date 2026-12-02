#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_04(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_woodwind_jet {
        // Woodwind Air-Jet Embouchure Mini Visualizer
        let (jet_resp, jet_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let jet_rect = jet_resp.rect;
        jet_painter.rect_filled(jet_rect, 2.0, Color32::from_rgb(10, 20, 32));

        let mut pressure = state
            .node_param_values
            .get("jet_pressure_kpa")
            .copied()
            .unwrap_or(1.25);
        let mut offset = state
            .node_param_values
            .get("jet_offset_mm")
            .copied()
            .unwrap_or(7.0);

        if jet_resp.dragged() {
            if let Some(pos) = jet_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - jet_rect.left()) / jet_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - jet_rect.top()) / jet_rect.height())).clamp(0.0, 1.0);
                pressure = 0.10 + norm_x * 3.90;
                offset = 2.0 + norm_y * 13.0;

                let p_pa = pressure * 1000.0;
                let vel = (2.0 * p_pa / 1.204).sqrt().clamp(5.0, 120.0);
                let d_m = offset * 1e-3;
                let v_profile = (0.4 * vel).max(1.0);
                let delay = (d_m / v_profile) * 1000.0;
                let score = (1.0 / (1.0 + (delay * 0.1).powi(2))).clamp(0.1, 1.0);

                state
                    .node_param_values
                    .insert("jet_pressure_kpa".to_string(), pressure);
                state
                    .node_param_values
                    .insert("jet_offset_mm".to_string(), offset);
                state
                    .node_param_values
                    .insert("jet_velocity_ms".to_string(), vel);
                state
                    .node_param_values
                    .insert("acoustic_coupling_score".to_string(), score);

                if let Some(bus) = param_bus {
                    let pid_p = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_o = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    let pid_v = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 2,
                    );
                    let pid_s = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 3,
                    );
                    if bus.get(pid_p).is_some() {
                        bus.set(pid_p, pressure);
                    }
                    if bus.get(pid_o).is_some() {
                        bus.set(pid_o, offset);
                    }
                    if bus.get(pid_v).is_some() {
                        bus.set(pid_v, vel);
                    }
                    if bus.get(pid_s).is_some() {
                        bus.set(pid_s, score);
                    }
                }
            }
        }

        // Air-Jet stream curve and labium splitting wedge
        let lip_x = jet_rect.left() + 10.0;
        let lip_y = jet_rect.top() + jet_rect.height() * 0.45;
        let wedge_x = jet_rect.right() - 20.0;
        let wedge_y = jet_rect.top() + jet_rect.height() * 0.45;

        // Labium splitting wedge triangle
        jet_painter.line_segment(
            [
                egui::pos2(wedge_x, wedge_y - 12.0),
                egui::pos2(wedge_x, wedge_y + 12.0),
            ],
            Stroke::new(2.0_f32, Color32::from_rgb(255, 107, 43)),
        );
        jet_painter.line_segment(
            [
                egui::pos2(wedge_x, wedge_y),
                egui::pos2(jet_rect.right() - 6.0, wedge_y - 8.0),
            ],
            Stroke::new(1.5_f32, Color32::from_rgb(255, 107, 43)),
        );

        // Modulated air jet streamline
        let steps = 16;
        for s in 0..steps {
            let frac1 = s as f32 / steps as f32;
            let frac2 = (s + 1) as f32 / steps as f32;
            let x1 = lip_x + frac1 * (wedge_x - lip_x);
            let x2 = lip_x + frac2 * (wedge_x - lip_x);
            let wave1 = (frac1 * std::f32::consts::PI * 3.0).sin() * (offset / 15.0) * 8.0;
            let wave2 = (frac2 * std::f32::consts::PI * 3.0).sin() * (offset / 15.0) * 8.0;
            jet_painter.line_segment(
                [egui::pos2(x1, lip_y + wave1), egui::pos2(x2, lip_y + wave2)],
                Stroke::new(1.5_f32, Color32::from_rgb(0, 229, 255)),
            );
        }

        // Draggable puck
        let px = jet_rect.left()
            + 4.0
            + ((pressure - 0.10) / 3.90).clamp(0.0, 1.0) * (jet_rect.width() - 8.0);
        let py = jet_rect.top()
            + 4.0
            + (1.0 - ((offset - 2.0) / 13.0).clamp(0.0, 1.0)) * (jet_rect.height() - 8.0);
        jet_painter.circle_stroke(
            egui::pos2(px, py),
            5.0,
            Stroke::new(1.2_f32, Color32::from_rgb(0, 229, 255)),
        );
        jet_painter.circle_filled(egui::pos2(px, py), 2.5, Color32::from_rgb(255, 255, 255));

        // Readout
        jet_painter.text(
            egui::pos2(jet_rect.left() + 4.0, jet_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("{:.2} kPa", pressure),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );
        jet_painter.text(
            egui::pos2(jet_rect.right() - 4.0, jet_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("{:.1} mm", offset),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 215, 0),
        );

        if jet_resp.hovered() {
            let _ = jet_resp.on_hover_text(format!("Woodwind Air-Jet Embouchure HUD\nPressure: {:.2} kPa | Offset: {:.1} mm\n[Drag horizontally: Blow pressure | Drag vertically: Jet offset]", pressure, offset));
        }
    } else if flags.is_tonehole_matrix {
        // Woodwind 6-Tonehole Radiation Mini Visualizer
        let (th_resp, th_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let th_rect = th_resp.rect;
        th_painter.rect_filled(th_rect, 2.0, Color32::from_rgb(18, 14, 28));

        let mut bore_len = state
            .node_param_values
            .get("bore_length_m")
            .copied()
            .unwrap_or(0.60);
        let mut cutoff = state
            .node_param_values
            .get("lattice_cutoff_hz")
            .copied()
            .unwrap_or(2200.0);

        if th_resp.dragged() {
            if let Some(pos) = th_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - th_rect.left()) / th_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - th_rect.top()) / th_rect.height())).clamp(0.0, 1.0);
                bore_len = 0.20 + norm_x * 1.00;
                cutoff = 500.0 + norm_y * 5500.0;

                let fund = (343.2 / (2.0 * bore_len)).clamp(40.0, 4000.0);
                let power = 14.5 + (fund / 100.0);

                state
                    .node_param_values
                    .insert("bore_length_m".to_string(), bore_len);
                state
                    .node_param_values
                    .insert("lattice_cutoff_hz".to_string(), cutoff);
                state
                    .node_param_values
                    .insert("fundamental_hz".to_string(), fund);
                state
                    .node_param_values
                    .insert("radiated_power_mw".to_string(), power);

                if let Some(bus) = param_bus {
                    let pid_l = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_c = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    let pid_f = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 2,
                    );
                    let pid_p = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 3,
                    );
                    if bus.get(pid_l).is_some() {
                        bus.set(pid_l, bore_len);
                    }
                    if bus.get(pid_c).is_some() {
                        bus.set(pid_c, cutoff);
                    }
                    if bus.get(pid_f).is_some() {
                        bus.set(pid_f, fund);
                    }
                    if bus.get(pid_p).is_some() {
                        bus.set(pid_p, power);
                    }
                }
            }
        }

        // Cylindrical bore tube contour & standing wave
        let bore_y = th_rect.top() + th_rect.height() * 0.50;
        th_painter.line_segment(
            [
                egui::pos2(th_rect.left() + 6.0, bore_y - 10.0),
                egui::pos2(th_rect.right() - 6.0, bore_y - 10.0),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(60, 45, 80)),
        );
        th_painter.line_segment(
            [
                egui::pos2(th_rect.left() + 6.0, bore_y + 10.0),
                egui::pos2(th_rect.right() - 6.0, bore_y + 10.0),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(60, 45, 80)),
        );

        // 6 Tonehole indicator dots
        let num_holes = 6;
        let hole_spacing = (th_rect.width() - 32.0) / (num_holes - 1) as f32;
        for h in 0..num_holes {
            let hx = th_rect.left() + 16.0 + h as f32 * hole_spacing;
            let h_col = if h < 3 {
                Color32::from_rgb(0, 229, 255)
            } else {
                Color32::from_rgb(255, 107, 43)
            };
            th_painter.circle_filled(egui::pos2(hx, bore_y - 10.0), 3.0, h_col);
            th_painter.circle_filled(egui::pos2(hx, bore_y + 10.0), 3.0, h_col);
        }

        // Standing wave sinusoidal profile
        let wave_steps = 20;
        for s in 0..wave_steps {
            let f1 = s as f32 / wave_steps as f32;
            let f2 = (s + 1) as f32 / wave_steps as f32;
            let x1 = th_rect.left() + 8.0 + f1 * (th_rect.width() - 16.0);
            let x2 = th_rect.left() + 8.0 + f2 * (th_rect.width() - 16.0);
            let y1 = bore_y - (f1 * std::f32::consts::PI).sin() * 8.0;
            let y2 = bore_y - (f2 * std::f32::consts::PI).sin() * 8.0;
            th_painter.line_segment(
                [egui::pos2(x1, y1), egui::pos2(x2, y2)],
                Stroke::new(1.5_f32, Color32::from_rgb(255, 107, 43)),
            );
        }

        // Draggable puck
        let px = th_rect.left()
            + 4.0
            + ((bore_len - 0.20) / 1.00).clamp(0.0, 1.0) * (th_rect.width() - 8.0);
        let py = th_rect.top()
            + 4.0
            + (1.0 - ((cutoff - 500.0) / 5500.0).clamp(0.0, 1.0)) * (th_rect.height() - 8.0);
        th_painter.circle_stroke(
            egui::pos2(px, py),
            5.0,
            Stroke::new(1.2_f32, Color32::from_rgb(255, 107, 43)),
        );
        th_painter.circle_filled(egui::pos2(px, py), 2.5, Color32::from_rgb(255, 255, 255));

        // Readout
        th_painter.text(
            egui::pos2(th_rect.left() + 4.0, th_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("{:.2} m", bore_len),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 107, 43),
        );
        th_painter.text(
            egui::pos2(th_rect.right() - 4.0, th_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("{:.0} Hz", cutoff),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );

        if th_resp.hovered() {
            let _ = th_resp.on_hover_text(format!("Woodwind 6-Tonehole Radiation HUD\nBore Length: {:.2} m | Cutoff: {:.0} Hz\n[Drag horizontally: Bore length | Drag vertically: Radiation cutoff]", bore_len, cutoff));
        }
    } else if flags.is_plate_dispersion {
        // Plate Dispersion & APDN Reverb Mini Visualizer
        let (pl_resp, pl_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let pl_rect = pl_resp.rect;
        pl_painter.rect_filled(pl_rect, 2.0, Color32::from_rgb(14, 20, 32));

        let mut disp = state
            .node_param_values
            .get("dispersion_factor")
            .copied()
            .unwrap_or(0.65);
        let mut damper = state
            .node_param_values
            .get("damper_position")
            .copied()
            .unwrap_or(0.30);

        if pl_resp.dragged() {
            if let Some(pos) = pl_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - pl_rect.left()) / pl_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - pl_rect.top()) / pl_rect.height())).clamp(0.0, 1.0);
                disp = norm_x;
                damper = (1.0 - norm_y).clamp(0.0, 1.0);
                let t60 = (3.5 * (1.0 - 0.85 * damper)).clamp(0.4, 8.0);
                let high_damp = 0.45;

                state
                    .node_param_values
                    .insert("dispersion_factor".to_string(), disp);
                state
                    .node_param_values
                    .insert("damper_position".to_string(), damper);
                state
                    .node_param_values
                    .insert("decay_t60_sec".to_string(), t60);
                state
                    .node_param_values
                    .insert("high_damping".to_string(), high_damp);

                if let Some(bus) = param_bus {
                    let pid_d = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_p = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    let pid_t = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 2,
                    );
                    let pid_h = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 3,
                    );
                    if bus.get(pid_d).is_some() {
                        bus.set(pid_d, disp);
                    }
                    if bus.get(pid_p).is_some() {
                        bus.set(pid_p, damper);
                    }
                    if bus.get(pid_t).is_some() {
                        bus.set(pid_t, t60);
                    }
                    if bus.get(pid_h).is_some() {
                        bus.set(pid_h, high_damp);
                    }
                }
            }
        }

        // Flexural dispersion curve v_p ~ f^(0.25 + 0.35 * disp)
        let curve_steps = 16;
        for s in 0..curve_steps {
            let f1 = (s + 1) as f32 / (curve_steps + 1) as f32;
            let f2 = (s + 2) as f32 / (curve_steps + 1) as f32;
            let exp = 0.25 + 0.35 * disp;
            let v1 = f1.powf(exp).clamp(0.05, 1.0);
            let v2 = f2.powf(exp).clamp(0.05, 1.0);

            let x1 =
                pl_rect.left() + 8.0 + (s as f32 / curve_steps as f32) * (pl_rect.width() * 0.50);
            let x2 = pl_rect.left()
                + 8.0
                + ((s + 1) as f32 / curve_steps as f32) * (pl_rect.width() * 0.50);
            let y1 = pl_rect.bottom() - 10.0 - v1 * 36.0;
            let y2 = pl_rect.bottom() - 10.0 - v2 * 36.0;
            pl_painter.line_segment(
                [egui::pos2(x1, y1), egui::pos2(x2, y2)],
                Stroke::new(1.8_f32, Color32::from_rgb(255, 170, 0)),
            );
        }

        // Damper absorption pad line (right side)
        let pad_x = pl_rect.left() + pl_rect.width() * 0.65;
        let pad_w = pl_rect.width() * 0.30;
        let pad_h = 40.0;
        let pad_y = pl_rect.top() + 14.0;
        pl_painter.rect_stroke(
            egui::Rect::from_min_size(egui::pos2(pad_x, pad_y), egui::vec2(pad_w, pad_h)),
            2.0_f32,
            Stroke::new(1.0_f32, Color32::from_rgb(60, 75, 100)),
        );

        // Draggable puck
        let px = pad_x + disp * pad_w;
        let py = pad_y + damper * pad_h;
        pl_painter.circle_stroke(
            egui::pos2(px, py),
            5.0,
            Stroke::new(1.2_f32, Color32::from_rgb(0, 229, 255)),
        );
        pl_painter.circle_filled(egui::pos2(px, py), 2.5, Color32::from_rgb(255, 255, 255));

        // Readouts
        let t60_val = (3.5 * (1.0 - 0.85 * damper)).clamp(0.4, 8.0);
        pl_painter.text(
            egui::pos2(pl_rect.left() + 4.0, pl_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("{:.0}% disp", disp * 100.0),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 170, 0),
        );
        pl_painter.text(
            egui::pos2(pl_rect.right() - 4.0, pl_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("{:.1}s T60", t60_val),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );

        if pl_resp.hovered() {
            let _ = pl_resp.on_hover_text(format!("Plate Dispersion & APDN Reverb HUD\nDispersion: {:.1}% | Damper Pad: {:.1}%\n[Drag horizontally: Dispersion factor | Drag vertically: Damper position]", disp * 100.0, damper * 100.0));
        }
    } else if flags.is_membrane_cavity {
        // Membrane Cavity Phase & Drum Displacement Mini Visualizer
        let (mem_resp, mem_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let mem_rect = mem_resp.rect;
        mem_painter.rect_filled(mem_rect, 2.0, Color32::from_rgb(24, 12, 18));

        let mut strike_r = state
            .node_param_values
            .get("radial_strike_pos")
            .copied()
            .unwrap_or(0.70);
        let mut strike_v = state
            .node_param_values
            .get("strike_velocity")
            .copied()
            .unwrap_or(0.80);

        if mem_resp.dragged() {
            if let Some(pos) = mem_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - mem_rect.left()) / mem_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - mem_rect.top()) / mem_rect.height())).clamp(0.0, 1.0);
                strike_r = norm_x;
                strike_v = 0.05 + norm_y * 0.95;
                let air = 0.85;
                let rim = 0.05;

                state
                    .node_param_values
                    .insert("radial_strike_pos".to_string(), strike_r);
                state
                    .node_param_values
                    .insert("strike_velocity".to_string(), strike_v);
                state
                    .node_param_values
                    .insert("air_cavity_depth".to_string(), air);
                state
                    .node_param_values
                    .insert("rimshot_damping".to_string(), rim);

                if let Some(bus) = param_bus {
                    let pid_r = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_v = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    let pid_a = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 2,
                    );
                    let pid_m = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 3,
                    );
                    if bus.get(pid_r).is_some() {
                        bus.set(pid_r, strike_r);
                    }
                    if bus.get(pid_v).is_some() {
                        bus.set(pid_v, strike_v);
                    }
                    if bus.get(pid_a).is_some() {
                        bus.set(pid_a, air);
                    }
                    if bus.get(pid_m).is_some() {
                        bus.set(pid_m, rim);
                    }
                }
            }
        }

        // Circular drumhead rim hoop & concentric Bessel nodal rings
        let cx = mem_rect.left() + 38.0;
        let cy = mem_rect.top() + 34.0;
        let drum_radius = 24.0;
        mem_painter.circle_stroke(
            egui::pos2(cx, cy),
            drum_radius,
            Stroke::new(2.5_f32, Color32::from_rgb(255, 170, 0)),
        );
        mem_painter.circle_stroke(
            egui::pos2(cx, cy),
            drum_radius * 0.50,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(100, 70, 90, 100)),
        );

        // Radial strike puck
        let puck_dist = drum_radius * strike_r.clamp(0.0, 1.0);
        let px = cx + puck_dist;
        let py = cy;
        mem_painter.circle_stroke(
            egui::pos2(px, py),
            5.0,
            Stroke::new(1.2_f32, Color32::from_rgb(0, 229, 255)),
        );
        mem_painter.circle_filled(egui::pos2(px, py), 2.5, Color32::from_rgb(255, 255, 255));

        // Strike velocity & air cavity bar (right side)
        let bar_x = mem_rect.left() + 82.0;
        let bar_w = 66.0;
        let bar_h = 10.0;
        let bar_y1 = mem_rect.top() + 20.0;
        let bar_y2 = mem_rect.top() + 38.0;
        mem_painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(bar_x, bar_y1),
                egui::vec2(bar_w * strike_v, bar_h),
            ),
            2.0_f32,
            Color32::from_rgb(255, 107, 43),
        );
        mem_painter.rect_stroke(
            egui::Rect::from_min_size(egui::pos2(bar_x, bar_y1), egui::vec2(bar_w, bar_h)),
            2.0_f32,
            Stroke::new(1.0_f32, Color32::from_rgb(80, 50, 60)),
        );

        // Readouts
        mem_painter.text(
            egui::pos2(bar_x, bar_y2),
            egui::Align2::LEFT_TOP,
            format!("r: {:.2}  vel: {:.2}", strike_r, strike_v),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 190, 120),
        );

        if mem_resp.hovered() {
            let _ = mem_resp.on_hover_text(format!("Membrane Cavity Phase & Drum Displacement HUD\nRadial Strike: {:.1}% | Velocity: {:.2}\n[Drag horizontally: Radial strike position | Drag vertically: Strike velocity]", strike_r * 100.0, strike_v));
        }
    } else if flags.is_embouchure_angle {
        // Shakuhachi Embouchure & Meri/Kari Radiation Mini Visualizer
        let (emb_resp, emb_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let emb_rect = emb_resp.rect;
        emb_painter.rect_filled(emb_rect, 2.0, Color32::from_rgb(10, 18, 26));

        let mut angle = state
            .node_param_values
            .get("embouchure_angle_deg")
            .copied()
            .unwrap_or(38.0);
        let mut press = state
            .node_param_values
            .get("blowing_pressure_pa")
            .copied()
            .unwrap_or(850.0);

        if emb_resp.dragged() {
            if let Some(pos) = emb_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - emb_rect.left()) / emb_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - emb_rect.top()) / emb_rect.height())).clamp(0.0, 1.0);
                angle = 10.0 + norm_x * 50.0;
                press = 100.0 + norm_y * 2900.0;
                let jet_v = (2.0 * press / 1.204).sqrt().clamp(10.0, 80.0);
                let meri = (state
                    .node_param_values
                    .get("meri_kari_cents")
                    .copied()
                    .unwrap_or(0.0))
                .clamp(-300.0, 200.0);

                state
                    .node_param_values
                    .insert("embouchure_angle_deg".to_string(), angle);
                state
                    .node_param_values
                    .insert("blowing_pressure_pa".to_string(), press);
                state
                    .node_param_values
                    .insert("jet_velocity_mps".to_string(), jet_v);
                state
                    .node_param_values
                    .insert("meri_kari_cents".to_string(), meri);

                if let Some(bus) = param_bus {
                    let pid_ang = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_prs = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    let pid_vel = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 2,
                    );
                    let pid_mer = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 3,
                    );
                    if bus.get(pid_ang).is_some() {
                        bus.set(pid_ang, angle);
                    }
                    if bus.get(pid_prs).is_some() {
                        bus.set(pid_prs, press);
                    }
                    if bus.get(pid_vel).is_some() {
                        bus.set(pid_vel, jet_v);
                    }
                    if bus.get(pid_mer).is_some() {
                        bus.set(pid_mer, meri);
                    }
                }
            }
        }

        // Utaguchi splitting wedge & jet stream
        let wedge_x = emb_rect.left() + 48.0;
        let wedge_y = emb_rect.top() + 34.0;
        let rad = angle.to_radians();
        let wx = wedge_x - 16.0 * rad.sin();
        let wy = wedge_y + 16.0 * rad.cos();
        emb_painter.line_segment(
            [egui::pos2(wedge_x, wedge_y), egui::pos2(wx, wy)],
            Stroke::new(2.5_f32, Color32::from_rgb(255, 180, 50)),
        );
        emb_painter.line_segment(
            [
                egui::pos2(emb_rect.left() + 10.0, wedge_y - 2.0),
                egui::pos2(wedge_x, wedge_y),
            ],
            Stroke::new(1.8_f32, Color32::from_rgb(0, 229, 255)),
        );

        // Puck
        let norm_x = ((angle - 10.0) / 50.0).clamp(0.0, 1.0);
        let norm_y = ((press - 100.0) / 2900.0).clamp(0.0, 1.0);
        let px = emb_rect.left() + 12.0 + norm_x * 70.0;
        let py = emb_rect.bottom() - 10.0 - norm_y * 45.0;
        emb_painter.circle_stroke(
            egui::pos2(px, py),
            4.5,
            Stroke::new(1.2_f32, Color32::from_rgb(0, 229, 255)),
        );
        emb_painter.circle_filled(egui::pos2(px, py), 2.0, Color32::from_rgb(255, 255, 255));

        // Harmonic overtone mini-bars on right side
        let bar_base_x = emb_rect.left() + 96.0;
        for h in 0..4 {
            let bx = bar_base_x + h as f32 * 14.0;
            let h_amp = match h {
                0 => 0.90,
                1 => 0.60 * (angle / 60.0),
                2 => 0.40,
                _ => 0.25 * (press / 3000.0),
            };
            let bh = (h_amp * 30.0).clamp(3.0, 30.0);
            let col = if h == 0 {
                Color32::from_rgb(255, 180, 50)
            } else {
                Color32::from_rgb(0, 255, 180)
            };
            emb_painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(bx, emb_rect.bottom() - 14.0 - bh),
                    egui::pos2(bx + 10.0, emb_rect.bottom() - 14.0),
                ),
                1.5_f32,
                col,
            );
        }

        // Readouts
        emb_painter.text(
            egui::pos2(emb_rect.left() + 4.0, emb_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("{:.1}°", angle),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );
        emb_painter.text(
            egui::pos2(emb_rect.right() - 4.0, emb_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("{:.0}Pa", press),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 180, 50),
        );

        if emb_resp.hovered() {
            let _ = emb_resp.on_hover_text(format!("Shakuhachi Embouchure & Meri/Kari HUD\nAngle: {:.1}° | Pressure: {:.0} Pa\n[Drag horizontally: Utaguchi angle | Drag vertically: Blowing pressure]", angle, press));
        }
    } else if flags.is_friction_orbit {
        // Bowed String Stick-Slip Friction & Orbit Mini Visualizer
        let (fric_resp, fric_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let fric_rect = fric_resp.rect;
        fric_painter.rect_filled(fric_rect, 2.0, Color32::from_rgb(20, 14, 24));

        let mut bow_v = state
            .node_param_values
            .get("bow_velocity_mps")
            .copied()
            .unwrap_or(0.45);
        let mut bow_f = state
            .node_param_values
            .get("bow_force_n")
            .copied()
            .unwrap_or(1.25);

        if fric_resp.dragged() {
            if let Some(pos) = fric_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - fric_rect.left()) / fric_rect.width()).clamp(0.0, 1.0);
                let norm_y =
                    (1.0 - ((pos.y - fric_rect.top()) / fric_rect.height())).clamp(0.0, 1.0);
                bow_v = 0.01 + norm_x * 1.99;
                bow_f = 0.05 + norm_y * 4.95;
                let adhesion = (82.0 + (bow_f / 5.0) * 15.0).clamp(10.0, 100.0);
                let score = (0.95 - (bow_v / 2.0) * 0.15).clamp(0.5, 1.0);

                state
                    .node_param_values
                    .insert("bow_velocity_mps".to_string(), bow_v);
                state
                    .node_param_values
                    .insert("bow_force_n".to_string(), bow_f);
                state
                    .node_param_values
                    .insert("rosin_adhesion_pct".to_string(), adhesion);
                state
                    .node_param_values
                    .insert("helmholtz_coherence_score".to_string(), score);

                if let Some(bus) = param_bus {
                    let pid_v = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_f = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    let pid_a = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 2,
                    );
                    let pid_s = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 3,
                    );
                    if bus.get(pid_v).is_some() {
                        bus.set(pid_v, bow_v);
                    }
                    if bus.get(pid_f).is_some() {
                        bus.set(pid_f, bow_f);
                    }
                    if bus.get(pid_a).is_some() {
                        bus.set(pid_a, adhesion);
                    }
                    if bus.get(pid_s).is_some() {
                        bus.set(pid_s, score);
                    }
                }
            }
        }

        // Hyperbolic friction characteristic line
        let left_w = 64.0;
        let mid_y = fric_rect.center().y;
        let mut prev_pt = None;
        for s in 0..=12 {
            let frac = s as f32 / 12.0;
            let v_rel = frac * 4.0 - 2.0;
            let mu = v_rel.signum() * (0.35 + 0.60 / (1.0 + 3.0 * v_rel.abs()));
            let px = fric_rect.left() + 6.0 + frac * left_w;
            let py = mid_y - mu * 18.0;
            let pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                fric_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.5_f32, Color32::from_rgb(0, 229, 255)),
                );
            }
            prev_pt = Some(pt);
        }

        // Helmholtz limit cycle loop on right side
        let cx = fric_rect.left() + 115.0;
        let cy = fric_rect.top() + 34.0;
        let rx = 24.0 * (bow_v / 2.0).clamp(0.3, 1.0);
        let ry = 18.0 * (bow_f / 5.0).clamp(0.3, 1.0);
        let mut prev_loop = None;
        for s in 0..=16 {
            let ph = s as f32 / 16.0 * std::f32::consts::TAU;
            let lx = cx + rx * ph.cos();
            let ly = cy + ry * ph.sin();
            let pt = egui::pos2(lx, ly);
            if let Some(prev) = prev_loop {
                fric_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.8_f32, Color32::from_rgb(255, 215, 0)),
                );
            }
            prev_loop = Some(pt);
        }

        // Interactive Puck
        let norm_x = ((bow_v - 0.01) / 1.99).clamp(0.0, 1.0);
        let norm_y = ((bow_f - 0.05) / 4.95).clamp(0.0, 1.0);
        let px = cx + (norm_x * 2.0 - 1.0) * rx;
        let py = cy - (norm_y * 2.0 - 1.0) * ry;
        fric_painter.circle_stroke(
            egui::pos2(px, py),
            4.5,
            Stroke::new(1.2_f32, Color32::from_rgb(255, 107, 43)),
        );
        fric_painter.circle_filled(egui::pos2(px, py), 2.0, Color32::from_rgb(255, 255, 255));

        // Readouts
        fric_painter.text(
            egui::pos2(fric_rect.left() + 4.0, fric_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("{:.2}m/s", bow_v),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );
        fric_painter.text(
            egui::pos2(fric_rect.right() - 4.0, fric_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("{:.2}N", bow_f),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 107, 43),
        );

        if fric_resp.hovered() {
            let _ = fric_resp.on_hover_text(format!("Bowed String Stick-Slip Friction & Orbit HUD\nVelocity: {:.2} m/s | Force: {:.2} N\n[Drag horizontally: Bow velocity | Drag vertically: Bow normal force]", bow_v, bow_f));
        }
    } else if flags.is_rank_voicing {
        // Pipe Organ Rank Voicing & Flue Cutup Mini Visualizer
        let (rank_resp, rank_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let rank_rect = rank_resp.rect;
        rank_painter.rect_filled(rank_rect, 2.0, Color32::from_rgb(14, 18, 28));

        let mut cutup = state
            .node_param_values
            .get("cutup_ratio")
            .copied()
            .unwrap_or(0.25);
        let mut toe = state
            .node_param_values
            .get("toe_hole_aperture")
            .copied()
            .unwrap_or(0.85);

        if rank_resp.dragged() {
            if let Some(pos) = rank_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - rank_rect.left()) / rank_rect.width()).clamp(0.0, 1.0);
                let norm_y =
                    (1.0 - ((pos.y - rank_rect.top()) / rank_rect.height())).clamp(0.0, 1.0);
                cutup = 0.15 + norm_x * 0.35;
                toe = 0.20 + norm_y * 0.80;
                let air_v = (2.0 * (80.0 * 9.80665) / 1.204f32).sqrt() * toe;

                state
                    .node_param_values
                    .insert("cutup_ratio".to_string(), cutup);
                state
                    .node_param_values
                    .insert("toe_hole_aperture".to_string(), toe);
                state
                    .node_param_values
                    .insert("air_velocity_mps".to_string(), air_v);

                if let Some(bus) = param_bus {
                    let pid_cut = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_toe = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_cut).is_some() {
                        bus.set(pid_cut, cutup);
                    }
                    if bus.get(pid_toe).is_some() {
                        bus.set(pid_toe, toe);
                    }
                }
            }
        }

        // Pipe body and flue mouth outline
        let pipe_x0 = rank_rect.left() + 20.0;
        let pipe_w = 40.0;
        let pipe_bot = rank_rect.bottom() - 6.0;
        let pipe_top = rank_rect.top() + 6.0;
        rank_painter.rect_stroke(
            egui::Rect::from_min_max(
                egui::pos2(pipe_x0, pipe_top),
                egui::pos2(pipe_x0 + pipe_w, pipe_bot),
            ),
            2.0,
            Stroke::new(1.2_f32, Color32::from_rgb(120, 140, 180)),
        );

        // Flue mouth opening cutup
        let mouth_h = (cutup * 50.0).clamp(6.0, 30.0);
        let mouth_y = pipe_bot - 14.0 - mouth_h;
        rank_painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(pipe_x0 + 4.0, mouth_y),
                egui::pos2(pipe_x0 + pipe_w - 4.0, mouth_y + mouth_h),
            ),
            1.0,
            Color32::from_rgb(255, 180, 50),
        );

        // Air jet stream line
        let jet_x = pipe_x0 + pipe_w * 0.5;
        rank_painter.line_segment(
            [egui::pos2(jet_x, pipe_bot), egui::pos2(jet_x, mouth_y)],
            Stroke::new(1.8_f32 * toe, Color32::from_rgb(56, 189, 248)),
        );

        // Radiation bars on right
        let bars_x0 = rank_rect.left() + 75.0;
        let bars_w = rank_rect.right() - bars_x0 - 8.0;
        for b in 0..6 {
            let bx = bars_x0 + (b as f32 / 5.0) * (bars_w - 8.0);
            let bh = (28.0 / (b as f32 + 1.0).sqrt() * toe).clamp(4.0, 38.0);
            let by = rank_rect.bottom() - 10.0 - bh;
            rank_painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(bx, by),
                    egui::pos2(bx + 6.0, rank_rect.bottom() - 10.0),
                ),
                1.0,
                Color32::from_rgb(255, 200, 80),
            );
        }

        // Readouts
        rank_painter.text(
            egui::pos2(rank_rect.left() + 4.0, rank_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Cutup: {:.2}", cutup),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 180, 50),
        );
        rank_painter.text(
            egui::pos2(rank_rect.right() - 4.0, rank_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Toe: {:.2}", toe),
            FontId::proportional(8.5),
            Color32::from_rgb(56, 189, 248),
        );

        if rank_resp.hovered() {
            let _ = rank_resp.on_hover_text(format!("Pipe Organ Rank Voicing HUD\nCutup: {:.2} | Toe Hole: {:.2}\n[Drag horizontally: Mouth cutup ratio | Drag vertically: Toe hole aperture]", cutup, toe));
        }
    } else if flags.is_tine_resonator {
        // Electromechanical Tine Resonator & Tremolo Mini Visualizer
        let (tine_resp, tine_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let tine_rect = tine_resp.rect;
        tine_painter.rect_filled(tine_rect, 2.0, Color32::from_rgb(18, 16, 26));

        let mut coupling = state
            .node_param_values
            .get("tonebar_coupling")
            .copied()
            .unwrap_or(0.70);
        let mut stiff = state
            .node_param_values
            .get("beam_stiffness")
            .copied()
            .unwrap_or(0.42);

        if tine_resp.dragged() {
            if let Some(pos) = tine_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - tine_rect.left()) / tine_rect.width()).clamp(0.0, 1.0);
                let norm_y =
                    (1.0 - ((pos.y - tine_rect.top()) / tine_rect.height())).clamp(0.0, 1.0);
                coupling = norm_x;
                stiff = norm_y;

                state
                    .node_param_values
                    .insert("tonebar_coupling".to_string(), coupling);
                state
                    .node_param_values
                    .insert("beam_stiffness".to_string(), stiff);

                if let Some(bus) = param_bus {
                    let pid_cpl = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_stf = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_cpl).is_some() {
                        bus.set(pid_cpl, coupling);
                    }
                    if bus.get(pid_stf).is_some() {
                        bus.set(pid_stf, stiff);
                    }
                }
            }
        }

        // Cantilever tine clamped beam curve
        let beam_x0 = tine_rect.left() + 8.0;
        let beam_w = 60.0;
        let beam_y = tine_rect.center().y;
        // Clamping block
        tine_painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(beam_x0, beam_y - 8.0),
                egui::pos2(beam_x0 + 6.0, beam_y + 8.0),
            ),
            1.0,
            Color32::from_rgb(100, 116, 139),
        );
        let mut prev_beam = None;
        for s in 0..=12 {
            let frac = s as f32 / 12.0;
            let px = beam_x0 + 6.0 + frac * beam_w;
            let deflect = (frac * frac * frac) * 16.0 * (1.0 - 0.4 * stiff);
            let py = beam_y - deflect;
            let pt = egui::pos2(px, py);
            if let Some(prev) = prev_beam {
                tine_painter.line_segment(
                    [prev, pt],
                    Stroke::new(2.0_f32, Color32::from_rgb(255, 183, 3)),
                );
            }
            prev_beam = Some(pt);
        }

        // Tonebar mass
        tine_painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(beam_x0 + 10.0, beam_y + 4.0),
                egui::pos2(beam_x0 + 50.0, beam_y + 12.0),
            ),
            2.0,
            Color32::from_rgb(217, 119, 6),
        );

        // Tremolo Lissajous mini ellipse on right
        let cx = tine_rect.left() + 118.0;
        let cy = tine_rect.top() + 34.0;
        let rx = 24.0 * coupling.clamp(0.2, 1.0);
        let ry = 18.0;
        let mut prev_ell = None;
        for s in 0..=16 {
            let ph = s as f32 / 16.0 * std::f32::consts::TAU;
            let lx = cx + rx * ph.cos();
            let ly = cy + ry * ph.sin();
            let pt = egui::pos2(lx, ly);
            if let Some(prev) = prev_ell {
                tine_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.4_f32, Color32::from_rgb(0, 245, 212)),
                );
            }
            prev_ell = Some(pt);
        }

        // Drag Puck
        let puck_px = beam_x0 + 6.0 + coupling * beam_w;
        let puck_py = beam_y - (coupling * coupling * coupling) * 16.0 * (1.0 - 0.4 * stiff);
        tine_painter.circle_stroke(
            egui::pos2(puck_px, puck_py),
            4.5,
            Stroke::new(1.2_f32, Color32::from_rgb(255, 183, 3)),
        );
        tine_painter.circle_filled(
            egui::pos2(puck_px, puck_py),
            2.0,
            Color32::from_rgb(255, 255, 255),
        );

        // Readouts
        tine_painter.text(
            egui::pos2(tine_rect.left() + 4.0, tine_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Cpl: {:.0}%", coupling * 100.0),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 183, 3),
        );
        tine_painter.text(
            egui::pos2(tine_rect.right() - 4.0, tine_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Stiff: {:.2}", stiff),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 245, 212),
        );

        if tine_resp.hovered() {
            let _ = tine_resp.on_hover_text(format!("Electric Piano Tine Resonator HUD\nCoupling: {:.0}% | Stiffness: {:.2}\n[Drag horizontally: Tonebar coupling | Drag vertically: Beam stiffness]", coupling * 100.0, stiff));
        }
    } else if flags.is_spring_reverb {
        // Spring Reverb Tank Coils & Boing Dispersion Mini Visualizer
        let (sp_resp, sp_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let sp_rect = sp_resp.rect;
        sp_painter.rect_filled(sp_rect, 2.0, Color32::from_rgb(10, 14, 24));

        let mut tension = state
            .node_param_values
            .get("tension_pct")
            .copied()
            .unwrap_or(60.0);
        let mut chirp = state
            .node_param_values
            .get("dispersion_chirp_pct")
            .copied()
            .unwrap_or(65.0);

        if sp_resp.dragged() {
            if let Some(pos) = sp_resp.interact_pointer_pos() {
                let nx = ((pos.x - sp_rect.left()) / sp_rect.width()).clamp(0.05, 0.95);
                let ny = (1.0 - ((pos.y - sp_rect.top()) / sp_rect.height())).clamp(0.05, 0.95);
                tension = nx * 100.0;
                chirp = ny * 100.0;
                state
                    .node_param_values
                    .insert("tension_pct".to_string(), tension);
                state
                    .node_param_values
                    .insert("dispersion_chirp_pct".to_string(), chirp);
                if let Some(bus) = param_bus {
                    let pid_tns = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_tns).is_some() {
                        bus.set(pid_tns, tension);
                    }
                    let pid_chp = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_chp).is_some() {
                        bus.set(pid_chp, chirp);
                    }
                }
            }
        }

        // Draw mini spring coils
        let num_coils = 2;
        let coil_colors = [
            Color32::from_rgb(0, 229, 255),
            Color32::from_rgb(255, 107, 43),
        ];
        for c in 0..num_coils {
            let y_base = sp_rect.top() + 18.0 + c as f32 * 24.0;
            let mut prev_pt = None;
            for s in 0..24 {
                let t = s as f32 / 23.0;
                let px = sp_rect.left() + 8.0 + t * (sp_rect.width() - 16.0);
                let py =
                    y_base + (t * std::f32::consts::PI * 8.0 * (0.5 + tension * 0.005)).sin() * 5.0;
                let pt = egui::pos2(px, py);
                if let Some(prev) = prev_pt {
                    sp_painter.line_segment([prev, pt], Stroke::new(1.4_f32, coil_colors[c % 2]));
                }
                prev_pt = Some(pt);
            }
        }

        // Drag Puck
        let puck_px = sp_rect.left() + (tension / 100.0) * sp_rect.width();
        let puck_py = sp_rect.top() + (1.0 - chirp / 100.0) * sp_rect.height();
        sp_painter.circle_stroke(
            egui::pos2(puck_px, puck_py),
            4.5,
            Stroke::new(1.2_f32, Color32::from_rgb(0, 229, 255)),
        );
        sp_painter.circle_filled(
            egui::pos2(puck_px, puck_py),
            2.0,
            Color32::from_rgb(255, 255, 255),
        );

        // Readouts
        sp_painter.text(
            egui::pos2(sp_rect.left() + 4.0, sp_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Tens: {:.0}%", tension),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );
        sp_painter.text(
            egui::pos2(sp_rect.right() - 4.0, sp_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Boing: {:.0}%", chirp),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 107, 43),
        );

        if sp_resp.hovered() {
            let _ = sp_resp.on_hover_text(format!("Spring Reverb Tank HUD\nTension: {:.0}% | Boing: {:.0}%\n[Drag horizontally: Tension | Drag vertically: Dispersion Chirp]", tension, chirp));
        }
    } else {
        return false;
    }
    true
}

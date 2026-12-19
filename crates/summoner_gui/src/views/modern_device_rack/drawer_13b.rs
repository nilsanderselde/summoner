#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_13b(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_glottal_pulse {
        // Glottal Pulse Mini View
        let (gl_resp, gl_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let gl_rect = gl_resp.rect;
        gl_painter.rect_filled(gl_rect, 2.0, Color32::from_rgb(8, 20, 14));

        let mut open_q = state
            .node_param_values
            .get("open_quotient")
            .or_else(|| state.node_param_values.get("glottal_open_quotient"))
            .copied()
            .unwrap_or(0.60);
        let mut speed_q = state
            .node_param_values
            .get("speed_quotient")
            .or_else(|| state.node_param_values.get("glottal_speed_quotient"))
            .copied()
            .unwrap_or(2.0);
        let ee_score = (1.5 * speed_q / (1.0 + open_q)).clamp(0.1, 2.5);

        if gl_resp.dragged() || gl_resp.clicked() {
            if let Some(pos) = gl_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - gl_rect.left()) / (gl_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - gl_rect.top() - 10.0) / (gl_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                open_q =
                    crate::views::glottal_pulse_view::GlottalPulseView::normalized_to_open_quotient(
                        norm_x,
                    );
                speed_q = crate::views::glottal_pulse_view::GlottalPulseView::normalized_to_speed_quotient(norm_y);
                state
                    .node_param_values
                    .insert("open_quotient".to_string(), open_q);
                state
                    .node_param_values
                    .insert("glottal_open_quotient".to_string(), open_q);
                state
                    .node_param_values
                    .insert("speed_quotient".to_string(), speed_q);
                state
                    .node_param_values
                    .insert("glottal_speed_quotient".to_string(), speed_q);
                if let Some(bus) = param_bus {
                    let pid_oq = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_sq = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_oq).is_some() {
                        bus.set(pid_oq, open_q);
                    }
                    if bus.get(pid_sq).is_some() {
                        bus.set(pid_sq, speed_q);
                    }
                }
            }
        }

        // Mini volume velocity pulse curve
        let num_steps = 16;
        let mut prev_pt = None;
        for s in 0..=num_steps {
            let frac = s as f32 / num_steps as f32;
            let px = gl_rect.left() + 4.0 + frac * (gl_rect.width() - 60.0);
            let ug = if frac < open_q {
                let t_norm = frac / open_q;
                (std::f32::consts::PI * t_norm).sin().powi(2)
            } else {
                0.0
            };
            let py = gl_rect.bottom() - 12.0 - ug * 22.0;
            let pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                gl_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.4_f32, Color32::from_rgb(52, 211, 153)),
                );
            }
            prev_pt = Some(pt);
        }

        // Target puck
        let norm_oq =
            crate::views::glottal_pulse_view::GlottalPulseView::open_quotient_to_normalized(open_q);
        let norm_sq =
            crate::views::glottal_pulse_view::GlottalPulseView::speed_quotient_to_normalized(
                speed_q,
            );
        let puck_x = gl_rect.left() + 4.0 + norm_oq * (gl_rect.width() - 60.0);
        let puck_y = gl_rect.bottom() - 10.0 - norm_sq * (gl_rect.height() - 20.0);
        gl_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(52, 211, 153),
        );
        gl_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        gl_painter.text(
            egui::pos2(gl_rect.right() - 4.0, gl_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "GLOTTAL\nOq {:.2}\nSq {:.2}\nEe {:.2}",
                open_q, speed_q, ee_score
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(52, 211, 153),
        );

        if gl_resp.hovered() {
            let _ = gl_resp.on_hover_text(format!(
                "Physical Modeling Glottal Pulse Flow HUD\nOpen Quotient: {:.2} | Speed Quotient: {:.2}\n[Drag: Open Quot (X) / Speed Quot (Y) Puck]",
                open_q, speed_q
            ));
        }
    } else if flags.is_hammer_strike {
        // Felt Hammer & Plectrum Contact Mini View
        let (hm_resp, hm_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let hm_rect = hm_resp.rect;
        hm_painter.rect_filled(hm_rect, 2.0, Color32::from_rgb(20, 16, 10));

        let mut strike_pos = state
            .node_param_values
            .get("strike_position")
            .or_else(|| state.node_param_values.get("hammer_strike_position"))
            .copied()
            .unwrap_or(0.12);
        let mut strike_vel = state
            .node_param_values
            .get("strike_velocity")
            .or_else(|| state.node_param_values.get("hammer_velocity"))
            .copied()
            .unwrap_or(2.8);
        let f_peak = state
            .node_param_values
            .get("peak_force_n")
            .copied()
            .unwrap_or(145.0);

        if hm_resp.dragged() || hm_resp.clicked() {
            if let Some(pos) = hm_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - hm_rect.left()) / (hm_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - hm_rect.top() - 10.0) / (hm_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                strike_pos = crate::views::hammer_strike_view::HammerStrikeView::normalized_to_strike_position(norm_x);
                strike_vel = crate::views::hammer_strike_view::HammerStrikeView::normalized_to_strike_velocity(norm_y);
                state
                    .node_param_values
                    .insert("strike_position".to_string(), strike_pos);
                state
                    .node_param_values
                    .insert("hammer_strike_position".to_string(), strike_pos);
                state
                    .node_param_values
                    .insert("strike_velocity".to_string(), strike_vel);
                state
                    .node_param_values
                    .insert("hammer_velocity".to_string(), strike_vel);
                if let Some(bus) = param_bus {
                    let pid_pos = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_vel = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_pos).is_some() {
                        bus.set(pid_pos, strike_pos);
                    }
                    if bus.get(pid_vel).is_some() {
                        bus.set(pid_vel, strike_vel);
                    }
                }
            }
        }

        // Force pulse curve mini preview
        let num_steps = 14;
        let mut prev_pt = None;
        for s in 0..=num_steps {
            let frac = s as f32 / num_steps as f32;
            let px = hm_rect.left() + 4.0 + frac * (hm_rect.width() - 60.0);
            let pulse = (std::f32::consts::PI * frac).sin().powf(2.4);
            let py = hm_rect.bottom() - 12.0 - pulse * 22.0;
            let pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                hm_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.3_f32, Color32::from_rgb(251, 191, 36)),
                );
            }
            prev_pt = Some(pt);
        }

        // Target puck
        let norm_pos =
            crate::views::hammer_strike_view::HammerStrikeView::strike_position_to_normalized(
                strike_pos,
            );
        let norm_vel =
            crate::views::hammer_strike_view::HammerStrikeView::strike_velocity_to_normalized(
                strike_vel,
            );
        let puck_x = hm_rect.left() + 4.0 + norm_pos * (hm_rect.width() - 60.0);
        let puck_y = hm_rect.bottom() - 10.0 - norm_vel * (hm_rect.height() - 20.0);
        hm_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(251, 191, 36),
        );
        hm_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        hm_painter.text(
            egui::pos2(hm_rect.right() - 4.0, hm_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "HAMMER\nβ {:.2}\n{:.1}m/s\n{:.0}N Fpk",
                strike_pos, strike_vel, f_peak
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(251, 191, 36),
        );

        if hm_resp.hovered() {
            let _ = hm_resp.on_hover_text(format!(
                "Physical Modeling Felt Hammer Contact HUD\nStrike Pos β: {:.2} | Velocity: {:.1} m/s\n[Drag: Pos (X) / Vel (Y) Puck]",
                strike_pos, strike_vel
            ));
        }
    } else if flags.is_console_emulation {
        // Console Desk Emulation Mini View
        let (cs_resp, cs_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let cs_rect = cs_resp.rect;
        cs_painter.rect_filled(cs_rect, 2.0, Color32::from_rgb(18, 14, 10));

        let mut drive = state
            .node_param_values
            .get("drive_db")
            .or_else(|| state.node_param_values.get("console_drive_db"))
            .copied()
            .unwrap_or(3.5);
        let mut sat = state
            .node_param_values
            .get("transformer_saturation")
            .or_else(|| state.node_param_values.get("console_saturation"))
            .copied()
            .unwrap_or(0.65);
        let thd = state
            .node_param_values
            .get("thd_percentage")
            .copied()
            .unwrap_or(1.25);

        if cs_resp.dragged() || cs_resp.clicked() {
            if let Some(pos) = cs_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - cs_rect.left()) / (cs_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - cs_rect.top() - 10.0) / (cs_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                drive =
                    crate::views::console_emulation_view::ConsoleEmulationView::normalized_to_drive(
                        norm_x,
                    );
                sat = crate::views::console_emulation_view::ConsoleEmulationView::normalized_to_saturation(norm_y);
                state
                    .node_param_values
                    .insert("drive_db".to_string(), drive);
                state
                    .node_param_values
                    .insert("console_drive_db".to_string(), drive);
                state
                    .node_param_values
                    .insert("transformer_saturation".to_string(), sat);
                state
                    .node_param_values
                    .insert("console_saturation".to_string(), sat);
                if let Some(bus) = param_bus {
                    let pid_drv = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_sat = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_drv).is_some() {
                        bus.set(pid_drv, drive);
                    }
                    if bus.get(pid_sat).is_some() {
                        bus.set(pid_sat, sat);
                    }
                }
            }
        }

        // Saturation transfer curve mini preview
        let num_steps = 14;
        let mut prev_pt = None;
        let gain = 10.0f32.powf(drive / 20.0);
        for s in 0..=num_steps {
            let frac = s as f32 / num_steps as f32;
            let vin = (frac - 0.5) * 3.0;
            let vout = (vin * gain * (0.7 + sat * 0.6)).tanh();
            let px = cs_rect.left() + 4.0 + frac * (cs_rect.width() - 60.0);
            let py = cs_rect.center().y - vout * 16.0;
            let pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                cs_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.3_f32, Color32::from_rgb(249, 115, 22)),
                );
            }
            prev_pt = Some(pt);
        }

        // Target puck
        let norm_drv =
            crate::views::console_emulation_view::ConsoleEmulationView::drive_to_normalized(drive);
        let norm_sat =
            crate::views::console_emulation_view::ConsoleEmulationView::saturation_to_normalized(
                sat,
            );
        let puck_x = cs_rect.left() + 4.0 + norm_drv * (cs_rect.width() - 60.0);
        let puck_y = cs_rect.bottom() - 10.0 - norm_sat * (cs_rect.height() - 20.0);
        cs_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(249, 115, 22),
        );
        cs_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        cs_painter.text(
            egui::pos2(cs_rect.right() - 4.0, cs_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("DESK\n{:.1}dB Drv\n{:.2} Sat\n{:.1}% THD", drive, sat, thd),
            FontId::proportional(7.5),
            Color32::from_rgb(249, 115, 22),
        );

        if cs_resp.hovered() {
            let _ = cs_resp.on_hover_text(format!(
                "Analog Console Desk Emulation HUD\nDrive: {:.1} dB | Saturation: {:.2}\n[Drag: Drive (X) / Sat (Y) Puck]",
                drive, sat
            ));
        }
    } else if flags.is_biwa_sawari {
        // Japanese Satsuma Biwa Silk String & Sawari Buzz Mini View
        let (bw_resp, bw_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let bw_rect = bw_resp.rect;
        bw_painter.rect_filled(bw_rect, 2.0, Color32::from_rgb(18, 14, 10));

        let mut bachi_vel = state
            .node_param_values
            .get("bachi_plectrum_velocity")
            .or_else(|| state.node_param_values.get("biwa_bachi_velocity"))
            .copied()
            .unwrap_or(0.85);
        let mut sawari_gap = state
            .node_param_values
            .get("sawari_buzz_clearance")
            .or_else(|| state.node_param_values.get("biwa_sawari_clearance"))
            .copied()
            .unwrap_or(0.40);

        if bw_resp.dragged() || bw_resp.clicked() {
            if let Some(pos) = bw_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - bw_rect.left()) / (bw_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - bw_rect.top() - 10.0) / (bw_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                bachi_vel =
                    crate::views::biwa_sawari_view::BiwaSawariView::normalized_to_bachi_velocity(
                        norm_x,
                    );
                sawari_gap =
                    crate::views::biwa_sawari_view::BiwaSawariView::normalized_to_sawari_clearance(
                        norm_y,
                    );
                state
                    .node_param_values
                    .insert("bachi_plectrum_velocity".to_string(), bachi_vel);
                state
                    .node_param_values
                    .insert("biwa_bachi_velocity".to_string(), bachi_vel);
                state
                    .node_param_values
                    .insert("sawari_buzz_clearance".to_string(), sawari_gap);
                state
                    .node_param_values
                    .insert("biwa_sawari_clearance".to_string(), sawari_gap);
                if let Some(bus) = param_bus {
                    let pid_vel = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_gap = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_vel).is_some() {
                        bus.set(pid_vel, bachi_vel);
                    }
                    if bus.get(pid_gap).is_some() {
                        bus.set(pid_gap, sawari_gap);
                    }
                }
            }
        }

        // String deflection wave mini preview
        let num_steps = 16;
        let mut prev_pt = None;
        let barrier_norm = sawari_gap / 2.0;
        for s in 0..=num_steps {
            let frac = s as f32 / num_steps as f32;
            let phase = frac * std::f32::consts::TAU;
            let mut wave = bachi_vel * (phase.sin() + 0.35 * (2.0 * phase).sin());
            if wave < -barrier_norm {
                wave = -barrier_norm + (barrier_norm + wave).abs() * 0.5;
            }
            let px = bw_rect.left() + 4.0 + frac * (bw_rect.width() - 60.0);
            let py = bw_rect.center().y - wave * 16.0;
            let pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                bw_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.3_f32, Color32::from_rgb(245, 158, 11)),
                );
            }
            prev_pt = Some(pt);
        }

        // Target puck
        let norm_vel =
            crate::views::biwa_sawari_view::BiwaSawariView::bachi_velocity_to_normalized(bachi_vel);
        let norm_gap =
            crate::views::biwa_sawari_view::BiwaSawariView::sawari_clearance_to_normalized(
                sawari_gap,
            );
        let puck_x = bw_rect.left() + 4.0 + norm_vel * (bw_rect.width() - 60.0);
        let puck_y = bw_rect.bottom() - 10.0 - norm_gap * (bw_rect.height() - 20.0);
        bw_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(245, 158, 11),
        );
        bw_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        bw_painter.text(
            egui::pos2(bw_rect.right() - 4.0, bw_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("BIWA\n{:.2} Vel\n{:.2}mm Gap", bachi_vel, sawari_gap),
            FontId::proportional(7.5),
            Color32::from_rgb(245, 158, 11),
        );

        if bw_resp.hovered() {
            let _ = bw_resp.on_hover_text(format!(
                "Japanese Satsuma Biwa Silk String & Sawari Buzz HUD\nBachi Velocity: {:.2} | Sawari Gap: {:.2} mm\n[Drag: Velocity (X) / Clearance (Y) Puck]",
                bachi_vel, sawari_gap
            ));
        }
    } else if flags.is_schottky_wavefolder {
        // Discrete Schottky Diode Wavefolder Mini View
        let (sf_resp, sf_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let sf_rect = sf_resp.rect;
        sf_painter.rect_filled(sf_rect, 2.0, Color32::from_rgb(20, 10, 10));

        let mut drive = state
            .node_param_values
            .get("input_drive_gain")
            .or_else(|| state.node_param_values.get("schottky_drive_db"))
            .copied()
            .unwrap_or(18.0);
        let mut bias = state
            .node_param_values
            .get("fold_symmetry_bias")
            .or_else(|| state.node_param_values.get("schottky_bias"))
            .copied()
            .unwrap_or(0.0);

        if sf_resp.dragged() || sf_resp.clicked() {
            if let Some(pos) = sf_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - sf_rect.left()) / (sf_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - sf_rect.top() - 10.0) / (sf_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                drive = crate::views::schottky_wavefolder_view::SchottkyWavefolderView::normalized_to_drive(norm_x);
                bias = crate::views::schottky_wavefolder_view::SchottkyWavefolderView::normalized_to_bias(norm_y);
                state
                    .node_param_values
                    .insert("input_drive_gain".to_string(), drive);
                state
                    .node_param_values
                    .insert("schottky_drive_db".to_string(), drive);
                state
                    .node_param_values
                    .insert("fold_symmetry_bias".to_string(), bias);
                state
                    .node_param_values
                    .insert("schottky_bias".to_string(), bias);
                if let Some(bus) = param_bus {
                    let pid_drv = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_bias = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_drv).is_some() {
                        bus.set(pid_drv, drive);
                    }
                    if bus.get(pid_bias).is_some() {
                        bus.set(pid_bias, bias);
                    }
                }
            }
        }

        // Folded transfer curve mini preview
        let num_steps = 16;
        let mut prev_pt = None;
        let drive_lin = 10.0f32.powf(drive / 20.0);
        for s in 0..=num_steps {
            let frac = s as f32 / num_steps as f32;
            let vin = (frac - 0.5) * 3.0 + bias * 0.45;
            let vout = (vin * drive_lin * 0.5 * std::f32::consts::FRAC_PI_2).sin();
            let px = sf_rect.left() + 4.0 + frac * (sf_rect.width() - 60.0);
            let py = sf_rect.center().y - vout * 16.0;
            let pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                sf_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.3_f32, Color32::from_rgb(239, 68, 68)),
                );
            }
            prev_pt = Some(pt);
        }

        // Target puck
        let norm_drv =
            crate::views::schottky_wavefolder_view::SchottkyWavefolderView::drive_to_normalized(
                drive,
            );
        let norm_bias =
            crate::views::schottky_wavefolder_view::SchottkyWavefolderView::bias_to_normalized(
                bias,
            );
        let puck_x = sf_rect.left() + 4.0 + norm_drv * (sf_rect.width() - 60.0);
        let puck_y = sf_rect.bottom() - 10.0 - norm_bias * (sf_rect.height() - 20.0);
        sf_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(239, 68, 68),
        );
        sf_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        sf_painter.text(
            egui::pos2(sf_rect.right() - 4.0, sf_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("FOLD\n{:.1}dB Drv\n{:.2} Bias", drive, bias),
            FontId::proportional(7.5),
            Color32::from_rgb(239, 68, 68),
        );

        if sf_resp.hovered() {
            let _ = sf_resp.on_hover_text(format!(
                "Discrete Schottky Diode Wavefolder HUD\nDrive: {:.1} dB | Symmetry Bias: {:.2}\n[Drag: Drive (X) / Bias (Y) Puck]",
                drive, bias
            ));
        }
    } else if flags.is_windchest_reservoir {
        // Organ Windchest Aerodynamics Mini View
        let (wc_resp, wc_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let wc_rect = wc_resp.rect;
        wc_painter.rect_filled(wc_rect, 2.0, Color32::from_rgb(10, 20, 26));

        let mut pres = state
            .node_param_values
            .get("nominal_pressure_mmh2o")
            .or_else(|| state.node_param_values.get("windchest_pressure"))
            .copied()
            .unwrap_or(68.0);
        let mut sag = state
            .node_param_values
            .get("sag_coefficient")
            .or_else(|| state.node_param_values.get("windchest_sag"))
            .copied()
            .unwrap_or(0.012);

        if wc_resp.dragged() || wc_resp.clicked() {
            if let Some(pos) = wc_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - wc_rect.left()) / (wc_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - wc_rect.top() - 10.0) / (wc_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                pres = crate::views::windchest_reservoir_view::WindchestReservoirView::normalized_to_pressure(norm_x);
                sag = crate::views::windchest_reservoir_view::WindchestReservoirView::normalized_to_sag(norm_y);
                state
                    .node_param_values
                    .insert("nominal_pressure_mmh2o".to_string(), pres);
                state
                    .node_param_values
                    .insert("windchest_pressure".to_string(), pres);
                state
                    .node_param_values
                    .insert("sag_coefficient".to_string(), sag);
                state
                    .node_param_values
                    .insert("windchest_sag".to_string(), sag);
                if let Some(bus) = param_bus {
                    let pid_pres = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_sag = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_pres).is_some() {
                        bus.set(pid_pres, pres);
                    }
                    if bus.get(pid_sag).is_some() {
                        bus.set(pid_sag, sag);
                    }
                }
            }
        }

        // Dynamic pressure envelope mini preview
        let num_steps = 16;
        let mut prev_pt = None;
        for s in 0..=num_steps {
            let frac = s as f32 / num_steps as f32;
            let sag_drop = (sag * 15.0) * (1.0 - (-frac * 4.0).exp());
            let p_norm = ((1.0 - sag_drop) * (pres / 160.0)).clamp(0.1, 1.0);
            let px = wc_rect.left() + 4.0 + frac * (wc_rect.width() - 60.0);
            let py = wc_rect.bottom() - 10.0 - p_norm * (wc_rect.height() - 20.0);
            let pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                wc_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.3_f32, Color32::from_rgb(6, 182, 212)),
                );
            }
            prev_pt = Some(pt);
        }

        // Target puck
        let norm_pres =
            crate::views::windchest_reservoir_view::WindchestReservoirView::pressure_to_normalized(
                pres,
            );
        let norm_sag =
            crate::views::windchest_reservoir_view::WindchestReservoirView::sag_to_normalized(sag);
        let puck_x = wc_rect.left() + 4.0 + norm_pres * (wc_rect.width() - 60.0);
        let puck_y = wc_rect.bottom() - 10.0 - norm_sag * (wc_rect.height() - 20.0);
        wc_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(6, 182, 212),
        );
        wc_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        wc_painter.text(
            egui::pos2(wc_rect.right() - 4.0, wc_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("WIND\n{:.0} mmH2O\n{:.3} Sag", pres, sag),
            FontId::proportional(7.5),
            Color32::from_rgb(6, 182, 212),
        );

        if wc_resp.hovered() {
            let _ = wc_resp.on_hover_text(format!(
                "Pipe Organ Windchest HUD\nPressure: {:.1} mmH2O | Sag Coeff: {:.4}\n[Drag: Pressure (X) / Sag (Y) Puck]",
                pres, sag
            ));
        }
    } else {
        return false;
    }
    true
}

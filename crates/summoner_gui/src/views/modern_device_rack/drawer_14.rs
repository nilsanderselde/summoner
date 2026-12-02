#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_14(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_tape_stop_glitch {
        // Vinyl Turntable Tape Stop & Stutter Mini View
        let (ts_resp, ts_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let ts_rect = ts_resp.rect;
        ts_painter.rect_filled(ts_rect, 2.0, Color32::from_rgb(26, 16, 8));

        let mut brake_ms = state
            .node_param_values
            .get("brake_duration_ms")
            .or_else(|| state.node_param_values.get("tape_stop_ms"))
            .copied()
            .unwrap_or(650.0);
        let mut div = state
            .node_param_values
            .get("stutter_division")
            .or_else(|| state.node_param_values.get("stutter_div"))
            .copied()
            .unwrap_or(16.0);

        if ts_resp.dragged() || ts_resp.clicked() {
            if let Some(pos) = ts_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - ts_rect.left()) / (ts_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - ts_rect.top() - 10.0) / (ts_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                brake_ms =
                    crate::views::tape_stop_glitch_view::TapeStopGlitchView::normalized_to_brake(
                        norm_x,
                    );
                div =
                    crate::views::tape_stop_glitch_view::TapeStopGlitchView::normalized_to_division(
                        norm_y,
                    );
                state
                    .node_param_values
                    .insert("brake_duration_ms".to_string(), brake_ms);
                state
                    .node_param_values
                    .insert("tape_stop_ms".to_string(), brake_ms);
                state
                    .node_param_values
                    .insert("stutter_division".to_string(), div);
                state
                    .node_param_values
                    .insert("stutter_div".to_string(), div);
                if let Some(bus) = param_bus {
                    let pid_brk = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_div = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 2,
                    );
                    if bus.get(pid_brk).is_some() {
                        bus.set(pid_brk, brake_ms);
                    }
                    if bus.get(pid_div).is_some() {
                        bus.set(pid_div, div);
                    }
                }
            }
        }

        // Deceleration curve mini preview
        let num_steps = 16;
        let mut prev_pt = None;
        for s in 0..=num_steps {
            let frac = s as f32 / num_steps as f32;
            let v_curve = (1.0 - frac).max(0.0).powf(1.8);
            let px = ts_rect.left() + 4.0 + frac * (ts_rect.width() - 60.0);
            let py = ts_rect.bottom() - 10.0 - v_curve * (ts_rect.height() - 20.0);
            let pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                ts_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.3_f32, Color32::from_rgb(245, 158, 11)),
                );
            }
            prev_pt = Some(pt);
        }

        // Target puck
        let norm_brk =
            crate::views::tape_stop_glitch_view::TapeStopGlitchView::brake_to_normalized(brake_ms);
        let norm_div =
            crate::views::tape_stop_glitch_view::TapeStopGlitchView::division_to_normalized(div);
        let puck_x = ts_rect.left() + 4.0 + norm_brk * (ts_rect.width() - 60.0);
        let puck_y = ts_rect.bottom() - 10.0 - norm_div * (ts_rect.height() - 20.0);
        ts_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(245, 158, 11),
        );
        ts_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        ts_painter.text(
            egui::pos2(ts_rect.right() - 4.0, ts_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("BRAKE\n{:.0} ms\n1/{:.0} Div", brake_ms, div),
            FontId::proportional(7.5),
            Color32::from_rgb(245, 158, 11),
        );

        if ts_resp.hovered() {
            let _ = ts_resp.on_hover_text(format!(
                "Vinyl Turntable Tape Stop & Stutter HUD\nBrake Duration: {:.0} ms | Division: 1/{:.0}\n[Drag: Brake (X) / Stutter (Y) Puck]",
                brake_ms, div
            ));
        }
    } else if flags.is_quantum_bloch_sphere {
        // Quantum Bloch Sphere Mini View
        let (q_resp, q_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let q_rect = q_resp.rect;
        q_painter.rect_filled(q_rect, 2.0, Color32::from_rgb(6, 10, 20));

        let mut alpha = state
            .node_param_values
            .get("alpha_prob")
            .or_else(|| state.node_param_values.get("quantum_alpha"))
            .copied()
            .unwrap_or(0.50);
        let mut phase = state
            .node_param_values
            .get("relative_phase_rad")
            .or_else(|| state.node_param_values.get("quantum_phase"))
            .copied()
            .unwrap_or(0.0);

        if q_resp.dragged() || q_resp.clicked() {
            if let Some(pos) = q_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - q_rect.left() - 4.0) / (q_rect.width() - 60.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - q_rect.top() - 10.0) / (q_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                alpha = crate::views::quantum_bloch_sphere_view::QuantumBlochSphereView::normalized_to_alpha_prob(norm_x);
                phase = crate::views::quantum_bloch_sphere_view::QuantumBlochSphereView::normalized_to_phase(norm_y);
                state
                    .node_param_values
                    .insert("alpha_prob".to_string(), alpha);
                state
                    .node_param_values
                    .insert("quantum_alpha".to_string(), alpha);
                state
                    .node_param_values
                    .insert("relative_phase_rad".to_string(), phase);
                state
                    .node_param_values
                    .insert("quantum_phase".to_string(), phase);
                if let Some(bus) = param_bus {
                    let pid_alpha = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_phase = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_alpha).is_some() {
                        bus.set(pid_alpha, alpha);
                    }
                    if bus.get(pid_phase).is_some() {
                        bus.set(pid_phase, phase);
                    }
                }
            }
        }

        // Draw Bloch circle and equator
        let center = egui::pos2(q_rect.left() + 48.0, q_rect.center().y);
        q_painter.circle_stroke(
            center,
            24.0,
            Stroke::new(1.0_f32, Color32::from_rgb(51, 65, 85)),
        );
        q_painter.line_segment(
            [
                egui::pos2(center.x - 24.0, center.y),
                egui::pos2(center.x + 24.0, center.y),
            ],
            Stroke::new(0.8_f32, Color32::from_rgb(71, 85, 105)),
        );

        // Target puck
        let norm_a = crate::views::quantum_bloch_sphere_view::QuantumBlochSphereView::alpha_prob_to_normalized(alpha);
        let norm_p =
            crate::views::quantum_bloch_sphere_view::QuantumBlochSphereView::phase_to_normalized(
                phase,
            );
        let puck_x = q_rect.left() + 4.0 + norm_a * (q_rect.width() - 60.0);
        let puck_y = q_rect.bottom() - 10.0 - norm_p * (q_rect.height() - 20.0);
        q_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(168, 85, 247),
        );
        q_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        q_painter.text(
            egui::pos2(q_rect.right() - 4.0, q_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("QUBIT\n|α|² {:.0}%\nϕ {:.1} rad", alpha * 100.0, phase),
            FontId::proportional(7.5),
            Color32::from_rgb(168, 85, 247),
        );

        if q_resp.hovered() {
            let _ = q_resp.on_hover_text(format!(
                "Quantum Bloch Sphere HUD\n|α|² (|0⟩): {:.1}% | Phase ϕ: {:.2} rad\n[Drag: Superposition (X) / Phase (Y) Puck]",
                alpha * 100.0, phase
            ));
        }
    } else if flags.is_chaotic_attractor {
        // Chaotic Attractor Mini View
        let (ch_resp, ch_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let ch_rect = ch_resp.rect;
        ch_painter.rect_filled(ch_rect, 2.0, Color32::from_rgb(16, 12, 6));

        let mut rho = state
            .node_param_values
            .get("rayleigh_rho")
            .or_else(|| state.node_param_values.get("attractor_rho"))
            .copied()
            .unwrap_or(28.0);
        let mut sigma = state
            .node_param_values
            .get("prandtl_sigma")
            .or_else(|| state.node_param_values.get("attractor_sigma"))
            .copied()
            .unwrap_or(10.0);

        if ch_resp.dragged() || ch_resp.clicked() {
            if let Some(pos) = ch_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - ch_rect.left() - 4.0) / (ch_rect.width() - 60.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - ch_rect.top() - 10.0) / (ch_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                rho = crate::views::chaotic_attractor_view::ChaoticAttractorView::normalized_to_rho(
                    norm_x,
                );
                sigma =
                    crate::views::chaotic_attractor_view::ChaoticAttractorView::normalized_to_sigma(
                        norm_y,
                    );
                state
                    .node_param_values
                    .insert("rayleigh_rho".to_string(), rho);
                state
                    .node_param_values
                    .insert("attractor_rho".to_string(), rho);
                state
                    .node_param_values
                    .insert("prandtl_sigma".to_string(), sigma);
                state
                    .node_param_values
                    .insert("attractor_sigma".to_string(), sigma);
                if let Some(bus) = param_bus {
                    let pid_rho = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_sigma = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_rho).is_some() {
                        bus.set(pid_rho, rho);
                    }
                    if bus.get(pid_sigma).is_some() {
                        bus.set(pid_sigma, sigma);
                    }
                }
            }
        }

        // Draw butterfly trajectory ribbon outline
        let center_x = ch_rect.left() + 45.0;
        let bottom_y = ch_rect.bottom() - 8.0;
        for i in 0..16 {
            let t = (i as f32) / 15.0;
            let bx = (t * std::f32::consts::TAU).sin() * 20.0;
            let bz = (t * std::f32::consts::TAU * 2.0).cos() * 18.0 + 20.0;
            ch_painter.circle_filled(
                egui::pos2(center_x + bx, bottom_y - bz),
                1.0,
                Color32::from_rgb(234, 179, 8),
            );
        }

        // Target puck
        let norm_rho =
            crate::views::chaotic_attractor_view::ChaoticAttractorView::rho_to_normalized(rho);
        let norm_sig =
            crate::views::chaotic_attractor_view::ChaoticAttractorView::sigma_to_normalized(sigma);
        let puck_x = ch_rect.left() + 4.0 + norm_rho * (ch_rect.width() - 60.0);
        let puck_y = ch_rect.bottom() - 10.0 - norm_sig * (ch_rect.height() - 20.0);
        ch_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(234, 179, 8),
        );
        ch_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        ch_painter.text(
            egui::pos2(ch_rect.right() - 4.0, ch_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("CHAOS\nρ {:.1}\nσ {:.1}", rho, sigma),
            FontId::proportional(7.5),
            Color32::from_rgb(234, 179, 8),
        );

        if ch_resp.hovered() {
            let _ = ch_resp.on_hover_text(format!(
                "Chaotic Strange Attractor HUD\nRayleigh Drive ρ: {:.1} | Prandtl Dissipation σ: {:.1}\n[Drag: Drive (X) / Dissipation (Y) Puck]",
                rho, sigma
            ));
        }
    } else if flags.is_spectrogram_art {
        // Visual Spectrogram Art Mini View
        let (sp_resp, sp_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let sp_rect = sp_resp.rect;
        sp_painter.rect_filled(sp_rect, 2.0, Color32::from_rgb(8, 12, 22));

        let mut playhead = state
            .node_param_values
            .get("playhead_pos")
            .or_else(|| state.node_param_values.get("spectrogram_playhead"))
            .copied()
            .unwrap_or(0.25);
        let mut density = state
            .node_param_values
            .get("spectral_density")
            .or_else(|| state.node_param_values.get("spectrogram_density"))
            .copied()
            .unwrap_or(128.0);

        if sp_resp.dragged() || sp_resp.clicked() {
            if let Some(pos) = sp_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - sp_rect.left() - 4.0) / (sp_rect.width() - 60.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - sp_rect.top() - 10.0) / (sp_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                playhead =
                    crate::views::spectrogram_art_view::SpectrogramArtView::normalized_to_playhead(
                        norm_x,
                    );
                density =
                    crate::views::spectrogram_art_view::SpectrogramArtView::normalized_to_density(
                        norm_y,
                    ) as f32;
                state
                    .node_param_values
                    .insert("playhead_pos".to_string(), playhead);
                state
                    .node_param_values
                    .insert("spectrogram_playhead".to_string(), playhead);
                state
                    .node_param_values
                    .insert("spectral_density".to_string(), density);
                state
                    .node_param_values
                    .insert("spectrogram_density".to_string(), density);
                if let Some(bus) = param_bus {
                    let pid_playhead = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_density = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_playhead).is_some() {
                        bus.set(pid_playhead, playhead);
                    }
                    if bus.get(pid_density).is_some() {
                        bus.set(pid_density, density);
                    }
                }
            }
        }

        // Draw raster scan lines preview
        for i in 0..8 {
            let y = sp_rect.top() + 8.0 + i as f32 * 6.5;
            sp_painter.line_segment(
                [
                    egui::pos2(sp_rect.left() + 4.0, y),
                    egui::pos2(sp_rect.left() + 94.0, y),
                ],
                Stroke::new(0.8_f32, Color32::from_rgb(15, 35, 45)),
            );
        }

        // Scanning playhead line
        let norm_p = crate::views::spectrogram_art_view::SpectrogramArtView::playhead_to_normalized(
            playhead,
        );
        let norm_d = crate::views::spectrogram_art_view::SpectrogramArtView::density_to_normalized(
            density as usize,
        );
        let pl_x = sp_rect.left() + 4.0 + norm_p * (sp_rect.width() - 60.0);
        sp_painter.line_segment(
            [
                egui::pos2(pl_x, sp_rect.top() + 6.0),
                egui::pos2(pl_x, sp_rect.bottom() - 6.0),
            ],
            Stroke::new(1.2_f32, Color32::from_rgb(45, 212, 191)),
        );

        // Target puck
        let puck_y = sp_rect.bottom() - 10.0 - norm_d * (sp_rect.height() - 20.0);
        sp_painter.circle_filled(
            egui::pos2(pl_x, puck_y),
            4.0,
            Color32::from_rgb(20, 184, 166),
        );
        sp_painter.circle_stroke(
            egui::pos2(pl_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        sp_painter.text(
            egui::pos2(sp_rect.right() - 4.0, sp_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "SPECTRO\nPos {:.0}%\nBands {:.0}",
                playhead * 100.0,
                density
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(45, 212, 191),
        );

        if sp_resp.hovered() {
            let _ = sp_resp.on_hover_text(format!(
                "Visual Spectrogram Art HUD\nPlayhead: {:.1}% | Bands: {:.0}\n[Drag: Playhead (X) / Density (Y) Puck]",
                playhead * 100.0, density
            ));
        }
    } else if flags.is_bci_eeg_decoder {
        // BCI EEG Decoder Mini View
        let (bci_resp, bci_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let bci_rect = bci_resp.rect;
        bci_painter.rect_filled(bci_rect, 2.0, Color32::from_rgb(10, 16, 26));

        let mut alpha = state
            .node_param_values
            .get("alpha_power")
            .or_else(|| state.node_param_values.get("bci_alpha"))
            .copied()
            .unwrap_or(0.85);
        let mut beta = state
            .node_param_values
            .get("beta_power")
            .or_else(|| state.node_param_values.get("bci_beta"))
            .copied()
            .unwrap_or(0.20);

        if bci_resp.dragged() || bci_resp.clicked() {
            if let Some(pos) = bci_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - bci_rect.left() - 4.0) / (bci_rect.width() - 60.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - bci_rect.top() - 10.0) / (bci_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                alpha = crate::views::bci_eeg_decoder_view::BciEegDecoderView::normalized_to_alpha(
                    norm_x,
                );
                beta = crate::views::bci_eeg_decoder_view::BciEegDecoderView::normalized_to_beta(
                    norm_y,
                );
                state
                    .node_param_values
                    .insert("alpha_power".to_string(), alpha);
                state
                    .node_param_values
                    .insert("bci_alpha".to_string(), alpha);
                state
                    .node_param_values
                    .insert("beta_power".to_string(), beta);
                state.node_param_values.insert("bci_beta".to_string(), beta);
                if let Some(bus) = param_bus {
                    let pid_alpha = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_beta = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_alpha).is_some() {
                        bus.set(pid_alpha, alpha);
                    }
                    if bus.get(pid_beta).is_some() {
                        bus.set(pid_beta, beta);
                    }
                }
            }
        }

        // Draw 5 mini-band levels
        let mini_bands = [
            (0.25, Color32::from_rgb(6, 182, 212)),
            (0.50, Color32::from_rgb(20, 184, 166)),
            (alpha, Color32::from_rgb(34, 197, 94)),
            (beta, Color32::from_rgb(245, 158, 11)),
            (0.15, Color32::from_rgb(168, 85, 247)),
        ];
        for (idx, (pwr, col)) in mini_bands.iter().enumerate() {
            let bx = bci_rect.left() + 6.0 + idx as f32 * 17.0;
            let bar_h = (pwr.clamp(0.0, 1.0) * 44.0).max(2.0);
            bci_painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(bx, bci_rect.bottom() - 10.0 - bar_h),
                    Vec2::new(12.0, bar_h),
                ),
                1.0,
                *col,
            );
        }

        // Target puck
        let norm_a =
            crate::views::bci_eeg_decoder_view::BciEegDecoderView::alpha_to_normalized(alpha);
        let norm_b =
            crate::views::bci_eeg_decoder_view::BciEegDecoderView::beta_to_normalized(beta);
        let puck_x = bci_rect.left() + 4.0 + norm_a * (bci_rect.width() - 60.0);
        let puck_y = bci_rect.bottom() - 10.0 - norm_b * (bci_rect.height() - 20.0);
        bci_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(16, 185, 129),
        );
        bci_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        bci_painter.text(
            egui::pos2(bci_rect.right() - 4.0, bci_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("BCI EEG\nα {:.0}%\nβ {:.0}%", alpha * 100.0, beta * 100.0),
            FontId::proportional(7.5),
            Color32::from_rgb(34, 197, 94),
        );

        if bci_resp.hovered() {
            let _ = bci_resp.on_hover_text(format!(
                "10-20 BCI EEG Brainwave Decoder HUD\nAlpha Power: {:.0}% | Beta Focus: {:.0}%\n[Drag: Alpha (X) / Beta (Y) Puck]",
                alpha * 100.0, beta * 100.0
            ));
        }
    } else if flags.is_ring_mod {
        // Ring Modulator Mini View
        let (rm_resp, rm_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let rm_rect = rm_resp.rect;
        rm_painter.rect_filled(rm_rect, 2.0, Color32::from_rgb(24, 14, 8));

        let mut freq = state
            .node_param_values
            .get("carrier_freq_hz")
            .or_else(|| state.node_param_values.get("carrier_freq"))
            .copied()
            .unwrap_or(30.0);
        let mut depth = state
            .node_param_values
            .get("mod_depth")
            .or_else(|| state.node_param_values.get("ring_depth"))
            .copied()
            .unwrap_or(1.0);

        if rm_resp.dragged() || rm_resp.clicked() {
            if let Some(pos) = rm_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - rm_rect.left() - 4.0) / (rm_rect.width() - 60.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - rm_rect.top() - 10.0) / (rm_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                freq = crate::views::ring_mod_view::RingModulatorView::normalized_to_freq(norm_x);
                depth = crate::views::ring_mod_view::RingModulatorView::normalized_to_depth(norm_y);
                state
                    .node_param_values
                    .insert("carrier_freq_hz".to_string(), freq);
                state
                    .node_param_values
                    .insert("carrier_freq".to_string(), freq);
                state
                    .node_param_values
                    .insert("mod_depth".to_string(), depth);
                state
                    .node_param_values
                    .insert("ring_depth".to_string(), depth);
                if let Some(bus) = param_bus {
                    let pid_freq = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_depth = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_freq).is_some() {
                        bus.set(pid_freq, freq);
                    }
                    if bus.get(pid_depth).is_some() {
                        bus.set(pid_depth, depth);
                    }
                }
            }
        }

        // Draw carrier waveform preview curve
        for i in 0..16 {
            let frac1 = i as f32 / 16.0;
            let frac2 = (i + 1) as f32 / 16.0;
            let v1 = (frac1 * std::f32::consts::TAU * 2.0).sin();
            let v2 = (frac2 * std::f32::consts::TAU * 2.0).sin();
            let p1 = egui::pos2(
                rm_rect.left() + 6.0 + frac1 * (rm_rect.width() - 65.0),
                rm_rect.center().y - v1 * 18.0,
            );
            let p2 = egui::pos2(
                rm_rect.left() + 6.0 + frac2 * (rm_rect.width() - 65.0),
                rm_rect.center().y - v2 * 18.0,
            );
            rm_painter.line_segment(
                [p1, p2],
                Stroke::new(1.0_f32, Color32::from_rgb(234, 88, 12)),
            );
        }

        // Target puck
        let norm_f = crate::views::ring_mod_view::RingModulatorView::freq_to_normalized(freq);
        let norm_d = crate::views::ring_mod_view::RingModulatorView::depth_to_normalized(depth);
        let puck_x = rm_rect.left() + 4.0 + norm_f * (rm_rect.width() - 60.0);
        let puck_y = rm_rect.bottom() - 10.0 - norm_d * (rm_rect.height() - 20.0);
        rm_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(251, 146, 60),
        );
        rm_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        rm_painter.text(
            egui::pos2(rm_rect.right() - 4.0, rm_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("RING MOD\n{:.0} Hz\n{:.0}%", freq, depth * 100.0),
            FontId::proportional(7.5),
            Color32::from_rgb(251, 146, 60),
        );

        if rm_resp.hovered() {
            let _ = rm_resp.on_hover_text(format!(
                "Analog Diode-Ring Modulator HUD\nCarrier: {:.1} Hz | Depth: {:.0}%\n[Drag: Freq (X) / Depth (Y) Puck]",
                freq, depth * 100.0
            ));
        }
    } else if flags.is_dither_quantizer {
        // Dither Quantizer Mini View
        let (dq_resp, dq_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let dq_rect = dq_resp.rect;
        dq_painter.rect_filled(dq_rect, 2.0, Color32::from_rgb(8, 18, 30));

        let mut bits = state
            .node_param_values
            .get("bit_depth")
            .or_else(|| state.node_param_values.get("dither_bits"))
            .copied()
            .unwrap_or(16.0);
        let mut shaping = state
            .node_param_values
            .get("shaping_intensity")
            .or_else(|| state.node_param_values.get("dither_shaping"))
            .copied()
            .unwrap_or(1.0);

        if dq_resp.dragged() || dq_resp.clicked() {
            if let Some(pos) = dq_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - dq_rect.left() - 4.0) / (dq_rect.width() - 60.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - dq_rect.top() - 10.0) / (dq_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                bits = crate::views::dither_quantizer_view::DitherQuantizerView::normalized_to_bit_depth(norm_x) as f32;
                shaping =
                    crate::views::dither_quantizer_view::DitherQuantizerView::normalized_to_shaping(
                        norm_y,
                    );
                state
                    .node_param_values
                    .insert("bit_depth".to_string(), bits);
                state
                    .node_param_values
                    .insert("dither_bits".to_string(), bits);
                state
                    .node_param_values
                    .insert("shaping_intensity".to_string(), shaping);
                state
                    .node_param_values
                    .insert("dither_shaping".to_string(), shaping);
                if let Some(bus) = param_bus {
                    let pid_bits = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_shaping = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_bits).is_some() {
                        bus.set(pid_bits, bits);
                    }
                    if bus.get(pid_shaping).is_some() {
                        bus.set(pid_shaping, shaping);
                    }
                }
            }
        }

        // Draw staircase / noise floor contour
        for i in 0..8 {
            let step_x = dq_rect.left() + 6.0 + i as f32 * 11.5;
            let step_y = dq_rect.bottom() - 10.0 - (i as f32 / 7.0) * 44.0;
            dq_painter.rect_filled(
                egui::Rect::from_min_size(egui::pos2(step_x, step_y), Vec2::new(10.0, 4.0)),
                1.0,
                Color32::from_rgb(14, 165, 233),
            );
        }

        // Target puck
        let norm_b =
            crate::views::dither_quantizer_view::DitherQuantizerView::bit_depth_to_normalized(
                bits as u8,
            );
        let norm_s =
            crate::views::dither_quantizer_view::DitherQuantizerView::shaping_to_normalized(
                shaping,
            );
        let puck_x = dq_rect.left() + 4.0 + norm_b * (dq_rect.width() - 60.0);
        let puck_y = dq_rect.bottom() - 10.0 - norm_s * (dq_rect.height() - 20.0);
        dq_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(56, 189, 248),
        );
        dq_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        dq_painter.text(
            egui::pos2(dq_rect.right() - 4.0, dq_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("DITHER\n{:.0} bits\n{:.1}x", bits, shaping),
            FontId::proportional(7.5),
            Color32::from_rgb(56, 189, 248),
        );

        if dq_resp.hovered() {
            let _ = dq_resp.on_hover_text(format!(
                "Psychoacoustic Shaped Noise Dither HUD\nBit Depth: {:.0} bits | Shaping: {:.2}x\n[Drag: Bit Depth (X) / Shaping (Y) Puck]",
                bits, shaping
            ));
        }
    } else if flags.is_air_reed {
        // Air-Jet Reed & Utaguchi Flue Vortex Mini View
        let (ar_resp, ar_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let ar_rect = ar_resp.rect;
        ar_painter.rect_filled(ar_rect, 2.0, Color32::from_rgb(8, 22, 18));

        let mut pressure = state
            .node_param_values
            .get("blowing_pressure_pa")
            .copied()
            .unwrap_or(800.0);
        let mut cents = state
            .node_param_values
            .get("meri_kari_cents")
            .copied()
            .unwrap_or(0.0);

        if ar_resp.dragged() || ar_resp.clicked() {
            if let Some(pos) = ar_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - ar_rect.left() - 4.0) / (ar_rect.width() - 60.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - ar_rect.top() - 10.0) / (ar_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                pressure = crate::views::air_reed_view::AirReedView::normalized_to_pressure(norm_x);
                cents = crate::views::air_reed_view::AirReedView::normalized_to_meri_kari(norm_y);
                state
                    .node_param_values
                    .insert("blowing_pressure_pa".to_string(), pressure);
                state
                    .node_param_values
                    .insert("meri_kari_cents".to_string(), cents);
                if let Some(bus) = param_bus {
                    let pid_pressure = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_cents = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_pressure).is_some() {
                        bus.set(pid_pressure, pressure);
                    }
                    if bus.get(pid_cents).is_some() {
                        bus.set(pid_cents, cents);
                    }
                }
            }
        }

        // Draw utaguchi splitting curve preview
        for i in 0..16 {
            let frac1 = i as f32 / 16.0;
            let frac2 = (i + 1) as f32 / 16.0;
            let d1 = -1.5 + frac1 * 3.0;
            let d2 = -1.5 + frac2 * 3.0;
            let v1 = (d1 * 1.45).tanh() - 0.22 * (d1 * 1.45).clamp(-2.0, 2.0).powi(3);
            let v2 = (d2 * 1.45).tanh() - 0.22 * (d2 * 1.45).clamp(-2.0, 2.0).powi(3);
            let p1 = egui::pos2(
                ar_rect.left() + 6.0 + frac1 * (ar_rect.width() - 65.0),
                ar_rect.center().y - v1 * 18.0,
            );
            let p2 = egui::pos2(
                ar_rect.left() + 6.0 + frac2 * (ar_rect.width() - 65.0),
                ar_rect.center().y - v2 * 18.0,
            );
            ar_painter.line_segment(
                [p1, p2],
                Stroke::new(1.0_f32, Color32::from_rgb(52, 211, 153)),
            );
        }

        let norm_p = crate::views::air_reed_view::AirReedView::pressure_to_normalized(pressure);
        let norm_c = crate::views::air_reed_view::AirReedView::meri_kari_to_normalized(cents);
        let puck_x = ar_rect.left() + 4.0 + norm_p * (ar_rect.width() - 60.0);
        let puck_y = ar_rect.bottom() - 10.0 - norm_c * (ar_rect.height() - 20.0);
        ar_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(52, 211, 153),
        );
        ar_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        ar_painter.text(
            egui::pos2(ar_rect.right() - 4.0, ar_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("AIR REED\n{:.0} Pa\n{:+.0} c", pressure, cents),
            FontId::proportional(7.5),
            Color32::from_rgb(52, 211, 153),
        );

        if ar_resp.hovered() {
            let _ = ar_resp.on_hover_text(format!(
                "Air-Jet Reed & Utaguchi Flue Vortex HUD\nPressure: {:.0} Pa | Meri/Kari: {:+.0} cents\n[Drag: Pressure (X) / Meri-Kari (Y) Puck]",
                pressure, cents
            ));
        }
    } else if flags.is_stem_separator {
        // Neural ONNX 4-Stem Separator Mini View
        let (ss_resp, ss_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let ss_rect = ss_resp.rect;
        ss_painter.rect_filled(ss_rect, 2.0, Color32::from_rgb(18, 12, 28));

        let mut tilt = state
            .node_param_values
            .get("spectral_tilt")
            .copied()
            .unwrap_or(0.50);
        let mut sharp = state
            .node_param_values
            .get("mask_sharpness")
            .copied()
            .unwrap_or(0.75);

        if ss_resp.dragged() || ss_resp.clicked() {
            if let Some(pos) = ss_resp.interact_pointer_pos() {
                tilt = ((pos.x - ss_rect.left() - 4.0) / (ss_rect.width() - 60.0)).clamp(0.0, 1.0);
                sharp = (1.0 - ((pos.y - ss_rect.top() - 10.0) / (ss_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                state
                    .node_param_values
                    .insert("spectral_tilt".to_string(), tilt);
                state
                    .node_param_values
                    .insert("mask_sharpness".to_string(), sharp);
                if let Some(bus) = param_bus {
                    let pid_tilt = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_sharp = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_tilt).is_some() {
                        bus.set(pid_tilt, tilt);
                    }
                    if bus.get(pid_sharp).is_some() {
                        bus.set(pid_sharp, sharp);
                    }
                }
            }
        }

        // Draw 4 stem frequency sub-band bars
        let bar_cols = [
            Color32::from_rgb(249, 115, 22),
            Color32::from_rgb(56, 189, 248),
            Color32::from_rgb(192, 132, 252),
            Color32::from_rgb(52, 211, 153),
        ];
        for (idx, &col) in bar_cols.iter().enumerate() {
            let bx = ss_rect.left() + 8.0 + idx as f32 * 21.0;
            let bh = 16.0 + ((idx as f32 * 0.3 + tilt).sin().abs()) * 28.0;
            ss_painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(bx, ss_rect.bottom() - 8.0 - bh),
                    Vec2::new(15.0, bh),
                ),
                1.5,
                col,
            );
        }

        let puck_x = ss_rect.left() + 4.0 + tilt * (ss_rect.width() - 60.0);
        let puck_y = ss_rect.bottom() - 10.0 - sharp * (ss_rect.height() - 20.0);
        ss_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(192, 132, 252),
        );
        ss_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        ss_painter.text(
            egui::pos2(ss_rect.right() - 4.0, ss_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("4-STEM\nT:{:.0}%\nS:{:.0}%", tilt * 100.0, sharp * 100.0),
            FontId::proportional(7.5),
            Color32::from_rgb(192, 132, 252),
        );

        if ss_resp.hovered() {
            let _ = ss_resp.on_hover_text(format!(
                "Neural ONNX 4-Stem Separator HUD\nSpectral Tilt: {:.0}% | Sharpness: {:.0}%\n[Drag: Tilt (X) / Sharpness (Y) Puck]",
                tilt * 100.0, sharp * 100.0
            ));
        }
    } else if flags.is_chromatic_tuner {
        // Chromatic Autocorrelation Pitch Tuner Mini View
        let (ct_resp, ct_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let ct_rect = ct_resp.rect;
        ct_painter.rect_filled(ct_rect, 2.0, Color32::from_rgb(8, 16, 28));

        let mut ref_a4 = state
            .node_param_values
            .get("reference_a4_hz")
            .copied()
            .unwrap_or(440.0);
        let mut cents = state
            .node_param_values
            .get("cents_deviation")
            .copied()
            .unwrap_or(0.0);

        if ct_resp.dragged() || ct_resp.clicked() {
            if let Some(pos) = ct_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - ct_rect.left() - 4.0) / (ct_rect.width() - 60.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - ct_rect.top() - 10.0) / (ct_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                ref_a4 = crate::views::chromatic_tuner_view::ChromaticTunerView::normalized_to_reference_a4(norm_x);
                cents = crate::views::chromatic_tuner_view::ChromaticTunerView::normalized_to_cents(
                    norm_y,
                );
                state
                    .node_param_values
                    .insert("reference_a4_hz".to_string(), ref_a4);
                state
                    .node_param_values
                    .insert("cents_deviation".to_string(), cents);
                if let Some(bus) = param_bus {
                    let pid_a4 = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_cents = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_a4).is_some() {
                        bus.set(pid_a4, ref_a4);
                    }
                    if bus.get(pid_cents).is_some() {
                        bus.set(pid_cents, cents);
                    }
                }
            }
        }

        // Draw center 0-cent lock line
        ct_painter.line_segment(
            [
                egui::pos2(ct_rect.left() + 4.0, ct_rect.center().y),
                egui::pos2(ct_rect.right() - 56.0, ct_rect.center().y),
            ],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(52, 211, 153, 95)),
        );

        let norm_x =
            crate::views::chromatic_tuner_view::ChromaticTunerView::reference_a4_to_normalized(
                ref_a4,
            );
        let norm_y =
            crate::views::chromatic_tuner_view::ChromaticTunerView::cents_to_normalized(cents);
        let puck_x = ct_rect.left() + 4.0 + norm_x * (ct_rect.width() - 60.0);
        let puck_y = ct_rect.bottom() - 10.0 - norm_y * (ct_rect.height() - 20.0);
        ct_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(56, 189, 248),
        );
        ct_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        ct_painter.text(
            egui::pos2(ct_rect.right() - 4.0, ct_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("TUNER\n{:.0} Hz\n{:+.0} c", ref_a4, cents),
            FontId::proportional(7.5),
            Color32::from_rgb(56, 189, 248),
        );

        if ct_resp.hovered() {
            let _ = ct_resp.on_hover_text(format!(
                "Chromatic Autocorrelation Tuner HUD\nRef A4: {:.1} Hz | Cents: {:+.1} c\n[Drag: Ref A4 (X) / Cents (Y) Puck]",
                ref_a4, cents
            ));
        }
    } else if flags.is_drum_machine {
        // GM Multi-Pad Drum Machine Mini View
        let (dm_resp, dm_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let dm_rect = dm_resp.rect;
        dm_painter.rect_filled(dm_rect, 2.0, Color32::from_rgb(22, 12, 8));

        let mut decay = state
            .node_param_values
            .get("decay_scale")
            .copied()
            .unwrap_or(1.35);
        let mut pitch = state
            .node_param_values
            .get("pitch_semitones")
            .copied()
            .unwrap_or(-2.0);

        if dm_resp.dragged() || dm_resp.clicked() {
            if let Some(pos) = dm_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - dm_rect.left() - 4.0) / (dm_rect.width() - 60.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - dm_rect.top() - 10.0) / (dm_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                decay = crate::views::drum_machine_view::DrumMachinePadView::normalized_to_decay(
                    norm_x,
                );
                pitch = crate::views::drum_machine_view::DrumMachinePadView::normalized_to_pitch(
                    norm_y,
                );
                state
                    .node_param_values
                    .insert("decay_scale".to_string(), decay);
                state
                    .node_param_values
                    .insert("pitch_semitones".to_string(), pitch);
                if let Some(bus) = param_bus {
                    let pid_decay = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_pitch = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_decay).is_some() {
                        bus.set(pid_decay, decay);
                    }
                    if bus.get(pid_pitch).is_some() {
                        bus.set(pid_pitch, pitch);
                    }
                }
            }
        }

        let norm_x =
            crate::views::drum_machine_view::DrumMachinePadView::decay_to_normalized(decay);
        let norm_y =
            crate::views::drum_machine_view::DrumMachinePadView::pitch_to_normalized(pitch);
        let puck_x = dm_rect.left() + 4.0 + norm_x * (dm_rect.width() - 60.0);
        let puck_y = dm_rect.bottom() - 10.0 - norm_y * (dm_rect.height() - 20.0);
        dm_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(249, 115, 22),
        );
        dm_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        dm_painter.text(
            egui::pos2(dm_rect.right() - 4.0, dm_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("DRUMS\nD:{:.1}x\n{:+.0}st", decay, pitch),
            FontId::proportional(7.5),
            Color32::from_rgb(249, 115, 22),
        );

        if dm_resp.hovered() {
            let _ = dm_resp.on_hover_text(format!(
                "GM Drum Machine HUD\nDecay Scale: {:.2}x | Pitch: {:+.1} st\n[Drag: Decay (X) / Pitch (Y) Puck]",
                decay, pitch
            ));
        }
    } else if flags.is_live_session_recorder {
        // Live Session Recorder Mini View
        let (rec_resp, rec_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let rec_rect = rec_resp.rect;
        rec_painter.rect_filled(rec_rect, 2.0, Color32::from_rgb(20, 8, 12));

        let mut trim = state
            .node_param_values
            .get("input_trim_db")
            .copied()
            .unwrap_or(0.0);
        let mut ceiling = state
            .node_param_values
            .get("safety_ceiling_db")
            .copied()
            .unwrap_or(-0.3);

        if rec_resp.dragged() || rec_resp.clicked() {
            if let Some(pos) = rec_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - rec_rect.left() - 4.0) / (rec_rect.width() - 60.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - rec_rect.top() - 10.0) / (rec_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                trim = crate::views::live_session_recorder_view::LiveSessionRecorderView::normalized_to_trim(norm_x);
                ceiling = crate::views::live_session_recorder_view::LiveSessionRecorderView::normalized_to_ceiling(norm_y);
                state
                    .node_param_values
                    .insert("input_trim_db".to_string(), trim);
                state
                    .node_param_values
                    .insert("safety_ceiling_db".to_string(), ceiling);
                if let Some(bus) = param_bus {
                    let pid_trim = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_ceil = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_trim).is_some() {
                        bus.set(pid_trim, trim);
                    }
                    if bus.get(pid_ceil).is_some() {
                        bus.set(pid_ceil, ceiling);
                    }
                }
            }
        }

        let norm_x =
            crate::views::live_session_recorder_view::LiveSessionRecorderView::trim_to_normalized(
                trim,
            );
        let norm_y = crate::views::live_session_recorder_view::LiveSessionRecorderView::ceiling_to_normalized(ceiling);
        let puck_x = rec_rect.left() + 4.0 + norm_x * (rec_rect.width() - 60.0);
        let puck_y = rec_rect.bottom() - 10.0 - norm_y * (rec_rect.height() - 20.0);
        rec_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(244, 63, 94),
        );
        rec_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        rec_painter.text(
            egui::pos2(rec_rect.right() - 4.0, rec_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("RECORDER\nT:{:+.1}dB\nC:{:.1}dB", trim, ceiling),
            FontId::proportional(7.5),
            Color32::from_rgb(244, 63, 94),
        );

        if rec_resp.hovered() {
            let _ = rec_resp.on_hover_text(format!(
                "Live Session Recorder HUD\nInput Trim: {:+.2} dB | Safety Ceiling: {:+.2} dBFS\n[Drag: Trim (X) / Ceiling (Y) Puck]",
                trim, ceiling
            ));
        }
    } else if flags.is_plugin_host {
        // Plugin Host Mini View
        let (ph_resp, ph_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let ph_rect = ph_resp.rect;
        ph_painter.rect_filled(ph_rect, 2.0, Color32::from_rgb(8, 16, 24));

        let mut wet = state
            .node_param_values
            .get("wet_mix")
            .copied()
            .unwrap_or(1.0);
        let mut cutoff = state
            .node_param_values
            .get("cutoff_hz")
            .copied()
            .unwrap_or(2400.0);

        if ph_resp.dragged() || ph_resp.clicked() {
            if let Some(pos) = ph_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - ph_rect.left() - 4.0) / (ph_rect.width() - 60.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - ph_rect.top() - 10.0) / (ph_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                wet = crate::views::plugin_host_view::PluginHostView::normalized_to_mix(norm_x);
                cutoff =
                    crate::views::plugin_host_view::PluginHostView::normalized_to_cutoff(norm_y);
                state.node_param_values.insert("wet_mix".to_string(), wet);
                state
                    .node_param_values
                    .insert("cutoff_hz".to_string(), cutoff);
                if let Some(bus) = param_bus {
                    let pid_wet = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_cut = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_wet).is_some() {
                        bus.set(pid_wet, wet);
                    }
                    if bus.get(pid_cut).is_some() {
                        bus.set(pid_cut, cutoff);
                    }
                }
            }
        }

        let norm_x = crate::views::plugin_host_view::PluginHostView::mix_to_normalized(wet);
        let norm_y = crate::views::plugin_host_view::PluginHostView::cutoff_to_normalized(cutoff);
        let puck_x = ph_rect.left() + 4.0 + norm_x * (ph_rect.width() - 60.0);
        let puck_y = ph_rect.bottom() - 10.0 - norm_y * (ph_rect.height() - 20.0);
        ph_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(56, 189, 248),
        );
        ph_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        ph_painter.text(
            egui::pos2(ph_rect.right() - 4.0, ph_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("PLUGIN\nW:{:.0}%\n{:.0}Hz", wet * 100.0, cutoff),
            FontId::proportional(7.5),
            Color32::from_rgb(56, 189, 248),
        );

        if ph_resp.hovered() {
            let _ = ph_resp.on_hover_text(format!(
                "Plugin Host HUD\nWet Mix: {:.0}% | Cutoff Morph: {:.0} Hz\n[Drag: Wet (X) / Cutoff (Y) Puck]",
                wet * 100.0, cutoff
            ));
        }
    } else if flags.is_ai_autonomous_mastering {
        // AI Autonomous Mastering Mini View
        let (am_resp, am_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let am_rect = am_resp.rect;
        am_painter.rect_filled(am_rect, 2.0, Color32::from_rgb(20, 14, 8));

        let mut target_lufs = state
            .node_param_values
            .get("target_lufs")
            .copied()
            .unwrap_or(-14.0);
        let mut ceiling_db = state
            .node_param_values
            .get("ceiling_db")
            .copied()
            .unwrap_or(-1.0);

        if am_resp.dragged() || am_resp.clicked() {
            if let Some(pos) = am_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - am_rect.left() - 4.0) / (am_rect.width() - 60.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - am_rect.top() - 10.0) / (am_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                target_lufs = crate::views::ai_autonomous_mastering_view::AiAutonomousMasteringView::normalized_to_lufs(norm_x);
                ceiling_db = crate::views::ai_autonomous_mastering_view::AiAutonomousMasteringView::normalized_to_ceiling(norm_y);
                state
                    .node_param_values
                    .insert("target_lufs".to_string(), target_lufs);
                state
                    .node_param_values
                    .insert("ceiling_db".to_string(), ceiling_db);
                if let Some(bus) = param_bus {
                    let pid_lufs = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_ceil = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_lufs).is_some() {
                        bus.set(pid_lufs, target_lufs);
                    }
                    if bus.get(pid_ceil).is_some() {
                        bus.set(pid_ceil, ceiling_db);
                    }
                }
            }
        }

        let norm_x = crate::views::ai_autonomous_mastering_view::AiAutonomousMasteringView::lufs_to_normalized(target_lufs);
        let norm_y = crate::views::ai_autonomous_mastering_view::AiAutonomousMasteringView::ceiling_to_normalized(ceiling_db);
        let puck_x = am_rect.left() + 4.0 + norm_x * (am_rect.width() - 60.0);
        let puck_y = am_rect.bottom() - 10.0 - norm_y * (am_rect.height() - 20.0);
        am_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(245, 158, 11),
        );
        am_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        am_painter.text(
            egui::pos2(am_rect.right() - 4.0, am_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("AI MASTER\n{:.1}LUFS\n{:+.1}dB", target_lufs, ceiling_db),
            FontId::proportional(7.5),
            Color32::from_rgb(245, 158, 11),
        );

        if am_resp.hovered() {
            let _ = am_resp.on_hover_text(format!(
                "AI Autonomous Mastering HUD\nTarget Loudness: {:.1} LUFS | Ceiling: {:+.2} dBFS\n[Drag: Target LUFS (X) / Ceiling (Y) Puck]",
                target_lufs, ceiling_db
            ));
        }
    } else {
        return false;
    }
    true
}

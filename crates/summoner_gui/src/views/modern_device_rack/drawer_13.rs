#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_13(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_spectral_unmasker {
        // Master Bus Multi-Point Spectral Dynamics Unmasker Mini View
        let (su_resp, su_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let su_rect = su_resp.rect;
        su_painter.rect_filled(su_rect, 2.0, Color32::from_rgb(10, 18, 24));

        let mut freq_hz = state
            .node_param_values
            .get("collision_freq_hz")
            .copied()
            .unwrap_or(68.4);
        let mut depth_db = state
            .node_param_values
            .get("reduction_depth_db")
            .copied()
            .unwrap_or(5.2);
        let clarity = state
            .node_param_values
            .get("clarity_gain_pct")
            .copied()
            .unwrap_or(94.5);

        if su_resp.dragged() || su_resp.clicked() {
            if let Some(pos) = su_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - su_rect.left()) / (su_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - su_rect.top() - 10.0) / (su_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                freq_hz =
                    crate::views::spectral_unmasker_view::SpectralUnmaskerView::normalized_to_freq(
                        norm_x,
                    );
                depth_db =
                    crate::views::spectral_unmasker_view::SpectralUnmaskerView::normalized_to_depth(
                        norm_y,
                    );
                state
                    .node_param_values
                    .insert("collision_freq_hz".to_string(), freq_hz);
                state
                    .node_param_values
                    .insert("reduction_depth_db".to_string(), depth_db);
                state
                    .node_param_values
                    .insert("unmasking_depth_db".to_string(), depth_db);
                if let Some(bus) = param_bus {
                    let pid_f = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_d = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_f).is_some() {
                        bus.set(pid_f, freq_hz);
                    }
                    if bus.get(pid_d).is_some() {
                        bus.set(pid_d, depth_db);
                    }
                }
            }
        }

        // 16-bar collision heatmap bars
        let num_bars = 16;
        let bar_w = (su_rect.width() - 60.0) / num_bars as f32;
        for b in 0..num_bars {
            let frac = b as f32 / num_bars as f32;
            let bar_freq =
                crate::views::spectral_unmasker_view::SpectralUnmaskerView::normalized_to_freq(
                    frac,
                );
            let log_dist = (bar_freq.log10() - freq_hz.log10()).abs();
            let collision = (-0.5 * (log_dist / 0.25).powi(2)).exp();
            let bh = collision * (su_rect.height() * 0.7);
            let bx = su_rect.left() + 4.0 + b as f32 * bar_w;
            let b_rect = egui::Rect::from_min_max(
                egui::pos2(bx, su_rect.bottom() - 6.0 - bh),
                egui::pos2(bx + bar_w - 1.0, su_rect.bottom() - 6.0),
            );
            let col = if collision > 0.6 {
                Color32::from_rgb(0, 255, 180)
            } else {
                Color32::from_rgb(30, 60, 70)
            };
            su_painter.rect_filled(b_rect, 0.5, col);
        }

        // Interactive Target Puck
        let norm_f =
            crate::views::spectral_unmasker_view::SpectralUnmaskerView::freq_to_normalized(freq_hz);
        let norm_d =
            crate::views::spectral_unmasker_view::SpectralUnmaskerView::depth_to_normalized(
                depth_db,
            );
        let puck_x = su_rect.left() + 4.0 + norm_f * (su_rect.width() - 60.0);
        let puck_y = su_rect.bottom() - 10.0 - norm_d * (su_rect.height() - 20.0);
        su_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(0, 255, 180),
        );
        su_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        su_painter.text(
            egui::pos2(su_rect.right() - 4.0, su_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "UNMASK\n{:.0}Hz\n-{:.1}dB\n{:.1}% Clr",
                freq_hz, depth_db, clarity
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 255, 180),
        );

        if su_resp.hovered() {
            let _ = su_resp.on_hover_text(format!(
                "Master Bus Multi-Point Spectral Dynamics Unmasker HUD\nCollision Freq: {:.1} Hz | Reduction Depth: -{:.1} dB\nClarity Recovery: {:.1}%\n[Drag: Frequency (X) / Reduction (Y) Puck]",
                freq_hz, depth_db, clarity
            ));
        }
    } else if flags.is_spectral_debleed {
        // Psychoacoustic Multi-Band Spectral Transient De-Bleed Mini View
        let (sd_resp, sd_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let sd_rect = sd_resp.rect;
        sd_painter.rect_filled(sd_rect, 2.0, Color32::from_rgb(10, 16, 26));

        let mut thresh_db = state
            .node_param_values
            .get("separation_thresh_db")
            .or_else(|| state.node_param_values.get("spectral_gate_threshold"))
            .copied()
            .unwrap_or(-28.0);
        let mut sharpness = state
            .node_param_values
            .get("mask_sharpness_gamma")
            .copied()
            .unwrap_or(2.4);
        let transient_preserve = state
            .node_param_values
            .get("transient_preserve_pct")
            .copied()
            .unwrap_or(0.95);

        if sd_resp.dragged() || sd_resp.clicked() {
            if let Some(pos) = sd_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - sd_rect.left()) / (sd_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - sd_rect.top() - 10.0) / (sd_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                thresh_db =
                    crate::views::spectral_debleed_view::SpectralDebleedView::normalized_to_thresh(
                        norm_x,
                    );
                sharpness = crate::views::spectral_debleed_view::SpectralDebleedView::normalized_to_sharpness(norm_y);
                state
                    .node_param_values
                    .insert("separation_thresh_db".to_string(), thresh_db);
                state
                    .node_param_values
                    .insert("spectral_gate_threshold".to_string(), thresh_db);
                state
                    .node_param_values
                    .insert("mask_sharpness_gamma".to_string(), sharpness);
                if let Some(bus) = param_bus {
                    let pid_t = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    let pid_s = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_t).is_some() {
                        bus.set(pid_t, thresh_db);
                    }
                    if bus.get(pid_s).is_some() {
                        bus.set(pid_s, sharpness * 5.0);
                    }
                }
            }
        }

        // 8-band leakage attenuation bars
        let num_bars = 8;
        let bar_w = (sd_rect.width() - 60.0) / num_bars as f32;
        let thresh_norm =
            crate::views::spectral_debleed_view::SpectralDebleedView::thresh_to_normalized(
                thresh_db,
            );
        for b in 0..num_bars {
            let leak_factor = (b as f32 + 1.0) / num_bars as f32;
            let att = (leak_factor * (1.0 - thresh_norm) * (sharpness / 2.0)).clamp(0.05, 0.95);
            let bh = att * (sd_rect.height() * 0.75);
            let bx = sd_rect.left() + 4.0 + b as f32 * bar_w;
            let b_rect = egui::Rect::from_min_max(
                egui::pos2(bx, sd_rect.bottom() - 6.0 - bh),
                egui::pos2(bx + bar_w - 1.0, sd_rect.bottom() - 6.0),
            );
            let col = if b >= 4 {
                Color32::from_rgb(0, 229, 255)
            } else {
                Color32::from_rgb(0, 180, 220)
            };
            sd_painter.rect_filled(b_rect, 0.5, col);
        }

        // Target puck
        let norm_t = crate::views::spectral_debleed_view::SpectralDebleedView::thresh_to_normalized(
            thresh_db,
        );
        let norm_s =
            crate::views::spectral_debleed_view::SpectralDebleedView::sharpness_to_normalized(
                sharpness,
            );
        let puck_x = sd_rect.left() + 4.0 + norm_t * (sd_rect.width() - 60.0);
        let puck_y = sd_rect.bottom() - 10.0 - norm_s * (sd_rect.height() - 20.0);
        sd_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(0, 229, 255),
        );
        sd_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        sd_painter.text(
            egui::pos2(sd_rect.right() - 4.0, sd_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "DEBLEED\n{:.1}dB\nγ={:.2}\n{:.0}% Dir",
                thresh_db,
                sharpness,
                transient_preserve * 100.0
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if sd_resp.hovered() {
            let _ = sd_resp.on_hover_text(format!(
                "Psychoacoustic Multi-Band Spectral Transient De-Bleed HUD\nThreshold: {:.1} dBFS | Sharpness (γ): {:.2}\nTransient Preserve: {:.0}%\n[Drag: Threshold (X) / Sharpness (Y) Puck]",
                thresh_db, sharpness, transient_preserve * 100.0
            ));
        }
    } else if flags.is_spectral_reshaper {
        // Multi-Band Transient Spectral Reshaper Mini View
        let (sr_resp, sr_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let sr_rect = sr_resp.rect;
        sr_painter.rect_filled(sr_rect, 2.0, Color32::from_rgb(14, 18, 28));

        let mut attack_db = state
            .node_param_values
            .get("attack_gain_db")
            .or_else(|| state.node_param_values.get("spectral_envelope_gain"))
            .copied()
            .unwrap_or(2.5);
        let mut sustain_db = state
            .node_param_values
            .get("sustain_gain_db")
            .or_else(|| state.node_param_values.get("formant_shift_semitones"))
            .copied()
            .unwrap_or(-1.0);
        let isolation = state
            .node_param_values
            .get("debleed_isolation_score")
            .copied()
            .unwrap_or(0.89);

        if sr_resp.dragged() || sr_resp.clicked() {
            if let Some(pos) = sr_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - sr_rect.left()) / (sr_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - sr_rect.top() - 10.0) / (sr_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                attack_db = crate::views::spectral_reshaper_view::SpectralReshaperView::normalized_to_attack(norm_x);
                sustain_db = crate::views::spectral_reshaper_view::SpectralReshaperView::normalized_to_sustain(norm_y);
                state
                    .node_param_values
                    .insert("attack_gain_db".to_string(), attack_db);
                state
                    .node_param_values
                    .insert("spectral_envelope_gain".to_string(), attack_db);
                state
                    .node_param_values
                    .insert("sustain_gain_db".to_string(), sustain_db);
                state
                    .node_param_values
                    .insert("formant_shift_semitones".to_string(), sustain_db);
                if let Some(bus) = param_bus {
                    let pid_a = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    let pid_s = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_a).is_some() {
                        bus.set(pid_a, attack_db);
                    }
                    if bus.get(pid_s).is_some() {
                        bus.set(pid_s, sustain_db);
                    }
                }
            }
        }

        // Response contour preview curve
        let num_steps = 16;
        let mut prev_pt = None;
        for s in 0..=num_steps {
            let frac = s as f32 / num_steps as f32;
            let px = sr_rect.left() + 4.0 + frac * (sr_rect.width() - 60.0);
            let weight = if frac < 0.5 { attack_db } else { sustain_db };
            let py = sr_rect.center().y - (weight / 12.0) * 18.0;
            let pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                sr_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.5_f32, Color32::from_rgb(255, 107, 43)),
                );
            }
            prev_pt = Some(pt);
        }

        // Target puck
        let norm_a =
            crate::views::spectral_reshaper_view::SpectralReshaperView::attack_to_normalized(
                attack_db,
            );
        let norm_s =
            crate::views::spectral_reshaper_view::SpectralReshaperView::sustain_to_normalized(
                sustain_db,
            );
        let puck_x = sr_rect.left() + 4.0 + norm_a * (sr_rect.width() - 60.0);
        let puck_y = sr_rect.bottom() - 10.0 - norm_s * (sr_rect.height() - 20.0);
        sr_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(255, 107, 43),
        );
        sr_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        sr_painter.text(
            egui::pos2(sr_rect.right() - 4.0, sr_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "RESHAPE\n{:+0.1}dB A\n{:+0.1}dB S\n{:.0}% Iso",
                attack_db,
                sustain_db,
                isolation * 100.0
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 107, 43),
        );

        if sr_resp.hovered() {
            let _ = sr_resp.on_hover_text(format!(
                "Multi-Band Transient Spectral Reshaper HUD\nActive Band Attack: {:+0.1} dB | Sustain: {:+0.1} dB\nDe-Bleed Isolation: {:.0}%\n[Drag: Attack (X) / Sustain (Y) Puck]",
                attack_db, sustain_db, isolation * 100.0
            ));
        }
    } else if flags.is_cassotto {
        // Cassotto Tone Chamber Mini View
        let (cas_resp, cas_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let cas_rect = cas_resp.rect;
        cas_painter.rect_filled(cas_rect, 2.0, Color32::from_rgb(18, 14, 10));

        let mut aperture = state
            .node_param_values
            .get("aperture")
            .or_else(|| state.node_param_values.get("aperture_shutter_fraction"))
            .copied()
            .unwrap_or(0.85);
        let mut warmth = state
            .node_param_values
            .get("wood_warmth")
            .or_else(|| state.node_param_values.get("wooden_warmth_resonance"))
            .copied()
            .unwrap_or(0.85);
        let cutoff = state
            .node_param_values
            .get("lowpass_cutoff_hz")
            .copied()
            .unwrap_or(2600.0);

        if cas_resp.dragged() || cas_resp.clicked() {
            if let Some(pos) = cas_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - cas_rect.left()) / (cas_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - cas_rect.top() - 10.0) / (cas_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                aperture = crate::views::cassotto_chamber_view::CassottoChamberView::normalized_to_aperture(norm_x);
                warmth =
                    crate::views::cassotto_chamber_view::CassottoChamberView::normalized_to_warmth(
                        norm_y,
                    );
                state
                    .node_param_values
                    .insert("aperture".to_string(), aperture);
                state
                    .node_param_values
                    .insert("aperture_shutter_fraction".to_string(), aperture);
                state
                    .node_param_values
                    .insert("wood_warmth".to_string(), warmth);
                state
                    .node_param_values
                    .insert("wooden_warmth_resonance".to_string(), warmth);
                if let Some(bus) = param_bus {
                    let pid_ap = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_ww = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_ap).is_some() {
                        bus.set(pid_ap, aperture);
                    }
                    if bus.get(pid_ww).is_some() {
                        bus.set(pid_ww, warmth);
                    }
                }
            }
        }

        // Resonance response curve
        let num_steps = 16;
        let mut prev_pt = None;
        for s in 0..=num_steps {
            let frac = s as f32 / num_steps as f32;
            let px = cas_rect.left() + 4.0 + frac * (cas_rect.width() - 60.0);
            let peak_gain = if (frac - 0.35).abs() < 0.15 {
                warmth * 8.0
            } else {
                0.0
            };
            let py = cas_rect.center().y - (peak_gain / 16.0) * 18.0 + (frac * 6.0);
            let pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                cas_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.5_f32, Color32::from_rgb(245, 158, 11)),
                );
            }
            prev_pt = Some(pt);
        }

        // Target puck
        let norm_a =
            crate::views::cassotto_chamber_view::CassottoChamberView::aperture_to_normalized(
                aperture,
            );
        let norm_w =
            crate::views::cassotto_chamber_view::CassottoChamberView::warmth_to_normalized(warmth);
        let puck_x = cas_rect.left() + 4.0 + norm_a * (cas_rect.width() - 60.0);
        let puck_y = cas_rect.bottom() - 10.0 - norm_w * (cas_rect.height() - 20.0);
        cas_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(245, 158, 11),
        );
        cas_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        cas_painter.text(
            egui::pos2(cas_rect.right() - 4.0, cas_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "CASSOTTO\n{:.0}% Apt\n{:.2}x Warm\n{:.0}Hz",
                aperture * 100.0,
                warmth,
                cutoff * (0.35 + 0.65 * aperture)
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(245, 158, 11),
        );

        if cas_resp.hovered() {
            let _ = cas_resp.on_hover_text(format!(
                "Physical Modeling Cassotto Tone Chamber HUD\nAperture Shutter: {:.0}% | Wooden Warmth: {:.2}x\n[Drag: Aperture (X) / Warmth (Y) Puck]",
                aperture * 100.0, warmth
            ));
        }
    } else if flags.is_zero_gravity {
        // Zero-Gravity Fluid Dynamics Mini View
        let (fl_resp, fl_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let fl_rect = fl_resp.rect;
        fl_painter.rect_filled(fl_rect, 2.0, Color32::from_rgb(10, 18, 26));

        let mut visc = state
            .node_param_values
            .get("viscosity_cst")
            .or_else(|| state.node_param_values.get("fluid_viscosity_cst"))
            .copied()
            .unwrap_or(1.0);
        let mut sound_speed = state
            .node_param_values
            .get("sound_speed_mps")
            .or_else(|| state.node_param_values.get("fluid_sound_speed_mps"))
            .copied()
            .unwrap_or(1482.0);
        let f_cap = state
            .node_param_values
            .get("capillary_freq_hz")
            .copied()
            .unwrap_or(18.5);

        if fl_resp.dragged() || fl_resp.clicked() {
            if let Some(pos) = fl_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - fl_rect.left()) / (fl_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - fl_rect.top() - 10.0) / (fl_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                visc = crate::views::zero_gravity_fluid_view::ZeroGravityFluidView::normalized_to_viscosity(norm_x);
                sound_speed = crate::views::zero_gravity_fluid_view::ZeroGravityFluidView::normalized_to_sound_speed(norm_y);
                state
                    .node_param_values
                    .insert("viscosity_cst".to_string(), visc);
                state
                    .node_param_values
                    .insert("fluid_viscosity_cst".to_string(), visc);
                state
                    .node_param_values
                    .insert("sound_speed_mps".to_string(), sound_speed);
                state
                    .node_param_values
                    .insert("fluid_sound_speed_mps".to_string(), sound_speed);
                if let Some(bus) = param_bus {
                    let pid_v = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_c = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_v).is_some() {
                        bus.set(pid_v, visc);
                    }
                    if bus.get(pid_c).is_some() {
                        bus.set(pid_c, sound_speed);
                    }
                }
            }
        }

        // 4x2 fluid pressure slice preview
        for gy in 0..2 {
            for gx in 0..4 {
                let bx = fl_rect.left() + 4.0 + gx as f32 * 22.0;
                let by = fl_rect.top() + 14.0 + gy as f32 * 20.0;
                let cell_rect =
                    egui::Rect::from_min_size(egui::pos2(bx, by), Vec2::new(18.0, 16.0));
                let color = if (gx + gy) % 2 == 0 {
                    Color32::from_rgb(0, 180, 220)
                } else {
                    Color32::from_rgb(0, 120, 160)
                };
                fl_painter.rect_filled(cell_rect, 1.0, color);
            }
        }

        // Target puck
        let norm_v =
            crate::views::zero_gravity_fluid_view::ZeroGravityFluidView::viscosity_to_normalized(
                visc,
            );
        let norm_c =
            crate::views::zero_gravity_fluid_view::ZeroGravityFluidView::sound_speed_to_normalized(
                sound_speed,
            );
        let puck_x = fl_rect.left() + 4.0 + norm_v * (fl_rect.width() - 60.0);
        let puck_y = fl_rect.bottom() - 10.0 - norm_c * (fl_rect.height() - 20.0);
        fl_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(0, 229, 255),
        );
        fl_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        fl_painter.text(
            egui::pos2(fl_rect.right() - 4.0, fl_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "FLUID\n{:.3}cSt\n{:.0}m/s\n{:.1}Hz f₀",
                visc, sound_speed, f_cap
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if fl_resp.hovered() {
            let _ = fl_resp.on_hover_text(format!(
                "Zero-Gravity Navier-Stokes Fluid Dynamics HUD\nKinematic Viscosity: {:.3} cSt | Speed of Sound: {:.0} m/s\n[Drag: Viscosity (X) / Sound Speed (Y) Puck]",
                visc, sound_speed
            ));
        }
    } else if flags.is_horn_reflection {
        // Horn Reflection & Flare Mini View
        let (horn_resp, horn_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let horn_rect = horn_resp.rect;
        horn_painter.rect_filled(horn_rect, 2.0, Color32::from_rgb(20, 16, 8));

        let mut cutoff = state
            .node_param_values
            .get("cutoff_hz")
            .or_else(|| state.node_param_values.get("flare_cutoff_hz"))
            .copied()
            .unwrap_or(650.0);
        let mut flare = state
            .node_param_values
            .get("flare_coefficient")
            .or_else(|| state.node_param_values.get("horn_flare_coefficient"))
            .copied()
            .unwrap_or(1.25);
        let bell_r = state
            .node_param_values
            .get("bell_radius_m")
            .copied()
            .unwrap_or(0.12);

        if horn_resp.dragged() || horn_resp.clicked() {
            if let Some(pos) = horn_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - horn_rect.left()) / (horn_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0
                    - ((pos.y - horn_rect.top() - 10.0) / (horn_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                cutoff =
                    crate::views::horn_reflection_view::HornReflectionView::normalized_to_cutoff(
                        norm_x,
                    );
                flare = crate::views::horn_reflection_view::HornReflectionView::normalized_to_flare(
                    norm_y,
                );
                state
                    .node_param_values
                    .insert("cutoff_hz".to_string(), cutoff);
                state
                    .node_param_values
                    .insert("flare_cutoff_hz".to_string(), cutoff);
                state
                    .node_param_values
                    .insert("flare_coefficient".to_string(), flare);
                state
                    .node_param_values
                    .insert("horn_flare_coefficient".to_string(), flare);
                if let Some(bus) = param_bus {
                    let pid_fc = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_fl = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_fc).is_some() {
                        bus.set(pid_fc, cutoff);
                    }
                    if bus.get(pid_fl).is_some() {
                        bus.set(pid_fl, flare);
                    }
                }
            }
        }

        // Flare profile mini curve
        let num_steps = 14;
        let mut prev_pt = None;
        for s in 0..=num_steps {
            let frac = s as f32 / num_steps as f32;
            let px = horn_rect.left() + 4.0 + frac * (horn_rect.width() - 60.0);
            let half_h = 2.0 + (frac.powf(flare * 1.8)) * 14.0;
            let pt = egui::pos2(px, horn_rect.center().y - half_h * 0.5);
            if let Some(prev) = prev_pt {
                horn_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.3_f32, Color32::from_rgb(255, 215, 0)),
                );
            }
            prev_pt = Some(pt);
        }

        // Target puck
        let norm_fc =
            crate::views::horn_reflection_view::HornReflectionView::cutoff_to_normalized(cutoff);
        let norm_fl =
            crate::views::horn_reflection_view::HornReflectionView::flare_to_normalized(flare);
        let puck_x = horn_rect.left() + 4.0 + norm_fc * (horn_rect.width() - 60.0);
        let puck_y = horn_rect.bottom() - 10.0 - norm_fl * (horn_rect.height() - 20.0);
        horn_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(255, 215, 0),
        );
        horn_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        horn_painter.text(
            egui::pos2(horn_rect.right() - 4.0, horn_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "HORN\n{:.0}Hz fc\n{:.2} Flare\n{:.1}cm Bell",
                cutoff,
                flare,
                bell_r * 100.0
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 215, 0),
        );

        if horn_resp.hovered() {
            let _ = horn_resp.on_hover_text(format!(
                "Waveguide Horn Flare & Impedance HUD\nCutoff Frequency: {:.0} Hz | Flare: {:.2}\n[Drag: Cutoff (X) / Flare (Y) Puck]",
                cutoff, flare
            ));
        }
    } else if flags.is_glottal_pulse {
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

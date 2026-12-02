#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_10(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_limiter {
        // Mastering True-Peak 8x Oversampled Limiter Mini Visualizer
        let (lm_resp, lm_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let lm_rect = lm_resp.rect;
        lm_painter.rect_filled(lm_rect, 2.0, Color32::from_rgb(10, 14, 24));

        let mut thresh = state
            .node_param_values
            .get("threshold_db")
            .copied()
            .unwrap_or(-6.0);
        let mut ceil = state
            .node_param_values
            .get("ceiling_dbtp")
            .copied()
            .unwrap_or(-0.3);
        let gr = state
            .node_param_values
            .get("gain_reduction_db")
            .copied()
            .unwrap_or(4.2);

        if lm_resp.dragged() {
            if let Some(pos) = lm_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - lm_rect.left()) / lm_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - lm_rect.top()) / lm_rect.height())).clamp(0.0, 1.0);
                thresh = crate::views::oversampled_limiter_view::OversampledLimiterView::normalized_to_thresh(norm_x);
                ceil = crate::views::oversampled_limiter_view::OversampledLimiterView::normalized_to_ceiling(norm_y);
                state
                    .node_param_values
                    .insert("threshold_db".to_string(), thresh);
                state
                    .node_param_values
                    .insert("ceiling_dbtp".to_string(), ceil);
                if let Some(bus) = param_bus {
                    let pid_ceil = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_ceil).is_some() {
                        bus.set(pid_ceil, ceil);
                    }
                    let pid_thresh = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_thresh).is_some() {
                        bus.set(pid_thresh, thresh);
                    }
                }
            }
        }

        // Background grid lines
        for step in 1..3 {
            let gy = lm_rect.top() + lm_rect.height() * (step as f32 * 0.33);
            lm_painter.line_segment(
                [
                    egui::pos2(lm_rect.left(), gy),
                    egui::pos2(lm_rect.right(), gy),
                ],
                Stroke::new(0.5_f32, Color32::from_rgba_unmultiplied(35, 50, 75, 80)),
            );
        }

        // 8x Polyphase Sinc ISP waveform preview (16 points)
        let norm_t =
            crate::views::oversampled_limiter_view::OversampledLimiterView::thresh_to_normalized(
                thresh,
            );
        let norm_c =
            crate::views::oversampled_limiter_view::OversampledLimiterView::ceiling_to_normalized(
                ceil,
            );
        let steps = 16;
        let mut prev_pt = None;
        for i in 0..=steps {
            let nx = i as f32 / steps as f32;
            let sinc = if (nx - 0.5).abs() < 1e-3 {
                1.0
            } else {
                let pi_t = std::f32::consts::PI * (nx - 0.5) * 4.0;
                (pi_t.sin() / pi_t).abs()
            };
            let px = lm_rect.left() + nx * lm_rect.width();
            let py = lm_rect.bottom()
                - (sinc * 0.75 * norm_c).clamp(0.0, 1.0) * (lm_rect.height() - 10.0)
                - 5.0;
            let cur_pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                lm_painter.line_segment(
                    [prev, cur_pt],
                    Stroke::new(1.3_f32, Color32::from_rgb(0, 229, 255)),
                );
            }
            prev_pt = Some(cur_pt);
        }

        // Puck handle
        let puck_x = lm_rect.left() + norm_t * lm_rect.width();
        let puck_y = lm_rect.bottom() - norm_c * (lm_rect.height() - 12.0) - 6.0;
        lm_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(0, 229, 255),
        );
        lm_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(180, 245, 255)),
        );

        // Readout
        lm_painter.text(
            egui::pos2(lm_rect.right() - 4.0, lm_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "LIMITER 8x ISP\nCeil:{:.1} | Th:{:.1}\nGR: -{:.1}dB",
                ceil, thresh, gr
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if lm_resp.hovered() {
            let _ = lm_resp.on_hover_text(format!(
                "Mastering True-Peak 8x Oversampled Limiter HUD\nCeiling: {:.1} dBTP | Threshold: {:.1} dB\nGain Reduction: -{:.1} dB\n[Drag: Thresh (X) / Ceiling (Y) Puck]",
                ceil, thresh, gr
            ));
        }
    } else if flags.is_vari_mu {
        // Mastering Dual-Mono Variable-Mu Tube Optical Compressor Mini Visualizer
        let (vm_resp, vm_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let vm_rect = vm_resp.rect;
        vm_painter.rect_filled(vm_rect, 2.0, Color32::from_rgb(18, 14, 22));

        let mut thresh = state
            .node_param_values
            .get("threshold_db")
            .copied()
            .unwrap_or(-14.0);
        let mut drive = state
            .node_param_values
            .get("input_drive_db")
            .copied()
            .unwrap_or(4.5);
        let ratio = state
            .node_param_values
            .get("dynamic_ratio")
            .copied()
            .unwrap_or(2.4);
        let thd = state
            .node_param_values
            .get("thd_distortion_pct")
            .copied()
            .unwrap_or(0.35);

        if vm_resp.dragged() {
            if let Some(pos) = vm_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - vm_rect.left()) / vm_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - vm_rect.top()) / vm_rect.height())).clamp(0.0, 1.0);
                thresh =
                    crate::views::vari_mu_master_view::VariMuMasterView::normalized_to_threshold(
                        norm_x,
                    );
                drive = crate::views::vari_mu_master_view::VariMuMasterView::normalized_to_drive(
                    norm_y,
                );
                state
                    .node_param_values
                    .insert("threshold_db".to_string(), thresh);
                state
                    .node_param_values
                    .insert("input_drive_db".to_string(), drive);
                if let Some(bus) = param_bus {
                    let pid_th = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_th).is_some() {
                        bus.set(pid_th, thresh);
                    }
                    let pid_drv = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_drv).is_some() {
                        bus.set(pid_drv, drive);
                    }
                }
            }
        }

        // Background grid lines & 1:1 diagonal guide
        for step in 1..3 {
            let gy = vm_rect.top() + vm_rect.height() * (step as f32 * 0.33);
            vm_painter.line_segment(
                [
                    egui::pos2(vm_rect.left(), gy),
                    egui::pos2(vm_rect.right(), gy),
                ],
                Stroke::new(0.5_f32, Color32::from_rgba_unmultiplied(60, 45, 35, 80)),
            );
        }
        vm_painter.line_segment(
            [vm_rect.left_bottom(), vm_rect.right_top()],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(100, 80, 60, 60)),
        );

        // Soft-knee dynamic compression curve preview (16 points)
        let norm_th =
            crate::views::vari_mu_master_view::VariMuMasterView::threshold_to_normalized(thresh);
        let norm_drv =
            crate::views::vari_mu_master_view::VariMuMasterView::drive_to_normalized(drive);
        let steps = 16;
        let mut prev_pt = None;
        for i in 0..=steps {
            let nx = i as f32 / steps as f32;
            let ny = if nx <= norm_th {
                nx * (0.8 + 0.2 * norm_drv)
            } else {
                norm_th * (0.8 + 0.2 * norm_drv) + (nx - norm_th) / ratio
            };
            let px = vm_rect.left() + nx * vm_rect.width();
            let py = vm_rect.bottom() - ny.clamp(0.0, 1.0) * (vm_rect.height() - 10.0) - 5.0;
            let cur_pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                vm_painter.line_segment(
                    [prev, cur_pt],
                    Stroke::new(1.3_f32, Color32::from_rgb(255, 170, 50)),
                );
            }
            prev_pt = Some(cur_pt);
        }

        // Puck handle
        let puck_x = vm_rect.left() + norm_th * vm_rect.width();
        let puck_y = vm_rect.bottom() - norm_drv * (vm_rect.height() - 12.0) - 6.0;
        vm_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(255, 170, 50),
        );
        vm_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(255, 220, 150)),
        );

        // Readout
        vm_painter.text(
            egui::pos2(vm_rect.right() - 4.0, vm_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "VARI-MU TUBE\nRatio:{:.1}:1\nTh:{:.0} | Drv:{:.0}\nTHD:{:.2}%",
                ratio, thresh, drive, thd
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 170, 50),
        );

        if vm_resp.hovered() {
            let _ = vm_resp.on_hover_text(format!(
                "Mastering Dual-Mono Variable-Mu Vacuum Tube Optical Compressor HUD\nThreshold: {:.1} dB | Drive: {:+.1} dB\nRatio: {:.1}:1 | THD: {:.2}%\n[Drag: Thresh (X) / Drive (Y) Puck]",
                thresh, drive, ratio, thd
            ));
        }
    } else if flags.is_through_zero_flanger {
        // Analog Tape Flanger Through-Zero Phase Null Mini Visualizer
        let (tz_resp, tz_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let tz_rect = tz_resp.rect;
        tz_painter.rect_filled(tz_rect, 2.0, Color32::from_rgb(12, 16, 26));

        let mut delay_ms = state
            .node_param_values
            .get("manual_delay_ms")
            .copied()
            .unwrap_or(0.0);
        let mut feedback_pct = state
            .node_param_values
            .get("feedback_pct")
            .copied()
            .unwrap_or(65.0);
        let lfo_rate = state
            .node_param_values
            .get("lfo_rate_hz")
            .copied()
            .unwrap_or(0.25);
        let sat = state
            .node_param_values
            .get("tape_saturation_pct")
            .copied()
            .unwrap_or(35.0);

        if tz_resp.dragged() {
            if let Some(pos) = tz_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - tz_rect.left()) / tz_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - tz_rect.top()) / tz_rect.height())).clamp(0.0, 1.0);
                delay_ms = crate::views::through_zero_flanger_view::ThroughZeroFlangerView::normalized_to_delay(norm_x);
                feedback_pct = crate::views::through_zero_flanger_view::ThroughZeroFlangerView::normalized_to_feedback(norm_y);
                state
                    .node_param_values
                    .insert("manual_delay_ms".to_string(), delay_ms);
                state
                    .node_param_values
                    .insert("feedback_pct".to_string(), feedback_pct);
                if let Some(bus) = param_bus {
                    let pid_delay = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_delay).is_some() {
                        bus.set(pid_delay, delay_ms);
                    }
                    let pid_fb = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 3,
                    );
                    if bus.get(pid_fb).is_some() {
                        bus.set(pid_fb, feedback_pct);
                    }
                }
            }
        }

        // Background grid lines
        for step in 1..3 {
            let gy = tz_rect.top() + tz_rect.height() * (step as f32 * 0.33);
            tz_painter.line_segment(
                [
                    egui::pos2(tz_rect.left(), gy),
                    egui::pos2(tz_rect.right(), gy),
                ],
                Stroke::new(0.5_f32, Color32::from_rgba_unmultiplied(35, 50, 75, 80)),
            );
        }

        // Center True Zero Null line
        let zero_x = tz_rect.left() + tz_rect.width() * 0.5;
        tz_painter.line_segment(
            [
                egui::pos2(zero_x, tz_rect.top()),
                egui::pos2(zero_x, tz_rect.bottom()),
            ],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 215, 0, 120)),
        );

        // Through-zero comb notch frequency response curve preview (16 points)
        let norm_d =
            crate::views::through_zero_flanger_view::ThroughZeroFlangerView::delay_to_normalized(
                delay_ms,
            );
        let norm_fb =
            crate::views::through_zero_flanger_view::ThroughZeroFlangerView::feedback_to_normalized(
                feedback_pct,
            );
        let steps = 16;
        let mut prev_pt = None;
        for i in 0..=steps {
            let nx = i as f32 / steps as f32;
            let phase =
                2.0 * std::f32::consts::PI * (nx * 4.0 + 1.0) * (delay_ms.abs() * 0.2 + 0.05);
            let mag = (1.0 - phase.cos()).max(0.0).sqrt() * 0.5;
            let px = tz_rect.left() + nx * tz_rect.width();
            let py = tz_rect.bottom()
                - (mag * (0.6 + 0.4 * norm_fb)).clamp(0.0, 1.0) * (tz_rect.height() - 10.0)
                - 5.0;
            let cur_pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                tz_painter.line_segment(
                    [prev, cur_pt],
                    Stroke::new(1.3_f32, Color32::from_rgb(0, 229, 255)),
                );
            }
            prev_pt = Some(cur_pt);
        }

        // Puck handle
        let puck_x = tz_rect.left() + norm_d * tz_rect.width();
        let puck_y = tz_rect.bottom() - norm_fb * (tz_rect.height() - 12.0) - 6.0;
        tz_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(0, 229, 255),
        );
        tz_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(180, 245, 255)),
        );

        // Readout
        tz_painter.text(
            egui::pos2(tz_rect.right() - 4.0, tz_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "TZ FLANGER\nNull:{:+.1}ms\nFB:{:+.0}%\nSat:{:.0}%",
                delay_ms, feedback_pct, sat
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if tz_resp.hovered() {
            let _ = tz_resp.on_hover_text(format!(
                "Analog Tape Flanger & Feedback Through-Zero Delay Modulator HUD\nManual Delay: {:+.2} ms | Feedback: {:+.0}%\nLFO Rate: {:.2} Hz | Saturation: {:.0}%\n[Drag: Delay (X) / Feedback (Y) Puck]",
                delay_ms, feedback_pct, lfo_rate, sat
            ));
        }
    } else if flags.is_multitap_delay {
        // Multi-Tap Delay Matrix Spatial Bounce Mini Visualizer
        let (mt_resp, mt_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let mt_rect = mt_resp.rect;
        mt_painter.rect_filled(mt_rect, 2.0, Color32::from_rgb(10, 15, 24));

        let mut width_pct = state
            .node_param_values
            .get("ping_pong_width_pct")
            .copied()
            .unwrap_or(75.0);
        let mut diff_pct = state
            .node_param_values
            .get("diffusion_pct")
            .copied()
            .unwrap_or(40.0);
        let bpm = state
            .node_param_values
            .get("tempo_bpm")
            .copied()
            .unwrap_or(120.0);
        let wet = state
            .node_param_values
            .get("master_dry_wet_pct")
            .copied()
            .unwrap_or(50.0);

        if mt_resp.dragged() {
            if let Some(pos) = mt_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - mt_rect.left()) / mt_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - mt_rect.top()) / mt_rect.height())).clamp(0.0, 1.0);
                width_pct =
                    crate::views::multitap_delay_view::MultitapDelayView::normalized_to_width(
                        norm_x,
                    );
                diff_pct =
                    crate::views::multitap_delay_view::MultitapDelayView::normalized_to_diffusion(
                        norm_y,
                    );
                state
                    .node_param_values
                    .insert("ping_pong_width_pct".to_string(), width_pct);
                state
                    .node_param_values
                    .insert("diffusion_pct".to_string(), diff_pct);
                if let Some(bus) = param_bus {
                    let pid_wet = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_wet).is_some() {
                        bus.set(pid_wet, wet);
                    }
                    let pid_width = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_width).is_some() {
                        bus.set(pid_width, width_pct);
                    }
                    let pid_diff = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 2,
                    );
                    if bus.get(pid_diff).is_some() {
                        bus.set(pid_diff, diff_pct);
                    }
                }
            }
        }

        // Background grid lines & center pan line
        let center_y = mt_rect.top() + mt_rect.height() * 0.5;
        mt_painter.line_segment(
            [
                egui::pos2(mt_rect.left(), center_y),
                egui::pos2(mt_rect.right(), center_y),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(60, 90, 120, 80)),
        );

        // Multi-tap spatial delay impulse bars (4 taps)
        let tap_offsets = [0.18, 0.38, 0.58, 0.82];
        let tap_pans = [-0.6, 0.6, -0.3, 0.3];
        let tap_gains = [0.85, 0.70, 0.55, 0.40];

        let norm_w =
            crate::views::multitap_delay_view::MultitapDelayView::width_to_normalized(width_pct);
        let norm_df =
            crate::views::multitap_delay_view::MultitapDelayView::diffusion_to_normalized(diff_pct);

        for i in 0..4 {
            let tx = mt_rect.left() + tap_offsets[i] * mt_rect.width();
            let pan_shift = tap_pans[i] * norm_w * 16.0;
            let ty_base = center_y + pan_shift;
            let h = tap_gains[i] * 18.0 * (1.0 - 0.3 * norm_df);
            mt_painter.line_segment(
                [
                    egui::pos2(tx, ty_base - h * 0.5),
                    egui::pos2(tx, ty_base + h * 0.5),
                ],
                Stroke::new(2.0_f32, Color32::from_rgb(56, 189, 248)),
            );
            mt_painter.circle_filled(
                egui::pos2(tx, ty_base - h * 0.5),
                2.5,
                Color32::from_rgb(0, 229, 255),
            );
        }

        // Puck handle (Width X / Diffusion Y)
        let puck_x = mt_rect.left() + norm_w * mt_rect.width();
        let puck_y = mt_rect.bottom() - norm_df * (mt_rect.height() - 12.0) - 6.0;
        mt_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(56, 189, 248),
        );
        mt_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(186, 230, 253)),
        );

        // Readout
        mt_painter.text(
            egui::pos2(mt_rect.right() - 4.0, mt_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "MULTITAP\nBPM:{:.0}\nWidth:{:.0}%\nDiff:{:.0}%",
                bpm, width_pct, diff_pct
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(56, 189, 248),
        );

        if mt_resp.hovered() {
            let _ = mt_resp.on_hover_text(format!(
                "Multi-Tap Delay Matrix & Stereo Spatial Tap-Tempo Bounce Editor HUD\nStereo Width: {:.0}% | Diffusion: {:.0}%\nTempo: {:.1} BPM | Dry/Wet: {:.0}%\n[Drag: Width (X) / Diffusion (Y) Puck]",
                width_pct, diff_pct, bpm, wet
            ));
        }
    } else if flags.is_frequency_shifter {
        // Frequency Shifter & SSB Quadrature Modulator Mini View
        let (fs_resp, fs_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let fs_rect = fs_resp.rect;
        fs_painter.rect_filled(fs_rect, 2.0, Color32::from_rgb(8, 14, 22));

        let mut shift_hz = state
            .node_param_values
            .get("shift_hz")
            .copied()
            .unwrap_or(0.0);
        let mut feedback_pct = state
            .node_param_values
            .get("feedback_pct")
            .copied()
            .unwrap_or(30.0);
        let phase_deg = state
            .node_param_values
            .get("quadrature_phase_deg")
            .copied()
            .unwrap_or(90.0);

        if fs_resp.dragged() {
            if let Some(pos) = fs_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - fs_rect.left()) / fs_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - fs_rect.top()) / fs_rect.height())).clamp(0.0, 1.0);
                shift_hz =
                    crate::views::frequency_shifter_view::FrequencyShifterView::normalized_to_shift(
                        norm_x,
                    );
                feedback_pct = crate::views::frequency_shifter_view::FrequencyShifterView::normalized_to_feedback(norm_y);
                state
                    .node_param_values
                    .insert("shift_hz".to_string(), shift_hz);
                state
                    .node_param_values
                    .insert("feedback_pct".to_string(), feedback_pct);

                if let Some(bus) = param_bus {
                    let pid_shift = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_shift).is_some() {
                        bus.set(pid_shift, shift_hz);
                    }
                    let pid_fb = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 3,
                    );
                    if bus.get(pid_fb).is_some() {
                        bus.set(pid_fb, feedback_pct);
                    }
                }
            }
        }

        // Background grid & center 0 Hz carrier line
        let center_x = fs_rect.left() + fs_rect.width() * 0.5;
        fs_painter.line_segment(
            [
                egui::pos2(center_x, fs_rect.top()),
                egui::pos2(center_x, fs_rect.bottom()),
            ],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 80)),
        );

        // Frequency spectrum shift curves (Upper & Lower sidebands)
        let norm_s =
            crate::views::frequency_shifter_view::FrequencyShifterView::shift_to_normalized(
                shift_hz,
            );
        let norm_fb =
            crate::views::frequency_shifter_view::FrequencyShifterView::feedback_to_normalized(
                feedback_pct,
            );

        let steps = 30;
        for i in 0..steps {
            let t0 = i as f32 / steps as f32;
            let t1 = (i + 1) as f32 / steps as f32;
            let x0 = fs_rect.left() + t0 * fs_rect.width();
            let x1 = fs_rect.left() + t1 * fs_rect.width();
            let delta0 = (t0 - norm_s).abs();
            let delta1 = (t1 - norm_s).abs();
            let y0 = fs_rect.bottom()
                - (-delta0 * 12.0).exp() * (fs_rect.height() - 10.0) * (0.3 + norm_fb * 0.6)
                - 5.0;
            let y1 = fs_rect.bottom()
                - (-delta1 * 12.0).exp() * (fs_rect.height() - 10.0) * (0.3 + norm_fb * 0.6)
                - 5.0;
            fs_painter.line_segment(
                [egui::pos2(x0, y0), egui::pos2(x1, y1)],
                Stroke::new(1.5_f32, Color32::from_rgb(0, 229, 255)),
            );
        }

        // Interactive Shift/FB puck
        let puck_x = fs_rect.left() + norm_s * fs_rect.width();
        let puck_y = fs_rect.bottom() - norm_fb * (fs_rect.height() - 12.0) - 6.0;
        fs_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(0, 229, 255),
        );
        fs_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(186, 230, 253)),
        );

        // Readout
        fs_painter.text(
            egui::pos2(fs_rect.right() - 4.0, fs_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "FREQSHIFT\nShift:{:+.0}Hz\nFB:{:.0}%\nPhase:{:.0}°",
                shift_hz, feedback_pct, phase_deg
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if fs_resp.hovered() {
            let _ = fs_resp.on_hover_text(format!(
                "Frequency Shifter & SSB Quadrature Modulator HUD\nShift: {:+.1} Hz | Feedback: {:.0}%\nQuadrature Phase: {:.1}°\n[Drag: Shift Hz (X) / Feedback % (Y) Puck]",
                shift_hz, feedback_pct, phase_deg
            ));
        }
    } else if flags.is_optical_compressor {
        // Vintage Optical & VCA Compressor Mini View
        let (op_resp, op_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let op_rect = op_resp.rect;
        op_painter.rect_filled(op_rect, 2.0, Color32::from_rgb(20, 18, 8));

        let mut thresh_db = state
            .node_param_values
            .get("threshold_db")
            .copied()
            .unwrap_or(-18.0);
        let mut knee_db = state
            .node_param_values
            .get("knee_width_db")
            .copied()
            .unwrap_or(8.0);
        let ratio = state.node_param_values.get("ratio").copied().unwrap_or(4.0);
        let gr_db = state
            .node_param_values
            .get("current_gain_reduction_db")
            .copied()
            .unwrap_or(0.0);

        if op_resp.dragged() {
            if let Some(pos) = op_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - op_rect.left()) / op_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - op_rect.top()) / op_rect.height())).clamp(0.0, 1.0);
                thresh_db = -40.0 + norm_x * 40.0;
                knee_db = crate::views::optical_compressor_view::OpticalCompressorView::normalized_to_knee(norm_y);
                state
                    .node_param_values
                    .insert("threshold_db".to_string(), thresh_db);
                state
                    .node_param_values
                    .insert("knee_width_db".to_string(), knee_db);

                if let Some(bus) = param_bus {
                    let pid_thresh = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_thresh).is_some() {
                        bus.set(pid_thresh, thresh_db);
                    }
                    let pid_knee = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 2,
                    );
                    if bus.get(pid_knee).is_some() {
                        bus.set(pid_knee, knee_db);
                    }
                }
            }
        }

        // 1:1 Unity Line
        op_painter.line_segment(
            [
                egui::pos2(op_rect.left(), op_rect.bottom()),
                egui::pos2(op_rect.right(), op_rect.top()),
            ],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(120, 110, 80, 80)),
        );

        // Compression Transfer Curve
        let norm_th = ((thresh_db + 40.0) / 40.0).clamp(0.0, 1.0);
        let norm_kn =
            crate::views::optical_compressor_view::OpticalCompressorView::knee_to_normalized(
                knee_db,
            );

        let steps = 30;
        for i in 0..steps {
            let t0 = i as f32 / steps as f32;
            let t1 = (i + 1) as f32 / steps as f32;
            let in_db0 = -40.0 + t0 * 40.0;
            let in_db1 = -40.0 + t1 * 40.0;

            let out_db0 = if in_db0 < thresh_db - knee_db * 0.5 {
                in_db0
            } else if in_db0 > thresh_db + knee_db * 0.5 {
                thresh_db + (in_db0 - thresh_db) / ratio
            } else {
                let k = (in_db0 - thresh_db + knee_db * 0.5) / knee_db.max(0.1);
                in_db0 + (1.0 / ratio - 1.0) * (in_db0 - thresh_db + knee_db * 0.5) * k * 0.5
            };

            let out_db1 = if in_db1 < thresh_db - knee_db * 0.5 {
                in_db1
            } else if in_db1 > thresh_db + knee_db * 0.5 {
                thresh_db + (in_db1 - thresh_db) / ratio
            } else {
                let k = (in_db1 - thresh_db + knee_db * 0.5) / knee_db.max(0.1);
                in_db1 + (1.0 / ratio - 1.0) * (in_db1 - thresh_db + knee_db * 0.5) * k * 0.5
            };

            let x0 = op_rect.left() + t0 * op_rect.width();
            let x1 = op_rect.left() + t1 * op_rect.width();
            let y0 =
                op_rect.bottom() - ((out_db0 + 40.0) / 40.0).clamp(0.0, 1.0) * op_rect.height();
            let y1 =
                op_rect.bottom() - ((out_db1 + 40.0) / 40.0).clamp(0.0, 1.0) * op_rect.height();

            op_painter.line_segment(
                [egui::pos2(x0, y0), egui::pos2(x1, y1)],
                Stroke::new(1.5_f32, Color32::from_rgb(255, 215, 0)),
            );
        }

        // Interactive Threshold/Knee puck
        let puck_x = op_rect.left() + norm_th * op_rect.width();
        let puck_y = op_rect.bottom() - norm_kn * (op_rect.height() - 12.0) - 6.0;
        op_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(255, 215, 0),
        );
        op_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(254, 240, 138)),
        );

        // Readout
        op_painter.text(
            egui::pos2(op_rect.right() - 4.0, op_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "OPTO COMP\nTh:{:.0}dB\nRatio:{:.1}:1\nGR:{:.1}dB",
                thresh_db, ratio, gr_db
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 215, 0),
        );

        if op_resp.hovered() {
            let _ = op_resp.on_hover_text(format!(
                "Vintage Optical & VCA Compressor HUD\nThreshold: {:.1} dB | Knee: {:.1} dB\nRatio: {:.1}:1 | GR: {:.1} dB\n[Drag: Threshold dB (X) / Knee dB (Y) Puck]",
                thresh_db, knee_db, ratio, gr_db
            ));
        }
    } else if flags.is_harmonic_exciter {
        // Dynamic Harmonic Exciter & Brilliance Curve Mini View
        let (ex_resp, ex_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let ex_rect = ex_resp.rect;
        ex_painter.rect_filled(ex_rect, 2.0, Color32::from_rgb(12, 16, 26));

        let mut fc_hz = state
            .node_param_values
            .get("crossover_freq_hz")
            .or_else(|| state.node_param_values.get("frequency"))
            .copied()
            .unwrap_or(5000.0);
        let mut drive = state
            .node_param_values
            .get("drive_percent")
            .or_else(|| state.node_param_values.get("drive"))
            .copied()
            .unwrap_or(45.0);
        let brill_db = state
            .node_param_values
            .get("brilliance_db")
            .or_else(|| state.node_param_values.get("brilliance"))
            .copied()
            .unwrap_or(6.5);

        if ex_resp.dragged() {
            if let Some(pos) = ex_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - ex_rect.left()) / ex_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - ex_rect.top()) / ex_rect.height())).clamp(0.0, 1.0);
                fc_hz =
                    crate::views::harmonic_exciter_view::HarmonicExciterView::normalized_to_freq(
                        norm_x,
                    );
                drive =
                    crate::views::harmonic_exciter_view::HarmonicExciterView::normalized_to_drive(
                        norm_y,
                    );
                state
                    .node_param_values
                    .insert("crossover_freq_hz".to_string(), fc_hz);
                state
                    .node_param_values
                    .insert("frequency".to_string(), fc_hz);
                state
                    .node_param_values
                    .insert("drive_percent".to_string(), drive);
                state.node_param_values.insert("drive".to_string(), drive);

                if let Some(bus) = param_bus {
                    let pid_drive = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_drive).is_some() {
                        bus.set(pid_drive, drive);
                    }
                    let pid_freq = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_freq).is_some() {
                        bus.set(pid_freq, fc_hz);
                    }
                }
            }
        }

        // Grid lines
        for s in 1..3 {
            let gy = ex_rect.top() + ex_rect.height() * (s as f32 * 0.33);
            ex_painter.line_segment(
                [
                    egui::pos2(ex_rect.left(), gy),
                    egui::pos2(ex_rect.right(), gy),
                ],
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(45, 60, 85, 60)),
            );
        }

        // Harmonic Response Curve
        let norm_fc =
            crate::views::harmonic_exciter_view::HarmonicExciterView::freq_to_normalized(fc_hz);
        let norm_dr =
            crate::views::harmonic_exciter_view::HarmonicExciterView::drive_to_normalized(drive);
        let cx = ex_rect.left() + norm_fc * ex_rect.width();

        // Crossover dashed line
        ex_painter.line_segment(
            [
                egui::pos2(cx, ex_rect.top() + 6.0),
                egui::pos2(cx, ex_rect.bottom() - 6.0),
            ],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 215, 0, 100)),
        );

        let steps = 30;
        let mut prev_pt: Option<egui::Pos2> = None;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let f = crate::views::harmonic_exciter_view::HarmonicExciterView::normalized_to_freq(t);
            let high_ratio = (f / fc_hz).clamp(0.5, 10.0);
            let curve = 1.0 - (-0.8 * (high_ratio - 0.5)).exp();
            let mag = (0.05 + curve * (0.45 * (drive / 100.0) + 0.50 * (brill_db / 18.0)))
                .clamp(0.0, 1.0);

            let px = ex_rect.left() + t * ex_rect.width();
            let py = ex_rect.bottom() - mag * (ex_rect.height() - 12.0) - 6.0;
            let pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                ex_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.5_f32, Color32::from_rgb(0, 229, 255)),
                );
            }
            prev_pt = Some(pt);
        }

        // Touch Puck
        let puck_x = cx;
        let puck_y = ex_rect.bottom() - norm_dr * (ex_rect.height() - 12.0) - 6.0;
        ex_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(0, 229, 255),
        );
        ex_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(255, 255, 255)),
        );

        // Readout
        ex_painter.text(
            egui::pos2(ex_rect.right() - 4.0, ex_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "EXCITER\nFc:{:.0}Hz\nDrv:{:.0}%\nBrill:+{:.1}dB",
                fc_hz, drive, brill_db
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if ex_resp.hovered() {
            let _ = ex_resp.on_hover_text(format!(
                "Dynamic Harmonic Exciter HUD\nCrossover: {:.0} Hz | Drive: {:.0}%\nBrilliance: +{:.1} dB\n[Drag: Crossover Hz (X) / Drive % (Y) Puck]",
                fc_hz, drive, brill_db
            ));
        }
    } else if flags.is_stereo_widener {
        // Psychoacoustic Stereo Widener Mini View
        let (sw_resp, sw_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let sw_rect = sw_resp.rect;
        sw_painter.rect_filled(sw_rect, 2.0, Color32::from_rgb(10, 14, 22));

        let mut mid_w = state
            .node_param_values
            .get("mid_band_width_pct")
            .or_else(|| state.node_param_values.get("mid_side_ratio"))
            .copied()
            .unwrap_or(100.0);
        let mut haas_ms = state
            .node_param_values
            .get("haas_delay_ms")
            .copied()
            .unwrap_or(8.5);
        let corr = state
            .node_param_values
            .get("phase_correlation")
            .copied()
            .unwrap_or(0.82);

        if sw_resp.dragged() {
            if let Some(pos) = sw_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - sw_rect.left()) / sw_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - sw_rect.top()) / sw_rect.height())).clamp(0.0, 1.0);
                mid_w = crate::views::stereo_widener_view::StereoWidenerView::normalized_to_width(
                    norm_x,
                );
                haas_ms =
                    crate::views::stereo_widener_view::StereoWidenerView::normalized_to_haas_delay(
                        norm_y,
                    );
                state
                    .node_param_values
                    .insert("mid_band_width_pct".to_string(), mid_w);
                state
                    .node_param_values
                    .insert("mid_side_ratio".to_string(), mid_w / 100.0 * 1.25);
                state
                    .node_param_values
                    .insert("haas_delay_ms".to_string(), haas_ms);

                if let Some(bus) = param_bus {
                    let pid_delay = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_delay).is_some() {
                        bus.set(pid_delay, haas_ms);
                    }
                    let pid_width = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_width).is_some() {
                        bus.set(pid_width, mid_w);
                    }
                }
            }
        }

        // Center Reference Axis
        let mid_y = sw_rect.center().y;
        sw_painter.line_segment(
            [
                egui::pos2(sw_rect.left(), mid_y),
                egui::pos2(sw_rect.right(), mid_y),
            ],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(60, 80, 110, 80)),
        );

        // Width Spread Bars
        let norm_w =
            crate::views::stereo_widener_view::StereoWidenerView::width_to_normalized(mid_w);
        let norm_h =
            crate::views::stereo_widener_view::StereoWidenerView::haas_delay_to_normalized(haas_ms);

        let spread_w = (sw_rect.width() * 0.40) * norm_w;
        let cx = sw_rect.center().x;
        sw_painter.line_segment(
            [
                egui::pos2(cx - spread_w, mid_y),
                egui::pos2(cx + spread_w, mid_y),
            ],
            Stroke::new(3.0_f32, Color32::from_rgb(0, 255, 180)),
        );

        // Interactive Width / Haas Puck
        let puck_x = sw_rect.left() + norm_w * sw_rect.width();
        let puck_y = sw_rect.bottom() - norm_h * (sw_rect.height() - 12.0) - 6.0;
        sw_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(0, 255, 180),
        );
        sw_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(255, 255, 255)),
        );

        // Readout
        sw_painter.text(
            egui::pos2(sw_rect.right() - 4.0, sw_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "WIDENER\nMidW:{:.0}%\nHaas:{:.1}ms\nCorr:{:+.2}",
                mid_w, haas_ms, corr
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 255, 180),
        );

        if sw_resp.hovered() {
            let _ = sw_resp.on_hover_text(format!(
                "Psychoacoustic Stereo Widener HUD\nMid Width: {:.0}% | Haas Delay: {:.1} ms\nCorrelation: {:+.2}\n[Drag: Mid Width % (X) / Haas Delay ms (Y) Puck]",
                mid_w, haas_ms, corr
            ));
        }
    } else if flags.is_subharmonic_synth {
        // Psychoacoustic Subharmonic Synth Mini View
        let (sub_resp, sub_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let sub_rect = sub_resp.rect;
        sub_painter.rect_filled(sub_rect, 2.0, Color32::from_rgb(12, 10, 24));

        let mut fc_hz = state
            .node_param_values
            .get("crossover_freq_hz")
            .or_else(|| state.node_param_values.get("frequency"))
            .copied()
            .unwrap_or(80.0);
        let mut drive_db = state
            .node_param_values
            .get("sub_drive_db")
            .or_else(|| state.node_param_values.get("drive"))
            .copied()
            .unwrap_or(4.5);
        let phase = state
            .node_param_values
            .get("phase_alignment_deg")
            .or_else(|| state.node_param_values.get("phase"))
            .copied()
            .unwrap_or(0.0);

        if sub_resp.dragged() {
            if let Some(pos) = sub_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - sub_rect.left()) / sub_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - sub_rect.top()) / sub_rect.height())).clamp(0.0, 1.0);
                fc_hz =
                    crate::views::subharmonic_synth_view::SubharmonicSynthView::normalized_to_freq(
                        norm_x,
                    );
                drive_db =
                    crate::views::subharmonic_synth_view::SubharmonicSynthView::normalized_to_drive(
                        norm_y,
                    );
                state
                    .node_param_values
                    .insert("crossover_freq_hz".to_string(), fc_hz);
                state
                    .node_param_values
                    .insert("frequency".to_string(), fc_hz);
                state
                    .node_param_values
                    .insert("sub_drive_db".to_string(), drive_db);
                state
                    .node_param_values
                    .insert("drive".to_string(), drive_db);

                if let Some(bus) = param_bus {
                    let pid_drive = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_drive).is_some() {
                        bus.set(pid_drive, drive_db);
                    }
                    let pid_freq = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_freq).is_some() {
                        bus.set(pid_freq, fc_hz);
                    }
                }
            }
        }

        // Subharmonic Energy Bars preview
        let norm_fc =
            crate::views::subharmonic_synth_view::SubharmonicSynthView::freq_to_normalized(fc_hz);
        let norm_dr =
            crate::views::subharmonic_synth_view::SubharmonicSynthView::drive_to_normalized(
                drive_db,
            );

        // Draw baseline
        sub_painter.line_segment(
            [
                egui::pos2(sub_rect.left(), sub_rect.bottom() - 8.0),
                egui::pos2(sub_rect.right(), sub_rect.bottom() - 8.0),
            ],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(100, 70, 160, 80)),
        );

        // Sub-octave bar indicator
        let bar_h1 = (norm_dr * (sub_rect.height() - 20.0)).clamp(4.0, sub_rect.height() - 20.0);
        let bar_h2 =
            (norm_dr * 0.7 * (sub_rect.height() - 20.0)).clamp(3.0, sub_rect.height() - 20.0);
        let b1_rect = egui::Rect::from_min_max(
            egui::pos2(sub_rect.left() + 12.0, sub_rect.bottom() - 8.0 - bar_h1),
            egui::pos2(sub_rect.left() + 24.0, sub_rect.bottom() - 8.0),
        );
        let b2_rect = egui::Rect::from_min_max(
            egui::pos2(sub_rect.left() + 28.0, sub_rect.bottom() - 8.0 - bar_h2),
            egui::pos2(sub_rect.left() + 40.0, sub_rect.bottom() - 8.0),
        );
        sub_painter.rect_filled(b1_rect, 2.0, Color32::from_rgb(180, 90, 255));
        sub_painter.rect_filled(b2_rect, 2.0, Color32::from_rgb(140, 60, 220));

        // Interactive Frequency/Drive Puck
        let puck_x = sub_rect.left() + norm_fc * (sub_rect.width() - 55.0) + 48.0;
        let puck_y = sub_rect.bottom() - norm_dr * (sub_rect.height() - 22.0) - 10.0;
        sub_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(180, 90, 255),
        );
        sub_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        // Readout
        sub_painter.text(
            egui::pos2(sub_rect.right() - 4.0, sub_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "SUB-SYNTH\nFc:{:.0}Hz\nDrv:{:+.1}dB\nPhs:{:+.0}°",
                fc_hz, drive_db, phase
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(180, 90, 255),
        );

        if sub_resp.hovered() {
            let _ = sub_resp.on_hover_text(format!(
                "Psychoacoustic Subharmonic Synth HUD\nCrossover: {:.1} Hz | Drive: {:+.1} dB\nPhase: {:+.1}°\n[Drag: Crossover Hz (X) / Sub Drive dB (Y) Puck]",
                fc_hz, drive_db, phase
            ));
        }
    } else if flags.is_tape_flutter {
        // Analog Tape Flutter/Wow Mini View
        let (tf_resp, tf_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let tf_rect = tf_resp.rect;
        tf_painter.rect_filled(tf_rect, 2.0, Color32::from_rgb(18, 12, 8));

        let mut drive_db = state
            .node_param_values
            .get("saturation_drive_db")
            .or_else(|| state.node_param_values.get("drive"))
            .copied()
            .unwrap_or(6.5);
        let mut wow_pct = state
            .node_param_values
            .get("wow_depth_percent")
            .or_else(|| state.node_param_values.get("wow_depth"))
            .copied()
            .unwrap_or(35.0);
        let flutter_pct = state
            .node_param_values
            .get("flutter_depth_percent")
            .or_else(|| state.node_param_values.get("flutter_depth"))
            .copied()
            .unwrap_or(25.0);

        if tf_resp.dragged() {
            if let Some(pos) = tf_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - tf_rect.left()) / tf_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - tf_rect.top()) / tf_rect.height())).clamp(0.0, 1.0);
                drive_db =
                    crate::views::tape_flutter_view::TapeFlutterView::normalized_to_drive(norm_x);
                wow_pct =
                    crate::views::tape_flutter_view::TapeFlutterView::normalized_to_modulation(
                        norm_y,
                    );
                state
                    .node_param_values
                    .insert("saturation_drive_db".to_string(), drive_db);
                state
                    .node_param_values
                    .insert("drive".to_string(), drive_db);
                state
                    .node_param_values
                    .insert("wow_depth_percent".to_string(), wow_pct);
                state
                    .node_param_values
                    .insert("wow_depth".to_string(), wow_pct);

                if let Some(bus) = param_bus {
                    let pid_drive = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_drive).is_some() {
                        bus.set(pid_drive, drive_db);
                    }
                    let pid_wow = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_wow).is_some() {
                        bus.set(pid_wow, wow_pct);
                    }
                }
            }
        }

        // Mini Hysteresis Curve Preview
        let steps = 24;
        let mut curve_pts = Vec::with_capacity(steps);
        let mid_y = tf_rect.center().y;
        let drive_gain = 10.0_f32.powf(drive_db / 20.0);
        for i in 0..steps {
            let t = i as f32 / (steps - 1) as f32;
            let px = tf_rect.left() + t * (tf_rect.width() - 55.0);
            let x = (t * 2.0 - 1.0) * drive_gain * 0.5;
            let y = (x / (1.0 + x * x).sqrt()).clamp(-1.0, 1.0);
            let py = mid_y - y * (tf_rect.height() * 0.38);
            curve_pts.push(egui::pos2(px, py));
        }
        tf_painter.add(egui::Shape::line(
            curve_pts,
            Stroke::new(1.8_f32, Color32::from_rgb(255, 107, 43)),
        ));

        // Interactive Drive/Wow Puck
        let norm_dr =
            crate::views::tape_flutter_view::TapeFlutterView::drive_to_normalized(drive_db);
        let norm_wow =
            crate::views::tape_flutter_view::TapeFlutterView::modulation_to_normalized(wow_pct);
        let puck_x = tf_rect.left() + norm_dr * (tf_rect.width() - 55.0);
        let puck_y = tf_rect.bottom() - norm_wow * (tf_rect.height() - 20.0) - 10.0;
        tf_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(255, 107, 43),
        );
        tf_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        // Readout
        tf_painter.text(
            egui::pos2(tf_rect.right() - 4.0, tf_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "TAPE FLUTTER\nDrv:{:+.1}dB\nWow:{:.0}%\nFlut:{:.0}%",
                drive_db, wow_pct, flutter_pct
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 107, 43),
        );

        if tf_resp.hovered() {
            let _ = tf_resp.on_hover_text(format!(
                "Analog Tape Flutter & Saturation HUD\nDrive: {:+.1} dB | Wow Drift: {:.0}%\nScrape Flutter: {:.0}%\n[Drag: Saturation Drive dB (X) / Wow Depth % (Y) Puck]",
                drive_db, wow_pct, flutter_pct
            ));
        }
    } else {
        return false;
    }
    true
}

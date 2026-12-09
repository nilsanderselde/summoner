#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_09(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_neural_inpaint {
        // Neural Diffusion Audio Inpainter & Spectral Repair Mini Visualizer
        let (nip_resp, nip_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let nip_rect = nip_resp.rect;
        nip_painter.rect_filled(nip_rect, 2.0, Color32::from_rgb(10, 16, 24));

        let mut time_ms = state
            .node_param_values
            .get("mask_center_time_ms")
            .copied()
            .unwrap_or(250.0);
        let mut freq_hz = state
            .node_param_values
            .get("mask_center_freq_hz")
            .copied()
            .unwrap_or(1000.0);
        let duration_ms = state
            .node_param_values
            .get("mask_duration_ms")
            .copied()
            .unwrap_or(45.0);
        let steps = state
            .node_param_values
            .get("diffusion_steps")
            .copied()
            .unwrap_or(25.0) as usize;
        let guidance = state
            .node_param_values
            .get("guidance_scale")
            .copied()
            .unwrap_or(4.5);

        let center = nip_rect.center();
        let max_box = 24.0;
        let nip_box = egui::Rect::from_center_size(
            egui::pos2(nip_rect.left() + 32.0, center.y),
            egui::vec2(max_box * 2.0, max_box * 2.0),
        );
        nip_painter.rect_filled(nip_box, 1.0, Color32::from_rgb(14, 22, 34));
        nip_painter.rect_stroke(
            nip_box,
            1.0,
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 80)),
        );

        if nip_resp.dragged() {
            if let Some(pos) = nip_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - nip_box.left()) / (max_box * 2.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - (pos.y - nip_box.top()) / (max_box * 2.0)).clamp(0.0, 1.0);
                time_ms = crate::views::neural_inpaint_view::NeuralInpaintView::normalized_to_time(
                    norm_x,
                );
                freq_hz = crate::views::neural_inpaint_view::NeuralInpaintView::normalized_to_freq(
                    norm_y,
                );

                state
                    .node_param_values
                    .insert("mask_center_time_ms".to_string(), time_ms);
                state
                    .node_param_values
                    .insert("mask_center_freq_hz".to_string(), freq_hz);

                if let Some(bus) = param_bus {
                    let pid_time = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_freq = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_time).is_some() {
                        bus.set(pid_time, time_ms);
                    }
                    if bus.get(pid_freq).is_some() {
                        bus.set(pid_freq, freq_hz);
                    }
                }
            }
        }

        // Grid crosshairs
        nip_painter.line_segment(
            [
                egui::pos2(nip_box.left(), nip_box.center().y),
                egui::pos2(nip_box.right(), nip_box.center().y),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 80)),
        );
        nip_painter.line_segment(
            [
                egui::pos2(nip_box.center().x, nip_box.top()),
                egui::pos2(nip_box.center().x, nip_box.bottom()),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 80)),
        );

        // Inpaint Mask Puck
        let norm_t =
            crate::views::neural_inpaint_view::NeuralInpaintView::time_to_normalized(time_ms);
        let norm_f =
            crate::views::neural_inpaint_view::NeuralInpaintView::freq_to_normalized(freq_hz);
        let px = nip_box.left() + norm_t * (max_box * 2.0);
        let py = nip_box.bottom() - norm_f * (max_box * 2.0);
        nip_painter.circle_filled(egui::pos2(px, py), 3.5, Color32::from_rgb(0, 229, 255));
        nip_painter.circle_stroke(
            egui::pos2(px, py),
            5.5,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 107, 43, 180)),
        );

        // Mask rectangle preview
        let mask_w = (duration_ms / 500.0) * (max_box * 2.0) * 1.5;
        let mask_rect = egui::Rect::from_center_size(
            egui::pos2(px, py),
            egui::vec2(mask_w.clamp(6.0, 36.0), 12.0),
        );
        nip_painter.rect_stroke(
            mask_rect,
            1.0,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 107, 43, 140)),
        );

        // Diffusion step progress bars preview
        let bars_left = nip_rect.left() + 72.0;
        let bars_w = nip_rect.right() - bars_left - 8.0;
        let num_steps = steps.clamp(5, 30);
        let step_w = (bars_w / num_steps as f32 - 1.0).max(1.5);
        let step_bottom = nip_rect.center().y + 18.0;
        for i in 0..num_steps {
            let bx = bars_left + i as f32 * (step_w + 1.0);
            let bh = ((i + 1) as f32 / num_steps as f32 * 22.0).clamp(3.0, 24.0);
            let col = if i < num_steps / 2 {
                Color32::from_rgb(0, 229, 255)
            } else {
                Color32::from_rgb(255, 215, 0)
            };
            nip_painter.rect_filled(
                egui::Rect::from_min_size(egui::pos2(bx, step_bottom - bh), egui::vec2(step_w, bh)),
                1.0,
                col,
            );
        }

        // Readout
        nip_painter.text(
            egui::pos2(nip_rect.right() - 4.0, nip_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "DIFFUSION INPAINT\n{:.1}ms @ {:.0}Hz\nSteps: {} | Guide: {:.1}x",
                time_ms, freq_hz, steps, guidance
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if nip_resp.hovered() {
            let _ = nip_resp.on_hover_text(format!(
                "Neural Diffusion Audio Inpainter HUD\nCenter: {:.1} ms @ {:.0} Hz | Duration: {:.1} ms\nDiffusion Steps: {} | Guidance: {:.1}x\n[Drag: Time (X) / Frequency (Y) Puck]",
                time_ms, freq_hz, duration_ms, steps, guidance
            ));
        }
    } else if flags.is_neural_timbre {
        // Neural Timbre Transfer Morphing Mini Visualizer
        let (nt_resp, nt_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let nt_rect = nt_resp.rect;
        nt_painter.rect_filled(nt_rect, 2.0, Color32::from_rgb(20, 10, 16));

        let mut z1 = state
            .node_param_values
            .get("latent_z1")
            .copied()
            .unwrap_or(0.45);
        let mut z2 = state
            .node_param_values
            .get("latent_z2")
            .copied()
            .unwrap_or(-0.30);
        let flow = state
            .node_param_values
            .get("flow_rate_hz")
            .copied()
            .unwrap_or(1.20);
        let blend = state
            .node_param_values
            .get("residual_blend")
            .copied()
            .unwrap_or(0.20);
        let conv = state
            .node_param_values
            .get("timbre_convergence_pct")
            .copied()
            .unwrap_or(99.4);

        let center = nt_rect.center();
        let max_box = 24.0;
        let nt_box = egui::Rect::from_center_size(
            egui::pos2(nt_rect.left() + 32.0, center.y),
            egui::vec2(max_box * 2.0, max_box * 2.0),
        );
        nt_painter.rect_filled(nt_box, 1.0, Color32::from_rgb(28, 14, 22));
        nt_painter.rect_stroke(
            nt_box,
            1.0,
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(244, 63, 94, 80)),
        );

        if nt_resp.dragged() {
            if let Some(pos) = nt_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - nt_box.left()) / (max_box * 2.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - (pos.y - nt_box.top()) / (max_box * 2.0)).clamp(0.0, 1.0);
                z1 =
                    crate::views::neural_timbre_view::NeuralTimbreView::normalized_to_coord(norm_x);
                z2 =
                    crate::views::neural_timbre_view::NeuralTimbreView::normalized_to_coord(norm_y);

                state.node_param_values.insert("latent_z1".to_string(), z1);
                state.node_param_values.insert("latent_z2".to_string(), z2);

                if let Some(bus) = param_bus {
                    let pid_z1 = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_z2 = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_z1).is_some() {
                        bus.set(pid_z1, z1);
                    }
                    if bus.get(pid_z2).is_some() {
                        bus.set(pid_z2, z2);
                    }
                }
            }
        }

        // Grid crosshairs
        nt_painter.line_segment(
            [
                egui::pos2(nt_box.left(), nt_box.center().y),
                egui::pos2(nt_box.right(), nt_box.center().y),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(244, 63, 94, 80)),
        );
        nt_painter.line_segment(
            [
                egui::pos2(nt_box.center().x, nt_box.top()),
                egui::pos2(nt_box.center().x, nt_box.bottom()),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(244, 63, 94, 80)),
        );

        // Timbre Puck
        let norm_z1 = crate::views::neural_timbre_view::NeuralTimbreView::coord_to_normalized(z1);
        let norm_z2 = crate::views::neural_timbre_view::NeuralTimbreView::coord_to_normalized(z2);
        let px = nt_box.left() + norm_z1 * (max_box * 2.0);
        let py = nt_box.bottom() - norm_z2 * (max_box * 2.0);
        nt_painter.circle_filled(egui::pos2(px, py), 3.5, Color32::from_rgb(244, 63, 94));
        nt_painter.circle_stroke(
            egui::pos2(px, py),
            5.5,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 160)),
        );

        // Spectral envelope trajectory preview curve
        let curve_left = nt_rect.left() + 72.0;
        let curve_w = nt_rect.right() - curve_left - 8.0;
        let curve_center_y = nt_rect.center().y + 8.0;
        let steps = 16;
        let mut prev_pt: Option<egui::Pos2> = None;
        for s in 0..=steps {
            let frac = s as f32 / steps as f32;
            let y_env = ((frac * 3.14159 * 2.0 + z1).sin() * 0.5 + (frac * 6.28 + z2).cos() * 0.3)
                * (0.6 + 0.4 * blend);
            let cur_pt = egui::pos2(curve_left + frac * curve_w, curve_center_y - y_env * 20.0);
            if let Some(p) = prev_pt {
                nt_painter.line_segment(
                    [p, cur_pt],
                    Stroke::new(1.2_f32, Color32::from_rgb(244, 63, 94)),
                );
            }
            prev_pt = Some(cur_pt);
        }

        // Readout
        nt_painter.text(
            egui::pos2(nt_rect.right() - 4.0, nt_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "TIMBRE FLOW\nZ: ({:.2}, {:.2})\nFlow: {:.2}Hz | {:.0}%",
                z1,
                z2,
                flow,
                blend * 100.0
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(244, 63, 94),
        );

        if nt_resp.hovered() {
            let _ = nt_resp.on_hover_text(format!(
                "Neural Timbre Transfer Morphing Resynthesizer HUD\nLatent Coord: ({:.2}, {:.2}) | Flow Rate: {:.2} Hz\nResidual Blend: {:.0}% | Convergence: {:.1}%\n[Drag: Latent Z1 (X) / Z2 (Y) Puck]",
                z1, z2, flow, blend * 100.0, conv
            ));
        }
    } else if flags.is_bitcrusher {
        // Tactile Bitcrusher & Quantization Mini Visualizer
        let (bc_resp, bc_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let bc_rect = bc_resp.rect;
        bc_painter.rect_filled(bc_rect, 2.0, Color32::from_rgb(14, 10, 8));

        let mut bits = state
            .node_param_values
            .get("bit_depth")
            .copied()
            .unwrap_or(6.5);
        let mut downsample = state
            .node_param_values
            .get("downsample_ratio")
            .copied()
            .unwrap_or(8.0);
        let jitter = state
            .node_param_values
            .get("jitter_pct")
            .copied()
            .unwrap_or(12.0);
        let drive = state
            .node_param_values
            .get("pre_drive_db")
            .copied()
            .unwrap_or(4.5);
        let mix = state
            .node_param_values
            .get("mix_pct")
            .copied()
            .unwrap_or(100.0);

        let center = bc_rect.center();
        let max_box = 24.0;
        let bc_box = egui::Rect::from_center_size(
            egui::pos2(bc_rect.left() + 32.0, center.y),
            egui::vec2(max_box * 2.0, max_box * 2.0),
        );
        bc_painter.rect_filled(bc_box, 1.0, Color32::from_rgb(24, 16, 12));
        bc_painter.rect_stroke(
            bc_box,
            1.0,
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(255, 107, 43, 80)),
        );

        if bc_resp.dragged() {
            if let Some(pos) = bc_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - bc_box.left()) / (max_box * 2.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - (pos.y - bc_box.top()) / (max_box * 2.0)).clamp(0.0, 1.0);
                bits = crate::views::bitcrusher_morph_view::BitcrusherMorphView::normalized_to_bit(
                    norm_x,
                );
                downsample = crate::views::bitcrusher_morph_view::BitcrusherMorphView::normalized_to_downsample(1.0 - norm_y);

                state
                    .node_param_values
                    .insert("bit_depth".to_string(), bits);
                state
                    .node_param_values
                    .insert("downsample_ratio".to_string(), downsample);

                if let Some(bus) = param_bus {
                    let pid_bits = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_down = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_bits).is_some() {
                        bus.set(pid_bits, bits);
                    }
                    if bus.get(pid_down).is_some() {
                        bus.set(pid_down, downsample);
                    }
                }
            }
        }

        // Grid crosshairs
        bc_painter.line_segment(
            [
                egui::pos2(bc_box.left(), bc_box.center().y),
                egui::pos2(bc_box.right(), bc_box.center().y),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(255, 107, 43, 80)),
        );
        bc_painter.line_segment(
            [
                egui::pos2(bc_box.center().x, bc_box.top()),
                egui::pos2(bc_box.center().x, bc_box.bottom()),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(255, 107, 43, 80)),
        );

        // Bitcrusher Puck
        let norm_bits =
            crate::views::bitcrusher_morph_view::BitcrusherMorphView::bit_to_normalized(bits);
        let norm_down = 1.0
            - crate::views::bitcrusher_morph_view::BitcrusherMorphView::downsample_to_normalized(
                downsample,
            );
        let px = bc_box.left() + norm_bits * (max_box * 2.0);
        let py = bc_box.bottom() - norm_down * (max_box * 2.0);
        bc_painter.circle_filled(egui::pos2(px, py), 3.5, Color32::from_rgb(255, 107, 43));
        bc_painter.circle_stroke(
            egui::pos2(px, py),
            5.5,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 160)),
        );

        // Quantization staircase curve preview
        let curve_left = bc_rect.left() + 72.0;
        let curve_w = bc_rect.right() - curve_left - 8.0;
        let curve_center_y = bc_rect.center().y + 8.0;
        let steps = 16;
        let levels = 2.0_f32.powf(bits.clamp(1.0, 16.0));
        let mut prev_pt: Option<egui::Pos2> = None;
        for s in 0..=steps {
            let t = -1.0 + (s as f32 / steps as f32) * 2.0;
            let q = (t * levels * 0.5).round() / (levels * 0.5);
            let cur_pt = egui::pos2(
                curve_left + (s as f32 / steps as f32) * curve_w,
                curve_center_y - q.clamp(-1.0, 1.0) * 20.0,
            );
            if let Some(p) = prev_pt {
                bc_painter.line_segment(
                    [p, cur_pt],
                    Stroke::new(1.2_f32, Color32::from_rgb(255, 107, 43)),
                );
            }
            prev_pt = Some(cur_pt);
        }

        // Readout
        bc_painter.text(
            egui::pos2(bc_rect.right() - 4.0, bc_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "BITCRUSHER\nBits: {:.1} | Down: {:.1}x\nJitter: {:.0}% | Mix: {:.0}%",
                bits, downsample, jitter, mix
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 107, 43),
        );

        if bc_resp.hovered() {
            let _ = bc_resp.on_hover_text(format!(
                "Tactile Bitcrusher & Morphology HUD\nBit Depth: {:.1} bits | Downsample: {:.1}x\nJitter: {:.0}% | Pre-Drive: {:+.1} dB\n[Drag: Bits (X) / Downsample (Y) Puck]",
                bits, downsample, jitter, drive
            ));
        }
    } else if flags.is_bbd_chorus {
        // Multi-Voice Analog Bucket-Brigade (BBD) Chorus Mini Visualizer
        let (bbd_resp, bbd_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let bbd_rect = bbd_resp.rect;
        bbd_painter.rect_filled(bbd_rect, 2.0, Color32::from_rgb(8, 16, 24));

        let mut spread = state
            .node_param_values
            .get("stereo_spread_percent")
            .copied()
            .unwrap_or(85.0);
        let mut feedback = state
            .node_param_values
            .get("feedback_percent")
            .copied()
            .unwrap_or(30.0);
        let mix = state
            .node_param_values
            .get("mix_percent")
            .copied()
            .unwrap_or(50.0);
        let clock = state
            .node_param_values
            .get("bbd_clock_rate_khz")
            .copied()
            .unwrap_or(44.1);

        let center = bbd_rect.center();
        let max_box = 24.0;
        let bbd_box = egui::Rect::from_center_size(
            egui::pos2(bbd_rect.left() + 32.0, center.y),
            egui::vec2(max_box * 2.0, max_box * 2.0),
        );
        bbd_painter.rect_filled(bbd_box, 1.0, Color32::from_rgb(12, 24, 34));
        bbd_painter.rect_stroke(
            bbd_box,
            1.0,
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 80)),
        );

        if bbd_resp.dragged() {
            if let Some(pos) = bbd_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - bbd_box.left()) / (max_box * 2.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - (pos.y - bbd_box.top()) / (max_box * 2.0)).clamp(0.0, 1.0);
                spread = crate::views::bbd_chorus_view::BbdChorusView::normalized_to_spread(norm_x);
                feedback =
                    crate::views::bbd_chorus_view::BbdChorusView::normalized_to_feedback(norm_y);

                state
                    .node_param_values
                    .insert("stereo_spread_percent".to_string(), spread);
                state
                    .node_param_values
                    .insert("feedback_percent".to_string(), feedback);

                if let Some(bus) = param_bus {
                    let pid_spr = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_fb = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_spr).is_some() {
                        bus.set(pid_spr, spread);
                    }
                    if bus.get(pid_fb).is_some() {
                        bus.set(pid_fb, feedback);
                    }
                }
            }
        }

        // Grid crosshairs
        bbd_painter.line_segment(
            [
                egui::pos2(bbd_box.left(), bbd_box.center().y),
                egui::pos2(bbd_box.right(), bbd_box.center().y),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 80)),
        );
        bbd_painter.line_segment(
            [
                egui::pos2(bbd_box.center().x, bbd_box.top()),
                egui::pos2(bbd_box.center().x, bbd_box.bottom()),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 80)),
        );

        // BBD Spatial Puck
        let norm_spr = crate::views::bbd_chorus_view::BbdChorusView::spread_to_normalized(spread);
        let norm_fb =
            crate::views::bbd_chorus_view::BbdChorusView::feedback_to_normalized(feedback);
        let px = bbd_box.left() + norm_spr * (max_box * 2.0);
        let py = bbd_box.bottom() - norm_fb * (max_box * 2.0);
        bbd_painter.circle_filled(egui::pos2(px, py), 3.5, Color32::from_rgb(0, 229, 255));
        bbd_painter.circle_stroke(
            egui::pos2(px, py),
            5.5,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 160)),
        );

        // Lissajous stereo phase ellipse preview
        let curve_left = bbd_rect.left() + 72.0;
        let curve_w = bbd_rect.right() - curve_left - 8.0;
        let curve_center_y = bbd_rect.center().y + 8.0;
        let steps = 24;
        let mut prev_pt: Option<egui::Pos2> = None;
        for s in 0..=steps {
            let theta = (s as f32 / steps as f32) * std::f32::consts::TAU;
            let phase_diff = (feedback / 100.0) * 1.5;
            let lx = theta.sin() * (spread / 100.0).clamp(0.2, 1.0);
            let ry = (theta + phase_diff).sin();
            let cur_pt = egui::pos2(
                curve_left + (lx * 0.5 + 0.5) * curve_w,
                curve_center_y - ry * 18.0,
            );
            if let Some(p) = prev_pt {
                bbd_painter.line_segment(
                    [p, cur_pt],
                    Stroke::new(1.2_f32, Color32::from_rgb(0, 229, 255)),
                );
            }
            prev_pt = Some(cur_pt);
        }

        // Readout
        bbd_painter.text(
            egui::pos2(bbd_rect.right() - 4.0, bbd_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "BBD CHORUS\nSpread: {:.0}% | FB: {:+.0}%\nMix: {:.0}% | {:.1}kHz",
                spread, feedback, mix, clock
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if bbd_resp.hovered() {
            let _ = bbd_resp.on_hover_text(format!(
                "Multi-Voice BBD Chorus Matrix HUD\nStereo Spread: {:.0}% | Feedback: {:+.0}%\nDry/Wet Mix: {:.0}% | Clock Rate: {:.1} kHz\n[Drag: Spread (X) / Feedback (Y) Puck]",
                spread, feedback, mix, clock
            ));
        }
    } else if flags.is_tube {
        // Vacuum Tube Triode Bias & Harmonic Distortion Mini Visualizer
        let (tb_resp, tb_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let tb_rect = tb_resp.rect;
        tb_painter.rect_filled(tb_rect, 2.0, Color32::from_rgb(14, 12, 10));

        let mut bias_v = state
            .node_param_values
            .get("bias_voltage_v")
            .copied()
            .unwrap_or(-1.85);
        let mut drive_db = state
            .node_param_values
            .get("drive_warmth_db")
            .copied()
            .unwrap_or(8.5);
        let plate_v = state
            .node_param_values
            .get("plate_voltage_v")
            .copied()
            .unwrap_or(250.0);

        if tb_resp.dragged() {
            if let Some(pos) = tb_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - tb_rect.left()) / tb_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - tb_rect.top()) / tb_rect.height())).clamp(0.0, 1.0);
                bias_v = -4.0 + norm_x * 4.0;
                drive_db = norm_y * 24.0;
                state
                    .node_param_values
                    .insert("bias_voltage_v".to_string(), bias_v);
                state
                    .node_param_values
                    .insert("drive_warmth_db".to_string(), drive_db);
                if let Some(bus) = param_bus {
                    let pid_bias = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_bias).is_some() {
                        bus.set(pid_bias, bias_v);
                    }
                    let pid_drive = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 2,
                    );
                    if bus.get(pid_drive).is_some() {
                        bus.set(pid_drive, drive_db);
                    }
                }
            }
        }

        // Load-line representation
        tb_painter.line_segment(
            [
                egui::pos2(tb_rect.left() + 8.0, tb_rect.top() + 14.0),
                egui::pos2(tb_rect.left() + 76.0, tb_rect.bottom() - 10.0),
            ],
            Stroke::new(1.2_f32, Color32::from_rgb(255, 107, 43)),
        );

        // Q-point puck
        let norm_b = ((bias_v - (-4.0)) / 4.0).clamp(0.0, 1.0);
        let norm_d = (drive_db / 24.0).clamp(0.0, 1.0);
        let q_x = tb_rect.left() + 8.0 + norm_b * 68.0;
        let q_y = tb_rect.bottom() - 10.0 - norm_d * 44.0;
        tb_painter.circle_filled(egui::pos2(q_x, q_y), 4.0, Color32::from_rgb(255, 215, 0));
        tb_painter.circle_stroke(
            egui::pos2(q_x, q_y),
            6.0,
            Stroke::new(1.0_f32, Color32::from_rgb(255, 240, 150)),
        );

        // Harmonic bars preview (f0..5f0)
        let bar_base_x = tb_rect.left() + 90.0;
        for i in 0..5 {
            let bx = bar_base_x + (i as f32) * 8.0;
            let bh = match i {
                0 => 32.0,
                1 => (drive_db / 24.0 * 24.0).max(6.0),
                2 => (drive_db / 24.0 * 18.0).max(4.0),
                3 => (drive_db / 24.0 * 12.0).max(2.0),
                _ => (drive_db / 24.0 * 8.0).max(1.0),
            };
            let b_col = if i == 0 {
                Color32::from_rgb(0, 229, 255)
            } else if i % 2 == 1 {
                Color32::from_rgb(255, 215, 0)
            } else {
                Color32::from_rgb(255, 107, 43)
            };
            tb_painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(bx, tb_rect.bottom() - 10.0 - bh),
                    egui::pos2(bx + 6.0, tb_rect.bottom() - 10.0),
                ),
                1.0,
                b_col,
            );
        }

        // Readout
        tb_painter.text(
            egui::pos2(tb_rect.right() - 4.0, tb_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "TUBE BIAS\n{:.2}V | +{:.1}dB\n{:.0}V DC",
                bias_v, drive_db, plate_v
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 215, 0),
        );

        if tb_resp.hovered() {
            let _ = tb_resp.on_hover_text(format!(
                "Vacuum Tube Triode Bias & Harmonic Distortion HUD\nGrid Bias: {:.2} V DC | Drive Warmth: +{:.1} dB\nPlate Voltage: {:.0} V DC\n[Drag: Grid Bias (X) / Drive (Y) Puck]",
                bias_v, drive_db, plate_v
            ));
        }
    } else if flags.is_tape {
        // Analog Tape Saturation & Magnetic Hysteresis Mini Visualizer
        let (tp_resp, tp_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let tp_rect = tp_resp.rect;
        tp_painter.rect_filled(tp_rect, 2.0, Color32::from_rgb(12, 14, 20));

        let mut drive = state.node_param_values.get("drive").copied().unwrap_or(2.0);
        let mut sat = state
            .node_param_values
            .get("saturation")
            .copied()
            .unwrap_or(0.6);
        let bias = state.node_param_values.get("bias").copied().unwrap_or(0.0);

        if tp_resp.dragged() {
            if let Some(pos) = tp_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - tp_rect.left()) / tp_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - tp_rect.top()) / tp_rect.height())).clamp(0.0, 1.0);
                drive = 0.1 + norm_x * (10.0 - 0.1);
                sat = norm_y;
                state.node_param_values.insert("drive".to_string(), drive);
                state
                    .node_param_values
                    .insert("saturation".to_string(), sat);
                if let Some(bus) = param_bus {
                    let pid_drv = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_drv).is_some() {
                        bus.set(pid_drv, drive);
                    }
                    let pid_sat = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_sat).is_some() {
                        bus.set(pid_sat, sat);
                    }
                }
            }
        }

        // Center crosshair
        let center_x = tp_rect.left() + 48.0;
        let center_y = tp_rect.center().y;
        tp_painter.line_segment(
            [
                egui::pos2(center_x, tp_rect.top() + 8.0),
                egui::pos2(center_x, tp_rect.bottom() - 8.0),
            ],
            Stroke::new(0.6_f32, Color32::from_rgb(35, 48, 68)),
        );
        tp_painter.line_segment(
            [
                egui::pos2(center_x - 38.0, center_y),
                egui::pos2(center_x + 38.0, center_y),
            ],
            Stroke::new(0.6_f32, Color32::from_rgb(35, 48, 68)),
        );

        // Hysteresis B-H loop preview (16 points)
        let steps = 16;
        let mut prev_pt = None;
        for i in 0..=steps {
            let t = (i as f32 / steps as f32) * std::f32::consts::TAU;
            let h = t.sin();
            let b = ((h + bias * 0.2).tanh() * sat + 0.25 * (t - 0.4).cos()).clamp(-1.0, 1.0);
            let px = center_x + h * 34.0;
            let py = center_y - b * 24.0;
            let cur_pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                tp_painter.line_segment(
                    [prev, cur_pt],
                    Stroke::new(1.2_f32, Color32::from_rgb(255, 179, 0)),
                );
            }
            prev_pt = Some(cur_pt);
        }

        // Puck
        let norm_drv = ((drive - 0.1) / (10.0 - 0.1)).clamp(0.0, 1.0);
        let puck_x = center_x - 34.0 + norm_drv * 68.0;
        let puck_y = center_y + 24.0 - sat * 48.0;
        tp_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(255, 179, 0),
        );
        tp_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.0,
            Stroke::new(1.0_f32, Color32::from_rgb(255, 220, 120)),
        );

        // Readout
        tp_painter.text(
            egui::pos2(tp_rect.right() - 4.0, tp_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "TAPE SAT\nDrv: {:.1}x | Sat: {:.0}%\nBias: {:+.1}",
                drive,
                sat * 100.0,
                bias
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 179, 0),
        );

        if tp_resp.hovered() {
            let _ = tp_resp.on_hover_text(format!(
                "Analog Tape Saturation & Magnetic Hysteresis HUD\nDrive: {:.1}x | Saturation: {:.0}%\nAC Bias: {:+.2}\n[Drag: Drive (X) / Saturation (Y) Puck]",
                drive, sat * 100.0, bias
            ));
        }
    } else if flags.is_ladder {
        // Analog Ladder 24dB/oct Filter Mini Visualizer
        let (lf_resp, lf_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let lf_rect = lf_resp.rect;
        lf_painter.rect_filled(lf_rect, 2.0, Color32::from_rgb(10, 14, 22));

        let mut cutoff = state
            .node_param_values
            .get("cutoff_freq_hz")
            .copied()
            .unwrap_or(1450.0);
        let mut res = state
            .node_param_values
            .get("resonance_q")
            .copied()
            .unwrap_or(6.5);
        let drive = state
            .node_param_values
            .get("drive_saturation")
            .copied()
            .unwrap_or(35.0);

        if lf_resp.dragged() {
            if let Some(pos) = lf_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - lf_rect.left()) / lf_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - lf_rect.top()) / lf_rect.height())).clamp(0.0, 1.0);
                cutoff =
                    crate::views::ladder_filter_view::LadderFilterView::normalized_to_freq(norm_x);
                res = crate::views::ladder_filter_view::LadderFilterView::normalized_to_resonance(
                    norm_y,
                );
                state
                    .node_param_values
                    .insert("cutoff_freq_hz".to_string(), cutoff);
                state
                    .node_param_values
                    .insert("resonance_q".to_string(), res);
                if let Some(bus) = param_bus {
                    let pid_cut = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_cut).is_some() {
                        bus.set(pid_cut, cutoff);
                    }
                    let pid_res = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_res).is_some() {
                        bus.set(pid_res, res);
                    }
                }
            }
        }

        // Background grid lines
        for step in 1..3 {
            let gy = lf_rect.top() + lf_rect.height() * (step as f32 * 0.33);
            lf_painter.line_segment(
                [
                    egui::pos2(lf_rect.left(), gy),
                    egui::pos2(lf_rect.right(), gy),
                ],
                Stroke::new(0.5_f32, Color32::from_rgba_unmultiplied(40, 55, 80, 80)),
            );
        }

        // Draw 24dB/oct response curve preview (16 points)
        let norm_cut =
            crate::views::ladder_filter_view::LadderFilterView::freq_to_normalized(cutoff);
        let norm_res =
            crate::views::ladder_filter_view::LadderFilterView::resonance_to_normalized(res);
        let steps = 16;
        let mut prev_pt = None;
        for i in 0..=steps {
            let nx = i as f32 / steps as f32;
            let slope = if nx <= norm_cut {
                1.0 + (norm_res * 0.8) * (1.0 - (nx - norm_cut).abs() * 3.0).max(0.0)
            } else {
                (1.0 - (nx - norm_cut) * 2.2).max(0.05)
            };
            let px = lf_rect.left() + nx * lf_rect.width();
            let py =
                lf_rect.bottom() - (slope.clamp(0.0, 1.8) / 1.8) * (lf_rect.height() - 10.0) - 5.0;
            let cur_pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                lf_painter.line_segment(
                    [prev, cur_pt],
                    Stroke::new(1.3_f32, Color32::from_rgb(0, 229, 255)),
                );
            }
            prev_pt = Some(cur_pt);
        }

        // Cutoff / Resonance Puck
        let puck_x = lf_rect.left() + norm_cut * lf_rect.width();
        let puck_y = lf_rect.bottom() - norm_res * (lf_rect.height() - 12.0) - 6.0;
        lf_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(0, 229, 255),
        );
        lf_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(140, 240, 255)),
        );

        // Readout
        lf_painter.text(
            egui::pos2(lf_rect.right() - 4.0, lf_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "LADDER 24dB\n{:.0}Hz | Q:{:.1}\nDrv:{:.0}%",
                cutoff, res, drive
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if lf_resp.hovered() {
            let _ = lf_resp.on_hover_text(format!(
                "Analog Ladder 24dB/oct Filter & Self-Oscillation HUD\nCutoff: {:.0} Hz | Res Q: {:.1}\nDrive: {:.0}%\n[Drag: Cutoff (X) / Resonance (Y) Puck]",
                cutoff, res, drive
            ));
        }
    } else if flags.is_granular_freeze {
        // Granular Spectral Cloud Freeze Mini Visualizer
        let (gf_resp, gf_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let gf_rect = gf_resp.rect;
        gf_painter.rect_filled(gf_rect, 2.0, Color32::from_rgb(12, 16, 26));

        let mut playhead = state
            .node_param_values
            .get("position_norm")
            .copied()
            .unwrap_or(0.45);
        let mut spray = state
            .node_param_values
            .get("pitch_spray_st")
            .copied()
            .unwrap_or(7.0);
        let size = state
            .node_param_values
            .get("grain_size_ms")
            .copied()
            .unwrap_or(120.0);
        let density = state
            .node_param_values
            .get("grain_density_hz")
            .copied()
            .unwrap_or(35.0);

        if gf_resp.dragged() {
            if let Some(pos) = gf_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - gf_rect.left()) / gf_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - gf_rect.top()) / gf_rect.height())).clamp(0.0, 1.0);
                playhead = norm_x;
                spray = crate::views::granular_freeze_view::GranularFreezeView::normalized_to_pitch(
                    norm_y,
                );
                state
                    .node_param_values
                    .insert("position_norm".to_string(), playhead);
                state
                    .node_param_values
                    .insert("pitch_spray_st".to_string(), spray);
                if let Some(bus) = param_bus {
                    let pid_spray = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 2,
                    );
                    if bus.get(pid_spray).is_some() {
                        bus.set(pid_spray, spray);
                    }
                }
            }
        }

        // Simulated grain particles cloud
        for i in 0..8 {
            let gx = gf_rect.left()
                + 10.0
                + ((i as f32 * 17.3 + playhead * 40.0) % (gf_rect.width() - 20.0));
            let gy = gf_rect.top() + 10.0 + ((i as f32 * 23.7) % (gf_rect.height() - 20.0));
            gf_painter.circle_filled(
                egui::pos2(gx, gy),
                2.5,
                Color32::from_rgba_premultiplied(0, 255, 180, 140),
            );
        }

        // Vertical Playhead Line
        let pk_x = gf_rect.left() + playhead * gf_rect.width();
        gf_painter.line_segment(
            [
                egui::pos2(pk_x, gf_rect.top() + 4.0),
                egui::pos2(pk_x, gf_rect.bottom() - 4.0),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)),
        );

        // Playhead Puck
        let norm_p =
            crate::views::granular_freeze_view::GranularFreezeView::pitch_to_normalized(spray);
        let pk_y = gf_rect.bottom() - norm_p * (gf_rect.height() - 12.0) - 6.0;
        gf_painter.circle_filled(egui::pos2(pk_x, pk_y), 4.0, Color32::from_rgb(0, 255, 180));
        gf_painter.circle_stroke(
            egui::pos2(pk_x, pk_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(160, 255, 220)),
        );

        // Readout
        gf_painter.text(
            egui::pos2(gf_rect.right() - 4.0, gf_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "GRANULAR\n{:.0}ms | {:+.1}st\n{:.0} gr/s",
                size, spray, density
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 255, 180),
        );

        if gf_resp.hovered() {
            let _ = gf_resp.on_hover_text(format!(
                "Granular Spectral Cloud Freeze & Trajectory HUD\nPitch Spray: {:+.1} st | Size: {:.0} ms\nDensity: {:.0} gr/s\n[Drag: Playhead (X) / Pitch Spray (Y) Puck]",
                spray, size, density
            ));
        }
    } else if flags.is_auto_wah {
        // Dynamic Resonant Auto-Wah Filter Mini Visualizer
        let (aw_resp, aw_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let aw_rect = aw_resp.rect;
        aw_painter.rect_filled(aw_rect, 2.0, Color32::from_rgb(10, 16, 24));

        let mut sens = state
            .node_param_values
            .get("sensitivity")
            .copied()
            .unwrap_or(0.75);
        let mut res = state
            .node_param_values
            .get("resonance_q")
            .copied()
            .unwrap_or(6.5);
        let base_freq = state
            .node_param_values
            .get("base_freq_hz")
            .copied()
            .unwrap_or(350.0);

        if aw_resp.dragged() {
            if let Some(pos) = aw_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - aw_rect.left()) / aw_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - aw_rect.top()) / aw_rect.height())).clamp(0.0, 1.0);
                sens = crate::views::auto_wah_view::AutoWahView::normalized_to_sensitivity(norm_x);
                res = crate::views::auto_wah_view::AutoWahView::normalized_to_resonance(norm_y);
                state
                    .node_param_values
                    .insert("sensitivity".to_string(), sens);
                state
                    .node_param_values
                    .insert("resonance_q".to_string(), res);
                if let Some(bus) = param_bus {
                    let pid_sens = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_sens).is_some() {
                        bus.set(pid_sens, sens);
                    }
                    let pid_res = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 3,
                    );
                    if bus.get(pid_res).is_some() {
                        bus.set(pid_res, res);
                    }
                }
            }
        }

        // Background grid lines
        for step in 1..3 {
            let gy = aw_rect.top() + aw_rect.height() * (step as f32 * 0.33);
            aw_painter.line_segment(
                [
                    egui::pos2(aw_rect.left(), gy),
                    egui::pos2(aw_rect.right(), gy),
                ],
                Stroke::new(0.5_f32, Color32::from_rgba_unmultiplied(40, 55, 80, 80)),
            );
        }

        // Draw bandpass response curve preview (16 points)
        let norm_s = crate::views::auto_wah_view::AutoWahView::sensitivity_to_normalized(sens);
        let norm_q = crate::views::auto_wah_view::AutoWahView::resonance_to_normalized(res);
        let steps = 16;
        let mut prev_pt = None;
        for i in 0..=steps {
            let nx = i as f32 / steps as f32;
            let bell = (1.0 - ((nx - norm_s) * 3.5).powi(2)).max(0.0) * (0.4 + norm_q * 0.6);
            let px = aw_rect.left() + nx * aw_rect.width();
            let py = aw_rect.bottom() - (bell.clamp(0.0, 1.0)) * (aw_rect.height() - 10.0) - 5.0;
            let cur_pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                aw_painter.line_segment(
                    [prev, cur_pt],
                    Stroke::new(1.3_f32, Color32::from_rgb(6, 214, 160)),
                );
            }
            prev_pt = Some(cur_pt);
        }

        // Puck handle
        let puck_x = aw_rect.left() + norm_s * aw_rect.width();
        let puck_y = aw_rect.bottom() - norm_q * (aw_rect.height() - 12.0) - 6.0;
        aw_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(6, 214, 160),
        );
        aw_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(140, 255, 220)),
        );

        // Readout
        aw_painter.text(
            egui::pos2(aw_rect.right() - 4.0, aw_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "AUTO-WAH\nSens:{:.2} | Q:{:.1}\n{:.0}Hz",
                sens, res, base_freq
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(6, 214, 160),
        );

        if aw_resp.hovered() {
            let _ = aw_resp.on_hover_text(format!(
                "Dynamic Resonant Auto-Wah Filter HUD\nSensitivity: {:.2} | Res Q: {:.1}\nBase Freq: {:.0} Hz\n[Drag: Sens (X) / Resonance (Y) Puck]",
                sens, res, base_freq
            ));
        }
    } else if flags.is_formant {
        // 5-Vowel Formant Filter Mini Visualizer
        let (fm_resp, fm_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let fm_rect = fm_resp.rect;
        fm_painter.rect_filled(fm_rect, 2.0, Color32::from_rgb(12, 14, 24));

        let mut morph_x = state
            .node_param_values
            .get("morph_pos_x")
            .copied()
            .unwrap_or(0.40);
        let mut morph_y = state
            .node_param_values
            .get("morph_pos_y")
            .copied()
            .unwrap_or(0.85);
        let res = state
            .node_param_values
            .get("resonance_q")
            .copied()
            .unwrap_or(8.0);
        let tract = state
            .node_param_values
            .get("vocal_tract_scale")
            .copied()
            .unwrap_or(1.0);

        if fm_resp.dragged() {
            if let Some(pos) = fm_resp.interact_pointer_pos() {
                morph_x = ((pos.x - fm_rect.left()) / fm_rect.width()).clamp(0.0, 1.0);
                morph_y = (1.0 - ((pos.y - fm_rect.top()) / fm_rect.height())).clamp(0.0, 1.0);
                state
                    .node_param_values
                    .insert("morph_pos_x".to_string(), morph_x);
                state
                    .node_param_values
                    .insert("morph_pos_y".to_string(), morph_y);
                if let Some(bus) = param_bus {
                    let pid_x = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 5,
                    );
                    if bus.get(pid_x).is_some() {
                        bus.set(pid_x, morph_x);
                    }
                    let pid_y = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 6,
                    );
                    if bus.get(pid_y).is_some() {
                        bus.set(pid_y, morph_y);
                    }
                }
            }
        }

        // Draw vowel landmark dots
        for (vx, vy, lbl) in [
            (0.40, 0.85, "A"),
            (0.70, 0.50, "E"),
            (0.90, 0.15, "I"),
            (0.20, 0.45, "O"),
            (0.10, 0.15, "U"),
        ] {
            let px = fm_rect.left() + vx * fm_rect.width();
            let py = fm_rect.bottom() - vy * (fm_rect.height() - 10.0) - 5.0;
            fm_painter.circle_filled(egui::pos2(px, py), 2.0, Color32::from_rgb(255, 215, 0));
            fm_painter.text(
                egui::pos2(px + 4.0, py - 4.0),
                egui::Align2::LEFT_TOP,
                lbl,
                FontId::monospace(6.5),
                Color32::from_rgb(180, 200, 230),
            );
        }

        // Puck handle
        let puck_x = fm_rect.left() + morph_x * fm_rect.width();
        let puck_y = fm_rect.bottom() - morph_y * (fm_rect.height() - 12.0) - 6.0;
        fm_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(255, 215, 0),
        );
        fm_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(255, 235, 120)),
        );

        // Readout
        fm_painter.text(
            egui::pos2(fm_rect.right() - 4.0, fm_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("FORMANT\nF1/F2 Morph\nQ:{:.1} | {:.2}x", res, tract),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 215, 0),
        );

        if fm_resp.hovered() {
            let _ = fm_resp.on_hover_text(format!(
                "5-Vowel Phonetic Formant Filter Resonator HUD\nMorph: ({:.2}, {:.2})\nRes Q: {:.1} | Vocal Tract: {:.2}x\n[Drag: F2 (X) / F1 (Y) Vowel Morph Puck]",
                morph_x, morph_y, res, tract
            ));
        }
    } else {
        return false;
    }
    true
}

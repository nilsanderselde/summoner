#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_11b(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_multiband_saturator {
        // Dynamic Multiband Saturator Mini View
        let (sat_resp, sat_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let sat_rect = sat_resp.rect;
        sat_painter.rect_filled(sat_rect, 2.0, Color32::from_rgb(18, 14, 22));

        let mut drive_db = state
            .node_param_values
            .get("drive_gain_db")
            .or_else(|| state.node_param_values.get("drive"))
            .copied()
            .unwrap_or(6.8);
        let mut bias = state
            .node_param_values
            .get("bias_even_harmonics")
            .or_else(|| state.node_param_values.get("bias"))
            .copied()
            .unwrap_or(-0.15);
        let mix = state
            .node_param_values
            .get("mix_percent")
            .or_else(|| state.node_param_values.get("mix"))
            .copied()
            .unwrap_or(85.0);

        if sat_resp.dragged() {
            if let Some(pos) = sat_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - sat_rect.left()) / sat_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - sat_rect.top()) / sat_rect.height())).clamp(0.0, 1.0);
                drive_db = crate::views::multiband_saturator_view::MultibandSaturatorView::normalized_to_drive(norm_x);
                bias = crate::views::multiband_saturator_view::MultibandSaturatorView::normalized_to_bias(norm_y);
                state
                    .node_param_values
                    .insert("drive_gain_db".to_string(), drive_db);
                state
                    .node_param_values
                    .insert("drive".to_string(), drive_db);
                state
                    .node_param_values
                    .insert("bias_even_harmonics".to_string(), bias);
                state.node_param_values.insert("bias".to_string(), bias);

                if let Some(bus) = param_bus {
                    let pid_dr = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_dr).is_some() {
                        bus.set(pid_dr, drive_db);
                    }
                    let pid_bi = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_bi).is_some() {
                        bus.set(pid_bi, bias);
                    }
                }
            }
        }

        // Mini Transfer Curve
        let steps = 30;
        let mut sat_pts = Vec::with_capacity(steps);
        let gain_lin = 10.0_f32.powf(drive_db / 20.0);
        for i in 0..steps {
            let t = i as f32 / (steps - 1) as f32;
            let in_x = t * 2.0 - 1.0;
            let pre = in_x * gain_lin + bias * 0.25;
            let sat_y = (pre * 1.5).tanh() * 0.85;
            let norm_y = ((sat_y.clamp(-1.2, 1.2) + 1.2) / 2.4).clamp(0.0, 1.0);
            let px = sat_rect.left() + t * (sat_rect.width() - 55.0);
            let py = sat_rect.bottom() - norm_y * (sat_rect.height() - 10.0) - 5.0;
            sat_pts.push(egui::pos2(px, py));
        }
        sat_painter.add(egui::Shape::line(
            sat_pts,
            Stroke::new(1.8_f32, Color32::from_rgb(255, 107, 43)),
        ));

        // Interactive Saturation Puck
        let norm_dr =
            crate::views::multiband_saturator_view::MultibandSaturatorView::drive_to_normalized(
                drive_db,
            );
        let norm_bi =
            crate::views::multiband_saturator_view::MultibandSaturatorView::bias_to_normalized(
                bias,
            );
        let puck_x = sat_rect.left() + norm_dr * (sat_rect.width() - 55.0);
        let puck_y = sat_rect.bottom() - norm_bi * (sat_rect.height() - 20.0) - 10.0;
        sat_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(255, 107, 43),
        );
        sat_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        sat_painter.text(
            egui::pos2(sat_rect.right() - 4.0, sat_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "SATURATOR\n+{:.1}dB\n{:+.2}Bias\n{:.0}%Mix",
                drive_db, bias, mix
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 107, 43),
        );

        if sat_resp.hovered() {
            let _ = sat_resp.on_hover_text(format!(
                "Dynamic Multiband Saturator HUD\nDrive Gain: +{:.1} dB | Harmonic Bias: {:+.2}\nMix: {:.0}%\n[Drag: Saturation Drive (X) / Harmonic Bias (Y) Puck]",
                drive_db, bias, mix
            ));
        }
    } else if flags.is_multiband_imager {
        // Multiband Stereo Imager Mini View
        let (img_resp, img_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let img_rect = img_resp.rect;
        img_painter.rect_filled(img_rect, 2.0, Color32::from_rgb(10, 16, 26));

        let mut width_pct = state
            .node_param_values
            .get("width_pct")
            .or_else(|| state.node_param_values.get("width"))
            .copied()
            .unwrap_or(135.0);
        let mut pan_pct = state
            .node_param_values
            .get("pan_pct")
            .or_else(|| state.node_param_values.get("pan"))
            .copied()
            .unwrap_or(0.0);
        let dry_wet = state
            .node_param_values
            .get("dry_wet_pct")
            .or_else(|| state.node_param_values.get("mix"))
            .copied()
            .unwrap_or(100.0);

        if img_resp.dragged() {
            if let Some(pos) = img_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - img_rect.left()) / img_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - img_rect.top()) / img_rect.height())).clamp(0.0, 1.0);
                width_pct =
                    crate::views::multiband_imager_view::MultibandImagerView::normalized_to_width(
                        norm_x,
                    );
                pan_pct =
                    crate::views::multiband_imager_view::MultibandImagerView::normalized_to_pan(
                        norm_y,
                    );
                state
                    .node_param_values
                    .insert("width_pct".to_string(), width_pct);
                state
                    .node_param_values
                    .insert("width".to_string(), width_pct);
                state
                    .node_param_values
                    .insert("pan_pct".to_string(), pan_pct);
                state.node_param_values.insert("pan".to_string(), pan_pct);

                if let Some(bus) = param_bus {
                    let pid_w = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_w).is_some() {
                        bus.set(pid_w, width_pct);
                    }
                    let pid_p = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_p).is_some() {
                        bus.set(pid_p, pan_pct);
                    }
                }
            }
        }

        // Draw Mini 4-Band Stereo Spread Wedge Preview
        let wedge_cx = img_rect.left() + (img_rect.width() - 55.0) * 0.5;
        let wedge_top_y = img_rect.top() + 8.0;
        let wedge_bot_y = img_rect.bottom() - 10.0;
        let spread_half = ((img_rect.width() - 55.0) * 0.45 * (width_pct / 200.0))
            .clamp(2.0, (img_rect.width() - 55.0) * 0.48);

        img_painter.line_segment(
            [
                egui::pos2(wedge_cx, wedge_top_y),
                egui::pos2(wedge_cx - spread_half, wedge_bot_y),
            ],
            Stroke::new(1.8_f32, Color32::from_rgb(0, 229, 255)),
        );
        img_painter.line_segment(
            [
                egui::pos2(wedge_cx, wedge_top_y),
                egui::pos2(wedge_cx + spread_half, wedge_bot_y),
            ],
            Stroke::new(1.8_f32, Color32::from_rgb(0, 229, 255)),
        );
        img_painter.line_segment(
            [
                egui::pos2(wedge_cx - spread_half, wedge_bot_y),
                egui::pos2(wedge_cx + spread_half, wedge_bot_y),
            ],
            Stroke::new(1.8_f32, Color32::from_rgb(0, 229, 255)),
        );

        // Interactive Imager Puck
        let norm_w = crate::views::multiband_imager_view::MultibandImagerView::width_to_normalized(
            width_pct,
        );
        let norm_p =
            crate::views::multiband_imager_view::MultibandImagerView::pan_to_normalized(pan_pct);
        let puck_x = img_rect.left() + norm_w * (img_rect.width() - 55.0);
        let puck_y = img_rect.bottom() - norm_p * (img_rect.height() - 20.0) - 10.0;
        img_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(0, 229, 255),
        );
        img_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        img_painter.text(
            egui::pos2(img_rect.right() - 4.0, img_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "IMAGER\n{:.0}%\n{:+.0}%Pan\n{:.0}%DryWet",
                width_pct, pan_pct, dry_wet
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if img_resp.hovered() {
            let _ = img_resp.on_hover_text(format!(
                "Multiband Stereo Imager HUD\nStereo Width: {:.0}%\nPan: {:+.0}%\nDry/Wet: {:.0}%\n[Drag: Stereo Width % (X) / Pan % (Y) Puck]",
                width_pct, pan_pct, dry_wet
            ));
        }
    } else if flags.is_multiband_clipper {
        // Mastering Linear-Phase Dynamic Multiband Clipper Mini View
        let (clip_resp, clip_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let clip_rect = clip_resp.rect;
        clip_painter.rect_filled(clip_rect, 2.0, Color32::from_rgb(12, 18, 28));

        let mut thresh_db = state
            .node_param_values
            .get("threshold_db")
            .or_else(|| state.node_param_values.get("threshold"))
            .copied()
            .unwrap_or(-4.5);
        let mut ceil_db = state
            .node_param_values
            .get("ceiling_db")
            .or_else(|| state.node_param_values.get("ceiling"))
            .copied()
            .unwrap_or(-0.8);
        let knee_w = state
            .node_param_values
            .get("knee_width_db")
            .or_else(|| state.node_param_values.get("knee"))
            .copied()
            .unwrap_or(4.0);

        if clip_resp.dragged() {
            if let Some(pos) = clip_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - clip_rect.left()) / clip_rect.width()).clamp(0.0, 1.0);
                let norm_y =
                    (1.0 - ((pos.y - clip_rect.top()) / clip_rect.height())).clamp(0.0, 1.0);
                thresh_db = crate::views::multiband_clipper_view::MultibandClipperView::normalized_to_threshold(norm_x);
                ceil_db = crate::views::multiband_clipper_view::MultibandClipperView::normalized_to_ceiling(norm_y);
                state
                    .node_param_values
                    .insert("threshold_db".to_string(), thresh_db);
                state
                    .node_param_values
                    .insert("threshold".to_string(), thresh_db);
                state
                    .node_param_values
                    .insert("ceiling_db".to_string(), ceil_db);
                state
                    .node_param_values
                    .insert("ceiling".to_string(), ceil_db);

                if let Some(bus) = param_bus {
                    let pid_th = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_th).is_some() {
                        bus.set(pid_th, thresh_db);
                    }
                    let pid_cl = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_cl).is_some() {
                        bus.set(pid_cl, ceil_db);
                    }
                }
            }
        }

        // Mini Dynamic Transfer Curve (30 steps)
        let steps = 30;
        let mut clip_pts = Vec::with_capacity(steps);
        for i in 0..steps {
            let t = i as f32 / (steps - 1) as f32;
            let in_db = -24.0 + t * 24.0;
            let out_db = if in_db < thresh_db {
                in_db
            } else {
                ceil_db - 1.0 / (1.0 + (in_db - thresh_db) * 0.5)
            };
            let norm_y = ((out_db + 24.0) / 24.0).clamp(0.0, 1.0);
            let px = clip_rect.left() + t * (clip_rect.width() - 55.0);
            let py = clip_rect.bottom() - norm_y * (clip_rect.height() - 10.0) - 5.0;
            clip_pts.push(egui::pos2(px, py));
        }
        clip_painter.add(egui::Shape::line(
            clip_pts,
            Stroke::new(1.8_f32, Color32::from_rgb(0, 229, 255)),
        ));

        // Interactive Clipper Puck
        let norm_th =
            crate::views::multiband_clipper_view::MultibandClipperView::threshold_to_normalized(
                thresh_db,
            );
        let norm_cl =
            crate::views::multiband_clipper_view::MultibandClipperView::ceiling_to_normalized(
                ceil_db,
            );
        let puck_x = clip_rect.left() + norm_th * (clip_rect.width() - 55.0);
        let puck_y = clip_rect.bottom() - norm_cl * (clip_rect.height() - 20.0) - 10.0;
        clip_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(0, 229, 255),
        );
        clip_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        clip_painter.text(
            egui::pos2(clip_rect.right() - 4.0, clip_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "CLIPPER\n{:.1}dB Th\n{:.1}dB Cl\n{:.1}dB Kn",
                thresh_db, ceil_db, knee_w
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if clip_resp.hovered() {
            let _ = clip_resp.on_hover_text(format!(
                "Mastering Linear-Phase Multiband Clipper HUD\nThreshold: {:.1} dB | Ceiling: {:.1} dB\nKnee Width: {:.1} dB\n[Drag: Threshold (X) / Ceiling (Y) Puck]",
                thresh_db, ceil_db, knee_w
            ));
        }
    } else if flags.is_multiband_expander {
        // 4-Band Dynamic Expander Mini View
        let (exp_resp, exp_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let exp_rect = exp_resp.rect;
        exp_painter.rect_filled(exp_rect, 2.0, Color32::from_rgb(10, 22, 18));

        let mut thresh_db = state
            .node_param_values
            .get("threshold_db")
            .or_else(|| state.node_param_values.get("threshold"))
            .copied()
            .unwrap_or(-32.0);
        let mut ratio = state.node_param_values.get("ratio").copied().unwrap_or(2.5);
        let knee = state
            .node_param_values
            .get("knee_db")
            .or_else(|| state.node_param_values.get("knee"))
            .copied()
            .unwrap_or(6.0);

        if exp_resp.dragged() {
            if let Some(pos) = exp_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - exp_rect.left()) / exp_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - exp_rect.top()) / exp_rect.height())).clamp(0.0, 1.0);
                thresh_db = crate::views::multiband_expander_view::MultibandExpanderView::normalized_to_threshold(norm_x);
                ratio = crate::views::multiband_expander_view::MultibandExpanderView::normalized_to_ratio(norm_y);
                state
                    .node_param_values
                    .insert("threshold_db".to_string(), thresh_db);
                state
                    .node_param_values
                    .insert("threshold".to_string(), thresh_db);
                state.node_param_values.insert("ratio".to_string(), ratio);

                if let Some(bus) = param_bus {
                    let pid_th = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_th).is_some() {
                        bus.set(pid_th, thresh_db);
                    }
                    let pid_rt = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_rt).is_some() {
                        bus.set(pid_rt, ratio);
                    }
                }
            }
        }

        // Mini Dynamic Expansion Transfer Curve (30 steps)
        let steps = 30;
        let mut exp_pts = Vec::with_capacity(steps);
        for i in 0..steps {
            let t = i as f32 / (steps - 1) as f32;
            let in_db = -60.0 + t * 60.0;
            let out_db = crate::views::multiband_expander_view::MultibandExpanderView::evaluate_transfer_curve(
                in_db,
                thresh_db,
                ratio,
                knee,
                crate::views::multiband_expander_view::ExpanderMode::DownwardExpansion,
            );
            let norm_y = ((out_db + 60.0) / 60.0).clamp(0.0, 1.0);
            let px = exp_rect.left() + t * (exp_rect.width() - 55.0);
            let py = exp_rect.bottom() - norm_y * (exp_rect.height() - 10.0) - 5.0;
            exp_pts.push(egui::pos2(px, py));
        }
        exp_painter.add(egui::Shape::line(
            exp_pts,
            Stroke::new(1.8_f32, Color32::from_rgb(0, 255, 180)),
        ));

        // Interactive Expander Puck
        let norm_th =
            crate::views::multiband_expander_view::MultibandExpanderView::threshold_to_normalized(
                thresh_db,
            );
        let norm_rt =
            crate::views::multiband_expander_view::MultibandExpanderView::ratio_to_normalized(
                ratio,
            );
        let puck_x = exp_rect.left() + norm_th * (exp_rect.width() - 55.0);
        let puck_y = exp_rect.bottom() - norm_rt * (exp_rect.height() - 20.0) - 10.0;
        exp_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(0, 255, 180),
        );
        exp_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        exp_painter.text(
            egui::pos2(exp_rect.right() - 4.0, exp_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "EXPANDER\n{:.1}dB Th\n1:{:.1} R\n{:.1}dB Kn",
                thresh_db, ratio, knee
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 255, 180),
        );

        if exp_resp.hovered() {
            let _ = exp_resp.on_hover_text(format!(
                "4-Band Dynamic Expander & Noise Gate HUD\nThreshold: {:.1} dB | Ratio: 1:{:.1}\nKnee: {:.1} dB\n[Drag: Threshold (X) / Ratio (Y) Puck]",
                thresh_db, ratio, knee
            ));
        }
    } else if flags.is_multiband_decompressor {
        // Mastering Linear-Phase Multiband Upward De-Compressor Mini View
        let (dec_resp, dec_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let dec_rect = dec_resp.rect;
        dec_painter.rect_filled(dec_rect, 2.0, Color32::from_rgb(10, 18, 28));

        let mut thresh_db = state
            .node_param_values
            .get("threshold_db")
            .or_else(|| state.node_param_values.get("threshold"))
            .copied()
            .unwrap_or(-18.0);
        let mut ratio = state.node_param_values.get("ratio").copied().unwrap_or(1.8);
        let range_db = state
            .node_param_values
            .get("range_db")
            .or_else(|| state.node_param_values.get("range"))
            .copied()
            .unwrap_or(6.0);

        if dec_resp.dragged() {
            if let Some(pos) = dec_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - dec_rect.left()) / dec_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - dec_rect.top()) / dec_rect.height())).clamp(0.0, 1.0);
                thresh_db = crate::views::multiband_decompressor_view::MultibandDecompressorView::normalized_to_threshold(norm_x);
                ratio = crate::views::multiband_decompressor_view::MultibandDecompressorView::normalized_to_ratio(norm_y);
                state
                    .node_param_values
                    .insert("threshold_db".to_string(), thresh_db);
                state
                    .node_param_values
                    .insert("threshold".to_string(), thresh_db);
                state.node_param_values.insert("ratio".to_string(), ratio);

                if let Some(bus) = param_bus {
                    let pid_th = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_th).is_some() {
                        bus.set(pid_th, thresh_db);
                    }
                    let pid_rt = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_rt).is_some() {
                        bus.set(pid_rt, ratio);
                    }
                }
            }
        }

        // Mini Upward Expansion Transfer Curve (30 steps)
        let steps = 30;
        let mut dec_pts = Vec::with_capacity(steps);
        for i in 0..steps {
            let t = i as f32 / (steps - 1) as f32;
            let in_db = -60.0 + t * 60.0;
            let out_db = if in_db > thresh_db {
                let over = in_db - thresh_db;
                in_db + (over * (ratio - 1.0)).min(range_db)
            } else {
                in_db
            };
            let norm_y = ((out_db + 60.0) / 66.0).clamp(0.0, 1.0);
            let px = dec_rect.left() + t * (dec_rect.width() - 55.0);
            let py = dec_rect.bottom() - norm_y * (dec_rect.height() - 10.0) - 5.0;
            dec_pts.push(egui::pos2(px, py));
        }
        dec_painter.add(egui::Shape::line(
            dec_pts,
            Stroke::new(1.8_f32, Color32::from_rgb(0, 229, 255)),
        ));

        // Interactive Decompressor Puck
        let norm_th = crate::views::multiband_decompressor_view::MultibandDecompressorView::threshold_to_normalized(thresh_db);
        let norm_rt = crate::views::multiband_decompressor_view::MultibandDecompressorView::ratio_to_normalized(ratio);
        let puck_x = dec_rect.left() + norm_th * (dec_rect.width() - 55.0);
        let puck_y = dec_rect.bottom() - norm_rt * (dec_rect.height() - 20.0) - 10.0;
        dec_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(0, 229, 255),
        );
        dec_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        dec_painter.text(
            egui::pos2(dec_rect.right() - 4.0, dec_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "DECOMP\n{:.1}dB Th\n1:{:.1} R\n+{:.1}dB",
                thresh_db, ratio, range_db
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if dec_resp.hovered() {
            let _ = dec_resp.on_hover_text(format!(
                "Mastering Linear-Phase Multiband De-Compressor HUD\nThreshold: {:.1} dB | Ratio: 1:{:.1}\nRange Boost: +{:.1} dB\n[Drag: Threshold (X) / Ratio (Y) Puck]",
                thresh_db, ratio, range_db
            ));
        }
    } else if flags.is_dynamic_stereo_width {
        // Mastering Dynamic Stereo Width & Bass Mono Mini View
        let (stw_resp, stw_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let stw_rect = stw_resp.rect;
        stw_painter.rect_filled(stw_rect, 2.0, Color32::from_rgb(12, 16, 26));

        let mut bass_hz = state
            .node_param_values
            .get("elliptical_bass_hz")
            .or_else(|| state.node_param_values.get("bass_cutoff_hz"))
            .copied()
            .unwrap_or(120.0);
        let mut width_ratio = state
            .node_param_values
            .get("side_width_ratio")
            .or_else(|| state.node_param_values.get("width"))
            .copied()
            .unwrap_or(1.25);

        if stw_resp.dragged() {
            if let Some(pos) = stw_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - stw_rect.left()) / stw_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - stw_rect.top()) / stw_rect.height())).clamp(0.0, 1.0);
                bass_hz = crate::views::dynamic_stereo_width_view::DynamicStereoWidthView::normalized_to_bass(norm_x);
                width_ratio = crate::views::dynamic_stereo_width_view::DynamicStereoWidthView::normalized_to_width(norm_y);
                state
                    .node_param_values
                    .insert("elliptical_bass_hz".to_string(), bass_hz);
                state
                    .node_param_values
                    .insert("side_width_ratio".to_string(), width_ratio);

                if let Some(bus) = param_bus {
                    let pid_b = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_b).is_some() {
                        bus.set(pid_b, bass_hz);
                    }
                    let pid_w = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_w).is_some() {
                        bus.set(pid_w, width_ratio);
                    }
                }
            }
        }

        // Mini Lissajous / Polar Phase Correlation Ellipse Preview
        let center = egui::pos2(stw_rect.left() + 45.0, stw_rect.center().y);
        let rx = (25.0 * (width_ratio / 1.25)).clamp(5.0, 40.0);
        let ry = 22.0;
        stw_painter.circle_stroke(
            center,
            rx.min(ry),
            Stroke::new(1.8_f32, Color32::from_rgb(255, 215, 0)),
        );

        // Interactive Puck
        let norm_b =
            crate::views::dynamic_stereo_width_view::DynamicStereoWidthView::bass_to_normalized(
                bass_hz,
            );
        let norm_w =
            crate::views::dynamic_stereo_width_view::DynamicStereoWidthView::width_to_normalized(
                width_ratio,
            );
        let puck_x = stw_rect.left() + norm_b * (stw_rect.width() - 55.0);
        let puck_y = stw_rect.bottom() - norm_w * (stw_rect.height() - 20.0) - 10.0;
        stw_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(255, 215, 0),
        );
        stw_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        stw_painter.text(
            egui::pos2(stw_rect.right() - 4.0, stw_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "WIDTH\n{:.0}Hz Mono\n{:.0}%\n[M/S]",
                bass_hz,
                width_ratio * 100.0
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 215, 0),
        );

        if stw_resp.hovered() {
            let _ = stw_resp.on_hover_text(format!(
                "Mastering Dynamic Stereo Width & Bass Mono HUD\nBass Cutoff: {:.0} Hz | Width: {:.0}%\n[Drag: Bass Mono Cutoff (X) / Side Width (Y) Puck]",
                bass_hz, width_ratio * 100.0
            ));
        }
    } else {
        return false;
    }
    true
}

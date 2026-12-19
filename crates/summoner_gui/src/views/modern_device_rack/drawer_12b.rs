#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_12b(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_transient_declicker {
        // Linear-Phase Dynamic Transient De-Clicker Mini View
        let (dec_resp, dec_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let dec_rect = dec_resp.rect;
        dec_painter.rect_filled(dec_rect, 2.0, Color32::from_rgb(14, 18, 28));

        let mut thresh_db = state
            .node_param_values
            .get("threshold_db")
            .copied()
            .unwrap_or(-18.5);
        let mut width_ms = state
            .node_param_values
            .get("click_width_ms")
            .copied()
            .unwrap_or(1.20);
        let crackle_pct = state
            .node_param_values
            .get("crackle_density_pct")
            .copied()
            .unwrap_or(68.0);

        if dec_resp.dragged() || dec_resp.clicked() {
            if let Some(pos) = dec_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - dec_rect.left()) / (dec_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - dec_rect.top() - 10.0) / (dec_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                width_ms = crate::views::transient_declicker_view::TransientDeclickerView::normalized_to_width(norm_x);
                thresh_db = crate::views::transient_declicker_view::TransientDeclickerView::normalized_to_threshold(norm_y);
                state
                    .node_param_values
                    .insert("click_width_ms".to_string(), width_ms);
                state
                    .node_param_values
                    .insert("threshold_db".to_string(), thresh_db);
                state
                    .node_param_values
                    .insert("detection_threshold_db".to_string(), thresh_db);
                if let Some(bus) = param_bus {
                    let pid_th = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_wd = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_th).is_some() {
                        bus.set(pid_th, thresh_db);
                    }
                    if bus.get(pid_wd).is_some() {
                        bus.set(pid_wd, width_ms);
                    }
                }
            }
        }

        // Background threshold line
        let norm_th =
            crate::views::transient_declicker_view::TransientDeclickerView::threshold_to_normalized(
                thresh_db,
            );
        let thresh_y = dec_rect.bottom() - norm_th * (dec_rect.height() - 20.0) - 10.0;
        dec_painter.line_segment(
            [
                egui::pos2(dec_rect.left() + 4.0, thresh_y),
                egui::pos2(dec_rect.right() - 55.0, thresh_y),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)),
        );

        // Waveform spikes (clicks vs smooth Hermite repair)
        let pts_count = 14;
        let mut wave_pts = Vec::with_capacity(pts_count);
        for i in 0..pts_count {
            let t = i as f32 / (pts_count - 1) as f32;
            let px = dec_rect.left() + 4.0 + t * (dec_rect.width() - 60.0);
            let spike = if i == 7 {
                0.85
            } else if i % 2 == 0 {
                0.2
            } else {
                -0.2
            };
            let py = dec_rect.center().y - spike * (dec_rect.height() * 0.35);
            wave_pts.push(egui::pos2(px, py));
        }
        dec_painter.add(egui::Shape::line(
            wave_pts,
            Stroke::new(1.2_f32, Color32::from_rgb(0, 229, 255)),
        ));

        // Interactive Puck
        let norm_wd =
            crate::views::transient_declicker_view::TransientDeclickerView::width_to_normalized(
                width_ms,
            );
        let puck_x = dec_rect.left() + norm_wd * (dec_rect.width() - 55.0);
        let puck_y = thresh_y;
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

        let snr_est = (10.0 + ((-thresh_db) / 48.0) * 8.0).clamp(5.0, 22.0);
        dec_painter.text(
            egui::pos2(dec_rect.right() - 4.0, dec_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "DE-CLICK\n{:.1}dB Th\n{:.2}ms Wd\n+{:.1}dB SNR",
                thresh_db, width_ms, snr_est
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if dec_resp.hovered() {
            let _ = dec_resp.on_hover_text(format!(
                "Linear-Phase Dynamic Transient De-Clicker HUD\nThreshold: {:.1} dB | Width: {:.2} ms | Crackle: {:.0}%\nEstimated SNR Gain: +{:.1} dB\n[Drag: Width (X) / Threshold (Y) Puck]",
                thresh_db, width_ms, crackle_pct, snr_est
            ));
        }
    } else if flags.is_transient_gate {
        // Dynamic Transient Sidechain Expander/Gate Mini View
        let (gate_resp, gate_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let gate_rect = gate_resp.rect;
        gate_painter.rect_filled(gate_rect, 2.0, Color32::from_rgb(12, 16, 26));

        let mut open_th = state
            .node_param_values
            .get("open_threshold_db")
            .copied()
            .unwrap_or(-32.0);
        let mut hyst_db = state
            .node_param_values
            .get("hysteresis_db")
            .copied()
            .unwrap_or(6.0);
        let att_ms = state
            .node_param_values
            .get("attack_ms")
            .copied()
            .unwrap_or(1.2);
        let rel_ms = state
            .node_param_values
            .get("release_ms")
            .copied()
            .unwrap_or(180.0);

        if gate_resp.dragged() || gate_resp.clicked() {
            if let Some(pos) = gate_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - gate_rect.left()) / (gate_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0
                    - ((pos.y - gate_rect.top() - 10.0) / (gate_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                open_th =
                    crate::views::transient_gate_view::TransientGateView::normalized_to_db(norm_x);
                hyst_db =
                    crate::views::transient_gate_view::TransientGateView::normalized_to_hysteresis(
                        norm_y,
                    );
                state
                    .node_param_values
                    .insert("open_threshold_db".to_string(), open_th);
                state
                    .node_param_values
                    .insert("threshold_db".to_string(), open_th);
                state
                    .node_param_values
                    .insert("hysteresis_db".to_string(), hyst_db);
                if let Some(bus) = param_bus {
                    let pid_th = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_hy = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_th).is_some() {
                        bus.set(pid_th, open_th);
                    }
                    if bus.get(pid_hy).is_some() {
                        bus.set(pid_hy, hyst_db);
                    }
                }
            }
        }

        // Shaded hysteresis zone
        let norm_open =
            crate::views::transient_gate_view::TransientGateView::db_to_normalized(open_th);
        let close_th = (open_th - hyst_db).max(-80.0);
        let norm_close =
            crate::views::transient_gate_view::TransientGateView::db_to_normalized(close_th);
        let open_x = gate_rect.left() + norm_open * (gate_rect.width() - 55.0);
        let close_x = gate_rect.left() + norm_close * (gate_rect.width() - 55.0);

        gate_painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(close_x, gate_rect.top() + 6.0),
                egui::pos2(open_x, gate_rect.bottom() - 6.0),
            ),
            0.0,
            Color32::from_rgba_unmultiplied(0, 229, 255, 30),
        );
        gate_painter.line_segment(
            [
                egui::pos2(open_x, gate_rect.top() + 6.0),
                egui::pos2(open_x, gate_rect.bottom() - 6.0),
            ],
            Stroke::new(1.5_f32, Color32::from_rgb(0, 255, 180)),
        );
        gate_painter.line_segment(
            [
                egui::pos2(close_x, gate_rect.top() + 6.0),
                egui::pos2(close_x, gate_rect.bottom() - 6.0),
            ],
            Stroke::new(1.5_f32, Color32::from_rgb(255, 107, 43)),
        );

        // Interactive Puck
        let norm_hy =
            crate::views::transient_gate_view::TransientGateView::hysteresis_to_normalized(hyst_db);
        let puck_x = open_x;
        let puck_y = gate_rect.bottom() - norm_hy * (gate_rect.height() - 20.0) - 10.0;
        gate_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(0, 255, 180),
        );
        gate_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        gate_painter.text(
            egui::pos2(gate_rect.right() - 4.0, gate_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "GATE/EXP\n{:.1}dB Op\n{:.1}dB Cl\n{:.1}ms Att",
                open_th, close_th, att_ms
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 255, 180),
        );

        if gate_resp.hovered() {
            let _ = gate_resp.on_hover_text(format!(
                "Dynamic Transient Sidechain Expander/Gate HUD\nOpen: {:.1} dB | Close: {:.1} dB | Hyst: {:.1} dB\nAttack: {:.1} ms | Release: {:.0} ms\n[Drag: Open Threshold (X) / Hysteresis (Y) Puck]",
                open_th, close_th, hyst_db, att_ms, rel_ms
            ));
        }
    } else if flags.is_dialog_gating {
        // Broadcast Mastering ITU-R BS.1770-4 Dialog Gating Mini View
        let (dg_resp, dg_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let dg_rect = dg_resp.rect;
        dg_painter.rect_filled(dg_rect, 2.0, Color32::from_rgb(10, 14, 24));

        let mut gated_lkfs = state
            .node_param_values
            .get("gated_integrated_lkfs")
            .copied()
            .unwrap_or(-23.0);
        let mut vad_pct = state
            .node_param_values
            .get("vad_speech_activity_pct")
            .copied()
            .unwrap_or(68.5);
        let tp_max = state
            .node_param_values
            .get("true_peak_max_dbtp")
            .copied()
            .unwrap_or(-1.25);

        if dg_resp.dragged() || dg_resp.clicked() {
            if let Some(pos) = dg_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - dg_rect.left()) / (dg_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - dg_rect.top() - 10.0) / (dg_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                gated_lkfs =
                    crate::views::dialog_gating_view::DialogGatingView::normalized_to_lufs(norm_x);
                vad_pct =
                    crate::views::dialog_gating_view::DialogGatingView::normalized_to_vad(norm_y);
                state
                    .node_param_values
                    .insert("gated_integrated_lkfs".to_string(), gated_lkfs);
                state
                    .node_param_values
                    .insert("target_lufs".to_string(), gated_lkfs);
                state
                    .node_param_values
                    .insert("vad_speech_activity_pct".to_string(), vad_pct);
                if let Some(bus) = param_bus {
                    let pid_lu = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_va = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_lu).is_some() {
                        bus.set(pid_lu, gated_lkfs);
                    }
                    if bus.get(pid_va).is_some() {
                        bus.set(pid_va, vad_pct);
                    }
                }
            }
        }

        // Histogram energy bars
        let num_bars = 16;
        let bar_w = (dg_rect.width() - 60.0) / num_bars as f32;
        for b in 0..num_bars {
            let frac = b as f32 / num_bars as f32;
            let lufs = -40.0 + frac * 30.0;
            let energy = (-0.5 * ((lufs - gated_lkfs) / 4.0).powi(2)).exp();
            let bh = energy * (dg_rect.height() * 0.7);
            let bx = dg_rect.left() + 4.0 + b as f32 * bar_w;
            let b_rect = egui::Rect::from_min_max(
                egui::pos2(bx, dg_rect.bottom() - 6.0 - bh),
                egui::pos2(bx + bar_w - 1.0, dg_rect.bottom() - 6.0),
            );
            let col = if lufs >= -23.0 {
                Color32::from_rgb(0, 229, 255)
            } else {
                Color32::from_rgb(45, 65, 95)
            };
            dg_painter.rect_filled(b_rect, 0.5, col);
        }

        // Target line (-23 LUFS EBU R128)
        let norm_target =
            crate::views::dialog_gating_view::DialogGatingView::lufs_to_normalized(-23.0);
        let tgt_x = dg_rect.left() + 4.0 + norm_target * (dg_rect.width() - 60.0);
        dg_painter.line_segment(
            [
                egui::pos2(tgt_x, dg_rect.top() + 6.0),
                egui::pos2(tgt_x, dg_rect.bottom() - 6.0),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)),
        );

        // Interactive Target Puck
        let norm_lu =
            crate::views::dialog_gating_view::DialogGatingView::lufs_to_normalized(gated_lkfs);
        let norm_va =
            crate::views::dialog_gating_view::DialogGatingView::vad_to_normalized(vad_pct);
        let puck_x = dg_rect.left() + 4.0 + norm_lu * (dg_rect.width() - 60.0);
        let puck_y = dg_rect.bottom() - 10.0 - norm_va * (dg_rect.height() - 20.0);
        dg_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(0, 229, 255),
        );
        dg_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        dg_painter.text(
            egui::pos2(dg_rect.right() - 4.0, dg_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "DIALOG\n{:.1}LKFS\nVAD {:.0}%\n{:.2}dBTP",
                gated_lkfs, vad_pct, tp_max
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if dg_resp.hovered() {
            let _ = dg_resp.on_hover_text(format!(
                "ITU-R BS.1770-4 Dialog Gating HUD\nGated Loudness: {:.1} LKFS | VAD Confidence: {:.1}%\nTrue-Peak: {:.2} dBTP\n[Drag: Gated LKFS (X) / VAD % (Y) Puck]",
                gated_lkfs, vad_pct, tp_max
            ));
        }
    } else if flags.is_transient_reconstructor {
        // Multiband Linear-Phase Transient Reconstructor Mini View
        let (tr_resp, tr_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let tr_rect = tr_resp.rect;
        tr_painter.rect_filled(tr_rect, 2.0, Color32::from_rgb(14, 18, 28));

        let mut lookahead_ms = state
            .node_param_values
            .get("lookahead_ms")
            .copied()
            .unwrap_or(4.0);
        let mut crest_boost_db = state
            .node_param_values
            .get("crest_factor_boost_db")
            .copied()
            .unwrap_or(3.5);
        let sens = state
            .node_param_values
            .get("transient_sensitivity")
            .copied()
            .unwrap_or(0.65);

        if tr_resp.dragged() || tr_resp.clicked() {
            if let Some(pos) = tr_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - tr_rect.left()) / (tr_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - tr_rect.top() - 10.0) / (tr_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                lookahead_ms = crate::views::transient_reconstructor_view::TransientReconstructorView::normalized_to_lookahead(norm_x);
                crest_boost_db = crate::views::transient_reconstructor_view::TransientReconstructorView::normalized_to_crest(norm_y);
                state
                    .node_param_values
                    .insert("lookahead_ms".to_string(), lookahead_ms);
                state
                    .node_param_values
                    .insert("crest_factor_boost_db".to_string(), crest_boost_db);
                if let Some(bus) = param_bus {
                    let pid_la = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_cr = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_la).is_some() {
                        bus.set(pid_la, lookahead_ms);
                    }
                    if bus.get(pid_cr).is_some() {
                        bus.set(pid_cr, crest_boost_db);
                    }
                }
            }
        }

        // 4-band crest expansion bars
        let bands = 4;
        let bar_w = (tr_rect.width() - 60.0) / bands as f32;
        let band_factors = [0.70, 0.90, 1.15, 0.85];
        for (b, &factor) in band_factors.iter().enumerate() {
            let gain = (crest_boost_db * factor * sens).clamp(0.0, 12.0);
            let bh = (gain / 12.0) * (tr_rect.height() * 0.7);
            let bx = tr_rect.left() + 4.0 + b as f32 * bar_w;
            let b_rect = egui::Rect::from_min_max(
                egui::pos2(bx, tr_rect.bottom() - 6.0 - bh),
                egui::pos2(bx + bar_w - 2.0, tr_rect.bottom() - 6.0),
            );
            let col = match b {
                0 => Color32::from_rgb(56, 189, 248),
                1 => Color32::from_rgb(0, 229, 255),
                2 => Color32::from_rgb(255, 180, 0),
                _ => Color32::from_rgb(0, 255, 180),
            };
            tr_painter.rect_filled(b_rect, 1.0, col);
        }

        // Interactive Puck
        let norm_la = crate::views::transient_reconstructor_view::TransientReconstructorView::lookahead_to_normalized(lookahead_ms);
        let norm_cr = crate::views::transient_reconstructor_view::TransientReconstructorView::crest_to_normalized(crest_boost_db);
        let puck_x = tr_rect.left() + 4.0 + norm_la * (tr_rect.width() - 60.0);
        let puck_y = tr_rect.bottom() - 10.0 - norm_cr * (tr_rect.height() - 20.0);
        tr_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(255, 180, 0),
        );
        tr_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        tr_painter.text(
            egui::pos2(tr_rect.right() - 4.0, tr_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "RECON\n{:.1}ms LA\n+{:.1}dB Cr\n{:.2} Sens",
                lookahead_ms, crest_boost_db, sens
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 180, 0),
        );

        if tr_resp.hovered() {
            let _ = tr_resp.on_hover_text(format!(
                "Multiband Linear-Phase Transient Reconstructor HUD\nLookahead: {:.1} ms | Crest Boost: +{:.1} dB | Sensitivity: {:.2}\n[Drag: Lookahead (X) / Crest Boost (Y) Puck]",
                lookahead_ms, crest_boost_db, sens
            ));
        }
    } else if flags.is_transient_unwrapper {
        // Psychoacoustic Dynamic Stereo Transient Unwrapper Mini View
        let (tu_resp, tu_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let tu_rect = tu_resp.rect;
        tu_painter.rect_filled(tu_rect, 2.0, Color32::from_rgb(10, 16, 26));

        let mut width_pct = state
            .node_param_values
            .get("spatial_width_pct")
            .copied()
            .unwrap_or(140.0);
        let mut delay_ms = state
            .node_param_values
            .get("decorrelation_delay_ms")
            .copied()
            .unwrap_or(4.5);
        let iacc = state
            .node_param_values
            .get("iacc_correlation")
            .copied()
            .unwrap_or(0.35);

        if tu_resp.dragged() || tu_resp.clicked() {
            if let Some(pos) = tu_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - tu_rect.left()) / (tu_rect.width() - 55.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - tu_rect.top() - 10.0) / (tu_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                width_pct = crate::views::transient_unwrapper_view::TransientUnwrapperView::normalized_to_width(norm_x);
                delay_ms = crate::views::transient_unwrapper_view::TransientUnwrapperView::normalized_to_delay(norm_y);
                let crest_ratio = (width_pct / 100.0).clamp(1.0, 3.5);
                state
                    .node_param_values
                    .insert("spatial_width_pct".to_string(), width_pct);
                state
                    .node_param_values
                    .insert("crest_expansion_ratio".to_string(), crest_ratio);
                state
                    .node_param_values
                    .insert("decorrelation_delay_ms".to_string(), delay_ms);
                if let Some(bus) = param_bus {
                    let pid_w = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_d = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_w).is_some() {
                        bus.set(pid_w, width_pct);
                    }
                    if bus.get(pid_d).is_some() {
                        bus.set(pid_d, delay_ms);
                    }
                }
            }
        }

        // Goniometer diamond guide & spread ellipse
        let g_center = egui::pos2(
            tu_rect.left() + (tu_rect.width() - 60.0) * 0.5,
            tu_rect.center().y,
        );
        let g_radius = 24.0_f32;
        tu_painter.line_segment(
            [
                egui::pos2(g_center.x - g_radius, g_center.y),
                egui::pos2(g_center.x + g_radius, g_center.y),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(25, 40, 65)),
        );
        tu_painter.line_segment(
            [
                egui::pos2(g_center.x, g_center.y - g_radius),
                egui::pos2(g_center.x, g_center.y + g_radius),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(25, 40, 65)),
        );

        // Ellipse spread
        let w_scale = (width_pct / 100.0).clamp(0.1, 2.0);
        let num_pts = 16;
        let mut prev_pt = None;
        for p in 0..=num_pts {
            let phase = (p as f32 / num_pts as f32) * std::f32::consts::TAU;
            let ex = g_center.x + phase.sin() * (g_radius * 0.5 * w_scale);
            let ey = g_center.y - phase.cos() * (g_radius * 0.7);
            let pt = egui::pos2(ex, ey);
            if let Some(prev) = prev_pt {
                tu_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.5_f32, Color32::from_rgb(0, 229, 255)),
                );
            }
            prev_pt = Some(pt);
        }

        // Interactive Target Puck
        let norm_w =
            crate::views::transient_unwrapper_view::TransientUnwrapperView::width_to_normalized(
                width_pct,
            );
        let norm_d =
            crate::views::transient_unwrapper_view::TransientUnwrapperView::delay_to_normalized(
                delay_ms,
            );
        let puck_x = tu_rect.left() + 4.0 + norm_w * (tu_rect.width() - 60.0);
        let puck_y = tu_rect.bottom() - 10.0 - norm_d * (tu_rect.height() - 20.0);
        tu_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(0, 229, 255),
        );
        tu_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        tu_painter.text(
            egui::pos2(tu_rect.right() - 4.0, tu_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "UNWRAP\n{:.0}% W\n{:.1}ms D\n{:.2} IACC",
                width_pct, delay_ms, iacc
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if tu_resp.hovered() {
            let _ = tu_resp.on_hover_text(format!(
                "Psychoacoustic Stereo Transient Unwrapper HUD\nSpatial Width: {:.0}% | Decorrelation Delay: {:.1} ms\nIACC Correlation: {:.2}\n[Drag: Width (X) / Decorrelation (Y) Puck]",
                width_pct, delay_ms, iacc
            ));
        }
    } else {
        return false;
    }
    true
}

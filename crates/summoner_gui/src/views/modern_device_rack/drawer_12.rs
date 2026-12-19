#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_12(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_dynamic_crest_shaper {
        // Mastering Multi-Band Dynamic Crest Shaper & Punch Leveler Mini View
        let (crs_resp, crs_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let crs_rect = crs_resp.rect;
        crs_painter.rect_filled(crs_rect, 2.0, Color32::from_rgb(14, 10, 22));

        let mut target_crest = state
            .node_param_values
            .get("target_crest_db")
            .or_else(|| state.node_param_values.get("crest"))
            .copied()
            .unwrap_or(16.5);
        let mut expansion = state
            .node_param_values
            .get("expansion_ratio")
            .or_else(|| state.node_param_values.get("ratio"))
            .copied()
            .unwrap_or(2.6);
        let comp = state
            .node_param_values
            .get("downward_comp_ratio")
            .copied()
            .unwrap_or(1.2);

        if crs_resp.dragged() {
            if let Some(pos) = crs_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - crs_rect.left()) / crs_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - crs_rect.top()) / crs_rect.height())).clamp(0.0, 1.0);
                target_crest = crate::views::dynamic_crest_shaper_view::DynamicCrestShaperView::normalized_to_crest(norm_x);
                expansion = crate::views::dynamic_crest_shaper_view::DynamicCrestShaperView::normalized_to_ratio(norm_y);
                state
                    .node_param_values
                    .insert("target_crest_db".to_string(), target_crest);
                state
                    .node_param_values
                    .insert("crest".to_string(), target_crest);
                state
                    .node_param_values
                    .insert("expansion_ratio".to_string(), expansion);
                state
                    .node_param_values
                    .insert("ratio".to_string(), expansion);

                if let Some(bus) = param_bus {
                    let pid_cr = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_cr).is_some() {
                        bus.set(pid_cr, target_crest);
                    }
                    let pid_ex = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_ex).is_some() {
                        bus.set(pid_ex, expansion);
                    }
                }
            }
        }

        // Mini Dynamic Crest Response Curve (30 steps)
        let steps = 30;
        let mut crs_pts = Vec::with_capacity(steps);
        for i in 0..steps {
            let t = i as f32 / (steps - 1) as f32;
            let in_amp = t;
            let out_amp = if in_amp > 0.4 {
                (in_amp + (in_amp - 0.4) * (expansion - 1.0) * 0.5).clamp(0.0, 1.0)
            } else {
                in_amp * (1.0 - (comp - 1.0) * 0.1).clamp(0.2, 1.0)
            };
            let px = crs_rect.left() + t * (crs_rect.width() - 55.0);
            let py = crs_rect.bottom() - out_amp * (crs_rect.height() - 14.0) - 7.0;
            crs_pts.push(egui::pos2(px, py));
        }
        crs_painter.add(egui::Shape::line(
            crs_pts,
            Stroke::new(1.8_f32, Color32::from_rgb(217, 70, 239)),
        ));

        // Interactive Puck
        let norm_c =
            crate::views::dynamic_crest_shaper_view::DynamicCrestShaperView::crest_to_normalized(
                target_crest,
            );
        let norm_e =
            crate::views::dynamic_crest_shaper_view::DynamicCrestShaperView::ratio_to_normalized(
                expansion,
            );
        let puck_x = crs_rect.left() + norm_c * (crs_rect.width() - 55.0);
        let puck_y = crs_rect.bottom() - norm_e * (crs_rect.height() - 20.0) - 10.0;
        crs_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(217, 70, 239),
        );
        crs_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        crs_painter.text(
            egui::pos2(crs_rect.right() - 4.0, crs_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "CREST\n{:.1}dB\n{:.2}:1 Up\n{:.1}:1 Dn",
                target_crest, expansion, comp
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(217, 70, 239),
        );

        if crs_resp.hovered() {
            let _ = crs_resp.on_hover_text(format!(
                "Mastering Dynamic Crest Shaper & Punch Leveler HUD\nTarget Crest: {:.1} dB | Upward Ratio: {:.2}:1\nDownward Comp: {:.1}:1\n[Drag: Target Crest (X) / Expansion Ratio (Y) Puck]",
                target_crest, expansion, comp
            ));
        }
    } else if flags.is_linear_phase_crossover {
        // Mastering Dynamic Linear-Phase Crossover & Limiter Mini View
        let (xov_resp, xov_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let xov_rect = xov_resp.rect;
        xov_painter.rect_filled(xov_rect, 2.0, Color32::from_rgb(8, 18, 20));

        let mut split_mid_hz = state
            .node_param_values
            .get("split_mid_hz")
            .copied()
            .unwrap_or(2400.0);
        let mut ceiling_db = state
            .node_param_values
            .get("ceiling_db")
            .or_else(|| state.node_param_values.get("ceiling"))
            .copied()
            .unwrap_or(-0.5);

        if xov_resp.dragged() {
            if let Some(pos) = xov_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - xov_rect.left()) / xov_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - xov_rect.top()) / xov_rect.height())).clamp(0.0, 1.0);
                split_mid_hz = crate::views::linear_phase_crossover_view::LinearPhaseCrossoverView::normalized_to_freq(norm_x);
                ceiling_db = crate::views::linear_phase_crossover_view::LinearPhaseCrossoverView::normalized_to_ceiling(norm_y);
                state
                    .node_param_values
                    .insert("split_mid_hz".to_string(), split_mid_hz);
                state
                    .node_param_values
                    .insert("ceiling_db".to_string(), ceiling_db);
                state
                    .node_param_values
                    .insert("ceiling".to_string(), ceiling_db);

                if let Some(bus) = param_bus {
                    let pid_mid = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_mid).is_some() {
                        bus.set(pid_mid, split_mid_hz);
                    }
                    let pid_cei = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 3,
                    );
                    if bus.get(pid_cei).is_some() {
                        bus.set(pid_cei, ceiling_db);
                    }
                }
            }
        }

        // Mini 4-Band Crossover Split Display (3 split vertical lines + curves)
        let norm_f =
            crate::views::linear_phase_crossover_view::LinearPhaseCrossoverView::freq_to_normalized(
                split_mid_hz,
            );
        let mid_x = xov_rect.left() + norm_f * (xov_rect.width() - 55.0);
        xov_painter.line_segment(
            [
                egui::pos2(mid_x, xov_rect.top() + 6.0),
                egui::pos2(mid_x, xov_rect.bottom() - 6.0),
            ],
            Stroke::new(1.2_f32, Color32::from_rgb(0, 255, 180)),
        );

        // Horizontal Limiter Ceiling Line
        let norm_c = crate::views::linear_phase_crossover_view::LinearPhaseCrossoverView::ceiling_to_normalized(ceiling_db);
        let cei_y = xov_rect.bottom() - norm_c * (xov_rect.height() - 20.0) - 10.0;
        xov_painter.line_segment(
            [
                egui::pos2(xov_rect.left() + 4.0, cei_y),
                egui::pos2(xov_rect.left() + xov_rect.width() - 55.0, cei_y),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(255, 180, 50)),
        );

        // Interactive Puck
        xov_painter.circle_filled(
            egui::pos2(mid_x, cei_y),
            4.0,
            Color32::from_rgb(0, 255, 180),
        );
        xov_painter.circle_stroke(
            egui::pos2(mid_x, cei_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        xov_painter.text(
            egui::pos2(xov_rect.right() - 4.0, xov_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "XOVER\n{:.0}Hz\n{:.1}dBFS\n[4-Band FIR]",
                split_mid_hz, ceiling_db
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 255, 180),
        );

        if xov_resp.hovered() {
            let _ = xov_resp.on_hover_text(format!(
                "Mastering Dynamic Linear-Phase Crossover & Multiband Limiter HUD\nMid Crossover: {:.0} Hz | Limiter Ceiling: {:.1} dBFS\nZero Group Delay (Phase Linear)\n[Drag: Crossover Cutoff (X) / Limiter Ceiling (Y) Puck]",
                split_mid_hz, ceiling_db
            ));
        }
    } else if flags.is_parallel_transient_saturator {
        // Mastering Multi-Bus Parallel Dynamic Transient / Body Saturator Mini View
        let (sat_resp, sat_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let sat_rect = sat_resp.rect;
        sat_painter.rect_filled(sat_rect, 2.0, Color32::from_rgb(20, 12, 16));

        let mut blend_ratio = state
            .node_param_values
            .get("blend_ratio")
            .or_else(|| state.node_param_values.get("blend"))
            .copied()
            .unwrap_or(0.50);
        let mut transient_drive = state
            .node_param_values
            .get("transient_drive_db")
            .or_else(|| state.node_param_values.get("drive"))
            .copied()
            .unwrap_or(6.0);
        let body_drive = state
            .node_param_values
            .get("body_sustain_drive_db")
            .copied()
            .unwrap_or(4.5);

        if sat_resp.dragged() {
            if let Some(pos) = sat_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - sat_rect.left()) / sat_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - sat_rect.top()) / sat_rect.height())).clamp(0.0, 1.0);
                blend_ratio = crate::views::parallel_transient_saturator_view::ParallelTransientSaturatorView::normalized_to_blend(norm_x);
                transient_drive = crate::views::parallel_transient_saturator_view::ParallelTransientSaturatorView::normalized_to_drive(norm_y);
                state
                    .node_param_values
                    .insert("blend_ratio".to_string(), blend_ratio);
                state
                    .node_param_values
                    .insert("blend".to_string(), blend_ratio);
                state
                    .node_param_values
                    .insert("transient_drive_db".to_string(), transient_drive);
                state
                    .node_param_values
                    .insert("drive".to_string(), transient_drive);

                if let Some(bus) = param_bus {
                    let pid_bl = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_bl).is_some() {
                        bus.set(pid_bl, blend_ratio);
                    }
                    let pid_dr = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_dr).is_some() {
                        bus.set(pid_dr, transient_drive);
                    }
                }
            }
        }

        // Mini Transfer Curve
        let steps = 25;
        let mut sat_pts = Vec::with_capacity(steps);
        for i in 0..steps {
            let t = i as f32 / (steps - 1) as f32;
            let in_val = (t - 0.5) * 2.0;
            let out_val = (in_val * (1.0 + transient_drive * 0.1)).tanh();
            let px = sat_rect.left() + t * (sat_rect.width() - 55.0);
            let py = sat_rect.center().y - out_val * (sat_rect.height() * 0.35);
            sat_pts.push(egui::pos2(px, py));
        }
        sat_painter.add(egui::Shape::line(
            sat_pts,
            Stroke::new(1.8_f32, Color32::from_rgb(255, 107, 43)),
        ));

        // Interactive Puck
        let norm_b = crate::views::parallel_transient_saturator_view::ParallelTransientSaturatorView::blend_to_normalized(blend_ratio);
        let norm_d = crate::views::parallel_transient_saturator_view::ParallelTransientSaturatorView::drive_to_normalized(transient_drive);
        let puck_x = sat_rect.left() + norm_b * (sat_rect.width() - 55.0);
        let puck_y = sat_rect.bottom() - norm_d * (sat_rect.height() - 20.0) - 10.0;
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

        let thd_est = (0.5 * (transient_drive / 20.0).exp().powi(2)).clamp(0.05, 15.0);
        sat_painter.text(
            egui::pos2(sat_rect.right() - 4.0, sat_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "SATURATOR\n{:.0}% Blend\n+{:.1}dB\n{:.2}%THD",
                blend_ratio * 100.0,
                transient_drive,
                thd_est
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 107, 43),
        );

        if sat_resp.hovered() {
            let _ = sat_resp.on_hover_text(format!(
                "Mastering Multi-Bus Parallel Dynamic Transient / Body Saturator HUD\nBlend: {:.0}% | Transient Drive: +{:.1} dB | Body Drive: +{:.1} dB\nEstimated THD: {:.2}%\n[Drag: Blend Ratio (X) / Transient Drive (Y) Puck]",
                blend_ratio * 100.0, transient_drive, body_drive, thd_est
            ));
        }
    } else if flags.is_midside_focuser {
        // Mastering Linear-Phase Stereo Mid/Side Dynamic Punch & Mono-Bass Focuser Mini View
        let (ms_resp, ms_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let ms_rect = ms_resp.rect;
        ms_painter.rect_filled(ms_rect, 2.0, Color32::from_rgb(10, 16, 26));

        let mut mono_cutoff_hz = state
            .node_param_values
            .get("mono_cutoff_hz")
            .or_else(|| state.node_param_values.get("cutoff_hz"))
            .copied()
            .unwrap_or(120.0);
        let mut mid_punch_db = state
            .node_param_values
            .get("mid_punch_boost_db")
            .or_else(|| state.node_param_values.get("mid_punch"))
            .copied()
            .unwrap_or(4.0);
        let side_width = state
            .node_param_values
            .get("side_width_ratio")
            .or_else(|| state.node_param_values.get("width"))
            .copied()
            .unwrap_or(1.35);

        if ms_resp.dragged() {
            if let Some(pos) = ms_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - ms_rect.left()) / ms_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - ms_rect.top()) / ms_rect.height())).clamp(0.0, 1.0);
                mono_cutoff_hz =
                    crate::views::midside_focuser_view::MidSideFocuserView::normalized_to_cutoff(
                        norm_x,
                    );
                mid_punch_db =
                    crate::views::midside_focuser_view::MidSideFocuserView::normalized_to_punch(
                        norm_y,
                    );
                state
                    .node_param_values
                    .insert("mono_cutoff_hz".to_string(), mono_cutoff_hz);
                state
                    .node_param_values
                    .insert("cutoff_hz".to_string(), mono_cutoff_hz);
                state
                    .node_param_values
                    .insert("mid_punch_boost_db".to_string(), mid_punch_db);
                state
                    .node_param_values
                    .insert("mid_punch".to_string(), mid_punch_db);

                if let Some(bus) = param_bus {
                    let pid_co = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_co).is_some() {
                        bus.set(pid_co, mono_cutoff_hz);
                    }
                    let pid_pu = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_pu).is_some() {
                        bus.set(pid_pu, mid_punch_db);
                    }
                }
            }
        }

        // Mono Cutoff vertical marker
        let norm_co = crate::views::midside_focuser_view::MidSideFocuserView::cutoff_to_normalized(
            mono_cutoff_hz,
        );
        let co_x = ms_rect.left() + norm_co * (ms_rect.width() - 55.0);
        ms_painter.line_segment(
            [
                egui::pos2(co_x, ms_rect.top() + 6.0),
                egui::pos2(co_x, ms_rect.bottom() - 6.0),
            ],
            Stroke::new(1.2_f32, Color32::from_rgb(0, 229, 255)),
        );

        // Mid Punch horizontal line
        let norm_pu = crate::views::midside_focuser_view::MidSideFocuserView::punch_to_normalized(
            mid_punch_db,
        );
        let pu_y = ms_rect.bottom() - norm_pu * (ms_rect.height() - 20.0) - 10.0;
        ms_painter.line_segment(
            [
                egui::pos2(ms_rect.left() + 4.0, pu_y),
                egui::pos2(ms_rect.left() + ms_rect.width() - 55.0, pu_y),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)),
        );

        // Interactive Puck
        ms_painter.circle_filled(egui::pos2(co_x, pu_y), 4.0, Color32::from_rgb(0, 229, 255));
        ms_painter.circle_stroke(
            egui::pos2(co_x, pu_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        ms_painter.text(
            egui::pos2(ms_rect.right() - 4.0, ms_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "M/S FOCUS\n{:.0}Hz Cut\n+{:.1}dB Pn\n{:.2}x Wide",
                mono_cutoff_hz, mid_punch_db, side_width
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if ms_resp.hovered() {
            let _ = ms_resp.on_hover_text(format!(
                "Mastering Linear-Phase Stereo Mid/Side Dynamic Punch & Mono-Bass Focuser HUD\nMono Cutoff: {:.0} Hz | Mid Punch Boost: +{:.1} dB | Side Width: {:.2}x\n[Drag: Mono Cutoff (X) / Mid Punch (Y) Puck]",
                mono_cutoff_hz, mid_punch_db, side_width
            ));
        }
    } else if flags.is_transient_clipper {
        // Mastering Multi-Band Dynamic Transient Clipper Mini View
        let (clip_resp, clip_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let clip_rect = clip_resp.rect;
        clip_painter.rect_filled(clip_rect, 2.0, Color32::from_rgb(17, 22, 37));

        let mut clip_drive_db = state
            .node_param_values
            .get("clip_drive_db")
            .or_else(|| state.node_param_values.get("threshold_db"))
            .copied()
            .unwrap_or(6.0);
        let mut knee_softness_db = state
            .node_param_values
            .get("knee_softness_db")
            .or_else(|| state.node_param_values.get("clip_hardness"))
            .copied()
            .unwrap_or(3.5);
        let ceiling_dbfs = state
            .node_param_values
            .get("ceiling_dbfs")
            .or_else(|| state.node_param_values.get("ceiling_db"))
            .copied()
            .unwrap_or(-0.1);

        if clip_resp.dragged() {
            if let Some(pos) = clip_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - clip_rect.left()) / clip_rect.width()).clamp(0.0, 1.0);
                let norm_y =
                    (1.0 - ((pos.y - clip_rect.top()) / clip_rect.height())).clamp(0.0, 1.0);
                clip_drive_db =
                    crate::views::transient_clipper_view::TransientClipperView::normalized_to_drive(
                        norm_x,
                    );
                knee_softness_db =
                    crate::views::transient_clipper_view::TransientClipperView::normalized_to_knee(
                        norm_y,
                    );
                state
                    .node_param_values
                    .insert("clip_drive_db".to_string(), clip_drive_db);
                state
                    .node_param_values
                    .insert("threshold_db".to_string(), clip_drive_db);
                state
                    .node_param_values
                    .insert("knee_softness_db".to_string(), knee_softness_db);
                state
                    .node_param_values
                    .insert("clip_hardness".to_string(), knee_softness_db);

                if let Some(bus) = param_bus {
                    let pid_dr = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_dr).is_some() {
                        bus.set(pid_dr, clip_drive_db);
                    }
                    let pid_kn = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_kn).is_some() {
                        bus.set(pid_kn, knee_softness_db);
                    }
                }
            }
        }

        // Mini Transfer Curve
        let steps = 25;
        let mut clip_pts = Vec::with_capacity(steps);
        let drive_lin = 10.0_f32.powf(clip_drive_db / 20.0);
        for i in 0..steps {
            let t = i as f32 / (steps - 1) as f32;
            let in_val = (t - 0.5) * 2.0;
            let driven = in_val * drive_lin;
            let out_val = if knee_softness_db < 0.5 {
                driven.clamp(-1.0, 1.0)
            } else {
                (driven
                    / (1.0 + driven.abs().powf(knee_softness_db / 3.0))
                        .powf(3.0 / knee_softness_db))
                .clamp(-1.0, 1.0)
            };
            let px = clip_rect.left() + t * (clip_rect.width() - 55.0);
            let py = clip_rect.center().y - out_val * (clip_rect.height() * 0.35);
            clip_pts.push(egui::pos2(px, py));
        }
        clip_painter.add(egui::Shape::line(
            clip_pts,
            Stroke::new(1.8_f32, Color32::from_rgb(255, 107, 107)),
        ));

        // Interactive Puck
        let norm_dr =
            crate::views::transient_clipper_view::TransientClipperView::drive_to_normalized(
                clip_drive_db,
            );
        let norm_kn =
            crate::views::transient_clipper_view::TransientClipperView::knee_to_normalized(
                knee_softness_db,
            );
        let puck_x = clip_rect.left() + norm_dr * (clip_rect.width() - 55.0);
        let puck_y = clip_rect.bottom() - norm_kn * (clip_rect.height() - 20.0) - 10.0;
        clip_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(255, 107, 107),
        );
        clip_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        let crest_red = (clip_drive_db * 0.70 - knee_softness_db * 0.15).clamp(0.0, 12.0);
        clip_painter.text(
            egui::pos2(clip_rect.right() - 4.0, clip_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "CLIPPER\n+{:.1}dB Dr\n{:.1}dB Kn\n-{:.1}dB Cr",
                clip_drive_db, knee_softness_db, crest_red
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 107, 107),
        );

        if clip_resp.hovered() {
            let _ = clip_resp.on_hover_text(format!(
                "Mastering Multi-Band Dynamic Transient Clipper HUD\nClip Drive: +{:.1} dB | Knee Softness: {:.1} dB | Ceiling: {:.1} dBFS\nCrest Factor Delta: -{:.1} dB\n[Drag: Drive (X) / Knee (Y) Puck]",
                clip_drive_db, knee_softness_db, ceiling_dbfs, crest_red
            ));
        }
    } else if flags.is_tape_flux_master {
        // Mastering Multi-Stage Magnetic Tape Flux Saturation Mini View
        let (tape_resp, tape_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let tape_rect = tape_resp.rect;
        tape_painter.rect_filled(tape_rect, 2.0, Color32::from_rgb(20, 14, 16));

        let mut flux_drive_db = state
            .node_param_values
            .get("flux_drive_db")
            .or_else(|| state.node_param_values.get("tape_flux_nanoweber"))
            .copied()
            .unwrap_or(9.0);
        let mut bias_trim_db = state
            .node_param_values
            .get("bias_trim_db")
            .or_else(|| state.node_param_values.get("bias_hf_saturation"))
            .copied()
            .unwrap_or(3.0);
        let speed_ips = state
            .node_param_values
            .get("tape_speed_ips")
            .copied()
            .unwrap_or(30.0);

        if tape_resp.dragged() {
            if let Some(pos) = tape_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - tape_rect.left()) / tape_rect.width()).clamp(0.0, 1.0);
                let norm_y =
                    (1.0 - ((pos.y - tape_rect.top()) / tape_rect.height())).clamp(0.0, 1.0);
                flux_drive_db =
                    crate::views::tape_flux_master_view::TapeFluxMasterView::normalized_to_drive(
                        norm_x,
                    );
                bias_trim_db =
                    crate::views::tape_flux_master_view::TapeFluxMasterView::normalized_to_bias(
                        norm_y,
                    );
                state
                    .node_param_values
                    .insert("flux_drive_db".to_string(), flux_drive_db);
                state
                    .node_param_values
                    .insert("tape_flux_nanoweber".to_string(), flux_drive_db);
                state
                    .node_param_values
                    .insert("bias_trim_db".to_string(), bias_trim_db);
                state
                    .node_param_values
                    .insert("bias_hf_saturation".to_string(), bias_trim_db);

                if let Some(bus) = param_bus {
                    let pid_fl = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_fl).is_some() {
                        bus.set(pid_fl, flux_drive_db);
                    }
                    let pid_bi = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_bi).is_some() {
                        bus.set(pid_bi, bias_trim_db);
                    }
                }
            }
        }

        // Mini Hysteresis Loop
        let steps = 20;
        let mut loop_pts = Vec::with_capacity(steps);
        let drive_lin = 10.0_f32.powf(flux_drive_db / 20.0);
        let rem = (0.25 - bias_trim_db * 0.03).clamp(0.05, 0.45);
        for i in 0..steps {
            let theta = i as f32 * (std::f32::consts::TAU / (steps as f32 - 1.0));
            let h = theta.cos() * 0.9;
            let dir = if theta.sin() >= 0.0 { 1.0 } else { -1.0 };
            let b = (h * drive_lin * 0.6).tanh() + dir * rem * (1.0 - h.abs() * 0.5);
            let px = tape_rect.left() + ((h + 1.0) * 0.5) * (tape_rect.width() - 55.0);
            let py = tape_rect.center().y - b.clamp(-1.0, 1.0) * (tape_rect.height() * 0.35);
            loop_pts.push(egui::pos2(px, py));
        }
        tape_painter.add(egui::Shape::line(
            loop_pts,
            Stroke::new(1.8_f32, Color32::from_rgb(235, 94, 40)),
        ));

        // Interactive Puck
        let norm_fl = crate::views::tape_flux_master_view::TapeFluxMasterView::drive_to_normalized(
            flux_drive_db,
        );
        let norm_bi = crate::views::tape_flux_master_view::TapeFluxMasterView::bias_to_normalized(
            bias_trim_db,
        );
        let puck_x = tape_rect.left() + norm_fl * (tape_rect.width() - 55.0);
        let puck_y = tape_rect.bottom() - norm_bi * (tape_rect.height() - 20.0) - 10.0;
        tape_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(235, 94, 40),
        );
        tape_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        let thd_est = (0.05 + (flux_drive_db / 18.0).powi(2) * 0.6).clamp(0.05, 3.5);
        tape_painter.text(
            egui::pos2(tape_rect.right() - 4.0, tape_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "TAPE FLUX\n+{:.1}dB Fl\n{:+.1}dB Bi\n{:.2}%THD",
                flux_drive_db, bias_trim_db, thd_est
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(235, 94, 40),
        );

        if tape_resp.hovered() {
            let _ = tape_resp.on_hover_text(format!(
                "Mastering Multi-Stage Magnetic Tape Flux Saturation HUD\nFlux Drive: +{:.1} dB | Bias Trim: {:+.1} dB | Speed: {:.1} ips\nEstimated THD: {:.2}%\n[Drag: Flux Drive (X) / Bias Trim (Y) Puck]",
                flux_drive_db, bias_trim_db, speed_ips, thd_est
            ));
        }
    } else {
        return false;
    }
    true
}

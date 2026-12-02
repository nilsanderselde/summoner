#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_15(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_hardware_control_surface {
        // Hardware Control Surface & CV/Gate Mini View
        let (hw_resp, hw_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let hw_rect = hw_resp.rect;
        hw_painter.rect_filled(hw_rect, 2.0, Color32::from_rgb(10, 18, 28));

        let mut cv_voltage = state
            .node_param_values
            .get("cv_voltage")
            .copied()
            .unwrap_or(1.0);
        let mut clock_offset_ms = state
            .node_param_values
            .get("clock_offset_ms")
            .copied()
            .unwrap_or(0.0);

        if hw_resp.dragged() || hw_resp.clicked() {
            if let Some(pos) = hw_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - hw_rect.left() - 4.0) / (hw_rect.width() - 60.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - hw_rect.top() - 10.0) / (hw_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                cv_voltage = crate::views::hardware_control_surface_view::HardwareControlSurfaceView::normalized_to_cv(norm_x);
                clock_offset_ms = crate::views::hardware_control_surface_view::HardwareControlSurfaceView::normalized_to_offset(norm_y);
                state
                    .node_param_values
                    .insert("cv_voltage".to_string(), cv_voltage);
                state
                    .node_param_values
                    .insert("clock_offset_ms".to_string(), clock_offset_ms);
                if let Some(bus) = param_bus {
                    let pid_cv = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_off = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_cv).is_some() {
                        bus.set(pid_cv, cv_voltage);
                    }
                    if bus.get(pid_off).is_some() {
                        bus.set(pid_off, clock_offset_ms);
                    }
                }
            }
        }

        let norm_x = crate::views::hardware_control_surface_view::HardwareControlSurfaceView::cv_to_normalized(cv_voltage);
        let norm_y = crate::views::hardware_control_surface_view::HardwareControlSurfaceView::offset_to_normalized(clock_offset_ms);
        let puck_x = hw_rect.left() + 4.0 + norm_x * (hw_rect.width() - 60.0);
        let puck_y = hw_rect.bottom() - 10.0 - norm_y * (hw_rect.height() - 20.0);
        hw_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(56, 189, 248),
        );
        hw_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        hw_painter.text(
            egui::pos2(hw_rect.right() - 4.0, hw_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("CV/SYNC\n{:+.1}V\n{:+.1}ms", cv_voltage, clock_offset_ms),
            FontId::proportional(7.5),
            Color32::from_rgb(56, 189, 248),
        );

        if hw_resp.hovered() {
            let _ = hw_resp.on_hover_text(format!(
                "Hardware Control Surface & CV/Gate HUD\nCV Pitch: {:+.2} V | Clock Offset: {:+.2} ms\n[Drag: CV Voltage (X) / Clock Offset (Y) Puck]",
                cv_voltage, clock_offset_ms
            ));
        }
    } else if flags.is_parametric_eq {
        // 8-Band Parametric Equalizer Mini View
        let (eq_resp, eq_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let eq_rect = eq_resp.rect;
        eq_painter.rect_filled(eq_rect, 2.0, Color32::from_rgb(10, 22, 20));

        let mut eq_freq_hz = state
            .node_param_values
            .get("eq_freq_hz")
            .copied()
            .unwrap_or(1000.0);
        let mut eq_gain_db = state
            .node_param_values
            .get("eq_gain_db")
            .copied()
            .unwrap_or(0.0);

        if eq_resp.dragged() || eq_resp.clicked() {
            if let Some(pos) = eq_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - eq_rect.left() - 4.0) / (eq_rect.width() - 60.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - eq_rect.top() - 10.0) / (eq_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                eq_freq_hz =
                    crate::views::parametric_eq_view::ParametricEqView::normalized_to_freq(norm_x);
                eq_gain_db =
                    crate::views::parametric_eq_view::ParametricEqView::normalized_to_gain(norm_y);
                state
                    .node_param_values
                    .insert("eq_freq_hz".to_string(), eq_freq_hz);
                state
                    .node_param_values
                    .insert("eq_gain_db".to_string(), eq_gain_db);
                if let Some(bus) = param_bus {
                    let pid_f = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_g = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_f).is_some() {
                        bus.set(pid_f, eq_freq_hz);
                    }
                    if bus.get(pid_g).is_some() {
                        bus.set(pid_g, eq_gain_db);
                    }
                }
            }
        }

        let norm_x =
            crate::views::parametric_eq_view::ParametricEqView::freq_to_normalized(eq_freq_hz);
        let norm_y =
            crate::views::parametric_eq_view::ParametricEqView::gain_to_normalized(eq_gain_db);
        let puck_x = eq_rect.left() + 4.0 + norm_x * (eq_rect.width() - 60.0);
        let puck_y = eq_rect.bottom() - 10.0 - norm_y * (eq_rect.height() - 20.0);
        eq_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(52, 211, 153),
        );
        eq_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        eq_painter.text(
            egui::pos2(eq_rect.right() - 4.0, eq_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("EQ8 BIQUAD\n{:.0}Hz\n{:+.1}dB", eq_freq_hz, eq_gain_db),
            FontId::proportional(7.5),
            Color32::from_rgb(52, 211, 153),
        );

        if eq_resp.hovered() {
            let _ = eq_resp.on_hover_text(format!(
                "8-Band Parametric EQ HUD\nActive Frequency: {:.0} Hz | Gain: {:+.1} dB\n[Drag: Frequency (X) / Gain dB (Y) Puck]",
                eq_freq_hz, eq_gain_db
            ));
        }
    } else if flags.is_sfz_sampler {
        // Multi-Sample SFZ Keyzone & Velocity Mapper Mini View
        let (sfz_resp, sfz_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let sfz_rect = sfz_resp.rect;
        sfz_painter.rect_filled(sfz_rect, 2.0, Color32::from_rgb(18, 12, 28));

        let mut loop_start = state
            .node_param_values
            .get("sfz_loop_start")
            .copied()
            .unwrap_or(0.25);
        let mut loop_len = state
            .node_param_values
            .get("sfz_loop_length")
            .copied()
            .unwrap_or(0.55);

        if sfz_resp.dragged() || sfz_resp.clicked() {
            if let Some(pos) = sfz_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - sfz_rect.left() - 4.0) / (sfz_rect.width() - 60.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - sfz_rect.top() - 10.0) / (sfz_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                loop_start =
                    crate::views::sfz_sampler_view::SfzSamplerView::normalized_to_loop_start(
                        norm_x,
                    );
                loop_len =
                    crate::views::sfz_sampler_view::SfzSamplerView::normalized_to_loop_length(
                        norm_y,
                    );
                state
                    .node_param_values
                    .insert("sfz_loop_start".to_string(), loop_start);
                state
                    .node_param_values
                    .insert("sfz_loop_length".to_string(), loop_len);
                if let Some(bus) = param_bus {
                    let pid_s = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_l = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_s).is_some() {
                        bus.set(pid_s, loop_start);
                    }
                    if bus.get(pid_l).is_some() {
                        bus.set(pid_l, loop_len);
                    }
                }
            }
        }

        let norm_x =
            crate::views::sfz_sampler_view::SfzSamplerView::loop_start_to_normalized(loop_start);
        let norm_y =
            crate::views::sfz_sampler_view::SfzSamplerView::loop_length_to_normalized(loop_len);
        let puck_x = sfz_rect.left() + 4.0 + norm_x * (sfz_rect.width() - 60.0);
        let puck_y = sfz_rect.bottom() - 10.0 - norm_y * (sfz_rect.height() - 20.0);
        sfz_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(192, 132, 252),
        );
        sfz_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        sfz_painter.text(
            egui::pos2(sfz_rect.right() - 4.0, sfz_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "SFZ LOOP\n{:.0}%..{:.0}%",
                loop_start * 100.0,
                (loop_start + loop_len).min(1.0) * 100.0
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(192, 132, 252),
        );

        if sfz_resp.hovered() {
            let _ = sfz_resp.on_hover_text(format!(
                "Multi-Sample SFZ Mapper HUD\nLoop Start: {:.0}% | Loop Length: {:.0}%\n[Drag: Loop Start (X) / Loop Length (Y) Puck]",
                loop_start * 100.0, loop_len * 100.0
            ));
        }
    } else if flags.is_aether_synth {
        // Aether Subtractive & Glitch Composite Synth Mini View
        let (ae_resp, ae_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let ae_rect = ae_resp.rect;
        ae_painter.rect_filled(ae_rect, 2.0, Color32::from_rgb(10, 18, 28));

        let mut osc_mix = state
            .node_param_values
            .get("aether_osc_mix")
            .copied()
            .unwrap_or(0.50);
        let mut cutoff_hz = state
            .node_param_values
            .get("aether_cutoff_hz")
            .copied()
            .unwrap_or(1200.0);

        if ae_resp.dragged() || ae_resp.clicked() {
            if let Some(pos) = ae_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - ae_rect.left() - 4.0) / (ae_rect.width() - 60.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - ae_rect.top() - 10.0) / (ae_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                osc_mix =
                    crate::views::aether_synth_view::AetherSynthView::normalized_to_mix(norm_x);
                cutoff_hz =
                    crate::views::aether_synth_view::AetherSynthView::normalized_to_cutoff(norm_y);
                state
                    .node_param_values
                    .insert("aether_osc_mix".to_string(), osc_mix);
                state
                    .node_param_values
                    .insert("aether_cutoff_hz".to_string(), cutoff_hz);
                if let Some(bus) = param_bus {
                    let pid_m = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_c = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_m).is_some() {
                        bus.set(pid_m, osc_mix);
                    }
                    if bus.get(pid_c).is_some() {
                        bus.set(pid_c, cutoff_hz);
                    }
                }
            }
        }

        let norm_x = crate::views::aether_synth_view::AetherSynthView::mix_to_normalized(osc_mix);
        let norm_y =
            crate::views::aether_synth_view::AetherSynthView::cutoff_to_normalized(cutoff_hz);
        let puck_x = ae_rect.left() + 4.0 + norm_x * (ae_rect.width() - 60.0);
        let puck_y = ae_rect.bottom() - 10.0 - norm_y * (ae_rect.height() - 20.0);
        ae_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(56, 189, 248),
        );
        ae_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        ae_painter.text(
            egui::pos2(ae_rect.right() - 4.0, ae_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("AETHER\n{:.0}% PLS\n{:.0}Hz", osc_mix * 100.0, cutoff_hz),
            FontId::proportional(7.5),
            Color32::from_rgb(56, 189, 248),
        );

        if ae_resp.hovered() {
            let _ = ae_resp.on_hover_text(format!(
                "Aether Composite Synth HUD\nOsc Mix: {:.0}% Pulse | Cutoff: {:.0} Hz\n[Drag: Osc Mix (X) / Ladder Cutoff (Y) Puck]",
                osc_mix * 100.0, cutoff_hz
            ));
        }
    } else if flags.is_polyphase_oversampler {
        // Polyphase 12-Tap Half-Band FIR Oversampler Mini View
        let (ov_resp, ov_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let ov_rect = ov_resp.rect;
        ov_painter.rect_filled(ov_rect, 2.0, Color32::from_rgb(24, 18, 10));

        let mut drive = state
            .node_param_values
            .get("oversample_drive")
            .copied()
            .unwrap_or(2.5);
        let mut stop_db = state
            .node_param_values
            .get("oversample_stopband_db")
            .copied()
            .unwrap_or(84.0);

        if ov_resp.dragged() || ov_resp.clicked() {
            if let Some(pos) = ov_resp.interact_pointer_pos() {
                let norm_x =
                    ((pos.x - ov_rect.left() - 4.0) / (ov_rect.width() - 60.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - ov_rect.top() - 10.0) / (ov_rect.height() - 20.0)))
                    .clamp(0.0, 1.0);
                drive = crate::views::polyphase_oversampler_view::PolyphaseOversamplerView::normalized_to_drive(norm_x);
                stop_db = crate::views::polyphase_oversampler_view::PolyphaseOversamplerView::normalized_to_stopband(norm_y);
                state
                    .node_param_values
                    .insert("oversample_drive".to_string(), drive);
                state
                    .node_param_values
                    .insert("oversample_stopband_db".to_string(), stop_db);
                if let Some(bus) = param_bus {
                    let pid_d = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_s = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_d).is_some() {
                        bus.set(pid_d, drive);
                    }
                    if bus.get(pid_s).is_some() {
                        bus.set(pid_s, stop_db);
                    }
                }
            }
        }

        let norm_x =
            crate::views::polyphase_oversampler_view::PolyphaseOversamplerView::drive_to_normalized(
                drive,
            );
        let norm_y = crate::views::polyphase_oversampler_view::PolyphaseOversamplerView::stopband_to_normalized(stop_db);
        let puck_x = ov_rect.left() + 4.0 + norm_x * (ov_rect.width() - 60.0);
        let puck_y = ov_rect.bottom() - 10.0 - norm_y * (ov_rect.height() - 20.0);
        ov_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(245, 158, 11),
        );
        ov_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        ov_painter.text(
            egui::pos2(ov_rect.right() - 4.0, ov_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("FIR 12T\n{:.1}x DRV\n-{:.0}dB", drive, stop_db),
            FontId::proportional(7.5),
            Color32::from_rgb(245, 158, 11),
        );

        if ov_resp.hovered() {
            let _ = ov_resp.on_hover_text(format!(
                "Polyphase 12-Tap FIR Oversampler HUD\nDrive: {:.2}x | Stopband: -{:.1} dB\n[Drag: Nonlinear Drive (X) / Stopband dB (Y) Puck]",
                drive, stop_db
            ));
        }
    } else if flags.is_simd_poly_wavetable {
        let (wt_resp, wt_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let wt_rect = wt_resp.rect;
        wt_painter.rect_filled(wt_rect, 2.0, Color32::from_rgb(8, 12, 22));

        let mut morph = state
            .node_param_values
            .get("poly_wavetable_morph")
            .copied()
            .unwrap_or(0.35)
            .clamp(0.0, 1.0);
        let mut freq_hz = state
            .node_param_values
            .get("poly_wavetable_freq_hz")
            .copied()
            .unwrap_or(220.0)
            .clamp(20.0, 8000.0);

        if wt_resp.dragged() {
            if let Some(pos) = wt_resp.interact_pointer_pos() {
                let nx = ((pos.x - wt_rect.left()) / wt_rect.width()).clamp(0.0, 1.0);
                let ny = (1.0 - ((pos.y - wt_rect.top()) / wt_rect.height())).clamp(0.0, 1.0);
                morph = nx;
                freq_hz = (20.0 * (8000.0 / 20.0_f32).powf(ny)).clamp(20.0, 8000.0);
                state
                    .node_param_values
                    .insert("poly_wavetable_morph".to_string(), morph);
                state
                    .node_param_values
                    .insert("poly_wavetable_freq_hz".to_string(), freq_hz);
                if let Some(bus) = param_bus {
                    let base_id = track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20;
                    let pid_morph = summoner_core::param_bus::ParamId(base_id);
                    if bus.get(pid_morph).is_some() {
                        bus.set(pid_morph, morph);
                    }
                    let pid_freq = summoner_core::param_bus::ParamId(base_id + 1);
                    if bus.get(pid_freq).is_some() {
                        bus.set(pid_freq, freq_hz);
                    }
                }
            }
        }

        let mid_y = wt_rect.center().y;
        let steps = 40usize;
        let mut pts = Vec::with_capacity(steps);
        for i in 0..steps {
            let t = i as f32 / (steps - 1) as f32;
            let px = wt_rect.left() + 4.0 + t * (wt_rect.width() - 56.0);
            let saw = 2.0 * t - 1.0;
            let sq = if t < 0.5 { 1.0 } else { -1.0 };
            let s = ((1.0 - morph) * saw + morph * sq).clamp(-1.0, 1.0);
            let py = mid_y - s * (wt_rect.height() * 0.34);
            pts.push(egui::pos2(px, py));
        }
        wt_painter.add(egui::Shape::line(
            pts,
            Stroke::new(1.4_f32, Color32::from_rgb(56, 189, 248)),
        ));

        let norm_y = ((freq_hz / 20.0).ln() / (8000.0_f32 / 20.0).ln()).clamp(0.0, 1.0);
        let puck_x = wt_rect.left() + 4.0 + morph * (wt_rect.width() - 60.0);
        let puck_y = wt_rect.bottom() - 8.0 - norm_y * (wt_rect.height() - 16.0);
        wt_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(245, 158, 11),
        );
        wt_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        wt_painter.text(
            egui::pos2(wt_rect.right() - 4.0, wt_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("POLY WT\nM:{:.0}%\n{:.0}Hz", morph * 100.0, freq_hz),
            FontId::proportional(7.5),
            Color32::from_rgb(56, 189, 248),
        );

        if wt_resp.hovered() {
            let _ = wt_resp.on_hover_text(format!(
                "SIMD 4-Wide Polyphonic Wavetable HUD\nMorph: {:.1}% | Pitch: {:.1} Hz\n[Drag: Morph (X) / Pitch Hz (Y) Puck]",
                morph * 100.0, freq_hz
            ));
        }
    } else if flags.is_multiband_compressor {
        let (mb_resp, mb_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let mb_rect = mb_resp.rect;
        mb_painter.rect_filled(mb_rect, 2.0, Color32::from_rgb(8, 12, 22));

        let mut low_mid_hz = state
            .node_param_values
            .get("mb_comp_low_mid_hz")
            .copied()
            .unwrap_or(200.0)
            .clamp(60.0, 800.0);
        let mut mid_high_hz = state
            .node_param_values
            .get("mb_comp_mid_high_hz")
            .copied()
            .unwrap_or(3000.0)
            .clamp(1000.0, 10000.0);

        if mb_resp.dragged() {
            if let Some(pos) = mb_resp.interact_pointer_pos() {
                let nx = ((pos.x - mb_rect.left()) / mb_rect.width()).clamp(0.0, 1.0);
                let ny = (1.0 - ((pos.y - mb_rect.top()) / mb_rect.height())).clamp(0.0, 1.0);
                low_mid_hz = (60.0 * (800.0 / 60.0_f32).powf(nx)).clamp(60.0, 800.0);
                mid_high_hz = (1000.0 * (10000.0 / 1000.0_f32).powf(ny)).clamp(1000.0, 10000.0);
                state
                    .node_param_values
                    .insert("mb_comp_low_mid_hz".to_string(), low_mid_hz);
                state
                    .node_param_values
                    .insert("mb_comp_mid_high_hz".to_string(), mid_high_hz);
                if let Some(bus) = param_bus {
                    let base_id = track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20;
                    let pid_lm = summoner_core::param_bus::ParamId(base_id);
                    if bus.get(pid_lm).is_some() {
                        bus.set(pid_lm, low_mid_hz);
                    }
                    let pid_mh = summoner_core::param_bus::ParamId(base_id + 1);
                    if bus.get(pid_mh).is_some() {
                        bus.set(pid_mh, mid_high_hz);
                    }
                }
            }
        }

        let norm_lm = ((low_mid_hz / 60.0).ln() / (800.0_f32 / 60.0).ln()).clamp(0.0, 1.0);
        let norm_mh = ((mid_high_hz / 1000.0).ln() / (10000.0_f32 / 1000.0).ln()).clamp(0.0, 1.0);

        let x_lm = mb_rect.left() + 8.0 + norm_lm * (mb_rect.width() * 0.35);
        let x_mh = mb_rect.left() + mb_rect.width() * 0.42 + norm_mh * (mb_rect.width() * 0.25);
        mb_painter.line_segment(
            [
                egui::pos2(x_lm, mb_rect.top() + 4.0),
                egui::pos2(x_lm, mb_rect.bottom() - 4.0),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)),
        );
        mb_painter.line_segment(
            [
                egui::pos2(x_mh, mb_rect.top() + 4.0),
                egui::pos2(x_mh, mb_rect.bottom() - 4.0),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)),
        );

        let puck_x = mb_rect.left() + 4.0 + norm_lm * (mb_rect.width() - 60.0);
        let puck_y = mb_rect.bottom() - 8.0 - norm_mh * (mb_rect.height() - 16.0);
        mb_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(245, 158, 11),
        );
        mb_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        mb_painter.text(
            egui::pos2(mb_rect.right() - 4.0, mb_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "MB COMP\n{:.0}Hz\n{:.1}kHz",
                low_mid_hz,
                mid_high_hz * 0.001
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(245, 158, 11),
        );

        if mb_resp.hovered() {
            let _ = mb_resp.on_hover_text(format!(
                "3-Band Multiband Dynamics Compressor HUD\nLow-Mid: {:.0} Hz | Mid-High: {:.0} Hz\n[Drag: Low-Mid Hz (X) / Mid-High Hz (Y) Puck]",
                low_mid_hz, mid_high_hz
            ));
        }
    } else {
        return false;
    }
    true
}

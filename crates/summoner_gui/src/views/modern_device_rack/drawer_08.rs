#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_08(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_neural_vocal_stylizer {
        // Neural Polyphonic Vocal Stylizer Mini Visualizer
        let (voc_resp, voc_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let voc_rect = voc_resp.rect;
        voc_painter.rect_filled(voc_rect, 2.0, Color32::from_rgb(18, 12, 22));

        let mut blend = state
            .node_param_values
            .get("style_blend_pct")
            .copied()
            .unwrap_or(0.85);
        let mut ornm = state
            .node_param_values
            .get("ornament_depth_pct")
            .copied()
            .unwrap_or(0.45);
        let v_rate = state
            .node_param_values
            .get("vibrato_rate_hz")
            .copied()
            .unwrap_or(5.8);
        let v_depth = state
            .node_param_values
            .get("vibrato_depth_cents")
            .copied()
            .unwrap_or(95.0);
        let snap = state
            .node_param_values
            .get("microtonal_snap_cents")
            .copied()
            .unwrap_or(25.0);

        let vcx = voc_rect.left() + 34.0;
        let vcy = voc_rect.center().y;
        let max_box = 24.0_f32;

        if voc_resp.dragged() {
            if let Some(pos) = voc_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - (vcx - max_box)) / (max_box * 2.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - (vcy - max_box)) / (max_box * 2.0))).clamp(0.0, 1.0);
                blend = norm_x;
                ornm = norm_y;
                state
                    .node_param_values
                    .insert("style_blend_pct".to_string(), blend);
                state
                    .node_param_values
                    .insert("ornament_depth_pct".to_string(), ornm);
                if let Some(bus) = param_bus {
                    let pid_blend = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_ornm = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    bus.set(pid_blend, blend);
                    bus.set(pid_ornm, ornm);
                }
            }
        }

        // Expression grid boundary & axes
        let expr_rect = egui::Rect::from_center_size(
            egui::pos2(vcx, vcy),
            egui::vec2(max_box * 2.0, max_box * 2.0),
        );
        voc_painter.rect_stroke(
            expr_rect,
            2.0,
            Stroke::new(1.0_f32, Color32::from_rgb(255, 93, 143)),
        );
        voc_painter.line_segment(
            [
                egui::pos2(expr_rect.left(), vcy),
                egui::pos2(expr_rect.right(), vcy),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(255, 93, 143, 80)),
        );
        voc_painter.line_segment(
            [
                egui::pos2(vcx, expr_rect.top()),
                egui::pos2(vcx, expr_rect.bottom()),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(255, 93, 143, 80)),
        );

        // Stylizer Puck
        let px = expr_rect.left() + blend.clamp(0.0, 1.0) * (max_box * 2.0);
        let py = expr_rect.bottom() - ornm.clamp(0.0, 1.0) * (max_box * 2.0);
        voc_painter.circle_filled(egui::pos2(px, py), 3.5, Color32::from_rgb(255, 93, 143));
        voc_painter.circle_stroke(
            egui::pos2(px, py),
            5.5,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 160)),
        );

        // 6-bar expression radar preview
        let bar_x_start = voc_rect.left() + 74.0;
        let bar_bottom = voc_rect.bottom() - 10.0;
        let env_heights = [ornm * 0.9, blend * 0.95, blend * 0.85, 0.25, 0.35, 0.88];
        for (b, base_h) in env_heights.iter().enumerate() {
            let bh = (base_h.clamp(0.1, 1.0)) * 26.0;
            let bx = bar_x_start + b as f32 * 4.5;
            let col = Color32::from_rgb(255, 93, 143);
            voc_painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(bx, bar_bottom - bh),
                    egui::pos2(bx + 3.0, bar_bottom),
                ),
                0.5,
                col,
            );
        }

        // Readout
        voc_painter.text(
            egui::pos2(voc_rect.right() - 4.0, voc_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("VOCAL STYLIZER\nBlend: {:.0}% | Ornm: {:.0}%\nVib: {:.1}Hz (±{:.0}c)\nSnap: {:.0}c", blend * 100.0, ornm * 100.0, v_rate, v_depth, snap),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 93, 143),
        );

        if voc_resp.hovered() {
            let _ = voc_resp.on_hover_text(format!(
                "Neural Polyphonic Vocal Stylizer & Microtonal Ornament HUD\nStyle Blend: {:.0}% | Ornament: {:.0}%\nVibrato: {:.1} Hz (±{:.0} cents) | Microtonal Snap: {:.0} cents\n[Drag: Style Blend / Ornament Depth Puck]",
                blend * 100.0, ornm * 100.0, v_rate, v_depth, snap
            ));
        }
    } else if flags.is_neural_speech_to_singing {
        // Neural Speech-to-Singing Synthesis Mini Visualizer
        let (sng_resp, sng_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let sng_rect = sng_resp.rect;
        sng_painter.rect_filled(sng_rect, 2.0, Color32::from_rgb(10, 16, 26));

        let mut pitch_f0 = state
            .node_param_values
            .get("target_pitch_hz")
            .copied()
            .unwrap_or(220.0);
        let mut vib_cents = state
            .node_param_values
            .get("vibrato_depth_cents")
            .copied()
            .unwrap_or(45.0);
        let v_rate = state
            .node_param_values
            .get("vibrato_rate_hz")
            .copied()
            .unwrap_or(5.8);
        let f_shift = state
            .node_param_values
            .get("formant_shift_semitones")
            .copied()
            .unwrap_or(0.0);
        let conf = state
            .node_param_values
            .get("f0_confidence")
            .copied()
            .unwrap_or(0.985);

        let scx = sng_rect.left() + 34.0;
        let scy = sng_rect.center().y;
        let max_box = 24.0_f32;

        if sng_resp.dragged() {
            if let Some(pos) = sng_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - (scx - max_box)) / (max_box * 2.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - (scy - max_box)) / (max_box * 2.0))).clamp(0.0, 1.0);
                pitch_f0 = crate::views::neural_speech_to_singing_view::NeuralSpeechToSingingView::normalized_to_pitch(norm_x);
                vib_cents = crate::views::neural_speech_to_singing_view::NeuralSpeechToSingingView::normalized_to_vibrato(norm_y);
                state
                    .node_param_values
                    .insert("target_pitch_hz".to_string(), pitch_f0);
                state
                    .node_param_values
                    .insert("vibrato_depth_cents".to_string(), vib_cents);
                if let Some(bus) = param_bus {
                    let pid_pitch = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_vib = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    bus.set(pid_pitch, pitch_f0);
                    bus.set(pid_vib, vib_cents);
                }
            }
        }

        // Retuning coordinate bounding box & axes
        let pitch_rect = egui::Rect::from_center_size(
            egui::pos2(scx, scy),
            egui::vec2(max_box * 2.0, max_box * 2.0),
        );
        sng_painter.rect_stroke(
            pitch_rect,
            2.0,
            Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)),
        );
        sng_painter.line_segment(
            [
                egui::pos2(pitch_rect.left(), scy),
                egui::pos2(pitch_rect.right(), scy),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 80)),
        );
        sng_painter.line_segment(
            [
                egui::pos2(scx, pitch_rect.top()),
                egui::pos2(scx, pitch_rect.bottom()),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 80)),
        );

        // Singing Puck
        let norm_p = crate::views::neural_speech_to_singing_view::NeuralSpeechToSingingView::pitch_to_normalized(pitch_f0);
        let norm_v = crate::views::neural_speech_to_singing_view::NeuralSpeechToSingingView::vibrato_to_normalized(vib_cents);
        let px = pitch_rect.left() + norm_p * (max_box * 2.0);
        let py = pitch_rect.bottom() - norm_v * (max_box * 2.0);
        sng_painter.circle_filled(egui::pos2(px, py), 3.5, Color32::from_rgb(0, 229, 255));
        sng_painter.circle_stroke(
            egui::pos2(px, py),
            5.5,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 160)),
        );

        // 6-bar formant envelope preview
        let bar_x_start = sng_rect.left() + 74.0;
        let bar_bottom = sng_rect.bottom() - 10.0;
        let env_heights: [f32; 6] = [0.95, 0.80, 0.60, 0.90, 0.45, 0.25];
        for (b, &base_h) in env_heights.iter().enumerate() {
            let bh = base_h.clamp(0.1_f32, 1.0_f32) * 26.0;
            let bx = bar_x_start + b as f32 * 4.5;
            let col = Color32::from_rgb(0, 229, 255);
            sng_painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(bx, bar_bottom - bh),
                    egui::pos2(bx + 3.0, bar_bottom),
                ),
                0.5,
                col,
            );
        }

        // Readout
        sng_painter.text(
            egui::pos2(sng_rect.right() - 4.0, sng_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("SPEECH2SING\nF0: {:.1}Hz | Vib: {:.0}c\nRate: {:.1}Hz | Shift: {:+.1}st\nConf: {:.0}%", pitch_f0, vib_cents, v_rate, f_shift, conf * 100.0),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if sng_resp.hovered() {
            let _ = sng_resp.on_hover_text(format!(
                "Neural Speech-to-Singing Prosody & Intonation Transformer HUD\nTarget F0: {:.1} Hz | Vibrato Depth: {:.0} cents\nVibrato Rate: {:.1} Hz | Formant Shift: {:+.1} semitones\n[Drag: F0 Pitch / Vibrato Depth Singing Puck]",
                pitch_f0, vib_cents, v_rate, f_shift
            ));
        }
    } else if flags.is_neural_choir_formant {
        // Neural Polyphonic Choir Formant Morpher Mini Visualizer
        let (choir_resp, choir_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let choir_rect = choir_resp.rect;
        choir_painter.rect_filled(choir_rect, 2.0, Color32::from_rgb(18, 16, 10));

        let mut f1 = state
            .node_param_values
            .get("formant_f1_hz")
            .copied()
            .unwrap_or(650.0);
        let mut f2 = state
            .node_param_values
            .get("formant_f2_hz")
            .copied()
            .unwrap_or(1400.0);
        let v_count = state
            .node_param_values
            .get("voice_count")
            .copied()
            .unwrap_or(32.0) as usize;
        let morph = state
            .node_param_values
            .get("neural_morph_blend")
            .copied()
            .unwrap_or(0.88);

        let ccx = choir_rect.left() + 34.0;
        let ccy = choir_rect.center().y;
        let max_box = 24.0_f32;

        if choir_resp.dragged() {
            if let Some(pos) = choir_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - (ccx - max_box)) / (max_box * 2.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - (ccy - max_box)) / (max_box * 2.0))).clamp(0.0, 1.0);
                f2 = crate::views::neural_choir_formant_view::NeuralChoirFormantView::normalized_to_f2(norm_x);
                f1 = crate::views::neural_choir_formant_view::NeuralChoirFormantView::normalized_to_f1(norm_y);
                state
                    .node_param_values
                    .insert("formant_f1_hz".to_string(), f1);
                state
                    .node_param_values
                    .insert("formant_f2_hz".to_string(), f2);
                if let Some(bus) = param_bus {
                    let pid_f1 = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_f2 = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    bus.set(pid_f1, f1);
                    bus.set(pid_f2, f2);
                }
            }
        }

        // Vowel space bounding box & crosshairs
        let vowel_rect = egui::Rect::from_center_size(
            egui::pos2(ccx, ccy),
            egui::vec2(max_box * 2.0, max_box * 2.0),
        );
        choir_painter.rect_stroke(
            vowel_rect,
            2.0,
            Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)),
        );
        choir_painter.line_segment(
            [
                egui::pos2(vowel_rect.left(), ccy),
                egui::pos2(vowel_rect.right(), ccy),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(255, 215, 0, 80)),
        );
        choir_painter.line_segment(
            [
                egui::pos2(ccx, vowel_rect.top()),
                egui::pos2(ccx, vowel_rect.bottom()),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(255, 215, 0, 80)),
        );

        // Choir Puck
        let norm_f2 =
            crate::views::neural_choir_formant_view::NeuralChoirFormantView::f2_to_normalized(f2);
        let norm_f1 =
            crate::views::neural_choir_formant_view::NeuralChoirFormantView::f1_to_normalized(f1);
        let px = vowel_rect.left() + norm_f2 * (max_box * 2.0);
        let py = vowel_rect.bottom() - norm_f1 * (max_box * 2.0);
        choir_painter.circle_filled(egui::pos2(px, py), 3.5, Color32::from_rgb(255, 215, 0));
        choir_painter.circle_stroke(
            egui::pos2(px, py),
            5.5,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 160)),
        );

        // 5-bar voice formant peaks preview
        let bar_x_start = choir_rect.left() + 74.0;
        let bar_bottom = choir_rect.bottom() - 10.0;
        let env_heights: [f32; 5] = [0.90, 0.75, 0.55, 0.40, 0.22];
        for (b, &base_h) in env_heights.iter().enumerate() {
            let bh = base_h.clamp(0.1_f32, 1.0_f32) * 26.0;
            let bx = bar_x_start + b as f32 * 4.5;
            let col = Color32::from_rgb(255, 215, 0);
            choir_painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(bx, bar_bottom - bh),
                    egui::pos2(bx + 3.0, bar_bottom),
                ),
                0.5,
                col,
            );
        }

        // Readout
        choir_painter.text(
            egui::pos2(choir_rect.right() - 4.0, choir_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "CHOIR FORMANT\nF1: {:.0}Hz | F2: {:.0}Hz\nVoices: {} | Morph: {:.0}%",
                f1,
                f2,
                v_count,
                morph * 100.0
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 215, 0),
        );

        if choir_resp.hovered() {
            let _ = choir_resp.on_hover_text(format!(
                "Neural Polyphonic Choir Formant Morpher HUD\nFormant F1: {:.0} Hz | Formant F2: {:.0} Hz\nVoice Count: {} | Morph Blend: {:.0}%\n[Drag: F2 (Frontness) / F1 (Height) Choir Puck]",
                f1, f2, v_count, morph * 100.0
            ));
        }
    } else if flags.is_neural_vocoder_morph {
        // Multi-Stage Neural Vocoder Formant Morpher Mini Visualizer
        let (voc_resp, voc_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let voc_rect = voc_resp.rect;
        voc_painter.rect_filled(voc_rect, 2.0, Color32::from_rgb(10, 18, 28));

        let mut f1 = state
            .node_param_values
            .get("f1_freq_hz")
            .copied()
            .unwrap_or(500.0);
        let mut f2 = state
            .node_param_values
            .get("f2_freq_hz")
            .copied()
            .unwrap_or(1500.0);
        let artic = state
            .node_param_values
            .get("articulation_depth_pct")
            .copied()
            .unwrap_or(82.5);
        let carrier = state
            .node_param_values
            .get("carrier_harmonics_mix")
            .copied()
            .unwrap_or(65.0);

        let vcx = voc_rect.left() + 34.0;
        let vcy = voc_rect.center().y;
        let max_box = 24.0_f32;

        if voc_resp.dragged() {
            if let Some(pos) = voc_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - (vcx - max_box)) / (max_box * 2.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - (vcy - max_box)) / (max_box * 2.0))).clamp(0.0, 1.0);
                f1 = crate::views::neural_vocoder_morph_view::NeuralVocoderMorphView::normalized_to_f1_freq(norm_x);
                f2 = crate::views::neural_vocoder_morph_view::NeuralVocoderMorphView::normalized_to_f2_freq(norm_y);
                state.node_param_values.insert("f1_freq_hz".to_string(), f1);
                state.node_param_values.insert("f2_freq_hz".to_string(), f2);
                if let Some(bus) = param_bus {
                    let pid_f1 = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_f2 = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    bus.set(pid_f1, f1);
                    bus.set(pid_f2, f2);
                }
            }
        }

        // Vowel formant box & crosshairs
        let formant_box = egui::Rect::from_center_size(
            egui::pos2(vcx, vcy),
            egui::vec2(max_box * 2.0, max_box * 2.0),
        );
        voc_painter.rect_stroke(
            formant_box,
            2.0,
            Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)),
        );
        voc_painter.line_segment(
            [
                egui::pos2(formant_box.left(), vcy),
                egui::pos2(formant_box.right(), vcy),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 80)),
        );
        voc_painter.line_segment(
            [
                egui::pos2(vcx, formant_box.top()),
                egui::pos2(vcx, formant_box.bottom()),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 80)),
        );

        // Formant Puck
        let norm_f1 =
            crate::views::neural_vocoder_morph_view::NeuralVocoderMorphView::f1_freq_to_normalized(
                f1,
            );
        let norm_f2 =
            crate::views::neural_vocoder_morph_view::NeuralVocoderMorphView::f2_freq_to_normalized(
                f2,
            );
        let px = formant_box.left() + norm_f1 * (max_box * 2.0);
        let py = formant_box.bottom() - norm_f2 * (max_box * 2.0);
        voc_painter.circle_filled(egui::pos2(px, py), 3.5, Color32::from_rgb(0, 229, 255));
        voc_painter.circle_stroke(
            egui::pos2(px, py),
            5.5,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 160)),
        );

        // 4-bar formant peaks preview
        let bar_x_start = voc_rect.left() + 74.0;
        let bar_bottom = voc_rect.bottom() - 10.0;
        let env_heights: [f32; 4] = [0.92, 0.78, 0.55, 0.35];
        for (b, &base_h) in env_heights.iter().enumerate() {
            let bh = base_h.clamp(0.1_f32, 1.0_f32) * 26.0;
            let bx = bar_x_start + b as f32 * 5.5;
            let col = Color32::from_rgb(0, 229, 255);
            voc_painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(bx, bar_bottom - bh),
                    egui::pos2(bx + 3.5, bar_bottom),
                ),
                0.5,
                col,
            );
        }

        // Readout
        voc_painter.text(
            egui::pos2(voc_rect.right() - 4.0, voc_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "VOCODER MORPH\nF1: {:.0}Hz | F2: {:.0}Hz\nArt: {:.0}% | Carr: {:.0}%",
                f1, f2, artic, carrier
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if voc_resp.hovered() {
            let _ = voc_resp.on_hover_text(format!(
                "Multi-Stage Neural Vocoder Formant Morpher HUD\nFormant F1: {:.0} Hz | Formant F2: {:.0} Hz\nArticulation Depth: {:.1}% | Carrier Harmonics: {:.1}%\n[Drag: F1 (X) / F2 (Y) Formant Puck]",
                f1, f2, artic, carrier
            ));
        }
    } else if flags.is_neural_wavetable {
        // Neural Wavetable Morphing Synthesizer Mini Visualizer
        let (wt_resp, wt_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let wt_rect = wt_resp.rect;
        wt_painter.rect_filled(wt_rect, 2.0, Color32::from_rgb(18, 12, 28));

        let mut z1 = state
            .node_param_values
            .get("latent_z1")
            .copied()
            .unwrap_or(0.62);
        let mut z2 = state
            .node_param_values
            .get("latent_z2")
            .copied()
            .unwrap_or(-0.45);
        let speed = state
            .node_param_values
            .get("morph_speed_hz")
            .copied()
            .unwrap_or(0.85);
        let radius = state
            .node_param_values
            .get("orbit_radius")
            .copied()
            .unwrap_or(0.45);

        let wcx = wt_rect.left() + 34.0;
        let wcy = wt_rect.center().y;
        let max_box = 24.0_f32;

        if wt_resp.dragged() {
            if let Some(pos) = wt_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - (wcx - max_box)) / (max_box * 2.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - (wcy - max_box)) / (max_box * 2.0))).clamp(0.0, 1.0);
                z1 = crate::views::neural_wavetable_view::NeuralWavetableView::normalized_to_coord(
                    norm_x,
                );
                z2 = crate::views::neural_wavetable_view::NeuralWavetableView::normalized_to_coord(
                    norm_y,
                );
                state.node_param_values.insert("latent_z1".to_string(), z1);
                state.node_param_values.insert("latent_z2".to_string(), z2);
                if let Some(bus) = param_bus {
                    let pid_z1 = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_z2 = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    bus.set(pid_z1, z1);
                    bus.set(pid_z2, z2);
                }
            }
        }

        // Latent manifold box & crosshairs
        let latent_box = egui::Rect::from_center_size(
            egui::pos2(wcx, wcy),
            egui::vec2(max_box * 2.0, max_box * 2.0),
        );
        wt_painter.rect_stroke(
            latent_box,
            2.0,
            Stroke::new(1.0_f32, Color32::from_rgb(180, 90, 255)),
        );
        wt_painter.line_segment(
            [
                egui::pos2(latent_box.left(), wcy),
                egui::pos2(latent_box.right(), wcy),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(180, 90, 255, 80)),
        );
        wt_painter.line_segment(
            [
                egui::pos2(wcx, latent_box.top()),
                egui::pos2(wcx, latent_box.bottom()),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(180, 90, 255, 80)),
        );

        // Orbital circle indicator
        let orbit_r = (radius / 2.0 * max_box).clamp(2.0, max_box - 2.0);
        wt_painter.circle_stroke(
            egui::pos2(wcx, wcy),
            orbit_r,
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(180, 90, 255, 100)),
        );

        // Latent Puck
        let norm_z1 =
            crate::views::neural_wavetable_view::NeuralWavetableView::coord_to_normalized(z1);
        let norm_z2 =
            crate::views::neural_wavetable_view::NeuralWavetableView::coord_to_normalized(z2);
        let px = latent_box.left() + norm_z1 * (max_box * 2.0);
        let py = latent_box.bottom() - norm_z2 * (max_box * 2.0);
        wt_painter.circle_filled(egui::pos2(px, py), 3.5, Color32::from_rgb(180, 90, 255));
        wt_painter.circle_stroke(
            egui::pos2(px, py),
            5.5,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 160)),
        );

        // Wavetable single-cycle wave curve preview
        let wave_left = wt_rect.left() + 72.0;
        let wave_w = wt_rect.right() - wave_left - 8.0;
        let wave_mid_y = wt_rect.center().y + 8.0;
        let steps = 24;
        let mut prev_pt: Option<egui::Pos2> = None;
        for s in 0..=steps {
            let phase = s as f32 / steps as f32;
            let sample = ((phase * std::f32::consts::PI * 2.0).sin() * (0.8 + z1 * 0.1)
                + (phase * std::f32::consts::PI * 4.0).sin() * (0.4 + z2.abs() * 0.2))
                .tanh()
                * 0.85;
            let cur_pt = egui::pos2(wave_left + phase * wave_w, wave_mid_y - sample * 14.0);
            if let Some(p) = prev_pt {
                wt_painter.line_segment(
                    [p, cur_pt],
                    Stroke::new(1.2_f32, Color32::from_rgb(180, 90, 255)),
                );
            }
            prev_pt = Some(cur_pt);
        }

        // Readout
        wt_painter.text(
            egui::pos2(wt_rect.right() - 4.0, wt_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "NEURAL WAVETABLE\nz1: {:.2} | z2: {:.2}\nSpeed: {:.2}Hz | Rad: {:.2}",
                z1, z2, speed, radius
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(180, 90, 255),
        );

        if wt_resp.hovered() {
            let _ = wt_resp.on_hover_text(format!(
                "Neural Wavetable Morphing Synthesizer HUD\nLatent Coord: ({:.2}, {:.2})\nMorph Speed: {:.2} Hz | Orbit Radius: {:.2}\n[Drag: z1 (X) / z2 (Y) Latent Puck]",
                z1, z2, speed, radius
            ));
        }
    } else if flags.is_neural_phoneme {
        // Neural Phoneme Morphing Vocoder Mini Visualizer
        let (phon_resp, phon_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let phon_rect = phon_resp.rect;
        phon_painter.rect_filled(phon_rect, 2.0, Color32::from_rgb(16, 12, 24));

        let mut f1 = state
            .node_param_values
            .get("formant_f1_hz")
            .copied()
            .unwrap_or(500.0);
        let mut f2 = state
            .node_param_values
            .get("formant_f2_hz")
            .copied()
            .unwrap_or(1800.0);
        let tract = state
            .node_param_values
            .get("vocal_tract_cm")
            .copied()
            .unwrap_or(17.0);
        let style_weight = state
            .node_param_values
            .get("latent_style_weight")
            .copied()
            .unwrap_or(0.80);

        let pcx = phon_rect.left() + 34.0;
        let pcy = phon_rect.center().y;
        let max_box = 24.0_f32;

        if phon_resp.dragged() {
            if let Some(pos) = phon_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - (pcx - max_box)) / (max_box * 2.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - (pcy - max_box)) / (max_box * 2.0))).clamp(0.0, 1.0);
                f2 = crate::views::neural_phoneme_view::NeuralPhonemeView::normalized_to_f2(norm_x);
                f1 = crate::views::neural_phoneme_view::NeuralPhonemeView::normalized_to_f1(norm_y);
                state
                    .node_param_values
                    .insert("formant_f1_hz".to_string(), f1);
                state
                    .node_param_values
                    .insert("formant_f2_hz".to_string(), f2);
                if let Some(bus) = param_bus {
                    let pid_f1 = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_f2 = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    bus.set(pid_f1, f1);
                    bus.set(pid_f2, f2);
                }
            }
        }

        // IPA Vowel Quadrilateral box & corner guides
        let vowel_box = egui::Rect::from_center_size(
            egui::pos2(pcx, pcy),
            egui::vec2(max_box * 2.0, max_box * 2.0),
        );
        phon_painter.rect_stroke(
            vowel_box,
            2.0,
            Stroke::new(1.0_f32, Color32::from_rgb(180, 90, 255)),
        );
        phon_painter.line_segment(
            [
                egui::pos2(vowel_box.left(), pcy),
                egui::pos2(vowel_box.right(), pcy),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(180, 90, 255, 80)),
        );
        phon_painter.line_segment(
            [
                egui::pos2(pcx, vowel_box.top()),
                egui::pos2(pcx, vowel_box.bottom()),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(180, 90, 255, 80)),
        );

        // Phoneme Puck
        let norm_f2 = crate::views::neural_phoneme_view::NeuralPhonemeView::f2_to_normalized(f2);
        let norm_f1 = crate::views::neural_phoneme_view::NeuralPhonemeView::f1_to_normalized(f1);
        let px = vowel_box.left() + norm_f2 * (max_box * 2.0);
        let py = vowel_box.bottom() - norm_f1 * (max_box * 2.0);
        phon_painter.circle_filled(egui::pos2(px, py), 3.5, Color32::from_rgb(180, 90, 255));
        phon_painter.circle_stroke(
            egui::pos2(px, py),
            5.5,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 160)),
        );

        // 4 Latent Style Bars preview
        let bar_left = phon_rect.left() + 72.0;
        let bar_bottom = phon_rect.center().y + 18.0;
        for i in 0..4 {
            let bx = bar_left + i as f32 * 7.0;
            let bh = ((i as f32 * 0.2 + 0.35) * style_weight * 26.0).clamp(4.0, 26.0);
            let col = Color32::from_rgb(180, 90, 255);
            phon_painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(bx, bar_bottom - bh),
                    egui::pos2(bx + 4.5, bar_bottom),
                ),
                0.5,
                col,
            );
        }

        // Readout
        phon_painter.text(
            egui::pos2(phon_rect.right() - 4.0, phon_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "PHONEME MORPH\nF1: {:.0}Hz | F2: {:.0}Hz\nTract: {:.1}cm | Style: {:.0}%",
                f1,
                f2,
                tract,
                style_weight * 100.0
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(180, 90, 255),
        );

        if phon_resp.hovered() {
            let _ = phon_resp.on_hover_text(format!(
                "Neural Phoneme Morphing Vocoder HUD\nFormant F1: {:.0} Hz | Formant F2: {:.0} Hz\nVocal Tract: {:.1} cm | Style Weight: {:.0}%\n[Drag: F2 (X) / F1 (Y) Phoneme Puck]",
                f1, f2, tract, style_weight * 100.0
            ));
        }
    } else if flags.is_neural_dereverb {
        // Neural Dereverberation & Deconvolution Mini Visualizer
        let (dr_resp, dr_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let dr_rect = dr_resp.rect;
        dr_painter.rect_filled(dr_rect, 2.0, Color32::from_rgb(8, 18, 20));

        let mut depth = state
            .node_param_values
            .get("suppression_depth_db")
            .copied()
            .unwrap_or(18.0);
        let mut drr = state
            .node_param_values
            .get("direct_to_reverberant_ratio_db")
            .copied()
            .unwrap_or(6.0);
        let rt60 = state
            .node_param_values
            .get("room_rt60_s")
            .copied()
            .unwrap_or(1.5);
        let blend = state
            .node_param_values
            .get("neural_blend_pct")
            .copied()
            .unwrap_or(85.0);

        let dcx = dr_rect.left() + 34.0;
        let dcy = dr_rect.center().y;
        let max_box = 24.0_f32;

        if dr_resp.dragged() {
            if let Some(pos) = dr_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - (dcx - max_box)) / (max_box * 2.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - (dcy - max_box)) / (max_box * 2.0))).clamp(0.0, 1.0);
                depth = crate::views::neural_dereverb_view::NeuralDereverbView::normalized_to_depth(
                    norm_x,
                );
                drr = crate::views::neural_dereverb_view::NeuralDereverbView::normalized_to_drr(
                    norm_y,
                );
                state
                    .node_param_values
                    .insert("suppression_depth_db".to_string(), depth);
                state
                    .node_param_values
                    .insert("direct_to_reverberant_ratio_db".to_string(), drr);
                if let Some(bus) = param_bus {
                    let pid_depth = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_drr = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    bus.set(pid_depth, depth);
                    bus.set(pid_drr, drr);
                }
            }
        }

        // DRR vs Depth coordinate box & crosshairs
        let drr_box = egui::Rect::from_center_size(
            egui::pos2(dcx, dcy),
            egui::vec2(max_box * 2.0, max_box * 2.0),
        );
        dr_painter.rect_stroke(
            drr_box,
            2.0,
            Stroke::new(1.0_f32, Color32::from_rgb(0, 245, 212)),
        );
        dr_painter.line_segment(
            [
                egui::pos2(drr_box.left(), dcy),
                egui::pos2(drr_box.right(), dcy),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 245, 212, 80)),
        );
        dr_painter.line_segment(
            [
                egui::pos2(dcx, drr_box.top()),
                egui::pos2(dcx, drr_box.bottom()),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 245, 212, 80)),
        );

        // Dereverb Puck
        let norm_depth =
            crate::views::neural_dereverb_view::NeuralDereverbView::depth_to_normalized(depth);
        let norm_drr =
            crate::views::neural_dereverb_view::NeuralDereverbView::drr_to_normalized(drr);
        let px = drr_box.left() + norm_depth * (max_box * 2.0);
        let py = drr_box.bottom() - norm_drr * (max_box * 2.0);
        dr_painter.circle_filled(egui::pos2(px, py), 3.5, Color32::from_rgb(0, 245, 212));
        dr_painter.circle_stroke(
            egui::pos2(px, py),
            5.5,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 160)),
        );

        // Impulse energy decay preview curve
        let curve_left = dr_rect.left() + 72.0;
        let curve_w = dr_rect.right() - curve_left - 8.0;
        let curve_bottom = dr_rect.center().y + 18.0;
        let steps = 16;
        let mut prev_pt: Option<egui::Pos2> = None;
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let raw_decay = (-3.0 * t / (rt60 * 0.5 + 0.1)).exp();
            let cleaned = raw_decay * (1.0 - (depth / 36.0) * (1.0 - (-8.0 * t).exp()));
            let cur_pt = egui::pos2(
                curve_left + t * curve_w,
                curve_bottom - cleaned.clamp(0.0, 1.0) * 28.0,
            );
            if let Some(p) = prev_pt {
                dr_painter.line_segment(
                    [p, cur_pt],
                    Stroke::new(1.2_f32, Color32::from_rgb(0, 245, 212)),
                );
            }
            prev_pt = Some(cur_pt);
        }

        // Readout
        dr_painter.text(
            egui::pos2(dr_rect.right() - 4.0, dr_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "NEURAL DEREVERB\nDepth: {:.1}dB | DRR: {:+.1}dB\nRT60: {:.2}s | Blend: {:.0}%",
                depth, drr, rt60, blend
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 245, 212),
        );

        if dr_resp.hovered() {
            let _ = dr_resp.on_hover_text(format!(
                "Neural Acoustic Blind Dereverberation HUD\nSuppression Depth: {:.1} dB | DRR: {:+.1} dB\nRoom RT60: {:.2} s | Blend: {:.0}%\n[Drag: Depth (X) / DRR (Y) Dereverb Puck]",
                depth, drr, rt60, blend
            ));
        }
    } else if flags.is_neural_super_res {
        // Neural Audio Super-Resolution & High-Frequency Bandwidth Extension Visualizer
        let (sr_resp, sr_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let sr_rect = sr_resp.rect;
        sr_painter.rect_filled(sr_rect, 2.0, Color32::from_rgb(6, 12, 22));

        let mut cont = state
            .node_param_values
            .get("spectral_continuity")
            .copied()
            .unwrap_or(0.75);
        let mut boost = state
            .node_param_values
            .get("hf_boost_db")
            .copied()
            .unwrap_or(4.5);
        let density = state
            .node_param_values
            .get("harmonic_density")
            .copied()
            .unwrap_or(0.60);
        let cutoff = state
            .node_param_values
            .get("cutoff_frequency_hz")
            .copied()
            .unwrap_or(12000.0);

        let center = sr_rect.center();
        let max_box = 24.0;
        let sr_box = egui::Rect::from_center_size(
            egui::pos2(sr_rect.left() + 32.0, center.y),
            egui::vec2(max_box * 2.0, max_box * 2.0),
        );
        sr_painter.rect_filled(sr_box, 1.0, Color32::from_rgb(10, 18, 30));
        sr_painter.rect_stroke(
            sr_box,
            1.0,
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(56, 189, 248, 80)),
        );

        if sr_resp.dragged() {
            if let Some(pos) = sr_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - sr_box.left()) / (max_box * 2.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - (pos.y - sr_box.top()) / (max_box * 2.0)).clamp(0.0, 1.0);
                cont = crate::views::neural_super_resolution_view::NeuralSuperResolutionView::normalized_to_continuity(norm_x);
                boost = crate::views::neural_super_resolution_view::NeuralSuperResolutionView::normalized_to_boost(norm_y);

                state
                    .node_param_values
                    .insert("spectral_continuity".to_string(), cont);
                state
                    .node_param_values
                    .insert("hf_boost_db".to_string(), boost);

                if let Some(bus) = param_bus {
                    let pid_boost = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_cont = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_boost).is_some() {
                        bus.set(pid_boost, boost);
                    }
                    if bus.get(pid_cont).is_some() {
                        bus.set(pid_cont, cont);
                    }
                }
            }
        }

        // Grid crosshairs
        sr_painter.line_segment(
            [
                egui::pos2(sr_box.left(), sr_box.center().y),
                egui::pos2(sr_box.right(), sr_box.center().y),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(56, 189, 248, 80)),
        );
        sr_painter.line_segment(
            [
                egui::pos2(sr_box.center().x, sr_box.top()),
                egui::pos2(sr_box.center().x, sr_box.bottom()),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(56, 189, 248, 80)),
        );

        // Super-Res Puck
        let norm_cont = crate::views::neural_super_resolution_view::NeuralSuperResolutionView::continuity_to_normalized(cont);
        let norm_boost = crate::views::neural_super_resolution_view::NeuralSuperResolutionView::boost_to_normalized(boost);
        let px = sr_box.left() + norm_cont * (max_box * 2.0);
        let py = sr_box.bottom() - norm_boost * (max_box * 2.0);
        sr_painter.circle_filled(egui::pos2(px, py), 3.5, Color32::from_rgb(56, 189, 248));
        sr_painter.circle_stroke(
            egui::pos2(px, py),
            5.5,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 160)),
        );

        // Spectrum analyzer preview bars (8 baseband + 8 reconstructed HF)
        let spec_left = sr_rect.left() + 72.0;
        let spec_w = sr_rect.right() - spec_left - 8.0;
        let bar_w = (spec_w / 16.0 - 1.0).max(1.5);
        let spec_bottom = sr_rect.center().y + 18.0;

        for i in 0..16 {
            let bx = spec_left + i as f32 * (bar_w + 1.0);
            let val = if i < 8 {
                (1.0 - 0.45 * (i as f32 / 8.0)).clamp(0.1, 1.0)
            } else {
                let decay = (-0.18 * (i - 8) as f32).exp();
                (decay * (1.0 + boost / 12.0) * (0.5 + 0.5 * cont) * (0.6 + 0.4 * density))
                    .clamp(0.05, 1.25)
            };
            let bh = (val * 24.0).clamp(2.0, 28.0);
            let color = if i < 8 {
                Color32::from_rgb(71, 85, 105)
            } else {
                Color32::from_rgb(56, 189, 248)
            };
            sr_painter.rect_filled(
                egui::Rect::from_min_size(egui::pos2(bx, spec_bottom - bh), egui::vec2(bar_w, bh)),
                1.0,
                color,
            );
        }

        // Readout
        sr_painter.text(
            egui::pos2(sr_rect.right() - 4.0, sr_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "SUPER-RESOLUTION\nBoost: +{:.1}dB | Cont: {:.0}%\nCutoff: {:.0}Hz",
                boost,
                cont * 100.0,
                cutoff
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(56, 189, 248),
        );

        if sr_resp.hovered() {
            let _ = sr_resp.on_hover_text(format!(
                "Neural Audio Super-Resolution HUD\nHF Boost: +{:.1} dB | Continuity: {:.0}%\nHarmonic Density: {:.0}% | Cutoff: {:.0} Hz\n[Drag: Continuity (X) / Boost (Y) Puck]",
                boost, cont * 100.0, density * 100.0, cutoff
            ));
        }
    } else if flags.is_nam_amp {
        // Neural Amp Modeler (NAM) WaveNet Guitar & Bass Amplifier Visualizer
        let (na_resp, na_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let na_rect = na_resp.rect;
        na_painter.rect_filled(na_rect, 2.0, Color32::from_rgb(18, 12, 6));

        let mut gate = state
            .node_param_values
            .get("gate_threshold_db")
            .copied()
            .unwrap_or(-60.0);
        let mut drive = state.node_param_values.get("drive").copied().unwrap_or(2.5);
        let gain = state
            .node_param_values
            .get("output_gain")
            .copied()
            .unwrap_or(0.95);
        let sag = state
            .node_param_values
            .get("tube_sag")
            .copied()
            .unwrap_or(0.35);

        let center = na_rect.center();
        let max_box = 24.0;
        let na_box = egui::Rect::from_center_size(
            egui::pos2(na_rect.left() + 32.0, center.y),
            egui::vec2(max_box * 2.0, max_box * 2.0),
        );
        na_painter.rect_filled(na_box, 1.0, Color32::from_rgb(26, 18, 10));
        na_painter.rect_stroke(
            na_box,
            1.0,
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(245, 158, 11, 80)),
        );

        if na_resp.dragged() {
            if let Some(pos) = na_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - na_box.left()) / (max_box * 2.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - (pos.y - na_box.top()) / (max_box * 2.0)).clamp(0.0, 1.0);
                gate = crate::views::nam_amp_view::NamAmpView::normalized_to_gate(norm_x);
                drive = crate::views::nam_amp_view::NamAmpView::normalized_to_drive(norm_y);

                state
                    .node_param_values
                    .insert("gate_threshold_db".to_string(), gate);
                state.node_param_values.insert("drive".to_string(), drive);

                if let Some(bus) = param_bus {
                    let pid_drive = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_gain = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    let pid_gate = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 2,
                    );
                    if bus.get(pid_drive).is_some() {
                        bus.set(pid_drive, drive);
                    }
                    if bus.get(pid_gain).is_some() {
                        bus.set(pid_gain, gain);
                    }
                    if bus.get(pid_gate).is_some() {
                        bus.set(pid_gate, gate);
                    }
                }
            }
        }

        // Grid crosshairs
        na_painter.line_segment(
            [
                egui::pos2(na_box.left(), na_box.center().y),
                egui::pos2(na_box.right(), na_box.center().y),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(245, 158, 11, 80)),
        );
        na_painter.line_segment(
            [
                egui::pos2(na_box.center().x, na_box.top()),
                egui::pos2(na_box.center().x, na_box.bottom()),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(245, 158, 11, 80)),
        );

        // NAM Amp Puck
        let norm_gate = crate::views::nam_amp_view::NamAmpView::gate_to_normalized(gate);
        let norm_drive = crate::views::nam_amp_view::NamAmpView::drive_to_normalized(drive);
        let px = na_box.left() + norm_gate * (max_box * 2.0);
        let py = na_box.bottom() - norm_drive * (max_box * 2.0);
        na_painter.circle_filled(egui::pos2(px, py), 3.5, Color32::from_rgb(245, 158, 11));
        na_painter.circle_stroke(
            egui::pos2(px, py),
            5.5,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 160)),
        );

        // Non-linear transfer curve preview
        let curve_left = na_rect.left() + 72.0;
        let curve_w = na_rect.right() - curve_left - 8.0;
        let curve_center_y = na_rect.center().y + 8.0;
        let steps = 16;
        let mut prev_pt: Option<egui::Pos2> = None;
        for s in 0..=steps {
            let t = -1.0 + (s as f32 / steps as f32) * 2.0;
            let y_sat = (t * drive * (1.0 + sag * 0.4)).tanh() * gain;
            let cur_pt = egui::pos2(
                curve_left + (s as f32 / steps as f32) * curve_w,
                curve_center_y - y_sat * 22.0,
            );
            if let Some(p) = prev_pt {
                na_painter.line_segment(
                    [p, cur_pt],
                    Stroke::new(1.2_f32, Color32::from_rgb(245, 158, 11)),
                );
            }
            prev_pt = Some(cur_pt);
        }

        // Readout
        na_painter.text(
            egui::pos2(na_rect.right() - 4.0, na_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "NAM WAVENET AMP\nDrive: {:.2}x | Gate: {:.1}dB\nGain: {:.2}x | Sag: {:.0}%",
                drive,
                gate,
                gain,
                sag * 100.0
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(245, 158, 11),
        );

        if na_resp.hovered() {
            let _ = na_resp.on_hover_text(format!(
                "Neural Amp Modeler (NAM) WaveNet HUD\nPre-Amp Drive: {:.2} x | Gate Threshold: {:.1} dB\nOutput Gain: {:.2} x | Tube Sag: {:.0}%\n[Drag: Gate (X) / Drive (Y) Amp Puck]",
                drive, gate, gain, sag * 100.0
            ));
        }
    } else {
        return false;
    }
    true
}

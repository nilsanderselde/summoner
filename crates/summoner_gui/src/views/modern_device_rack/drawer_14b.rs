#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_14b(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_air_reed {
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

// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Audio clip inspector strip extracted from `sequencer.rs`.

use crate::command::Command;
use crate::session::Session;
use crate::theme;
use egui::{Color32, RichText, Ui};
use summoner_project::audio_clip::{
    ArrangerLaneConfig, AudioClipConfig, ClipWarpMarker, ClipWarpMode, FadeCurve, GainEnvelopePoint,
};

fn fade_curve_label(curve: FadeCurve) -> &'static str {
    match curve {
        FadeCurve::Linear => "Lin",
        FadeCurve::Exponential => "Exp",
        FadeCurve::Logarithmic => "Log",
        FadeCurve::SCurve => "S",
    }
}

fn warp_mode_label(mode: ClipWarpMode) -> &'static str {
    match mode {
        ClipWarpMode::Beats => "Beats",
        ClipWarpMode::Tones => "Tones",
        ClipWarpMode::Texture => "Texture",
        ClipWarpMode::Complex => "Complex",
        ClipWarpMode::RePitch => "RePitch",
        ClipWarpMode::SpectralIdm => "Spectral IDM",
    }
}

/// Render the horizontal audio clips bar for the selected track.
pub fn show(
    ui: &mut Ui,
    session: &mut Session,
    track_id: u64,
    audio_clips: &[AudioClipConfig],
    track_color: Color32,
) {
    let lanes: Vec<ArrangerLaneConfig> = session
        .project
        .tracks
        .iter()
        .find(|t| t.id == track_id)
        .map(|t| t.arranger_lanes.clone())
        .unwrap_or_default();
    if audio_clips.is_empty() && lanes.is_empty() {
        return;
    }
    let pal = theme::palette(ui.ctx());
    let max_lane_idx = lanes
        .iter()
        .map(|l| l.lane_index)
        .chain(audio_clips.iter().map(|c| c.lane_index))
        .max()
        .unwrap_or(0);
    let sr = session.project.transport.sample_rate.max(1) as f64;
    let bpm = session.project.transport.bpm.max(1.0);
    let clip_summaries: Vec<(usize, String)> = audio_clips
        .iter()
        .enumerate()
        .map(|(i, c)| (i, c.name.clone()))
        .collect();

    // Comping / arranger lanes strip
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("Lanes:")
                .small()
                .strong()
                .color(pal.text_muted),
        );
        if lanes.is_empty() {
            ui.label(RichText::new("L1 (Main)").small().color(pal.text_muted));
        } else {
            for lane in &lanes {
                egui::Frame::none()
                    .fill(pal.surface)
                    .stroke(egui::Stroke::new(1.0_f32, pal.border))
                    .rounding(egui::Rounding::same(3.0))
                    .inner_margin(egui::Margin::symmetric(4.0, 1.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            ui.label(RichText::new(&lane.name).small().color(pal.text));
                            let m_btn = egui::Button::new(RichText::new("M").small().color(
                                if lane.muted {
                                    pal.on_accent
                                } else {
                                    pal.text_muted
                                },
                            ))
                            .fill(if lane.muted {
                                pal.mute_amber
                            } else {
                                pal.card
                            });
                            if ui.add(m_btn).on_hover_text("Mute comping lane").clicked() {
                                session.apply(Command::UpsertTrackArrangerLane {
                                    track_id,
                                    lane_index: lane.lane_index,
                                    name: lane.name.clone(),
                                    muted: !lane.muted,
                                    soloed: lane.soloed,
                                });
                            }
                            let s_btn = egui::Button::new(RichText::new("S").small().color(
                                if lane.soloed {
                                    pal.on_accent
                                } else {
                                    pal.text_muted
                                },
                            ))
                            .fill(if lane.soloed {
                                pal.solo_cyan
                            } else {
                                pal.card
                            });
                            if ui.add(s_btn).on_hover_text("Solo comping lane").clicked() {
                                session.apply(Command::UpsertTrackArrangerLane {
                                    track_id,
                                    lane_index: lane.lane_index,
                                    name: lane.name.clone(),
                                    muted: lane.muted,
                                    soloed: !lane.soloed,
                                });
                            }
                            let is_active_only = !lane.muted
                                && lanes
                                    .iter()
                                    .filter(|o| o.lane_index != lane.lane_index)
                                    .all(|o| o.muted);
                            let use_btn = egui::Button::new(RichText::new("Use").small().color(
                                if is_active_only && lanes.len() > 1 {
                                    pal.on_accent
                                } else {
                                    pal.text
                                },
                            ))
                            .fill(
                                if is_active_only && lanes.len() > 1 {
                                    pal.play_green
                                } else {
                                    pal.card
                                },
                            );
                            if ui
                                .add(use_btn)
                                .on_hover_text(
                                    "Activate this take lane only (mute siblings for comping)",
                                )
                                .clicked()
                            {
                                session.apply(Command::ActivateOnlyArrangerLane {
                                    track_id,
                                    lane_index: lane.lane_index,
                                });
                            }
                            if lane.lane_index > 0
                                && ui
                                    .small_button("×")
                                    .on_hover_text("Remove lane (clips move to Lane 1)")
                                    .clicked()
                            {
                                session.apply(Command::RemoveTrackArrangerLane {
                                    track_id,
                                    lane_index: lane.lane_index,
                                });
                            }
                        });
                    });
            }
        }
        if ui
            .small_button("+ Lane")
            .on_hover_text("Add comping take lane")
            .clicked()
        {
            let next_idx = if lanes.is_empty() {
                1
            } else {
                max_lane_idx + 1
            };
            session.apply(Command::UpsertTrackArrangerLane {
                track_id,
                lane_index: next_idx,
                name: format!("Lane {}", next_idx + 1),
                muted: false,
                soloed: false,
            });
        }
        if ui
            .small_button("+ Take Pass")
            .on_hover_text("Create a new comping take pass clamped to active Punch/Loop window")
            .clicked()
        {
            let (sb, db) = if session.project.punch_in_beat.is_some()
                || session.project.punch_out_beat.is_some()
            {
                let s = session.project.punch_in_beat.unwrap_or(0.0).max(0.0);
                let e = session
                    .project
                    .punch_out_beat
                    .unwrap_or(s + 4.0)
                    .max(s + 0.25);
                (s, e - s)
            } else if session.project.loop_enabled {
                let s = session.project.loop_start_beat.max(0.0);
                let e = session.project.loop_end_beat.max(s + 0.25);
                (s, e - s)
            } else {
                (0.0, 4.0)
            };
            session.apply(Command::CreateRecordTakePass {
                track_id,
                name: None,
                start_beat: sb,
                duration_beats: db,
                file_path: None,
            });
        }
        let comp_mode = session.project.loop_record_comp;
        let mode_btn = egui::Button::new(
            RichText::new(if comp_mode { "Comp" } else { "Overdub" })
                .small()
                .color(if comp_mode {
                    pal.on_accent
                } else {
                    pal.text_muted
                }),
        )
        .fill(if comp_mode { pal.play_green } else { pal.card });
        if ui
            .add(mode_btn)
            .on_hover_text("Toggle loop-record mode: Overdub vs auto-activate newest Comp take")
            .clicked()
        {
            session.apply(Command::SetLoopRecordComp(!comp_mode));
        }
    });

    if audio_clips.is_empty() {
        return;
    }

    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("Audio:")
                .small()
                .strong()
                .color(pal.text_muted),
        );
        for (aci, ac) in audio_clips.iter().enumerate() {
            egui::Frame::none()
                .fill(pal.surface)
                .stroke(egui::Stroke::new(1.0_f32, pal.border))
                .rounding(egui::Rounding::same(4.0))
                .inner_margin(egui::Margin::symmetric(6.0, 2.0))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let name_color = if ac.muted {
                            pal.text_muted
                        } else {
                            track_color
                        };
                        ui.label(RichText::new(&ac.name).small().strong().color(name_color));

                        let mut at_beat = ac.start_beat;
                        let mut dur_beats = ac.duration_beats;
                        let at_resp = ui
                            .add(
                                egui::DragValue::new(&mut at_beat)
                                    .range(0.0..=512.0)
                                    .speed(0.25)
                                    .fixed_decimals(2)
                                    .prefix("At "),
                            )
                            .on_hover_text("Audio clip start beat");
                        let len_resp = ui
                            .add(
                                egui::DragValue::new(&mut dur_beats)
                                    .range(0.25..=256.0)
                                    .speed(0.25)
                                    .fixed_decimals(2)
                                    .prefix("Len "),
                            )
                            .on_hover_text("Audio clip duration (beats)");
                        if at_resp.changed() || len_resp.changed() {
                            session.apply(Command::SetAudioClipTiming {
                                track_id,
                                clip_idx: aci,
                                start_beat: at_beat,
                                duration_beats: dur_beats,
                            });
                        }

                        let mut gain = ac.gain;
                        let mut pitch = ac.pitch_shift_semitones;
                        let mut harm = ac.harmonize_to_project_scale;
                        let g_resp = ui
                            .add(
                                egui::DragValue::new(&mut gain)
                                    .range(0.0..=2.0)
                                    .speed(0.02)
                                    .fixed_decimals(2)
                                    .prefix("G "),
                            )
                            .on_hover_text("Audio clip gain");
                        let p_resp = ui
                            .add(
                                egui::DragValue::new(&mut pitch)
                                    .range(-12.0..=12.0)
                                    .speed(0.1)
                                    .fixed_decimals(1)
                                    .prefix("Pt ")
                                    .suffix("st"),
                            )
                            .on_hover_text("Pitch shift (semitones)");
                        let h_btn =
                            egui::Button::new(RichText::new("Harm").small().color(if harm {
                                pal.on_accent
                            } else {
                                pal.text_muted
                            }))
                            .fill(if harm {
                                pal.accent
                            } else {
                                pal.card
                            });
                        let h_clicked = ui
                            .add(h_btn)
                            .on_hover_text("Elastic pitch-match clip to project scale")
                            .clicked();
                        if h_clicked {
                            harm = !harm;
                        }
                        if g_resp.changed() || p_resp.changed() || h_clicked {
                            session.apply(Command::SetAudioClipProps {
                                track_id,
                                clip_idx: aci,
                                gain,
                                pitch_shift_semitones: pitch,
                                harmonize_to_project_scale: harm,
                            });
                        }

                        // Playback controls: mute, reverse, pan, fade-in/out
                        let mut pan = ac.pan;
                        let mut fade_in = ac.fade_in_beats;
                        let mut fade_out = ac.fade_out_beats;
                        let mut is_reversed = ac.is_reversed;
                        let mut muted = ac.muted;
                        let max_fade = ac.duration_beats.max(0.0);

                        let m_btn = egui::Button::new(RichText::new("M").small().color(if muted {
                            pal.on_accent
                        } else {
                            pal.text_muted
                        }))
                        .fill(if muted {
                            pal.mute_amber
                        } else {
                            pal.card
                        });
                        let m_clicked = ui.add(m_btn).on_hover_text("Mute audio clip").clicked();
                        if m_clicked {
                            muted = !muted;
                        }

                        let rev_btn =
                            egui::Button::new(RichText::new("Rev").small().color(if is_reversed {
                                pal.on_accent
                            } else {
                                pal.text_muted
                            }))
                            .fill(if is_reversed {
                                pal.accent
                            } else {
                                pal.card
                            });
                        let rev_clicked = ui
                            .add(rev_btn)
                            .on_hover_text("Reverse audio clip")
                            .clicked();
                        if rev_clicked {
                            is_reversed = !is_reversed;
                        }

                        let mut pan_pct = pan * 100.0;
                        let pan_resp = ui
                            .add(
                                egui::DragValue::new(&mut pan_pct)
                                    .range(-100.0..=100.0)
                                    .speed(1.0)
                                    .fixed_decimals(0)
                                    .prefix("P "),
                            )
                            .on_hover_text("Clip pan (-100 L .. +100 R, double-click centers)");
                        let pan_changed = if pan_resp.double_clicked() {
                            pan = 0.0;
                            true
                        } else if pan_resp.changed() {
                            pan = pan_pct / 100.0;
                            true
                        } else {
                            false
                        };

                        let fi_resp = ui
                            .add(
                                egui::DragValue::new(&mut fade_in)
                                    .range(0.0..=max_fade)
                                    .speed(0.05)
                                    .fixed_decimals(2)
                                    .prefix("FI "),
                            )
                            .on_hover_text("Fade-in length (beats)");
                        let fo_resp = ui
                            .add(
                                egui::DragValue::new(&mut fade_out)
                                    .range(0.0..=max_fade)
                                    .speed(0.05)
                                    .fixed_decimals(2)
                                    .prefix("FO "),
                            )
                            .on_hover_text("Fade-out length (beats)");
                        if m_clicked
                            || rev_clicked
                            || pan_changed
                            || fi_resp.changed()
                            || fo_resp.changed()
                        {
                            session.apply(Command::SetAudioClipPlayback {
                                track_id,
                                clip_idx: aci,
                                pan,
                                fade_in_beats: fade_in,
                                fade_out_beats: fade_out,
                                is_reversed,
                                muted,
                            });
                        }

                        // Loop & fade curve shape controls
                        let mut loop_enabled = ac.loop_enabled;
                        let mut loop_len = if ac.loop_length_beats > 0.0 {
                            ac.loop_length_beats
                        } else {
                            ac.duration_beats.max(0.25)
                        };
                        let mut fade_in_curve = ac.fade_in_curve;
                        let mut fade_out_curve = ac.fade_out_curve;
                        let loop_btn = egui::Button::new(RichText::new("Loop").small().color(
                            if loop_enabled {
                                pal.on_accent
                            } else {
                                pal.text_muted
                            },
                        ))
                        .fill(if loop_enabled {
                            pal.accent
                        } else {
                            pal.card
                        });
                        let loop_clicked = ui
                            .add(loop_btn)
                            .on_hover_text("Loop audio clip region")
                            .clicked();
                        if loop_clicked {
                            loop_enabled = !loop_enabled;
                        }
                        let mut loop_len_changed = false;
                        if loop_enabled {
                            loop_len_changed = ui
                                .add(
                                    egui::DragValue::new(&mut loop_len)
                                        .range(0.25..=256.0)
                                        .speed(0.25)
                                        .fixed_decimals(2)
                                        .prefix("LL "),
                                )
                                .on_hover_text("Loop length (beats)")
                                .changed();
                        }
                        let mut curve_changed = false;
                        egui::ComboBox::from_id_source(("audio_fade_curve", track_id, aci))
                            .selected_text(format!("Crv:{}", fade_curve_label(fade_in_curve)))
                            .width(68.0)
                            .show_ui(ui, |ui| {
                                for c in [
                                    FadeCurve::Linear,
                                    FadeCurve::Exponential,
                                    FadeCurve::Logarithmic,
                                    FadeCurve::SCurve,
                                ] {
                                    if ui
                                        .selectable_label(fade_in_curve == c, fade_curve_label(c))
                                        .clicked()
                                    {
                                        fade_in_curve = c;
                                        fade_out_curve = c;
                                        curve_changed = true;
                                    }
                                }
                            });
                        if loop_clicked || loop_len_changed || curve_changed {
                            session.apply(Command::SetAudioClipLoopAndCurves {
                                track_id,
                                clip_idx: aci,
                                loop_enabled,
                                loop_length_beats: loop_len,
                                fade_in_curve,
                                fade_out_curve,
                            });
                        }

                        // ElasticWarpEngine controls
                        let mut warp_enabled = ac.warp_enabled;
                        let mut warp_mode = ac.warp_mode;
                        let mut formant = ac.formant_shift_semitones;
                        let mut grain_ms = ac.warp_grain_ms;
                        let mut flux = ac.warp_flux;
                        let w_btn = egui::Button::new(RichText::new("Warp").small().color(
                            if warp_enabled {
                                pal.on_accent
                            } else {
                                pal.text_muted
                            },
                        ))
                        .fill(if warp_enabled {
                            pal.accent
                        } else {
                            pal.card
                        });
                        let w_clicked = ui
                            .add(w_btn)
                            .on_hover_text("Enable ElasticWarpEngine time/pitch warping")
                            .clicked();
                        if w_clicked {
                            warp_enabled = !warp_enabled;
                        }
                        let mut mode_changed = false;
                        egui::ComboBox::from_id_source(("audio_warp_mode", track_id, aci))
                            .selected_text(warp_mode_label(warp_mode))
                            .width(92.0)
                            .show_ui(ui, |ui| {
                                for m in [
                                    ClipWarpMode::Beats,
                                    ClipWarpMode::Tones,
                                    ClipWarpMode::Texture,
                                    ClipWarpMode::Complex,
                                    ClipWarpMode::RePitch,
                                    ClipWarpMode::SpectralIdm,
                                ] {
                                    if ui
                                        .selectable_value(&mut warp_mode, m, warp_mode_label(m))
                                        .changed()
                                    {
                                        mode_changed = true;
                                    }
                                }
                            });
                        let f_resp = ui
                            .add(
                                egui::DragValue::new(&mut formant)
                                    .range(-12.0..=12.0)
                                    .speed(0.1)
                                    .fixed_decimals(1)
                                    .prefix("Fmt ")
                                    .suffix("st"),
                            )
                            .on_hover_text("Formant shift (semitones)");
                        let mut grain_changed = false;
                        let mut flux_changed = false;
                        if matches!(warp_mode, ClipWarpMode::Texture | ClipWarpMode::SpectralIdm) {
                            grain_changed = ui
                                .add(
                                    egui::DragValue::new(&mut grain_ms)
                                        .range(5.0..=200.0)
                                        .speed(1.0)
                                        .fixed_decimals(0)
                                        .prefix("Grn ")
                                        .suffix("ms"),
                                )
                                .on_hover_text("Warp grain size (ms)")
                                .changed();
                            let mut flux_pct = flux * 100.0;
                            if ui
                                .add(
                                    egui::DragValue::new(&mut flux_pct)
                                        .range(0.0..=100.0)
                                        .speed(1.0)
                                        .fixed_decimals(0)
                                        .prefix("Flx ")
                                        .suffix("%"),
                                )
                                .on_hover_text("Spectral / texture flux")
                                .changed()
                            {
                                flux = flux_pct / 100.0;
                                flux_changed = true;
                            }
                        }
                        if w_clicked
                            || mode_changed
                            || f_resp.changed()
                            || grain_changed
                            || flux_changed
                        {
                            session.apply(Command::SetAudioClipWarp {
                                track_id,
                                clip_idx: aci,
                                warp_enabled,
                                warp_mode,
                                formant_shift_semitones: formant,
                                warp_grain_ms: grain_ms,
                                warp_flux: flux,
                            });
                        }

                        // Non-destructive stretch ratio & start offset (beats)
                        let mut stretch = if ac.time_stretch_ratio > 0.0 {
                            ac.time_stretch_ratio
                        } else {
                            1.0
                        };
                        let mut offset_beats = (ac.offset_frames as f64 * bpm) / (sr * 60.0);
                        let str_resp = ui
                            .add(
                                egui::DragValue::new(&mut stretch)
                                    .range(0.25..=4.0)
                                    .speed(0.05)
                                    .fixed_decimals(2)
                                    .prefix("Str ")
                                    .suffix("×"),
                            )
                            .on_hover_text(
                                "Audio time-stretch ratio (double-click resets to 1.0×)",
                            );
                        let off_resp = ui
                            .add(
                                egui::DragValue::new(&mut offset_beats)
                                    .range(0.0..=256.0)
                                    .speed(0.25)
                                    .fixed_decimals(2)
                                    .prefix("Off "),
                            )
                            .on_hover_text(
                                "Source start offset in beats (double-click resets to 0)",
                            );
                        if str_resp.double_clicked() {
                            session.apply(Command::SetAudioClipStretchAndOffset {
                                track_id,
                                clip_idx: aci,
                                time_stretch_ratio: 1.0,
                                offset_beats,
                            });
                        } else if off_resp.double_clicked() {
                            session.apply(Command::SetAudioClipStretchAndOffset {
                                track_id,
                                clip_idx: aci,
                                time_stretch_ratio: stretch,
                                offset_beats: 0.0,
                            });
                        } else if str_resp.changed() || off_resp.changed() {
                            session.apply(Command::SetAudioClipStretchAndOffset {
                                track_id,
                                clip_idx: aci,
                                time_stretch_ratio: stretch,
                                offset_beats,
                            });
                        }

                        ui.menu_button(format!("L{} v", ac.lane_index + 1), |ui| {
                            for li in 0..=max_lane_idx.max(1) {
                                let label = lanes
                                    .iter()
                                    .find(|l| l.lane_index == li)
                                    .map(|l| l.name.clone())
                                    .unwrap_or_else(|| format!("Lane {}", li + 1));
                                if ui.selectable_label(ac.lane_index == li, label).clicked() {
                                    session.apply(Command::SetAudioClipLane {
                                        track_id,
                                        clip_idx: aci,
                                        lane_index: li,
                                    });
                                    ui.close_menu();
                                }
                            }
                        })
                        .response
                        .on_hover_text("Assign clip to comping lane");

                        ui.menu_button(format!("Warp ({}) v", ac.warp_markers.len()), |ui| {
                            let mut markers = ac.warp_markers.clone();
                            let mut wm_dirty = false;
                            let mut remove_idx: Option<usize> = None;
                            for (mi, m) in markers.iter_mut().enumerate() {
                                ui.horizontal(|ui| {
                                    let b_resp = ui.add(
                                        egui::DragValue::new(&mut m.target_beat)
                                            .range(0.0..=ac.duration_beats.max(0.25))
                                            .speed(0.05)
                                            .fixed_decimals(2)
                                            .suffix("b"),
                                    );
                                    let l_resp = ui.checkbox(&mut m.locked, "Lock");
                                    if b_resp.changed() || l_resp.changed() {
                                        wm_dirty = true;
                                    }
                                    if ui.small_button("×").clicked() {
                                        remove_idx = Some(mi);
                                    }
                                });
                            }
                            if let Some(ri) = remove_idx {
                                markers.remove(ri);
                                wm_dirty = true;
                            }
                            if wm_dirty {
                                session.apply(Command::SetAudioClipWarpMarkers {
                                    track_id,
                                    clip_idx: aci,
                                    warp_markers: markers.clone(),
                                });
                            }
                            ui.separator();
                            if ui.button("+ Marker").clicked() {
                                let step_b = (ac.duration_beats / (markers.len() + 2) as f64)
                                    .max(0.25);
                                let tgt = markers
                                    .last()
                                    .map(|m| (m.target_beat + step_b).min(ac.duration_beats))
                                    .unwrap_or(step_b.min(ac.duration_beats));
                                let src_frame = ac
                                    .offset_frames
                                    .saturating_add((tgt * sr * 60.0 / bpm).round() as u64);
                                markers.push(ClipWarpMarker {
                                    source_frame: src_frame,
                                    target_beat: tgt,
                                    transient_strength: 1.0,
                                    locked: false,
                                });
                                session.apply(Command::SetAudioClipWarpMarkers {
                                    track_id,
                                    clip_idx: aci,
                                    warp_markers: markers,
                                });
                            }
                            if !ac.warp_markers.is_empty() {
                                if ui.button("Quantize 1/4").clicked() {
                                    session.apply(Command::QuantizeAudioClipWarpMarkers {
                                        track_id,
                                        clip_idx: aci,
                                        grid_beats: 1.0,
                                        strength: 1.0,
                                    });
                                }
                                if ui.button("Quantize 1/16").clicked() {
                                    session.apply(Command::QuantizeAudioClipWarpMarkers {
                                        track_id,
                                        clip_idx: aci,
                                        grid_beats: 0.25,
                                        strength: 1.0,
                                    });
                                }
                                if ui.button("Slice @ Markers").clicked() {
                                    session.apply(Command::SliceAudioClipAtWarpMarkers {
                                        track_id,
                                        clip_idx: aci,
                                    });
                                    ui.close_menu();
                                }
                                if ui.button("Clear Markers").clicked() {
                                    session.apply(Command::SetAudioClipWarpMarkers {
                                        track_id,
                                        clip_idx: aci,
                                        warp_markers: Vec::new(),
                                    });
                                }
                            }
                        });

                        ui.menu_button(format!("Env ({}) v", ac.gain_envelope.len()), |ui| {
                            let dur = ac.duration_beats.max(0.25);
                            let mut pts = ac.gain_envelope.clone();
                            let mut env_dirty = false;
                            let mut rm_pt: Option<usize> = None;
                            ui.horizontal(|ui| {
                                if ui.small_button("Cresc").clicked() {
                                    pts = vec![
                                        GainEnvelopePoint {
                                            beat_offset: 0.0,
                                            gain: 0.2,
                                        },
                                        GainEnvelopePoint {
                                            beat_offset: dur,
                                            gain: 1.0,
                                        },
                                    ];
                                    env_dirty = true;
                                }
                                if ui.small_button("Decresc").clicked() {
                                    pts = vec![
                                        GainEnvelopePoint {
                                            beat_offset: 0.0,
                                            gain: 1.0,
                                        },
                                        GainEnvelopePoint {
                                            beat_offset: dur,
                                            gain: 0.2,
                                        },
                                    ];
                                    env_dirty = true;
                                }
                                if ui.small_button("Duck").clicked() {
                                    pts = vec![
                                        GainEnvelopePoint {
                                            beat_offset: 0.0,
                                            gain: 1.0,
                                        },
                                        GainEnvelopePoint {
                                            beat_offset: dur * 0.5,
                                            gain: 0.25,
                                        },
                                        GainEnvelopePoint {
                                            beat_offset: dur,
                                            gain: 1.0,
                                        },
                                    ];
                                    env_dirty = true;
                                }
                            });
                            for (pi, pt) in pts.iter_mut().enumerate() {
                                ui.horizontal(|ui| {
                                    let br = ui.add(
                                        egui::DragValue::new(&mut pt.beat_offset)
                                            .range(0.0..=dur)
                                            .speed(0.05)
                                            .fixed_decimals(2)
                                            .suffix("b"),
                                    );
                                    let gr = ui.add(
                                        egui::DragValue::new(&mut pt.gain)
                                            .range(0.0..=2.0)
                                            .speed(0.02)
                                            .fixed_decimals(2)
                                            .prefix("G "),
                                    );
                                    if br.changed() || gr.changed() {
                                        env_dirty = true;
                                    }
                                    if ui.small_button("×").clicked() {
                                        rm_pt = Some(pi);
                                    }
                                });
                            }
                            if let Some(ri) = rm_pt {
                                pts.remove(ri);
                                env_dirty = true;
                            }
                            if ui.button("+ Point").clicked() {
                                let next_b = pts
                                    .last()
                                    .map(|p| (p.beat_offset + dur * 0.25).min(dur))
                                    .unwrap_or(0.0);
                                pts.push(GainEnvelopePoint {
                                    beat_offset: next_b,
                                    gain: 1.0,
                                });
                                env_dirty = true;
                            }
                            if !ac.gain_envelope.is_empty() && ui.button("Clear Env").clicked() {
                                pts.clear();
                                env_dirty = true;
                            }
                            if env_dirty {
                                session.apply(Command::SetAudioClipGainEnvelope {
                                    track_id,
                                    clip_idx: aci,
                                    points: pts,
                                });
                            }
                        });

                        if clip_summaries.len() >= 2 {
                            let xf_lbl = if ac.crossfade_with_clip_id.is_some() {
                                "XFade* v"
                            } else {
                                "XFade v"
                            };
                            ui.menu_button(xf_lbl, |ui| {
                                for (other_idx, other_name) in &clip_summaries {
                                    if *other_idx == aci {
                                        continue;
                                    }
                                    ui.menu_button(other_name, |ui| {
                                        for xbeats in [0.25_f64, 0.5, 1.0, 2.0] {
                                            if ui.button(format!("{xbeats:.2} beats")).clicked() {
                                                session.apply(Command::CrossfadeAudioClips {
                                                    track_id,
                                                    clip_a_idx: aci,
                                                    clip_b_idx: *other_idx,
                                                    crossfade_beats: xbeats,
                                                });
                                                ui.close_menu();
                                            }
                                        }
                                    });
                                }
                            });
                        }

                        ui.menu_button("Slice v", |ui| {
                            for (label, threshold, mode) in [
                                (
                                    "Auto-Slice (Energy)",
                                    0.15_f32,
                                    summoner_engine::AudioSliceMode::EnergyDerivative,
                                ),
                                (
                                    "Auto-Slice (Spectral Flux)",
                                    0.15_f32,
                                    summoner_engine::AudioSliceMode::SpectralFlux,
                                ),
                                (
                                    "Auto-Slice (ONNX Neural)",
                                    0.12_f32,
                                    summoner_engine::AudioSliceMode::Onnx,
                                ),
                            ] {
                                if ui
                                    .button(label)
                                    .on_hover_text(
                                        "Transient slice audio clip into regions (matches summon auto-slice)",
                                    )
                                    .clicked()
                                {
                                    session.apply(Command::AutoSliceAudioClip {
                                        track_id,
                                        clip_idx: aci,
                                        threshold,
                                        mode,
                                    });
                                    ui.close_menu();
                                }
                            }
                        });
                        if ui
                            .small_button("Stems")
                            .on_hover_text(
                                "Separate clip into 4 stem tracks: Drums, Bass, Melody, Other (matches summon stem-split)",
                            )
                            .clicked()
                        {
                            session.apply(Command::StemSplitAudioClip {
                                track_id,
                                clip_idx: aci,
                                output_dir: None,
                            });
                        }

                        if ui
                            .small_button("×")
                            .on_hover_text("Remove audio clip")
                            .clicked()
                        {
                            session.apply(Command::RemoveAudioClip {
                                track_id,
                                clip_idx: aci,
                            });
                        }
                    });
                });
        }
    });
}

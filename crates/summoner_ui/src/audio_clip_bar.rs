// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Audio clip inspector strip extracted from `sequencer.rs`.

use crate::command::Command;
use crate::session::Session;
use crate::theme;
use egui::{Color32, RichText, Ui};
use summoner_project::audio_clip::{AudioClipConfig, ClipWarpMode, FadeCurve};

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
    if audio_clips.is_empty() {
        return;
    }
    let pal = theme::palette(ui.ctx());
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
                        let sr = session.project.transport.sample_rate.max(1) as f64;
                        let bpm = session.project.transport.bpm.max(1.0);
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

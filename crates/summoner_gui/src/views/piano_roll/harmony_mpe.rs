// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.

//! Interactive master chord-track lane and per-note MPE pitch-curve editor (`V6.4`).

use eframe::egui;
use summoner_harmony::{
    find_tuning_preset, generate_voice_led_progression, list_tuning_presets, ProgressionStyle,
};
use summoner_project::harmony_lane::{
    cycle_chord_quality, evaluate_mpe_pitch_curve, format_chord_label, remove_chord_event_at_beat,
    upsert_chord_event, upsert_mpe_pitch_point,
};
use summoner_project::schema::{TrackConfig, TrackerStepConfig, TransportConfig};

/// Visual semitone range displayed in the MPE pitch lane (`-12..=+12 st`).
const MPE_DISPLAY_SEMITONES: f32 = 12.0;

/// Map semitones (`-12..=+12`) into vertical pixel coordinate inside `rect`.
#[inline]
pub fn semitones_to_y(rect: egui::Rect, semitones: f32) -> f32 {
    let clamped = semitones.clamp(-MPE_DISPLAY_SEMITONES, MPE_DISPLAY_SEMITONES);
    let norm = (clamped + MPE_DISPLAY_SEMITONES) / (2.0 * MPE_DISPLAY_SEMITONES);
    let usable_h = (rect.height() - 8.0).max(4.0);
    rect.bottom() - 4.0 - norm * usable_h
}

/// Map a pointer Y coordinate inside `rect` to semitones (`-12..=+12`).
#[inline]
pub fn y_to_semitones(rect: egui::Rect, y: f32) -> f32 {
    let usable_h = (rect.height() - 8.0).max(4.0);
    let norm = ((rect.bottom() - 4.0 - y) / usable_h).clamp(0.0, 1.0);
    norm * (2.0 * MPE_DISPLAY_SEMITONES) - MPE_DISPLAY_SEMITONES
}

/// Return human-readable active tuning preset or EDO label for a track (`V8.2`).
pub fn active_tuning_preset_label(track: &TrackConfig) -> String {
    if let Some(ref raw) = track.tuning_scl_path {
        let trimmed = raw.trim();
        if let Some(preset_id) = trimmed.strip_prefix("preset:") {
            if let Some(info) = find_tuning_preset(preset_id) {
                return info.name.to_string();
            }
        }
        if let Some(info) = find_tuning_preset(trimmed) {
            return info.name.to_string();
        }
        if let Some(fname) = std::path::Path::new(trimmed)
            .file_name()
            .and_then(|s| s.to_str())
        {
            if !fname.is_empty() {
                return fname.to_string();
            }
        }
    }
    let edo = track.tuning_edo.unwrap_or(12);
    if edo == 12 {
        "12-TET Standard".to_string()
    } else {
        format!("{}-EDO", edo)
    }
}

/// Apply a built-in Scala/EDO preset to `track`, updating `tuning_scl_path` and `tuning_edo`.
pub fn apply_tuning_preset_to_track(track: &mut TrackConfig, preset_id: &str) -> bool {
    let Some(info) = find_tuning_preset(preset_id) else {
        return false;
    };
    track.tuning_scl_path = if info.id == "12-tet" {
        None
    } else {
        Some(format!("preset:{}", info.id))
    };
    track.tuning_edo = Some(info.notes_per_period as u32);
    true
}

/// Populate `transport.chord_track` with a deterministic voice-led progression (`V10.1`).
pub fn apply_generated_progression_to_transport(
    transport: &mut TransportConfig,
    style: ProgressionStyle,
    bars: usize,
    seed: u64,
) -> usize {
    let tonic = transport.active_key_at_beat(0.0).0 % 12;
    let steps = generate_voice_led_progression(style, tonic, bars, seed);
    transport.chord_track.clear();
    for step in &steps {
        upsert_chord_event(
            transport,
            step.beat,
            step.duration_beats,
            step.root_note,
            &step.quality,
        );
    }
    steps.len()
}

fn render_chord_strip_contents(
    ui: &mut egui::Ui,
    transport: &mut TransportConfig,
    max_beats: f64,
) -> bool {
    let mut changed = false;
    ui.label(
        egui::RichText::new("Chords:")
            .strong()
            .color(ui.visuals().strong_text_color()),
    );

    let add_chord_accent = crate::theme::readable_accent(ui, egui::Color32::from_rgb(56, 189, 248));
    if ui
        .button(egui::RichText::new("+ Chord").color(add_chord_accent))
        .on_hover_text("Insert a 4-beat chord at the next available bar")
        .clicked()
    {
        let next_beat = transport
            .chord_track
            .last()
            .map(|c| (c.beat + c.duration_beats).min(max_beats))
            .unwrap_or(0.0);
        let root = transport.active_key_at_beat(next_beat).0;
        upsert_chord_event(transport, next_beat, 4.0, root, "Maj");
        changed = true;
    }

    let gen_prog_accent = crate::theme::readable_accent(ui, egui::Color32::from_rgb(168, 85, 247));
    let gen_resp = ui.menu_button(
        egui::RichText::new("Gen Prog").color(gen_prog_accent),
        |ui| {
            let styles = [
                ("IDM Modal (4 bars)", ProgressionStyle::IdmModal),
                ("Dark Techno (4 bars)", ProgressionStyle::DarkTechno),
                ("Neo-Soul (4 bars)", ProgressionStyle::NeoSoul),
                (
                    "Cinematic Dorian (4 bars)",
                    ProgressionStyle::CinematicDorian,
                ),
                (
                    "Bohlen-Pierce Alien (4 bars)",
                    ProgressionStyle::BohlenPierceAlien,
                ),
            ];
            for (label, style) in styles {
                if ui.button(label).clicked() {
                    apply_generated_progression_to_transport(transport, style, 4, 42);
                    changed = true;
                    ui.close_menu();
                }
            }
        },
    );
    gen_resp
        .response
        .on_hover_text("Generate a voice-led 4-bar chord progression");

    let mut cycle_beat: Option<(f64, f64, u8, String)> = None;
    let mut root_beat: Option<(f64, f64, u8, String)> = None;
    let mut delete_beat: Option<f64> = None;

    for chord in &transport.chord_track {
        let label = format_chord_label(chord.root_note, &chord.quality);
        let pill = ui
            .button(
                egui::RichText::new(format!("b{:.0}: {}", chord.beat + 1.0, label))
                    .color(ui.visuals().strong_text_color()),
            )
            .on_hover_text("Left-click: cycle quality | Right-click: remove chord");
        if pill.clicked() {
            cycle_beat = Some((
                chord.beat,
                chord.duration_beats,
                chord.root_note,
                chord.quality.clone(),
            ));
        } else if pill.secondary_clicked() {
            delete_beat = Some(chord.beat);
        }

        if ui
            .small_button("^")
            .on_hover_text("Step chord root up +1 semitone")
            .clicked()
        {
            root_beat = Some((
                chord.beat,
                chord.duration_beats,
                (chord.root_note + 1) % 12,
                chord.quality.clone(),
            ));
        }
        if ui
            .small_button("x")
            .on_hover_text("Remove chord event")
            .clicked()
        {
            delete_beat = Some(chord.beat);
        }
        ui.separator();
    }

    if let Some((beat, dur, root, quality)) = cycle_beat {
        let next_q = cycle_chord_quality(&quality);
        upsert_chord_event(transport, beat, dur, root, next_q);
        changed = true;
    }
    if let Some((beat, dur, next_root, quality)) = root_beat {
        upsert_chord_event(transport, beat, dur, next_root, &quality);
        changed = true;
    }
    if let Some(beat) = delete_beat {
        if remove_chord_event_at_beat(transport, beat) {
            changed = true;
        }
    }

    changed
}

/// Render an interactive master chord-track lane with add, root step, quality cycle, and remove.
///
/// Returns `true` if `transport.chord_track` was mutated this frame.
pub fn render_chord_track_lane(
    ui: &mut egui::Ui,
    transport: &mut TransportConfig,
    total_beats: f64,
    beat_width: f32,
) -> bool {
    let mut changed = false;
    let max_beats = total_beats.max(4.0);
    let _strip_hint = max_beats * beat_width.max(12.0) as f64;

    let is_dark = ui.visuals().dark_mode;
    let bar_fill = if is_dark {
        egui::Color32::from_rgb(16, 20, 30)
    } else {
        ui.visuals().widgets.noninteractive.bg_fill
    };
    let bar_stroke = if is_dark {
        egui::Color32::from_rgb(45, 55, 72)
    } else {
        ui.visuals().widgets.noninteractive.bg_stroke.color
    };

    egui::Frame::none()
        .fill(bar_fill)
        .stroke(egui::Stroke::new(1.0_f32, bar_stroke))
        .rounding(4.0)
        .inner_margin(egui::Margin::symmetric(8.0, 4.0))
        .show(ui, |ui| {
            ui.set_min_height(24.0);
            ui.horizontal_wrapped(|ui| {
                changed = render_chord_strip_contents(ui, transport, max_beats);
            });
        });

    changed
}

/// Render combined 1-click Scala/EDO tuning preset selector + interactive Chord Track strip (`V8.2`).
pub fn render_chord_and_tuning_bar(
    ui: &mut egui::Ui,
    transport: &mut TransportConfig,
    track: &mut TrackConfig,
    total_beats: f64,
    beat_width: f32,
) -> bool {
    let mut changed = false;
    let max_beats = total_beats.max(4.0);
    let _strip_hint = max_beats * beat_width.max(12.0) as f64;

    let is_dark = ui.visuals().dark_mode;
    let bar_fill = if is_dark {
        egui::Color32::from_rgb(16, 20, 30)
    } else {
        ui.visuals().widgets.noninteractive.bg_fill
    };
    let bar_stroke = if is_dark {
        egui::Color32::from_rgb(45, 55, 72)
    } else {
        ui.visuals().widgets.noninteractive.bg_stroke.color
    };

    egui::Frame::none()
        .fill(bar_fill)
        .stroke(egui::Stroke::new(1.0_f32, bar_stroke))
        .rounding(4.0)
        .inner_margin(egui::Margin::symmetric(8.0, 4.0))
        .show(ui, |ui| {
            ui.set_min_height(24.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Tuning:")
                        .strong()
                        .color(ui.visuals().strong_text_color()),
                );
                let active_label = active_tuning_preset_label(track);
                let mut selected_preset_id: Option<&'static str> = None;
                egui::ComboBox::from_id_source("piano_roll_scl_preset_combo")
                    .selected_text(active_label)
                    .show_ui(ui, |ui| {
                        for preset in list_tuning_presets() {
                            let is_sel = track
                                .tuning_scl_path
                                .as_deref()
                                .is_some_and(|p| p.strip_prefix("preset:") == Some(preset.id))
                                || (preset.id == "12-tet" && track.tuning_scl_path.is_none());
                            if ui.selectable_label(is_sel, preset.name).clicked() {
                                selected_preset_id = Some(preset.id);
                            }
                        }
                    });
                if let Some(id) = selected_preset_id {
                    changed |= apply_tuning_preset_to_track(track, id);
                }

                ui.separator();
                changed |= render_chord_strip_contents(ui, transport, max_beats);
            });
        });

    changed
}

/// Render and edit per-note MPE pitch-glide curves (`-12..=+12 st`) inside `rect`.
///
/// Returns `true` if any step's `mpe_pitch_curve` or `pitch_offset` was modified.
pub fn render_mpe_pitch_lane(
    ui: &mut egui::Ui,
    steps: &mut [TrackerStepConfig],
    rect: egui::Rect,
    step_width: f32,
) -> bool {
    let mut changed = false;
    let painter = ui.painter_at(rect);
    let col_step_w = step_width.max(8.0);

    // Zero-semitone centerline + +/-12 st guide lines
    let mid_y = semitones_to_y(rect, 0.0);
    let top_y = semitones_to_y(rect, MPE_DISPLAY_SEMITONES);
    let bot_y = semitones_to_y(rect, -MPE_DISPLAY_SEMITONES);

    painter.line_segment(
        [
            egui::pos2(rect.left(), mid_y),
            egui::pos2(rect.right(), mid_y),
        ],
        egui::Stroke::new(
            1.0_f32,
            egui::Color32::from_rgba_unmultiplied(148, 163, 184, 110),
        ),
    );
    for guide_y in [top_y, bot_y] {
        painter.hline(
            rect.x_range(),
            guide_y,
            egui::Stroke::new(
                1.0_f32,
                egui::Color32::from_rgba_unmultiplied(71, 85, 105, 90),
            ),
        );
    }

    let pointer_pos = ui.input(|inp| inp.pointer.interact_pos());

    for (idx, step) in steps.iter_mut().enumerate() {
        let col_left = rect.left() + idx as f32 * col_step_w;
        let col_w = (col_step_w - 2.0).max(6.0);
        let col_rect = egui::Rect::from_min_size(
            egui::pos2(col_left, rect.top()),
            egui::vec2(col_w, rect.height()),
        );

        let curve_color = if step.active {
            egui::Color32::from_rgb(56, 189, 248)
        } else {
            egui::Color32::from_gray(70)
        };

        if step.mpe_pitch_curve.is_empty() {
            let y = semitones_to_y(rect, step.pitch_offset);
            painter.line_segment(
                [
                    egui::pos2(col_left + 1.0, y),
                    egui::pos2(col_left + col_w - 1.0, y),
                ],
                egui::Stroke::new(1.5_f32, curve_color),
            );
        } else {
            let mut pts = Vec::with_capacity(8);
            for sample_i in 0..=6 {
                let t = sample_i as f32 / 6.0;
                let st = evaluate_mpe_pitch_curve(&step.mpe_pitch_curve, t);
                let x = col_left + 1.0 + t * (col_w - 2.0).max(2.0);
                let y = semitones_to_y(rect, st);
                pts.push(egui::pos2(x, y));
            }
            painter.add(egui::Shape::line(
                pts,
                egui::Stroke::new(2.0_f32, curve_color),
            ));

            for node in &step.mpe_pitch_curve {
                let nx = col_left + 1.0 + node.time_norm.clamp(0.0, 1.0) * (col_w - 2.0).max(2.0);
                let ny = semitones_to_y(rect, node.semitones);
                painter.circle_filled(
                    egui::pos2(nx, ny),
                    3.0,
                    egui::Color32::from_rgb(245, 158, 11),
                );
            }
        }

        let interact = ui.interact(
            col_rect,
            ui.id().with(("mpe_pitch_col", idx)),
            egui::Sense::click_and_drag(),
        );
        if interact.clicked() || interact.dragged() {
            if let Some(pos) = pointer_pos {
                let t_norm = ((pos.x - col_left) / col_w.max(1.0)).clamp(0.0, 1.0);
                let semitones = y_to_semitones(rect, pos.y);
                upsert_mpe_pitch_point(&mut step.mpe_pitch_curve, t_norm, semitones);
                step.pitch_offset = semitones;
                changed = true;
            }
        }
    }

    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use summoner_project::harmony_lane::MpePitchPoint;

    #[test]
    fn test_mpe_semitone_coordinate_roundtrip() {
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(200.0, 60.0));
        for target in [-12.0f32, -6.0, 0.0, 5.5, 12.0] {
            let y = semitones_to_y(rect, target);
            let recovered = y_to_semitones(rect, y);
            assert!(
                (recovered - target).abs() < 1e-4,
                "Expected {}, got {}",
                target,
                recovered
            );
        }
    }

    #[test]
    fn test_chord_track_and_mpe_lane_render_without_panic() {
        let mut transport = TransportConfig::default();
        upsert_chord_event(&mut transport, 0.0, 4.0, 2, "min7");

        let mut steps = vec![TrackerStepConfig {
            note: 62.0,
            active: true,
            mpe_pitch_curve: vec![
                MpePitchPoint {
                    time_norm: 0.0,
                    semitones: -2.0,
                },
                MpePitchPoint {
                    time_norm: 1.0,
                    semitones: 3.0,
                },
            ],
            ..Default::default()
        }];

        let mut track = TrackConfig::default();
        assert_eq!(active_tuning_preset_label(&track), "12-TET Standard");
        assert!(apply_tuning_preset_to_track(&mut track, "bohlen-pierce"));
        assert_eq!(
            track.tuning_scl_path.as_deref(),
            Some("preset:bohlen-pierce")
        );
        assert_eq!(track.tuning_edo, Some(13));
        assert_eq!(
            active_tuning_preset_label(&track),
            "Bohlen-Pierce 13-Step Tritave"
        );
        assert!(apply_tuning_preset_to_track(&mut track, "19-edo"));
        assert_eq!(track.tuning_edo, Some(19));
        assert!(apply_tuning_preset_to_track(&mut track, "12-tet"));
        assert!(track.tuning_scl_path.is_none());
        assert!(!apply_tuning_preset_to_track(&mut track, "invalid-id"));

        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let _ = render_chord_and_tuning_bar(ui, &mut transport, &mut track, 16.0, 32.0);
                let _ = render_chord_track_lane(ui, &mut transport, 16.0, 32.0);
                let (resp, _) =
                    ui.allocate_painter(egui::vec2(240.0, 60.0), egui::Sense::click_and_drag());
                let _ = render_mpe_pitch_lane(ui, &mut steps, resp.rect, 24.0);
            });
        });
    }

    #[test]
    fn test_v10_1_apply_generated_progression_populates_chord_track() {
        let mut transport = TransportConfig::default();
        let count = apply_generated_progression_to_transport(
            &mut transport,
            ProgressionStyle::IdmModal,
            4,
            42,
        );
        assert_eq!(count, 4);
        assert_eq!(transport.chord_track.len(), 4);
        for (idx, chord) in transport.chord_track.iter().enumerate() {
            assert!((chord.beat - (idx as f64) * 4.0).abs() < 1e-6);
            assert!((chord.duration_beats - 4.0).abs() < 1e-6);
            assert!(!chord.quality.is_empty());
        }

        let switched = apply_generated_progression_to_transport(
            &mut transport,
            ProgressionStyle::DarkTechno,
            4,
            42,
        );
        assert_eq!(switched, 4);
        assert_eq!(transport.chord_track.len(), 4);
        assert_eq!(transport.chord_track[0].quality, "min");
    }
}

// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Multi-note selection toolbar and marquee highlight helpers extracted from `piano_roll.rs`.

use crate::command::Command;
use crate::session::Session;
use crate::theme;
use egui::{Color32, Painter, Pos2, Rect, RichText, Rounding, Stroke, Ui};

/// Render batch transformation actions when one or more steps are selected in the Piano Roll.
pub fn show_selection_bar(
    ui: &mut Ui,
    session: &mut Session,
    track_id: u64,
    clip_idx: usize,
    clip_len: usize,
    selected_steps: &mut Vec<usize>,
) {
    if selected_steps.is_empty() {
        return;
    }
    selected_steps.retain(|&i| i < clip_len);
    if selected_steps.is_empty() {
        return;
    }
    let pal = theme::palette(ui.ctx());
    type StepTransformArgs = (i32, isize, bool, f32, i32, Option<(f32, f32)>, bool);
    let mut emit: Option<StepTransformArgs> = None;
    let mut clear = false;
    let mut select_all = false;

    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(format!("Sel: {}", selected_steps.len()))
                .small()
                .strong()
                .color(pal.accent),
        );
        if ui
            .small_button("<-1")
            .on_hover_text("Move selected steps 1 step left")
            .clicked()
        {
            emit = Some((0, -1, false, 1.0, 0, None, false));
        }
        if ui
            .small_button("+1>")
            .on_hover_text("Move selected steps 1 step right")
            .clicked()
        {
            emit = Some((0, 1, false, 1.0, 0, None, false));
        }
        if ui
            .small_button("Dup+1")
            .on_hover_text("Copy selected steps 1 step right")
            .clicked()
        {
            emit = Some((0, 1, true, 1.0, 0, None, false));
        }
        ui.separator();
        if ui.small_button("-1st").clicked() {
            emit = Some((-1, 0, false, 1.0, 0, None, false));
        }
        if ui.small_button("+1st").clicked() {
            emit = Some((1, 0, false, 1.0, 0, None, false));
        }
        if ui
            .small_button("Stacc")
            .on_hover_text("Shorten selected note lengths (0.6x gate)")
            .clicked()
        {
            emit = Some((0, 0, false, 0.6, 0, None, false));
        }
        if ui
            .small_button("Legato")
            .on_hover_text("Lengthen selected note lengths (1.4x gate)")
            .clicked()
        {
            emit = Some((0, 0, false, 1.4, 0, None, false));
        }
        ui.separator();
        if ui
            .small_button("Early-5")
            .on_hover_text("Nudge micro-timing earlier by -5")
            .clicked()
        {
            emit = Some((0, 0, false, 1.0, -5, None, false));
        }
        if ui
            .small_button("Late+5")
            .on_hover_text("Nudge micro-timing later by +5")
            .clicked()
        {
            emit = Some((0, 0, false, 1.0, 5, None, false));
        }
        if ui
            .small_button("Cresc")
            .on_hover_text("Apply ascending velocity ramp (35% -> 95%)")
            .clicked()
        {
            emit = Some((0, 0, false, 1.0, 0, Some((0.35, 0.95)), false));
        }
        if ui
            .small_button("Decresc")
            .on_hover_text("Apply descending velocity ramp (95% -> 35%)")
            .clicked()
        {
            emit = Some((0, 0, false, 1.0, 0, Some((0.95, 0.35)), false));
        }
        ui.separator();
        if ui.small_button("Del").clicked() {
            emit = Some((0, 0, false, 1.0, 0, None, true));
            clear = true;
        }
        if ui.small_button("All").clicked() {
            select_all = true;
        }
        if ui.small_button("Clear").clicked() {
            clear = true;
        }
    });

    if let Some((semi, shift, copy, gate_scale, micro_delta, vel_ramp, del)) = emit {
        session.apply(Command::TransformSelectedSteps {
            track_id,
            clip_idx,
            step_indices: selected_steps.clone(),
            semitone_delta: semi,
            step_shift: shift,
            copy,
            gate_scale,
            micro_delta,
            velocity_ramp: vel_ramp,
            delete: del,
        });
        if shift != 0 && !copy {
            let next_sel: Vec<usize> = selected_steps
                .iter()
                .filter_map(|&i| {
                    let dst = i as isize + shift;
                    (dst >= 0 && (dst as usize) < clip_len).then_some(dst as usize)
                })
                .collect();
            *selected_steps = next_sel;
        }
    }
    if select_all {
        *selected_steps = (0..clip_len).collect();
    } else if clear {
        selected_steps.clear();
    }
}

/// Draw selection column highlights and optional active marquee drag rectangle.
#[allow(clippy::too_many_arguments)]
pub fn draw_selection_highlights(
    painter: &Painter,
    full_rect: Rect,
    key_w: f32,
    col_w: f32,
    grid_h: f32,
    selected_steps: &[usize],
    marquee_rect: Option<Rect>,
    accent_col: Color32,
) {
    let tint = Color32::from_rgba_unmultiplied(accent_col.r(), accent_col.g(), accent_col.b(), 28);
    for &si in selected_steps {
        let x = full_rect.left() + key_w + si as f32 * col_w;
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(x, full_rect.top()), egui::vec2(col_w, grid_h)),
            Rounding::ZERO,
            tint,
        );
    }
    if let Some(mrect) = marquee_rect {
        let clipped = mrect.intersect(full_rect);
        painter.rect_filled(
            clipped,
            Rounding::same(2.0),
            Color32::from_rgba_unmultiplied(accent_col.r(), accent_col.g(), accent_col.b(), 40),
        );
        painter.rect_stroke(
            clipped,
            Rounding::same(2.0),
            Stroke::new(1.0_f32, accent_col),
        );
    }
}

/// Render the 24px Harmony Inspector header strip above the Piano Roll grid.
#[allow(clippy::too_many_arguments)]
pub fn show_harmony_inspector(
    ui: &mut Ui,
    session: &Session,
    track_id: u64,
    clip_idx: usize,
    clip: &summoner_project::schema::SequenceConfig,
    root_note: u8,
    scale_type: &str,
    step_chords: &[Option<crate::session_chords::IdentifiedChord>],
    grid_w: f32,
    key_w: f32,
    col_w: f32,
) {
    let pal = theme::palette(ui.ctx());
    let detected_chord_count = step_chords.iter().filter(|c| c.is_some()).count();
    let harmony_h = 24.0_f32;
    let (hrect, _) = ui.allocate_exact_size(egui::vec2(grid_w, harmony_h), egui::Sense::hover());
    let hp = ui.painter();
    hp.rect_filled(hrect, Rounding::ZERO, pal.panel);
    hp.line_segment(
        [hrect.left_bottom(), hrect.right_bottom()],
        Stroke::new(1.0_f32, pal.border),
    );
    let key_hdr = Rect::from_min_size(hrect.min, egui::vec2(key_w - 1.0, harmony_h - 1.0));
    hp.rect_filled(key_hdr, Rounding::ZERO, pal.card);
    let key_lbl = format!(
        "{} {}",
        crate::catalog::NOTE_NAMES[root_note as usize % 12],
        scale_type
    );
    hp.text(
        Pos2::new(key_hdr.left() + 4.0, key_hdr.top() + 3.0),
        egui::Align2::LEFT_TOP,
        key_lbl,
        egui::FontId::monospace(8.0),
        pal.text,
    );
    if detected_chord_count > 0 {
        hp.text(
            Pos2::new(key_hdr.left() + 4.0, key_hdr.bottom() - 2.0),
            egui::Align2::LEFT_BOTTOM,
            format!("{detected_chord_count} ch"),
            egui::FontId::monospace(7.5),
            pal.accent,
        );
    }
    let step_div = clip.step_division.max(0.0625);
    let stretch = if clip.time_stretch > 0.0 {
        clip.time_stretch
    } else {
        1.0
    };
    for (si, opt_ch) in step_chords.iter().enumerate() {
        let sx = hrect.left() + key_w + si as f32 * col_w;
        let step_beat = clip.start_beat + si as f64 * step_div * stretch;
        let track_chord = session
            .project
            .transport
            .chord_track
            .iter()
            .find(|c| step_beat >= c.beat && step_beat < c.beat + c.duration_beats);
        if let Some(ch) = opt_ch {
            let badge_col = if ch.out_of_scale_count == 0 {
                pal.accent
            } else {
                pal.mute_amber
            };
            let pill = Rect::from_min_size(
                Pos2::new(sx + 1.0, hrect.top() + 2.0),
                egui::vec2(
                    (col_w * 2.0 - 2.0).min(hrect.right() - sx - 1.0),
                    harmony_h - 4.0,
                ),
            );
            hp.rect_filled(
                pill,
                Rounding::same(3.0),
                Color32::from_rgba_unmultiplied(badge_col.r(), badge_col.g(), badge_col.b(), 0x38),
            );
            hp.rect_stroke(pill, Rounding::same(3.0), Stroke::new(1.0_f32, badge_col));
            hp.text(
                Pos2::new(pill.left() + 3.0, pill.top() + 1.5),
                egui::Align2::LEFT_TOP,
                &ch.symbol,
                egui::FontId::monospace(8.5),
                pal.text,
            );
            hp.text(
                Pos2::new(pill.left() + 3.0, pill.bottom() - 1.0),
                egui::Align2::LEFT_BOTTOM,
                &ch.roman,
                egui::FontId::monospace(7.5),
                badge_col,
            );
            let mut tip = format!(
                "Chord: {} ({})\nKey: {} {} · {}",
                ch.symbol,
                ch.roman,
                crate::catalog::NOTE_NAMES[root_note as usize % 12],
                scale_type,
                if ch.out_of_scale_count == 0 {
                    "Diatonic".to_string()
                } else {
                    format!("{} borrowed tone(s)", ch.out_of_scale_count)
                }
            );
            if let Some(tc) = track_chord {
                tip.push_str(&format!(
                    "\nChord Track: {}{}",
                    crate::catalog::NOTE_NAMES[tc.root_note as usize % 12],
                    tc.quality
                ));
            }
            ui.interact(
                pill,
                egui::Id::new(("pr_chord_badge", track_id, clip_idx, si)),
                egui::Sense::hover(),
            )
            .on_hover_text(tip);
        } else if let Some(tc) = track_chord {
            let ref_lbl = format!(
                "({}{})",
                crate::catalog::NOTE_NAMES[tc.root_note as usize % 12],
                tc.quality
            );
            hp.text(
                Pos2::new(sx + 2.0, hrect.center().y),
                egui::Align2::LEFT_CENTER,
                ref_lbl,
                egui::FontId::monospace(7.5),
                pal.text_muted,
            );
        }
    }
}

// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Interactive arrangement section marker navigation, tempo ramp, and meter change strip.

use crate::command::Command;
use crate::session::Session;
use crate::theme::{self, Palette};
use egui::{Color32, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui};

/// Deterministic section marker color palette.
pub fn marker_color(name: &str, pal: &Palette) -> Color32 {
    let lower = name.to_ascii_lowercase();
    if lower.contains("intro") {
        pal.solo_cyan
    } else if lower.contains("pre") {
        Color32::from_rgb(0x60, 0xa5, 0xfa)
    } else if lower.contains("verse") {
        pal.accent
    } else if lower.contains("chorus") || lower.contains("drop") {
        pal.mute_amber
    } else if lower.contains("bridge") || lower.contains("break") {
        Color32::from_rgb(0xa7, 0x8b, 0xfa)
    } else if lower.contains("outro") {
        pal.play_green
    } else {
        pal.mute_amber
    }
}

/// Render clickable `< Prev` / `Next >` section navigation and active-section jump chips.
pub fn show_section_nav(
    ui: &mut Ui,
    session: &Session,
    current_beat: f64,
    seek_beat: &mut Option<f64>,
) {
    if session.project.markers.is_empty() {
        return;
    }
    let pal = theme::palette(ui.ctx());
    let markers = &session.project.markers;
    let active_idx = markers
        .iter()
        .enumerate()
        .rev()
        .find(|(_, m)| current_beat + 1e-3 >= m.beat)
        .map(|(i, _)| i);

    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("Sections:")
                .small()
                .strong()
                .color(pal.text_muted),
        );
        if ui
            .small_button("< Prev")
            .on_hover_text("Jump to previous arrangement section")
            .clicked()
        {
            if let Some(prev) = markers
                .iter()
                .rev()
                .find(|m| m.beat < current_beat - 0.1)
                .or_else(|| markers.first())
            {
                *seek_beat = Some(prev.beat);
            }
        }
        if ui
            .small_button("Next >")
            .on_hover_text("Jump to next arrangement section")
            .clicked()
        {
            if let Some(next) = markers
                .iter()
                .find(|m| m.beat > current_beat + 0.1)
                .or_else(|| markers.last())
            {
                *seek_beat = Some(next.beat);
            }
        }
        for (mi, m) in markers.iter().enumerate() {
            let col = marker_color(&m.name, &pal);
            let is_active = active_idx == Some(mi);
            let btn = egui::Button::new(RichText::new(&m.name).small().color(if is_active {
                pal.on_accent
            } else {
                col
            }))
            .fill(if is_active { col } else { pal.surface });
            if ui
                .add(btn)
                .on_hover_text(format!("Jump to {} (beat {:.1})", m.name, m.beat))
                .clicked()
            {
                *seek_beat = Some(m.beat);
            }
        }
    });
}

/// Deferred mutations emitted by the tempo/meter strip while `ScrollArea` borrows `session`.
#[derive(Default)]
pub struct TempoMeterPending {
    pub remove_tempo: Option<usize>,
    pub move_tempo: Option<(usize, f64)>,
    pub remove_meter: Option<usize>,
}

/// Render the interactive 24px tempo-ramp & time-signature strip inside the timeline scroll area.
pub fn show_tempo_meter_strip(
    ui: &mut Ui,
    session: &Session,
    width: f32,
    header_w: f32,
    total_beats: f64,
    px: f32,
    seek_beat: &mut Option<f64>,
) -> TempoMeterPending {
    let mut pending = TempoMeterPending::default();
    let tps = &session.project.transport.tempo_points;
    let mps = &session.project.transport.meter_points;
    if tps.is_empty() && mps.is_empty() {
        return pending;
    }

    let pal = theme::palette(ui.ctx());
    let strip_h = 24.0_f32;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, strip_h), Sense::hover());
    let grid_left = rect.left() + header_w;
    let p = ui.painter();
    p.rect_filled(rect, Rounding::ZERO, pal.panel);
    p.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(0.8_f32, pal.border),
    );
    p.text(
        Pos2::new(rect.left() + 8.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        "TEMPO/SIG",
        egui::FontId::monospace(8.5),
        pal.text_muted,
    );

    // Draw tempo curve lines (jump steps and linear ramps) normalized to 40..=240 BPM
    let bpm_to_y = |bpm: f64| -> f32 {
        let norm = ((bpm - 40.0) / 200.0).clamp(0.0, 1.0) as f32;
        rect.bottom() - 3.0 - norm * (strip_h - 6.0)
    };
    if !tps.is_empty() {
        let mut pts = Vec::new();
        let mut cur_bpm = session.project.transport.bpm;
        if tps[0].beat > 0.0 {
            pts.push(Pos2::new(grid_left, bpm_to_y(cur_bpm)));
        }
        for tp in tps {
            let x0 = grid_left + tp.beat as f32 * px;
            if tp.curve.eq_ignore_ascii_case("ramp") && tp.ramp_length_beats > 0.0 {
                let end_b = (tp.beat + tp.ramp_length_beats).min(total_beats + 4.0);
                let target = tp.target_bpm.unwrap_or(tp.bpm);
                pts.push(Pos2::new(x0, bpm_to_y(tp.bpm)));
                pts.push(Pos2::new(grid_left + end_b as f32 * px, bpm_to_y(target)));
                cur_bpm = target;
            } else {
                pts.push(Pos2::new(x0, bpm_to_y(cur_bpm)));
                pts.push(Pos2::new(x0, bpm_to_y(tp.bpm)));
                cur_bpm = tp.bpm;
            }
        }
        pts.push(Pos2::new(
            grid_left + (total_beats + 4.0) as f32 * px,
            bpm_to_y(cur_bpm),
        ));
        p.add(egui::Shape::line(pts, Stroke::new(1.5_f32, pal.play_green)));
    }

    // Draggable tempo change diamond handles
    for (ti, tp) in tps.iter().enumerate() {
        let x = grid_left + tp.beat as f32 * px;
        let y = bpm_to_y(tp.bpm);
        let r = 4.5_f32;
        let diamond = vec![
            Pos2::new(x, y - r),
            Pos2::new(x + r, y),
            Pos2::new(x, y + r),
            Pos2::new(x - r, y),
        ];
        ui.painter().add(egui::Shape::convex_polygon(
            diamond,
            pal.play_green,
            Stroke::new(1.0_f32, pal.bg),
        ));
        let lbl = if tp.curve.eq_ignore_ascii_case("ramp") {
            format!(">{:.0}", tp.target_bpm.unwrap_or(tp.bpm))
        } else {
            format!("{:.0}", tp.bpm)
        };
        ui.painter().text(
            Pos2::new(x + 6.0, rect.top() + 2.0),
            egui::Align2::LEFT_TOP,
            lbl,
            egui::FontId::monospace(8.0),
            pal.play_green,
        );
        let hit = Rect::from_center_size(Pos2::new(x, y), egui::vec2(14.0, strip_h));
        let resp = ui
            .interact(
                hit,
                egui::Id::new(("tl_tempo_pt", ti)),
                Sense::click_and_drag(),
            )
            .on_hover_text(format!(
                "Tempo {:.0} BPM @ {:.1}b{}\nClick: jump • Drag: move • Right-click: remove",
                tp.bpm,
                tp.beat,
                if tp.curve.eq_ignore_ascii_case("ramp") {
                    format!(
                        " -> {:.0} BPM ({:.1}b ramp)",
                        tp.target_bpm.unwrap_or(tp.bpm),
                        tp.ramp_length_beats
                    )
                } else {
                    String::new()
                }
            ));
        if resp.secondary_clicked() {
            pending.remove_tempo = Some(ti);
        } else if resp.dragged() && px > 0.0 {
            if let Some(pos) = resp.interact_pointer_pos() {
                let b = (((pos.x - grid_left) / px).max(0.0) as f64 * 2.0).round() / 2.0;
                if (b - tp.beat).abs() >= 0.49 {
                    pending.move_tempo = Some((ti, b));
                }
            }
        } else if resp.clicked() {
            *seek_beat = Some(tp.beat);
        }
    }

    // Meter change badges
    for (mi, mp) in mps.iter().enumerate() {
        let x = grid_left + mp.beat as f32 * px;
        let lbl = format!("{}/{}", mp.numerator, mp.denominator);
        let brect = Rect::from_min_size(
            Pos2::new(x + 1.0, rect.bottom() - 13.0),
            egui::vec2(26.0, 12.0),
        );
        ui.painter()
            .rect_filled(brect, Rounding::same(2.0), pal.solo_cyan);
        ui.painter().text(
            brect.center(),
            egui::Align2::CENTER_CENTER,
            &lbl,
            egui::FontId::monospace(8.0),
            pal.on_accent,
        );
        let resp = ui
            .interact(brect, egui::Id::new(("tl_meter_pt", mi)), Sense::click())
            .on_hover_text(format!(
                "Meter {lbl} @ {:.1}b — click: jump • right-click: remove",
                mp.beat
            ));
        if resp.secondary_clicked() {
            pending.remove_meter = Some(mi);
        } else if resp.clicked() {
            *seek_beat = Some(mp.beat);
        }
    }

    pending
}

/// Apply deferred mutations from `show_tempo_meter_strip` after `ScrollArea` releases `session`.
pub fn apply_tempo_meter_pending(session: &mut Session, pending: TempoMeterPending) {
    if let Some(ti) = pending.remove_tempo {
        session.apply(Command::RemoveTempoPoint { index: ti });
    }
    if let Some((ti, new_beat)) = pending.move_tempo {
        if let Some(tp) = session.project.transport.tempo_points.get(ti).cloned() {
            let bpm = tp.target_bpm.unwrap_or(tp.bpm);
            let ramp = if tp.curve.eq_ignore_ascii_case("ramp") {
                tp.ramp_length_beats
            } else {
                0.0
            };
            session.apply(Command::RemoveTempoPoint { index: ti });
            session.apply(Command::UpsertTempoPoint {
                beat: new_beat,
                bpm,
                ramp_length_beats: ramp,
            });
        }
    }
    if let Some(mi) = pending.remove_meter {
        session.apply(Command::RemoveMeterPoint { index: mi });
    }
}

// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Click-and-drag step grid editor extracted from `sequencer.rs`.

use crate::catalog;
use crate::command::Command;
use crate::session::Session;
use crate::theme;
use egui::{Color32, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui};
use summoner_project::schema::SequenceConfig;

/// Context passed to the step grid editor.
pub struct StepGridCtx<'a> {
    pub track_id: u64,
    pub clip_idx: usize,
    pub clip_snapshot: &'a SequenceConfig,
    pub track_color: Color32,
    pub playhead_step: Option<usize>,
    pub paint_state: &'a mut Option<bool>,
    pub show_expr: bool,
    pub audition_note: &'a mut Option<u8>,
}

/// Render the horizontal step pad grid with drag-painting, pitch, velocity, and gate.
pub fn show(ui: &mut Ui, session: &mut Session, ctx: StepGridCtx<'_>) {
    let StepGridCtx {
        track_id,
        clip_idx,
        clip_snapshot,
        track_color,
        playhead_step,
        paint_state,
        show_expr,
        audition_note,
    } = ctx;
    let pointer_down = ui.input(|i| i.pointer.primary_down());

    egui::ScrollArea::horizontal()
        .id_source("steps_scroll")
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for (si, step) in clip_snapshot.steps.iter().enumerate() {
                    let is_playhead = playhead_step == Some(si);
                    let group_bg = if (si / 4) % 2 == 0 {
                        theme::PANEL
                    } else {
                        theme::SURFACE
                    };
                    egui::Frame::none()
                        .fill(group_bg)
                        .stroke(Stroke::new(
                            if is_playhead { 1.5_f32 } else { 1.0_f32 },
                            if is_playhead {
                                theme::PLAY_GREEN
                            } else {
                                theme::BORDER
                            },
                        ))
                        .rounding(Rounding::same(5.0))
                        .inner_margin(egui::Margin::symmetric(4.0, 5.0))
                        .show(ui, |ui| {
                            ui.set_width(40.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new(format!("{}", si + 1))
                                        .small()
                                        .monospace()
                                        .color(if is_playhead {
                                            theme::PLAY_GREEN
                                        } else {
                                            theme::TEXT_MUTED
                                        }),
                                );

                                let pad_fill = if step.active { track_color } else { theme::BG };
                                let pad_stroke = Stroke::new(
                                    1.0_f32,
                                    if step.active {
                                        track_color
                                    } else {
                                        theme::BORDER
                                    },
                                );
                                let (pad_rect, pad_resp) = ui.allocate_exact_size(
                                    egui::vec2(34.0, 42.0),
                                    Sense::click_and_drag(),
                                );
                                let p = ui.painter();
                                p.rect_filled(pad_rect, Rounding::same(4.0), pad_fill);
                                p.rect_stroke(pad_rect, Rounding::same(4.0), pad_stroke);
                                if step.active {
                                    let vh =
                                        (pad_rect.height() - 4.0) * step.velocity.clamp(0.0, 1.0);
                                    let vrect = Rect::from_min_max(
                                        Pos2::new(
                                            pad_rect.left() + 2.0,
                                            pad_rect.bottom() - 2.0 - vh,
                                        ),
                                        Pos2::new(pad_rect.right() - 2.0, pad_rect.bottom() - 2.0),
                                    );
                                    p.rect_filled(
                                        vrect,
                                        Rounding::same(2.0),
                                        Color32::from_rgba_unmultiplied(255, 255, 255, 55),
                                    );
                                }

                                // Click-and-drag step painting
                                if pad_resp.is_pointer_button_down_on() && paint_state.is_none() {
                                    let target = !step.active;
                                    *paint_state = Some(target);
                                    session.apply(Command::SetStepActive {
                                        track_id,
                                        clip_idx,
                                        step_idx: si,
                                        active: target,
                                    });
                                    if target {
                                        *audition_note =
                                            Some(step.note.round().clamp(0.0, 127.0) as u8);
                                    }
                                } else if pointer_down
                                    && pad_resp.hovered()
                                    && ui.rect_contains_pointer(pad_rect)
                                {
                                    if let Some(target) = *paint_state {
                                        if step.active != target {
                                            session.apply(Command::SetStepActive {
                                                track_id,
                                                clip_idx,
                                                step_idx: si,
                                                active: target,
                                            });
                                        }
                                    }
                                }

                                // Note pitch selector
                                let mut note = step.note;
                                let note_label = catalog::midi_note_name(note);
                                let note_resp = ui
                                    .add(
                                        egui::DragValue::new(&mut note)
                                            .range(0.0..=127.0)
                                            .speed(0.25)
                                            .custom_formatter(move |n, _| {
                                                catalog::midi_note_name(n)
                                            }),
                                    )
                                    .on_hover_text(format!(
                                        "Pitch ({note_label}) — drag vertically"
                                    ));
                                if note_resp.changed() {
                                    session.apply(Command::SetStepNote {
                                        track_id,
                                        clip_idx,
                                        step_idx: si,
                                        note,
                                    });
                                }

                                // Velocity (%)
                                let mut vel_pct = step.velocity * 100.0;
                                if ui
                                    .add(
                                        egui::DragValue::new(&mut vel_pct)
                                            .range(0.0..=100.0)
                                            .speed(1.0)
                                            .fixed_decimals(0)
                                            .suffix("%"),
                                    )
                                    .on_hover_text("Velocity")
                                    .changed()
                                {
                                    session.apply(Command::SetStepVelocity {
                                        track_id,
                                        clip_idx,
                                        step_idx: si,
                                        velocity: vel_pct / 100.0,
                                    });
                                }

                                // Gate
                                let mut gate = step.gate;
                                if ui
                                    .add(
                                        egui::DragValue::new(&mut gate)
                                            .range(0.05..=1.0)
                                            .speed(0.02)
                                            .fixed_decimals(2),
                                    )
                                    .on_hover_text("Gate length")
                                    .changed()
                                {
                                    session.apply(Command::SetStepGate {
                                        track_id,
                                        clip_idx,
                                        step_idx: si,
                                        gate,
                                    });
                                }

                                if show_expr {
                                    let mut prob_pct = step.probability * 100.0;
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut prob_pct)
                                                .range(0.0..=100.0)
                                                .speed(1.0)
                                                .fixed_decimals(0)
                                                .suffix("%"),
                                        )
                                        .on_hover_text("Trigger probability")
                                        .changed()
                                    {
                                        session.apply(Command::SetStepProbability {
                                            track_id,
                                            clip_idx,
                                            step_idx: si,
                                            probability: prob_pct / 100.0,
                                        });
                                    }

                                    let mut ratchet = step.ratchet.max(1);
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut ratchet)
                                                .range(1..=8)
                                                .prefix("×"),
                                        )
                                        .on_hover_text("Step ratchet (retriggers)")
                                        .changed()
                                    {
                                        session.apply(Command::SetStepRatchet {
                                            track_id,
                                            clip_idx,
                                            step_idx: si,
                                            ratchet,
                                        });
                                    }
                                }
                            });
                        });
                }
            });
        });
}

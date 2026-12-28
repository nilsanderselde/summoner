// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Visual 2-octave Piano Roll editor for the active sequencer clip.

use crate::catalog;
use crate::command::Command;
use crate::session::Session;
use crate::theme;
use egui::{Color32, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui};
use summoner_project::schema::SequenceConfig;

const VISIBLE_SEMITONES: i32 = 24;
const ROW_H: f32 = 16.0;
const KEY_W: f32 = 46.0;
const COL_W: f32 = 34.0;

/// Context passed to the Piano Roll editor.
pub struct PianoRollCtx<'a> {
    pub track_id: u64,
    pub clip_idx: usize,
    pub clip: &'a SequenceConfig,
    pub track_color: Color32,
    pub root_note: u8,
    pub scale_type: &'a str,
    pub playhead_step: Option<usize>,
    pub base_octave: &'a mut i32,
    pub scale_fold: &'a mut bool,
    pub paint_state: &'a mut Option<bool>,
    pub audition_note: &'a mut Option<u8>,
}

fn is_black_key(midi: i32) -> bool {
    matches!(midi.rem_euclid(12), 1 | 3 | 6 | 8 | 10)
}

/// Render a 2-octave interactive Piano Roll with scale highlighting and drag-painting.
pub fn show(ui: &mut Ui, session: &mut Session, ctx: PianoRollCtx<'_>) {
    let pal = theme::palette(ui.ctx());
    // Compact octave controls
    ui.horizontal(|ui| {
        ui.label(RichText::new("Octave").small().color(pal.text_muted));
        if ui
            .small_button("−")
            .on_hover_text("Shift view down one octave")
            .clicked()
        {
            *ctx.base_octave = (*ctx.base_octave - 1).clamp(0, 7);
        }
        let low = ((*ctx.base_octave + 1) * 12).clamp(0, 127 - VISIBLE_SEMITONES);
        let high = (low + VISIBLE_SEMITONES - 1).min(127);
        ui.label(
            RichText::new(format!(
                "{} – {}",
                catalog::midi_note_name(low as f64),
                catalog::midi_note_name(high as f64)
            ))
            .small()
            .monospace()
            .color(pal.text),
        );
        if ui
            .small_button("+")
            .on_hover_text("Shift view up one octave")
            .clicked()
        {
            *ctx.base_octave = (*ctx.base_octave + 1).clamp(0, 7);
        }
        if ui
            .small_button("Fit Oct")
            .on_hover_text("Center octave view on active notes in this clip")
            .clicked()
        {
            let active_notes: Vec<f64> = ctx
                .clip
                .steps
                .iter()
                .filter(|s| s.active)
                .map(|s| s.note)
                .collect();
            if !active_notes.is_empty() {
                let avg = active_notes.iter().sum::<f64>() / active_notes.len() as f64;
                *ctx.base_octave = (((avg / 12.0).floor() as i32) - 1).clamp(0, 7);
            }
        }
        ui.separator();
        ui.toggle_value(ctx.scale_fold, "Fold")
            .on_hover_text("Hide out-of-scale rows for fast melody writing");
        ui.menu_button("Vel ▾", |ui| {
            use crate::patterns::VelocityShape;
            for (shape, label) in [
                (VelocityShape::RampUp, "Ramp Up ↗"),
                (VelocityShape::RampDown, "Ramp Down ↘"),
                (VelocityShape::AccentDownbeats, "Accent Beats"),
                (VelocityShape::Flat80, "Flat 80%"),
            ] {
                if ui.button(label).clicked() {
                    session.apply(Command::ApplyVelocityShape {
                        track_id: ctx.track_id,
                        clip_idx: ctx.clip_idx,
                        shape,
                    });
                    ui.close_menu();
                }
            }
        });
        ui.separator();
        ui.label(
            RichText::new(if *ctx.scale_fold {
                "Scale-folded view • Active notes always stay visible"
            } else {
                "Click or drag to paint notes • Highlighted rows are in scale"
            })
            .small()
            .color(pal.text_muted),
        );
    });

    let base_note = ((*ctx.base_octave + 1) * 12).clamp(0, 127 - VISIBLE_SEMITONES);
    let mut visible_notes: Vec<i32> = Vec::with_capacity(VISIBLE_SEMITONES as usize);
    for row in 0..VISIBLE_SEMITONES {
        let midi = base_note + (VISIBLE_SEMITONES - 1 - row);
        let in_scale = catalog::is_note_in_scale(midi, ctx.root_note, ctx.scale_type);
        let has_active_note = ctx
            .clip
            .steps
            .iter()
            .any(|s| s.active && !s.muted && (s.note.round() as i32) == midi);
        if !*ctx.scale_fold || in_scale || has_active_note {
            visible_notes.push(midi);
        }
    }
    if visible_notes.is_empty() {
        for row in 0..VISIBLE_SEMITONES {
            visible_notes.push(base_note + (VISIBLE_SEMITONES - 1 - row));
        }
    }
    let num_rows = visible_notes.len();
    let num_steps = ctx.clip.steps.len().max(1);
    let grid_w = KEY_W + num_steps as f32 * COL_W;
    let grid_h = num_rows as f32 * ROW_H;
    let root_pc = (ctx.root_note % 12) as i32;
    let pointer_down = ui.input(|i| i.pointer.primary_down());

    egui::ScrollArea::both()
        .id_source("piano_roll_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let (full_rect, resp) =
                ui.allocate_exact_size(egui::vec2(grid_w, grid_h), Sense::click_and_drag());
            let p = ui.painter();

            // Draw rows top-to-bottom (high pitch at top)
            for (row, &midi) in visible_notes.iter().enumerate() {
                let y = full_rect.top() + row as f32 * ROW_H;
                let in_scale = catalog::is_note_in_scale(midi, ctx.root_note, ctx.scale_type);
                let is_root = midi.rem_euclid(12) == root_pc;
                let black = is_black_key(midi);

                // Left keyboard key (skeuomorphic ivory/ebony piano key)
                let key_rect = Rect::from_min_size(
                    Pos2::new(full_rect.left(), y),
                    egui::vec2(KEY_W - 1.0, ROW_H),
                );
                let ivory = Color32::from_rgb(224, 228, 235);
                let ebony = Color32::from_rgb(24, 28, 36);
                p.rect_filled(key_rect, Rounding::same(1.0), ivory);
                if black {
                    let black_rect = Rect::from_min_size(
                        Pos2::new(full_rect.left(), y + 1.0),
                        egui::vec2((KEY_W - 1.0) * 0.66, ROW_H - 2.0),
                    );
                    p.rect_filled(black_rect, Rounding::same(1.5), ebony);
                    p.line_segment(
                        [
                            Pos2::new(black_rect.left() + 1.0, black_rect.top() + 1.0),
                            Pos2::new(black_rect.right() - 1.0, black_rect.top() + 1.0),
                        ],
                        Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 45)),
                    );
                }
                p.rect_stroke(
                    key_rect,
                    Rounding::same(1.0),
                    Stroke::new(0.5_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 90)),
                );
                if is_root {
                    p.circle_filled(
                        Pos2::new(key_rect.right() - 5.0, key_rect.center().y),
                        3.0,
                        ctx.track_color,
                    );
                } else if in_scale {
                    p.circle_filled(
                        Pos2::new(key_rect.right() - 5.0, key_rect.center().y),
                        1.8,
                        Color32::from_rgba_unmultiplied(
                            ctx.track_color.r(),
                            ctx.track_color.g(),
                            ctx.track_color.b(),
                            130,
                        ),
                    );
                }
                if midi.rem_euclid(12) == 0 || is_root || *ctx.scale_fold {
                    let lbl_col = if black {
                        Color32::from_rgb(215, 220, 230)
                    } else if is_root {
                        Color32::from_rgb(16, 20, 28)
                    } else {
                        Color32::from_rgb(65, 72, 86)
                    };
                    p.text(
                        key_rect.left_center() + egui::vec2(3.5, 0.0),
                        egui::Align2::LEFT_CENTER,
                        catalog::midi_note_name(midi as f64),
                        egui::FontId::monospace(9.0),
                        lbl_col,
                    );
                }

                // Grid lane background
                let lane_rect = Rect::from_min_size(
                    Pos2::new(full_rect.left() + KEY_W, y),
                    egui::vec2(num_steps as f32 * COL_W, ROW_H),
                );
                let lane_fill = if is_root {
                    Color32::from_rgba_unmultiplied(
                        ctx.track_color.r(),
                        ctx.track_color.g(),
                        ctx.track_color.b(),
                        0x20,
                    )
                } else if in_scale {
                    pal.surface
                } else {
                    pal.bg
                };
                p.rect_filled(lane_rect, Rounding::ZERO, lane_fill);
                p.line_segment(
                    [
                        Pos2::new(lane_rect.left(), lane_rect.bottom()),
                        Pos2::new(lane_rect.right(), lane_rect.bottom()),
                    ],
                    Stroke::new(
                        0.5_f32,
                        Color32::from_rgba_unmultiplied(0x34, 0x3b, 0x49, 0x80),
                    ),
                );
            }

            // Draw step columns, playhead tint, and active note blocks
            for (si, step) in ctx.clip.steps.iter().enumerate() {
                let x = full_rect.left() + KEY_W + si as f32 * COL_W;
                let is_beat = si % 4 == 0;
                if ctx.playhead_step == Some(si) {
                    let ph_rect = Rect::from_min_size(
                        Pos2::new(x, full_rect.top()),
                        egui::vec2(COL_W, grid_h),
                    );
                    p.rect_filled(
                        ph_rect,
                        Rounding::ZERO,
                        Color32::from_rgba_unmultiplied(0x34, 0xd3, 0x99, 0x22),
                    );
                }
                p.line_segment(
                    [
                        Pos2::new(x, full_rect.top()),
                        Pos2::new(x, full_rect.bottom()),
                    ],
                    Stroke::new(
                        if is_beat { 1.2_f32 } else { 0.5_f32 },
                        if is_beat {
                            pal.border
                        } else {
                            Color32::from_rgba_unmultiplied(0x34, 0x3b, 0x49, 0x60)
                        },
                    ),
                );

                if step.active && !step.muted {
                    let midi = step.note.round() as i32;
                    if let Some(row) = visible_notes.iter().position(|&m| m == midi) {
                        let y = full_rect.top() + row as f32 * ROW_H;
                        let nrect = Rect::from_min_size(
                            Pos2::new(x + 2.0, y + 1.5),
                            egui::vec2(COL_W - 4.0, ROW_H - 3.0),
                        );
                        let alpha = (145.0 + step.velocity.clamp(0.0, 1.0) * 110.0) as u8;
                        let fill = Color32::from_rgba_unmultiplied(
                            ctx.track_color.r(),
                            ctx.track_color.g(),
                            ctx.track_color.b(),
                            alpha,
                        );
                        if ctx.playhead_step == Some(si) {
                            p.rect_filled(
                                nrect.expand(1.5),
                                Rounding::same(4.0),
                                Color32::from_rgba_unmultiplied(
                                    pal.play_green.r(),
                                    pal.play_green.g(),
                                    pal.play_green.b(),
                                    90,
                                ),
                            );
                        }
                        p.rect_filled(nrect, Rounding::same(3.0), fill);
                        p.line_segment(
                            [
                                Pos2::new(nrect.left() + 2.0, nrect.top() + 1.0),
                                Pos2::new(nrect.right() - 2.0, nrect.top() + 1.0),
                            ],
                            Stroke::new(
                                1.0_f32,
                                Color32::from_rgba_unmultiplied(255, 255, 255, 75),
                            ),
                        );
                        p.rect_stroke(
                            nrect,
                            Rounding::same(3.0),
                            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 80)),
                        );
                        p.text(
                            nrect.center(),
                            egui::Align2::CENTER_CENTER,
                            catalog::midi_note_name(midi as f64),
                            egui::FontId::monospace(8.5),
                            pal.on_accent,
                        );
                    }
                } else if step.muted {
                    let midi = step.note.round() as i32;
                    if let Some(row) = visible_notes.iter().position(|&m| m == midi) {
                        let y = full_rect.top() + row as f32 * ROW_H;
                        let nrect = Rect::from_min_size(
                            Pos2::new(x + 2.0, y + 1.5),
                            egui::vec2(COL_W - 4.0, ROW_H - 3.0),
                        );
                        p.rect_filled(
                            nrect,
                            Rounding::same(3.0),
                            Color32::from_rgba_unmultiplied(
                                pal.mute_amber.r(),
                                pal.mute_amber.g(),
                                pal.mute_amber.b(),
                                0x55,
                            ),
                        );
                        p.rect_stroke(
                            nrect,
                            Rounding::same(3.0),
                            Stroke::new(1.0_f32, pal.mute_amber),
                        );
                        p.text(
                            nrect.center(),
                            egui::Align2::CENTER_CENTER,
                            "M",
                            egui::FontId::monospace(8.5),
                            pal.mute_amber,
                        );
                    }
                }
            }

            // Pointer click/drag interaction inside the note grid
            if (resp.is_pointer_button_down_on() || (pointer_down && resp.hovered()))
                && resp.interact_pointer_pos().is_some()
            {
                if let Some(pos) = resp.interact_pointer_pos() {
                    if pos.x < full_rect.left() + KEY_W
                        && pos.y >= full_rect.top()
                        && resp.clicked()
                    {
                        let row = ((pos.y - full_rect.top()) / ROW_H).floor() as isize;
                        if row >= 0 && (row as usize) < visible_notes.len() {
                            let midi = visible_notes[row as usize];
                            *ctx.audition_note = Some(midi.clamp(0, 127) as u8);
                        }
                    } else if pos.x >= full_rect.left() + KEY_W && pos.y >= full_rect.top() {
                        let si = ((pos.x - (full_rect.left() + KEY_W)) / COL_W).floor() as isize;
                        let row = ((pos.y - full_rect.top()) / ROW_H).floor() as isize;
                        if si >= 0
                            && (si as usize) < ctx.clip.steps.len()
                            && row >= 0
                            && (row as usize) < visible_notes.len()
                        {
                            let step_idx = si as usize;
                            let midi = visible_notes[row as usize];
                            let step = &ctx.clip.steps[step_idx];
                            let is_same_note = step.active && (step.note.round() as i32) == midi;

                            if ctx.paint_state.is_none() {
                                *ctx.paint_state = Some(!is_same_note);
                            }
                            if let Some(want_active) = *ctx.paint_state {
                                if want_active {
                                    if !step.active {
                                        session.apply(Command::SetStepActive {
                                            track_id: ctx.track_id,
                                            clip_idx: ctx.clip_idx,
                                            step_idx,
                                            active: true,
                                        });
                                    }
                                    if (step.note - midi as f64).abs() > 0.1 {
                                        session.apply(Command::SetStepNote {
                                            track_id: ctx.track_id,
                                            clip_idx: ctx.clip_idx,
                                            step_idx,
                                            note: midi as f64,
                                        });
                                        *ctx.audition_note = Some(midi.clamp(0, 127) as u8);
                                    } else if !step.active {
                                        *ctx.audition_note = Some(midi.clamp(0, 127) as u8);
                                    }
                                } else if is_same_note {
                                    session.apply(Command::SetStepActive {
                                        track_id: ctx.track_id,
                                        clip_idx: ctx.clip_idx,
                                        step_idx,
                                        active: false,
                                    });
                                }
                            }
                        }
                    }
                }
            }

            // Right-click a step column to toggle mute on that step
            if resp.secondary_clicked() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    if pos.x >= full_rect.left() + KEY_W && pos.y >= full_rect.top() {
                        let si = ((pos.x - (full_rect.left() + KEY_W)) / COL_W).floor() as isize;
                        if si >= 0 && (si as usize) < ctx.clip.steps.len() {
                            session.apply(Command::ToggleStepMute {
                                track_id: ctx.track_id,
                                clip_idx: ctx.clip_idx,
                                step_idx: si as usize,
                            });
                        }
                    }
                }
            }

            // Velocity / Gate lane directly beneath the note grid
            ui.add_space(4.0);
            let lane_id = egui::Id::new("piano_roll_lane_gate");
            let mut gate_mode = ui
                .data_mut(|d| d.get_temp::<bool>(lane_id))
                .unwrap_or(false);
            let vel_h = 36.0;
            let (vel_rect, vel_resp) =
                ui.allocate_exact_size(egui::vec2(grid_w, vel_h), Sense::click_and_drag());
            let vp = ui.painter();
            vp.rect_filled(vel_rect, Rounding::same(3.0), pal.bg);
            vp.rect_stroke(
                vel_rect,
                Rounding::same(3.0),
                Stroke::new(1.0_f32, pal.border),
            );
            vp.text(
                Pos2::new(vel_rect.left() + 6.0, vel_rect.center().y),
                egui::Align2::LEFT_CENTER,
                if gate_mode { "GATE" } else { "VEL" },
                egui::FontId::monospace(9.5),
                if gate_mode {
                    pal.accent
                } else {
                    pal.text_muted
                },
            );
            for (si, step) in ctx.clip.steps.iter().enumerate() {
                let x = vel_rect.left() + KEY_W + si as f32 * COL_W;
                let norm = if gate_mode {
                    step.gate.clamp(0.0, 1.0)
                } else {
                    step.velocity.clamp(0.0, 1.0)
                };
                let bar_h = (vel_rect.height() - 6.0) * norm;
                let brect = Rect::from_min_max(
                    Pos2::new(x + 6.0, vel_rect.bottom() - 3.0 - bar_h),
                    Pos2::new(x + COL_W - 6.0, vel_rect.bottom() - 3.0),
                );
                let fill = if step.muted {
                    pal.mute_amber
                } else if step.active {
                    if gate_mode {
                        pal.accent
                    } else {
                        ctx.track_color
                    }
                } else {
                    pal.surface
                };
                vp.rect_filled(brect, Rounding::same(2.0), fill);
            }
            if vel_resp.clicked() || vel_resp.dragged() {
                if let Some(pos) = vel_resp.interact_pointer_pos() {
                    if pos.x < vel_rect.left() + KEY_W && vel_resp.clicked() {
                        gate_mode = !gate_mode;
                        ui.data_mut(|d| d.insert_temp(lane_id, gate_mode));
                    } else if pos.x >= vel_rect.left() + KEY_W {
                        let si = ((pos.x - (vel_rect.left() + KEY_W)) / COL_W).floor() as isize;
                        if si >= 0 && (si as usize) < ctx.clip.steps.len() {
                            let val = ((vel_rect.bottom() - 3.0 - pos.y)
                                / (vel_rect.height() - 6.0).max(1.0))
                            .clamp(0.05, 1.0);
                            if gate_mode {
                                session.apply(Command::SetStepGate {
                                    track_id: ctx.track_id,
                                    clip_idx: ctx.clip_idx,
                                    step_idx: si as usize,
                                    gate: val,
                                });
                            } else {
                                session.apply(Command::SetStepVelocity {
                                    track_id: ctx.track_id,
                                    clip_idx: ctx.clip_idx,
                                    step_idx: si as usize,
                                    velocity: val,
                                });
                            }
                        }
                    }
                }
            }
            vel_resp.on_hover_text("Click VEL/GATE label to switch lane • Drag bars to edit");
        });
}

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
    pub plock_param: &'a mut String,
    pub audition_note: &'a mut Option<u8>,
}

/// Render the horizontal step pad grid with drag-painting, pitch, velocity, and gate.
pub fn show(ui: &mut Ui, session: &mut Session, ctx: StepGridCtx<'_>) {
    let pal = theme::palette(ui.ctx());
    let StepGridCtx {
        track_id,
        clip_idx,
        clip_snapshot,
        track_color,
        playhead_step,
        paint_state,
        show_expr,
        plock_param,
        audition_note,
    } = ctx;
    let pointer_down = ui.input(|i| i.pointer.primary_down());

    // Collect lockable parameter names from the track's device chain + native `fx.vol`
    let mut plock_options: Vec<String> = vec!["fx.vol".to_string()];
    let mut plock_defaults: std::collections::HashMap<String, f32> =
        std::collections::HashMap::new();
    plock_defaults.insert("fx.vol".to_string(), 1.0);
    if let Some(track) = session.project.tracks.iter().find(|t| t.id == track_id) {
        for node in &track.nodes {
            for (k, &v) in &node.params {
                if !plock_defaults.contains_key(k) {
                    plock_options.push(k.clone());
                    plock_defaults.insert(k.clone(), v);
                }
            }
        }
    }
    plock_options.sort();
    if plock_param.is_empty() || !plock_options.iter().any(|p| p == plock_param) {
        *plock_param = plock_options
            .first()
            .cloned()
            .unwrap_or_else(|| "fx.vol".to_string());
    }
    let active_plock = plock_param.clone();
    let (plock_min, plock_max, plock_default) = if active_plock == "fx.vol" {
        (0.0_f32, 2.0_f32, 1.0_f32)
    } else {
        let spec = catalog::param_spec(&active_plock);
        let d = plock_defaults
            .get(&active_plock)
            .copied()
            .unwrap_or((spec.min + spec.max) * 0.5);
        (spec.min, spec.max, d)
    };

    if show_expr {
        ui.horizontal(|ui| {
            ui.label(RichText::new("P-Lock:").small().color(pal.text_muted));
            egui::ComboBox::from_id_source("step_plock_param")
                .selected_text(&active_plock)
                .width(120.0)
                .show_ui(ui, |ui| {
                    for opt in &plock_options {
                        ui.selectable_value(plock_param, opt.clone(), opt);
                    }
                });
            ui.label(
                RichText::new("(+ adds lock, double-click clears)")
                    .small()
                    .color(pal.text_muted),
            );
        });
    }

    egui::ScrollArea::horizontal()
        .id_source("steps_scroll")
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for (si, step) in clip_snapshot.steps.iter().enumerate() {
                    let is_playhead = playhead_step == Some(si);
                    let group_bg = if (si / 4) % 2 == 0 {
                        pal.panel
                    } else {
                        pal.surface
                    };
                    egui::Frame::none()
                        .fill(group_bg)
                        .stroke(Stroke::new(
                            if is_playhead { 1.5_f32 } else { 1.0_f32 },
                            if is_playhead {
                                pal.play_green
                            } else {
                                pal.border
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
                                            pal.play_green
                                        } else {
                                            pal.text_muted
                                        }),
                                );

                                let pad_fill = if step.active && step.muted {
                                    pal.surface
                                } else if step.active {
                                    track_color
                                } else {
                                    pal.bg
                                };
                                let pad_stroke = Stroke::new(
                                    if step.muted { 1.5_f32 } else { 1.0_f32 },
                                    if step.muted {
                                        pal.mute_amber
                                    } else if step.active {
                                        track_color
                                    } else {
                                        pal.border
                                    },
                                );
                                let (pad_rect, pad_resp) = ui.allocate_exact_size(
                                    egui::vec2(34.0, 42.0),
                                    Sense::click_and_drag(),
                                );
                                let p = ui.painter();
                                p.rect_filled(pad_rect, Rounding::same(4.0), pad_fill);
                                p.rect_stroke(pad_rect, Rounding::same(4.0), pad_stroke);
                                if step.active && !step.muted {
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
                                } else if step.muted {
                                    p.text(
                                        pad_rect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        "M",
                                        egui::FontId::monospace(11.0),
                                        pal.mute_amber,
                                    );
                                }

                                let pad_resp =
                                    pad_resp.on_hover_text("Click/drag: toggle • Right-click: mute/unmute step");
                                if pad_resp.secondary_clicked() {
                                    session.apply(Command::ToggleStepMute {
                                        track_id,
                                        clip_idx,
                                        step_idx: si,
                                    });
                                } else if pad_resp.is_pointer_button_down_on()
                                    && paint_state.is_none()
                                {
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

                                    let mut shift = step.micro_shift;
                                    let sh_resp = ui
                                        .add(
                                            egui::DragValue::new(&mut shift)
                                                .range(-50..=50)
                                                .speed(0.5)
                                                .suffix("%"),
                                        )
                                        .on_hover_text(
                                            "Micro-timing offset (% of step, double-click resets)",
                                        );
                                    if sh_resp.double_clicked() {
                                        session.apply(Command::SetStepMicroShift {
                                            track_id,
                                            clip_idx,
                                            step_idx: si,
                                            micro_shift: 0,
                                        });
                                    } else if sh_resp.changed() {
                                        session.apply(Command::SetStepMicroShift {
                                            track_id,
                                            clip_idx,
                                            step_idx: si,
                                            micro_shift: shift,
                                        });
                                    }

                                    let mut bend = step.pitch_offset;
                                    let b_resp = ui
                                        .add(
                                            egui::DragValue::new(&mut bend)
                                                .range(-12.0..=12.0)
                                                .speed(0.05)
                                                .fixed_decimals(2)
                                                .suffix("st"),
                                        )
                                        .on_hover_text(
                                            "Microtonal step pitch offset in semitones (0.50 = quarter-tone, double-click resets)",
                                        );
                                    if b_resp.double_clicked() {
                                        session.apply(Command::SetStepPitchOffset {
                                            track_id,
                                            clip_idx,
                                            step_idx: si,
                                            pitch_offset: 0.0,
                                        });
                                    } else if b_resp.changed() {
                                        session.apply(Command::SetStepPitchOffset {
                                            track_id,
                                            clip_idx,
                                            step_idx: si,
                                            pitch_offset: bend,
                                        });
                                    }

                                    if let Some(&locked_val) = step.param_locks.get(&active_plock) {
                                        let mut lv = locked_val;
                                        let lo = plock_min.min(lv);
                                        let hi = plock_max.max(lv);
                                        let pl_resp = ui
                                            .add(
                                                egui::DragValue::new(&mut lv)
                                                    .range(lo..=hi)
                                                    .speed(((hi - lo) / 100.0).max(0.01)),
                                            )
                                            .on_hover_text(format!(
                                                "P-Lock {active_plock} (double-click removes)"
                                            ));
                                        if pl_resp.double_clicked() {
                                            session.apply(Command::SetStepParamLock {
                                                track_id,
                                                clip_idx,
                                                step_idx: si,
                                                param: active_plock.clone(),
                                                value: None,
                                            });
                                        } else if pl_resp.changed() {
                                            session.apply(Command::SetStepParamLock {
                                                track_id,
                                                clip_idx,
                                                step_idx: si,
                                                param: active_plock.clone(),
                                                value: Some(lv),
                                            });
                                        }
                                    } else if ui
                                        .small_button("+")
                                        .on_hover_text(format!("Lock {active_plock} on this step"))
                                        .clicked()
                                    {
                                        session.apply(Command::SetStepParamLock {
                                            track_id,
                                            clip_idx,
                                            step_idx: si,
                                            param: active_plock.clone(),
                                            value: Some(plock_default),
                                        });
                                    }
                                }
                            });
                        });
                }
            });
        });
}

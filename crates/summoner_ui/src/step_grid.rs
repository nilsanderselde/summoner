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

const MPE_PRESETS: &[(&str, &[(f32, f32)])] = &[
    ("Flat (Off)", &[]),
    ("Scoop ↑", &[(0.0, -2.0), (0.35, 0.0), (1.0, 0.0)]),
    ("Fall ↓", &[(0.0, 0.0), (0.6, 0.0), (1.0, -3.0)]),
    (
        "Vib ~",
        &[
            (0.0, 0.0),
            (0.25, 0.35),
            (0.5, -0.35),
            (0.75, 0.35),
            (1.0, 0.0),
        ],
    ),
    ("Oct ↑", &[(0.0, 0.0), (1.0, 12.0)]),
];

fn mpe_preset_label(points: &[summoner_project::harmony_lane::MpePitchPoint]) -> &'static str {
    if points.is_empty() {
        return "~";
    }
    for (lbl, pts) in MPE_PRESETS.iter().skip(1) {
        if points.len() == pts.len()
            && points.iter().zip(pts.iter()).all(|(a, &(t, st))| {
                (a.time_norm - t).abs() < 1e-3 && (a.semitones - st).abs() < 1e-3
            })
        {
            return match *lbl {
                "Scoop ↑" => "Scoop",
                "Fall ↓" => "Fall",
                "Vib ~" => "Vib",
                "Oct ↑" => "Oct",
                _ => "Curve",
            };
        }
    }
    "Curve"
}

fn plock_display_label(param: &str) -> &str {
    match param {
        "fx.vol" => "fx.vol — Step Volume",
        "fx.glide" => "fx.glide — Portamento (ms)",
        "fx.arp" => "fx.arp — Chip Arp (EDO)",
        "fx.offset" => "fx.offset — Sample Start",
        other => other,
    }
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

    // Collect native live tracker FX first, then lockable device chain parameters.
    const NATIVE_FX: &[&str] = &["fx.vol", "fx.glide", "fx.arp", "fx.offset"];
    let mut plock_options: Vec<String> = NATIVE_FX.iter().map(|s| (*s).to_string()).collect();
    let mut plock_defaults: std::collections::HashMap<String, f32> =
        std::collections::HashMap::new();
    plock_defaults.insert("fx.vol".to_string(), 1.0);
    plock_defaults.insert("fx.glide".to_string(), 80.0);
    plock_defaults.insert("fx.arp".to_string(), 55.0);
    plock_defaults.insert("fx.offset".to_string(), 0.25);
    let mut device_params: Vec<String> = Vec::new();
    if let Some(track) = session.project.tracks.iter().find(|t| t.id == track_id) {
        for node in &track.nodes {
            for (k, &v) in &node.params {
                if !plock_defaults.contains_key(k) {
                    device_params.push(k.clone());
                    plock_defaults.insert(k.clone(), v);
                }
            }
        }
    }
    device_params.sort();
    plock_options.extend(device_params);
    if plock_param.is_empty() || !plock_options.iter().any(|p| p == plock_param) {
        *plock_param = plock_options
            .first()
            .cloned()
            .unwrap_or_else(|| "fx.vol".to_string());
    }
    let active_plock = plock_param.clone();
    let (plock_min, plock_max, plock_default) = match active_plock.as_str() {
        "fx.vol" => (0.0_f32, 2.0_f32, 1.0_f32),
        "fx.glide" => (0.0_f32, 1000.0_f32, 80.0_f32),
        "fx.arp" => (0.0_f32, 255.0_f32, 55.0_f32),
        "fx.offset" => (0.0_f32, 0.99_f32, 0.25_f32),
        _ => {
            let spec = catalog::param_spec(&active_plock);
            let d = plock_defaults
                .get(&active_plock)
                .copied()
                .unwrap_or((spec.min + spec.max) * 0.5);
            (spec.min, spec.max, d)
        }
    };
    let has_active_plock = clip_snapshot
        .steps
        .iter()
        .any(|s| s.param_locks.contains_key(&active_plock));

    if show_expr {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("P-Lock:").small().color(pal.text_muted));
            egui::ComboBox::from_id_source("step_plock_param")
                .selected_text(plock_display_label(&active_plock))
                .width(175.0)
                .show_ui(ui, |ui| {
                    for opt in &plock_options {
                        ui.selectable_value(plock_param, opt.clone(), plock_display_label(opt));
                    }
                });
            if active_plock == "fx.arp" {
                for (label, code) in [
                    ("Maj", 71.0_f32),
                    ("Min", 55.0),
                    ("5th", 124.0),
                    ("Oct", 192.0),
                ] {
                    if ui
                        .small_button(label)
                        .on_hover_text(format!(
                            "Apply {label} chip arp (EDO steps) to all active steps"
                        ))
                        .clicked()
                    {
                        for (si, step) in clip_snapshot.steps.iter().enumerate() {
                            if step.active {
                                session.apply(Command::SetStepParamLock {
                                    track_id,
                                    clip_idx,
                                    step_idx: si,
                                    param: "fx.arp".to_string(),
                                    value: Some(code),
                                });
                            }
                        }
                    }
                }
            }
            if has_active_plock
                && ui
                    .small_button("Clear")
                    .on_hover_text(format!(
                        "Clear {active_plock} P-locks from all steps in this clip"
                    ))
                    .clicked()
            {
                session.apply(Command::ClearClipParamLocks {
                    track_id,
                    clip_idx,
                    param: Some(active_plock.clone()),
                });
            }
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
                                    Color32::from_rgba_unmultiplied(
                                        track_color.r(),
                                        track_color.g(),
                                        track_color.b(),
                                        195,
                                    )
                                } else {
                                    pal.bg
                                };
                                let pad_stroke = Stroke::new(
                                    if step.muted || is_playhead {
                                        1.5_f32
                                    } else {
                                        1.0_f32
                                    },
                                    if is_playhead {
                                        pal.play_green
                                    } else if step.muted {
                                        pal.mute_amber
                                    } else if step.active {
                                        track_color
                                    } else {
                                        pal.border
                                    },
                                );
                                let (pad_rect, pad_resp) = ui.allocate_exact_size(
                                    egui::vec2(34.0, 44.0),
                                    Sense::click_and_drag(),
                                );
                                let p = ui.painter();
                                // Recessed hardware socket
                                p.rect_filled(
                                    pad_rect.expand(1.0),
                                    Rounding::same(5.0),
                                    Color32::from_rgba_unmultiplied(0, 0, 0, 85),
                                );
                                // Beveled button body
                                p.rect_filled(pad_rect, Rounding::same(4.0), pad_fill);
                                p.line_segment(
                                    [
                                        Pos2::new(pad_rect.left() + 3.0, pad_rect.top() + 1.0),
                                        Pos2::new(pad_rect.right() - 3.0, pad_rect.top() + 1.0),
                                    ],
                                    Stroke::new(
                                        1.0_f32,
                                        Color32::from_rgba_unmultiplied(255, 255, 255, 38),
                                    ),
                                );
                                p.rect_stroke(pad_rect, Rounding::same(4.0), pad_stroke);

                                // Top hardware LED bar (TR / Elektron style)
                                let led_rect = Rect::from_min_max(
                                    Pos2::new(pad_rect.left() + 6.0, pad_rect.top() + 4.0),
                                    Pos2::new(pad_rect.right() - 6.0, pad_rect.top() + 7.5),
                                );
                                let led_color = if is_playhead {
                                    pal.play_green
                                } else if step.muted {
                                    pal.mute_amber
                                } else if step.active {
                                    Color32::from_rgb(
                                        track_color.r().saturating_add(55),
                                        track_color.g().saturating_add(55),
                                        track_color.b().saturating_add(55),
                                    )
                                } else {
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 18)
                                };
                                if is_playhead || (step.active && !step.muted) {
                                    p.rect_filled(
                                        led_rect.expand(1.5),
                                        Rounding::same(3.0),
                                        Color32::from_rgba_unmultiplied(
                                            led_color.r(),
                                            led_color.g(),
                                            led_color.b(),
                                            65,
                                        ),
                                    );
                                }
                                p.rect_filled(led_rect, Rounding::same(2.0), led_color);

                                if step.active && !step.muted {
                                    let vh =
                                        (pad_rect.height() - 12.0) * step.velocity.clamp(0.0, 1.0);
                                    let vrect = Rect::from_min_max(
                                        Pos2::new(
                                            pad_rect.left() + 3.0,
                                            pad_rect.bottom() - 2.0 - vh,
                                        ),
                                        Pos2::new(pad_rect.right() - 3.0, pad_rect.bottom() - 2.0),
                                    );
                                    p.rect_filled(
                                        vrect,
                                        Rounding::same(2.0),
                                        Color32::from_rgba_unmultiplied(255, 255, 255, 58),
                                    );
                                } else if step.muted {
                                    p.text(
                                        Pos2::new(pad_rect.center().x, pad_rect.center().y + 3.0),
                                        egui::Align2::CENTER_CENTER,
                                        "M",
                                        egui::FontId::monospace(11.0),
                                        pal.mute_amber,
                                    );
                                }
                                if !step.param_locks.is_empty() {
                                    p.circle_filled(
                                        Pos2::new(pad_rect.right() - 5.0, pad_rect.top() + 5.0),
                                        2.5,
                                        pal.mute_amber,
                                    );
                                }
                                if !step.mpe_pitch_curve.is_empty() {
                                    p.circle_filled(
                                        Pos2::new(pad_rect.left() + 5.0, pad_rect.top() + 5.0),
                                        2.5,
                                        pal.accent,
                                    );
                                }

                                let mut pad_tip = if step.param_locks.is_empty() {
                                    "Click/drag: toggle • Right-click: mute/unmute step".to_string()
                                } else {
                                    let keys: Vec<&str> = step
                                        .param_locks
                                        .keys()
                                        .map(|k| k.as_str())
                                        .collect();
                                    format!(
                                        "Click/drag: toggle • Right-click: mute/unmute\nP-Locks ({}): {}",
                                        keys.len(),
                                        keys.join(", ")
                                    )
                                };
                                if !step.mpe_pitch_curve.is_empty() {
                                    pad_tip.push_str("\nMPE pitch curve active");
                                }
                                let pad_resp = pad_resp.on_hover_text(pad_tip);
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
                                        let drag = match active_plock.as_str() {
                                            "fx.glide" => egui::DragValue::new(&mut lv)
                                                .range(lo..=hi)
                                                .speed(2.0)
                                                .fixed_decimals(0)
                                                .suffix("ms"),
                                            "fx.arp" => egui::DragValue::new(&mut lv)
                                                .range(0.0..=255.0)
                                                .speed(1.0)
                                                .custom_formatter(|v, _| {
                                                    let c = v.round().clamp(0.0, 255.0) as u32;
                                                    format!("{},{}", (c >> 4) & 0xF, c & 0xF)
                                                }),
                                            "fx.offset" => egui::DragValue::new(&mut lv)
                                                .range(0.0..=0.99)
                                                .speed(0.01)
                                                .fixed_decimals(2),
                                            _ => egui::DragValue::new(&mut lv)
                                                .range(lo..=hi)
                                                .speed(((hi - lo) / 100.0).max(0.01)),
                                        };
                                        let pl_tip = match active_plock.as_str() {
                                            "fx.glide" => {
                                                "Portamento glide duration in ms (double-click removes)"
                                                    .to_string()
                                            }
                                            "fx.arp" => {
                                                "Chip arpeggio [0, x, y] in active EDO steps (double-click removes)"
                                                    .to_string()
                                            }
                                            "fx.offset" => {
                                                "Sampler start offset 0.00–0.99 (double-click removes)"
                                                    .to_string()
                                            }
                                            _ => format!(
                                                "P-Lock {active_plock} (double-click removes)"
                                            ),
                                        };
                                        let pl_resp = ui.add(drag).on_hover_text(pl_tip);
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

                                    let mpe_label = mpe_preset_label(&step.mpe_pitch_curve);
                                    ui.menu_button(
                                        RichText::new(mpe_label).small().color(
                                            if step.mpe_pitch_curve.is_empty() {
                                                pal.text_muted
                                            } else {
                                                pal.accent
                                            },
                                        ),
                                        |ui| {
                                            for (lbl, pts) in MPE_PRESETS {
                                                if ui.button(*lbl).clicked() {
                                                    let points = pts
                                                        .iter()
                                                        .map(|&(t, st)| {
                                                            summoner_project::harmony_lane::MpePitchPoint {
                                                                time_norm: t,
                                                                semitones: st,
                                                            }
                                                        })
                                                        .collect();
                                                    session.apply(Command::SetStepMpeCurve {
                                                        track_id,
                                                        clip_idx,
                                                        step_idx: si,
                                                        points,
                                                    });
                                                    ui.close_menu();
                                                }
                                            }
                                        },
                                    )
                                    .response
                                    .on_hover_text("Per-step MPE pitch bend curve");
                                }
                            });
                        });
                }
            });
        });
}

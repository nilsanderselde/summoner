// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Sequencer view: arrangement timeline overview on top, clickable step editor below.

use crate::catalog;
use crate::command::Command;
use crate::session::{self, Session};
use crate::theme;
use egui::{Color32, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui};

/// Ephemeral view parameters for the Sequencer.
pub struct SequencerParams<'a> {
    pub selected_track_id: &'a mut Option<u64>,
    pub selected_clip_idx: &'a mut usize,
    pub px_per_beat: &'a mut f32,
    pub current_beat: f64,
    pub seek_beat: &'a mut Option<f64>,
}

const DIVISIONS: &[(&str, f64)] = &[
    ("1/16", 0.25),
    ("1/8", 0.5),
    ("1/4", 1.0),
    ("1/2", 2.0),
    ("1 bar", 4.0),
];

const EDO_CHOICES: &[u32] = &[12, 19, 24, 31, 13];

/// Render the Sequencer view inside the central panel.
pub fn show(ui: &mut Ui, session: &mut Session, mut params: SequencerParams<'_>) {
    let avail_h = ui.available_height();
    let timeline_h = (avail_h * 0.42).clamp(150.0, 320.0);

    // Top half: Arrangement timeline
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), timeline_h),
        egui::Layout::top_down(egui::Align::LEFT),
        |ui| {
            show_timeline(ui, session, &mut params);
        },
    );

    ui.separator();

    // Bottom half: Active clip step editor
    show_step_editor(ui, session, params);
}

fn show_timeline(ui: &mut Ui, session: &mut Session, params: &mut SequencerParams<'_>) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("TIMELINE")
                .small()
                .strong()
                .color(theme::TEXT_MUTED),
        );
        if let Some(tid) = *params.selected_track_id {
            if ui
                .button("+ Clip")
                .on_hover_text("Add a 16-step clip to selected track")
                .clicked()
            {
                let start = next_free_beat(session, tid);
                session.apply(Command::AddClip {
                    track_id: tid,
                    start_beat: start,
                    steps: 16,
                    step_division: 0.25,
                });
            }
        }
        ui.separator();
        ui.label(RichText::new("Zoom").small().color(theme::TEXT_MUTED));
        ui.add(egui::Slider::new(params.px_per_beat, 24.0..=120.0).show_value(false));
        if session.project.loop_enabled {
            ui.separator();
            ui.label(RichText::new("Loop End").small().color(theme::TEXT_MUTED));
            let mut end = session.project.loop_end_beat;
            let start = session.project.loop_start_beat;
            if ui
                .add(
                    egui::DragValue::new(&mut end)
                        .range((start + 1.0)..=256.0)
                        .speed(0.5)
                        .suffix(" b"),
                )
                .changed()
            {
                session.apply(Command::SetLoopRange { start, end });
            }
        }
    });

    let total_beats = session.total_beats().max(16.0);
    let px = *params.px_per_beat;
    let width = ((total_beats + 4.0) as f32 * px).max(ui.available_width());
    let row_h = 34.0;
    let ruler_h = 24.0;

    egui::ScrollArea::both()
        .id_source("timeline_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Beat ruler (click/drag to seek)
            let (ruler_rect, ruler_resp) =
                ui.allocate_exact_size(egui::vec2(width, ruler_h), Sense::click_and_drag());
            let p = ui.painter();
            p.rect_filled(ruler_rect, Rounding::same(2.0), theme::BG);

            if session.project.loop_enabled {
                let lx0 = ruler_rect.left() + session.project.loop_start_beat as f32 * px;
                let lx1 = ruler_rect.left() + session.project.loop_end_beat as f32 * px;
                let lrect = Rect::from_min_max(
                    Pos2::new(lx0, ruler_rect.top()),
                    Pos2::new(lx1, ruler_rect.bottom()),
                );
                p.rect_filled(
                    lrect,
                    Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(0x4f, 0xb3, 0xff, 0x30),
                );
                p.line_segment(
                    [lrect.left_top(), lrect.right_top()],
                    Stroke::new(2.0_f32, theme::ACCENT),
                );
            }

            let beats_int = (total_beats + 4.0).ceil() as usize;
            for b in 0..=beats_int {
                let x = ruler_rect.left() + b as f32 * px;
                let is_bar = b % 4 == 0;
                let tick_h = if is_bar { ruler_h } else { 8.0 };
                p.line_segment(
                    [
                        Pos2::new(x, ruler_rect.bottom() - tick_h),
                        Pos2::new(x, ruler_rect.bottom()),
                    ],
                    Stroke::new(
                        1.0_f32,
                        if is_bar {
                            theme::BORDER
                        } else {
                            theme::SURFACE
                        },
                    ),
                );
                if is_bar {
                    p.text(
                        Pos2::new(x + 4.0, ruler_rect.top() + 3.0),
                        egui::Align2::LEFT_TOP,
                        format!("{}", (b / 4) + 1),
                        egui::FontId::monospace(11.0),
                        theme::TEXT_MUTED,
                    );
                }
            }

            if (ruler_resp.clicked() || ruler_resp.dragged()) && px > 0.0 {
                if let Some(pos) = ruler_resp.interact_pointer_pos() {
                    let beat = ((pos.x - ruler_rect.left()) / px).max(0.0) as f64;
                    let snapped = (beat * 4.0).round() / 4.0;
                    *params.seek_beat = Some(snapped);
                }
            }

            // Track clip rows
            let mut row_top = ruler_rect.bottom();
            for (t_idx, track) in session.project.tracks.iter().enumerate() {
                let (row_rect, _) =
                    ui.allocate_exact_size(egui::vec2(width, row_h), Sense::hover());
                let row_bg = if *params.selected_track_id == Some(track.id) {
                    Color32::from_rgba_unmultiplied(0x4f, 0xb3, 0xff, 0x16)
                } else if t_idx % 2 == 0 {
                    theme::PANEL
                } else {
                    theme::SURFACE
                };
                let p = ui.painter();
                p.rect_filled(row_rect, Rounding::ZERO, row_bg);

                // Bar grid lines
                for b in (0..=beats_int).step_by(4) {
                    let x = row_rect.left() + b as f32 * px;
                    p.line_segment(
                        [
                            Pos2::new(x, row_rect.top()),
                            Pos2::new(x, row_rect.bottom()),
                        ],
                        Stroke::new(
                            1.0_f32,
                            Color32::from_rgba_unmultiplied(0x34, 0x3b, 0x49, 0x80),
                        ),
                    );
                }

                let t_col = theme::track_color(track, t_idx);
                let count = session::track_clip_count(track);
                for c_idx in 0..count {
                    let Some(clip) = session::track_clip(track, c_idx) else {
                        continue;
                    };
                    let clip_beats =
                        (clip.steps.len() as f64 * clip.step_division.max(0.0625)).max(0.5);
                    let cx0 = row_rect.left() + clip.start_beat as f32 * px;
                    let cw = (clip_beats as f32 * px).max(12.0);
                    let crect = Rect::from_min_size(
                        Pos2::new(cx0, row_rect.top() + 3.0),
                        egui::vec2(cw, row_h - 6.0),
                    );
                    let is_sel = *params.selected_track_id == Some(track.id)
                        && *params.selected_clip_idx == c_idx;
                    let bg = Color32::from_rgba_unmultiplied(
                        t_col.r(),
                        t_col.g(),
                        t_col.b(),
                        if is_sel { 0x90 } else { 0x52 },
                    );
                    let p = ui.painter();
                    p.rect_filled(crect, Rounding::same(4.0), bg);
                    p.rect_stroke(
                        crect,
                        Rounding::same(4.0),
                        Stroke::new(if is_sel { 2.0_f32 } else { 1.0_f32 }, t_col),
                    );

                    // Mini pitch-dot preview of active steps
                    let n_steps = clip.steps.len().max(1);
                    for (si, step) in clip.steps.iter().enumerate() {
                        if !step.active || step.muted {
                            continue;
                        }
                        let sx = crect.left() + (si as f32 / n_steps as f32) * crect.width();
                        let sw = (crect.width() / n_steps as f32 - 1.0).max(2.0);
                        let norm_p = ((step.note as f32 - 36.0) / 48.0).clamp(0.0, 1.0);
                        let sy = crect.bottom() - 4.0 - norm_p * (crect.height() - 10.0);
                        p.rect_filled(
                            Rect::from_min_size(Pos2::new(sx, sy), egui::vec2(sw, 2.5)),
                            Rounding::ZERO,
                            Color32::from_rgba_unmultiplied(255, 255, 255, 210),
                        );
                    }

                    let label = clip
                        .clip_name
                        .as_deref()
                        .filter(|s| !s.is_empty())
                        .unwrap_or(track.name.as_str());
                    p.text(
                        crect.left_top() + egui::vec2(5.0, 2.0),
                        egui::Align2::LEFT_TOP,
                        label,
                        egui::FontId::proportional(10.5),
                        theme::TEXT,
                    );

                    if ui
                        .interact(
                            crect,
                            egui::Id::new(("tl_clip", track.id, c_idx)),
                            Sense::click(),
                        )
                        .clicked()
                    {
                        *params.selected_track_id = Some(track.id);
                        *params.selected_clip_idx = c_idx;
                    }
                }
                row_top = row_rect.bottom();
            }

            // Playhead vertical line
            let ph_x = ruler_rect.left() + params.current_beat.max(0.0) as f32 * px;
            ui.painter().line_segment(
                [
                    Pos2::new(ph_x, ruler_rect.top()),
                    Pos2::new(ph_x, row_top.max(ruler_rect.bottom())),
                ],
                Stroke::new(2.0_f32, theme::PLAY_GREEN),
            );
        });
}

fn show_step_editor(ui: &mut Ui, session: &mut Session, params: SequencerParams<'_>) {
    let Some(track_id) = *params.selected_track_id else {
        ui.centered_and_justified(|ui| {
            ui.label(
                RichText::new("Select or add a track to edit steps.").color(theme::TEXT_MUTED),
            );
        });
        return;
    };

    let Some(t_idx) = session.project.tracks.iter().position(|t| t.id == track_id) else {
        ui.label("Selected track not found.");
        return;
    };

    let t_col = theme::track_color(&session.project.tracks[t_idx], t_idx);
    let track_name = session.project.tracks[t_idx].name.clone();
    let clip_count = session::track_clip_count(&session.project.tracks[t_idx]);
    if clip_count == 0 {
        ui.centered_and_justified(|ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(format!("No clips on '{track_name}' yet."))
                        .color(theme::TEXT_MUTED),
                );
                if ui
                    .add(egui::Button::new(
                        RichText::new("+ Create 16-Step Clip").strong(),
                    ))
                    .clicked()
                {
                    session.apply(Command::AddClip {
                        track_id,
                        start_beat: 0.0,
                        steps: 16,
                        step_division: 0.25,
                    });
                    *params.selected_clip_idx = 0;
                }
            });
        });
        return;
    }

    if *params.selected_clip_idx >= clip_count {
        *params.selected_clip_idx = clip_count - 1;
    }
    let clip_idx = *params.selected_clip_idx;

    // Header controls: Clip picker, timing, steps
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(format!("{track_name} — Steps"))
                .strong()
                .color(t_col),
        );

        if clip_count > 1 {
            egui::ComboBox::from_id_source("clip_picker")
                .selected_text(format!("Clip {}", clip_idx + 1))
                .width(84.0)
                .show_ui(ui, |ui| {
                    for ci in 0..clip_count {
                        let name = session::track_clip(&session.project.tracks[t_idx], ci)
                            .and_then(|c| c.clip_name.as_deref())
                            .unwrap_or("Clip");
                        ui.selectable_value(
                            params.selected_clip_idx,
                            ci,
                            format!("{}: {name}", ci + 1),
                        );
                    }
                });
        }

        if ui.button("Dup").on_hover_text("Duplicate clip").clicked() {
            session.apply(Command::DuplicateClip { track_id, clip_idx });
        }
        if ui.button("Del").on_hover_text("Delete clip").clicked() {
            session.apply(Command::RemoveClip { track_id, clip_idx });
            return;
        }

        let Some(clip) = session::track_clip(&session.project.tracks[t_idx], clip_idx) else {
            return;
        };
        let mut start_beat = clip.start_beat;
        let step_div = clip.step_division;
        let mut num_steps = clip.steps.len();

        ui.separator();
        ui.label(RichText::new("Start").small().color(theme::TEXT_MUTED));
        if ui
            .add(
                egui::DragValue::new(&mut start_beat)
                    .range(0.0..=512.0)
                    .speed(0.25)
                    .suffix(" b"),
            )
            .changed()
        {
            session.apply(Command::SetClipTiming {
                track_id,
                clip_idx,
                start_beat,
                step_division: step_div,
            });
        }

        ui.label(RichText::new("Div").small().color(theme::TEXT_MUTED));
        let div_label = DIVISIONS
            .iter()
            .find(|(_, d)| (*d - step_div).abs() < 1e-4)
            .map(|(l, _)| *l)
            .unwrap_or("Custom");
        egui::ComboBox::from_id_source("step_div_combo")
            .selected_text(div_label)
            .width(68.0)
            .show_ui(ui, |ui| {
                for &(label, val) in DIVISIONS {
                    if ui
                        .selectable_label((step_div - val).abs() < 1e-4, label)
                        .clicked()
                    {
                        session.apply(Command::SetClipTiming {
                            track_id,
                            clip_idx,
                            start_beat,
                            step_division: val,
                        });
                    }
                }
            });

        ui.label(RichText::new("Steps").small().color(theme::TEXT_MUTED));
        if ui
            .add(egui::DragValue::new(&mut num_steps).range(1..=64))
            .changed()
        {
            session.apply(Command::ResizeClipSteps {
                track_id,
                clip_idx,
                num_steps,
            });
        }
    });

    // Harmony & microtonal tuning bar
    let track_ref = &session.project.tracks[t_idx];
    let mut root_note = track_ref.root_note;
    let mut scale_type = track_ref.scale_type.clone();
    let mut scale_lock = track_ref.scale_lock;
    let edo_opt = track_ref.tuning_edo;
    let root_hz_opt = track_ref.tuning_root_hz;

    ui.horizontal(|ui| {
        ui.label(RichText::new("Key").small().color(theme::TEXT_MUTED));
        egui::ComboBox::from_id_source("seq_key_root")
            .selected_text(catalog::NOTE_NAMES[(root_note % 12) as usize])
            .width(50.0)
            .show_ui(ui, |ui| {
                for (i, name) in catalog::NOTE_NAMES.iter().enumerate() {
                    if ui
                        .selectable_label(root_note as usize == i, *name)
                        .clicked()
                    {
                        root_note = i as u8;
                        session.apply(Command::SetTrackHarmony {
                            track_id,
                            root_note,
                            scale_type: scale_type.clone(),
                            scale_lock,
                        });
                    }
                }
            });

        egui::ComboBox::from_id_source("seq_scale_type")
            .selected_text(&scale_type)
            .width(96.0)
            .show_ui(ui, |ui| {
                for &s in catalog::SCALE_TYPES {
                    if ui.selectable_label(scale_type == s, s).clicked() {
                        scale_type = s.to_string();
                        session.apply(Command::SetTrackHarmony {
                            track_id,
                            root_note,
                            scale_type: scale_type.clone(),
                            scale_lock,
                        });
                    }
                }
            });

        if ui.checkbox(&mut scale_lock, "Lock").changed() {
            session.apply(Command::SetTrackHarmony {
                track_id,
                root_note,
                scale_type,
                scale_lock,
            });
        }

        ui.separator();
        ui.label(RichText::new("EDO").small().color(theme::TEXT_MUTED));
        let edo_label = format!("{}", edo_opt.unwrap_or(12));
        egui::ComboBox::from_id_source("seq_edo")
            .selected_text(edo_label)
            .width(56.0)
            .show_ui(ui, |ui| {
                for &e in EDO_CHOICES {
                    if ui
                        .selectable_label(edo_opt.unwrap_or(12) == e, format!("{e}-EDO"))
                        .clicked()
                    {
                        session.apply(Command::SetTrackTuning {
                            track_id,
                            edo: if e == 12 { None } else { Some(e) },
                            root_hz: root_hz_opt,
                        });
                    }
                }
            });
    });

    // Clickable step grid
    let Some(clip_snapshot) =
        session::track_clip(&session.project.tracks[t_idx], clip_idx).cloned()
    else {
        return;
    };

    let playhead_step = {
        let rel = params.current_beat - clip_snapshot.start_beat;
        let div = clip_snapshot.step_division.max(0.0625);
        if rel >= 0.0 && rel < clip_snapshot.steps.len() as f64 * div {
            Some((rel / div).floor() as usize)
        } else {
            None
        }
    };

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

                                let pad_fill = if step.active { t_col } else { theme::BG };
                                let pad_stroke = Stroke::new(
                                    1.0_f32,
                                    if step.active { t_col } else { theme::BORDER },
                                );
                                let (pad_rect, pad_resp) =
                                    ui.allocate_exact_size(egui::vec2(34.0, 42.0), Sense::click());
                                let p = ui.painter();
                                p.rect_filled(pad_rect, Rounding::same(4.0), pad_fill);
                                p.rect_stroke(pad_rect, Rounding::same(4.0), pad_stroke);
                                if step.active {
                                    // Velocity fill bar inside pad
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
                                if pad_resp.clicked() {
                                    session.apply(Command::ToggleStep {
                                        track_id,
                                        clip_idx,
                                        step_idx: si,
                                    });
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
                            });
                        });
                }
            });
        });
}

fn next_free_beat(session: &Session, track_id: u64) -> f64 {
    let Some(track) = session.project.tracks.iter().find(|t| t.id == track_id) else {
        return 0.0;
    };
    let mut end = 0.0f64;
    for seq in track.all_sequences() {
        let e = seq.start_beat + seq.steps.len() as f64 * seq.step_division.max(0.0625);
        if e > end {
            end = e;
        }
    }
    end
}

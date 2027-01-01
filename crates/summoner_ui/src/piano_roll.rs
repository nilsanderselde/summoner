// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Visual 2-octave Piano Roll editor for the active sequencer clip.

use crate::catalog;
use crate::command::Command;
use crate::piano_roll_tools;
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
    pub track_instrument_kind: Option<&'a str>,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum LaneMode {
    #[default]
    Velocity,
    Gate,
    Probability,
    MicroTiming,
    Expression,
}

impl LaneMode {
    fn tag(self) -> &'static str {
        match self {
            Self::Velocity => "VEL",
            Self::Gate => "GATE",
            Self::Probability => "PROB",
            Self::MicroTiming => "TIME",
            Self::Expression => "EXPR",
        }
    }

    fn button_label(self) -> &'static str {
        match self {
            Self::Velocity => "Vel",
            Self::Gate => "Gate",
            Self::Probability => "Prob",
            Self::MicroTiming => "Timing",
            Self::Expression => "Expr",
        }
    }

    fn step_value(self, step: &summoner_project::schema::TrackerStepConfig) -> f32 {
        match self {
            Self::Velocity => step.velocity.clamp(0.0, 1.0),
            Self::Gate => step.gate.clamp(0.0, 1.0),
            Self::Probability => step.probability.clamp(0.0, 1.0),
            Self::MicroTiming => (step.micro_shift.clamp(-50, 50) as f32 + 50.0) / 100.0,
            Self::Expression => 0.0,
        }
    }

    fn color(self, track_color: Color32, pal: &theme::Palette) -> Color32 {
        match self {
            Self::Velocity => track_color,
            Self::Gate => pal.accent,
            Self::Probability => pal.solo_cyan,
            Self::MicroTiming => pal.mute_amber,
            Self::Expression => pal.play_green,
        }
    }
}

fn default_expr_param(track_instrument_kind: Option<&str>, clip: &SequenceConfig) -> String {
    if let Some(fam) = crate::session_articulation::AcousticFamily::detect(track_instrument_kind) {
        if let Some(&(k, _, _, _)) = fam.expression_params().first() {
            return k.to_string();
        }
    }
    for step in &clip.steps {
        if let Some(k) = step.param_locks.keys().find(|k| !k.starts_with("fx.")) {
            return k.clone();
        }
    }
    "bow_force".to_string()
}

fn collect_expr_param_options(
    track_instrument_kind: Option<&str>,
    clip: &SequenceConfig,
    current: &str,
) -> Vec<(String, String)> {
    fn push_unique(out: &mut Vec<(String, String)>, key: &str, label: &str) {
        if !out.iter().any(|(k, _)| k == key) {
            out.push((key.to_string(), label.to_string()));
        }
    }
    let mut out: Vec<(String, String)> = Vec::new();
    if let Some(fam) = crate::session_articulation::AcousticFamily::detect(track_instrument_kind) {
        for &(k, lbl, _, _) in fam.expression_params() {
            push_unique(&mut out, k, lbl);
        }
    }
    for step in &clip.steps {
        for k in step.param_locks.keys() {
            if !k.starts_with("fx.") {
                let short = crate::session_articulation::AcousticFamily::ALL
                    .iter()
                    .flat_map(|f| f.expression_params().iter())
                    .find(|&&(ek, _, _, _)| ek == k.as_str())
                    .map(|&(_, lbl, _, _)| lbl)
                    .unwrap_or(k.as_str());
                push_unique(&mut out, k, short);
            }
        }
    }
    if out.is_empty() {
        for &(k, lbl, _, _) in
            crate::session_articulation::AcousticFamily::BowedStrings.expression_params()
        {
            push_unique(&mut out, k, lbl);
        }
    }
    if !current.is_empty() && !out.iter().any(|(k, _)| k == current) {
        out.push((current.to_string(), current.to_string()));
    }
    out
}

fn apply_lane_edit(
    session: &mut Session,
    lane_mode: LaneMode,
    track_id: u64,
    clip_idx: usize,
    step_idx: usize,
    norm: f32,
) {
    match lane_mode {
        LaneMode::Velocity => {
            session.apply(Command::SetStepVelocity {
                track_id,
                clip_idx,
                step_idx,
                velocity: norm.clamp(0.05, 1.0),
            });
        }
        LaneMode::Gate => {
            session.apply(Command::SetStepGate {
                track_id,
                clip_idx,
                step_idx,
                gate: norm.clamp(0.05, 1.0),
            });
        }
        LaneMode::Probability => {
            session.apply(Command::SetStepProbability {
                track_id,
                clip_idx,
                step_idx,
                probability: norm.clamp(0.0, 1.0),
            });
        }
        LaneMode::MicroTiming => {
            let shift = ((norm.clamp(0.0, 1.0) - 0.5) * 100.0).round() as i32;
            session.apply(Command::SetStepMicroShift {
                track_id,
                clip_idx,
                step_idx,
                micro_shift: shift.clamp(-50, 50),
            });
        }
        LaneMode::Expression => {}
    }
}

/// Render a 2-octave interactive Piano Roll with scale highlighting and drag-painting.
pub fn show(ui: &mut Ui, session: &mut Session, ctx: PianoRollCtx<'_>) {
    let pal = theme::palette(ui.ctx());
    let lane_id = egui::Id::new("piano_roll_lane_mode");
    let mut lane_mode = ui
        .data_mut(|d| d.get_temp::<LaneMode>(lane_id))
        .unwrap_or_default();
    let expr_param_id = egui::Id::new(("piano_roll_expr_param", ctx.track_id));
    let mut expr_param = ui
        .data_mut(|d| d.get_temp::<String>(expr_param_id))
        .unwrap_or_else(|| default_expr_param(ctx.track_instrument_kind, ctx.clip));
    let chord_mode_id = egui::Id::new("piano_roll_chord_mode");
    let mut chord_mode = ui
        .data_mut(|d| d.get_temp::<bool>(chord_mode_id))
        .unwrap_or(false);
    let select_mode_id = egui::Id::new("pr_select_mode");
    let mut select_mode = ui
        .data_mut(|d| d.get_temp::<bool>(select_mode_id))
        .unwrap_or(false);
    let sel_steps_id = egui::Id::new(("pr_selected_steps", ctx.track_id, ctx.clip_idx));
    let mut selected_steps: Vec<usize> = ui
        .data_mut(|d| d.get_temp::<Vec<usize>>(sel_steps_id))
        .unwrap_or_default();
    let marquee_id = egui::Id::new(("pr_marquee_start", ctx.track_id, ctx.clip_idx));
    let curve_tool_id = egui::Id::new("piano_roll_curve_tool");
    let mut curve_tool = ui
        .data_mut(|d| d.get_temp::<crate::session_chords::LaneCurveShape>(curve_tool_id))
        .unwrap_or_default();
    let curve_anchor_id = egui::Id::new(("piano_roll_curve_anchor", ctx.track_id, ctx.clip_idx));
    let mut curve_anchor = ui
        .data_mut(|d| d.get_temp::<Option<(usize, f32)>>(curve_anchor_id))
        .flatten();
    // Compact octave & transpose controls
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Octave").small().color(pal.text_muted));
        if ui
            .small_button("-")
            .on_hover_text("Shift view down one octave")
            .clicked()
        {
            *ctx.base_octave = (*ctx.base_octave - 1).clamp(0, 7);
        }
        let low = ((*ctx.base_octave + 1) * 12).clamp(0, 127 - VISIBLE_SEMITONES);
        let high = (low + VISIBLE_SEMITONES - 1).min(127);
        ui.label(
            RichText::new(format!(
                "{} - {}",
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
            let mut active_notes: Vec<f64> = Vec::new();
            for s in ctx.clip.steps.iter().filter(|s| s.active) {
                active_notes.push(s.note);
                active_notes.extend_from_slice(&s.chord_notes);
            }
            if !active_notes.is_empty() {
                let avg = active_notes.iter().sum::<f64>() / active_notes.len() as f64;
                *ctx.base_octave = (((avg / 12.0).floor() as i32) - 1).clamp(0, 7);
            }
        }
        ui.separator();
        ui.toggle_value(ctx.scale_fold, "Fold")
            .on_hover_text("Hide out-of-scale rows for fast melody writing");
        if ui
            .toggle_value(&mut chord_mode, "Chord")
            .on_hover_text("Stack multiple notes per step (or hold Shift while clicking)")
            .changed()
        {
            ui.data_mut(|d| d.insert_temp(chord_mode_id, chord_mode));
        }
        if ui
            .toggle_value(&mut select_mode, "Select")
            .on_hover_text("Marquee-select multiple steps to move, copy, scale gate, nudge timing, or ramp velocity")
            .changed()
        {
            ui.data_mut(|d| d.insert_temp(select_mode_id, select_mode));
        }
        ui.menu_button("Chords v", |ui| {
            use crate::session_chords::{ChordVoicingPreset, VoiceLeadingOp};
            ui.label(RichText::new("Voicings").small().strong().color(pal.accent));
            for &preset in ChordVoicingPreset::ALL {
                if preset == ChordVoicingPreset::ClearChord {
                    ui.separator();
                }
                if ui.button(preset.label()).clicked() {
                    session.apply(Command::ApplyClipChordVoicing {
                        track_id: ctx.track_id,
                        clip_idx: ctx.clip_idx,
                        preset,
                    });
                    ui.close_menu();
                }
            }
            ui.separator();
            ui.label(
                RichText::new("Voice Leading")
                    .small()
                    .strong()
                    .color(pal.accent),
            );
            for &op in VoiceLeadingOp::ALL {
                if ui.button(op.label()).clicked() {
                    session.apply(Command::ApplyClipVoiceLeading {
                        track_id: ctx.track_id,
                        clip_idx: ctx.clip_idx,
                        op,
                    });
                    ui.close_menu();
                }
            }
        });
        ui.menu_button("Vel v", |ui| {
            use crate::patterns::VelocityShape;
            for (shape, label) in [
                (VelocityShape::RampUp, "Ramp Up"),
                (VelocityShape::RampDown, "Ramp Down"),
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
        ui.menu_button("Artic v", |ui| {
            use crate::session_articulation::{AcousticFamily, ArticulationGesturePreset};
            let detected = AcousticFamily::detect(ctx.track_instrument_kind);
            if let Some(fam) = detected {
                ui.label(
                    RichText::new(format!("{} (Track)", fam.label()))
                        .small()
                        .strong()
                        .color(pal.accent),
                );
                for &preset in ArticulationGesturePreset::presets_for(fam) {
                    if ui.button(preset.label()).clicked() {
                        session.apply(Command::ApplyArticulationGesture {
                            track_id: ctx.track_id,
                            clip_idx: ctx.clip_idx,
                            preset,
                        });
                        lane_mode = LaneMode::Expression;
                        expr_param = preset.primary_param().to_string();
                        ui.data_mut(|d| {
                            d.insert_temp(lane_id, lane_mode);
                            d.insert_temp(expr_param_id, expr_param.clone());
                        });
                        ui.close_menu();
                    }
                }
                ui.separator();
            }
            for &fam in AcousticFamily::ALL {
                ui.menu_button(fam.label(), |ui| {
                    for &preset in ArticulationGesturePreset::presets_for(fam) {
                        if ui.button(preset.label()).clicked() {
                            session.apply(Command::ApplyArticulationGesture {
                                track_id: ctx.track_id,
                                clip_idx: ctx.clip_idx,
                                preset,
                            });
                            lane_mode = LaneMode::Expression;
                            expr_param = preset.primary_param().to_string();
                            ui.data_mut(|d| {
                                d.insert_temp(lane_id, lane_mode);
                                d.insert_temp(expr_param_id, expr_param.clone());
                            });
                            ui.close_menu();
                        }
                    }
                });
            }
            ui.separator();
            let ks_count = session
                .project
                .tracks
                .iter()
                .find(|t| t.id == ctx.track_id)
                .map(|t| t.keyswitches.len())
                .unwrap_or(0);
            let ks_fam = detected.unwrap_or(AcousticFamily::BowedStrings);
            if ui
                .button(format!("Load Keyswitches (C0-E0, {ks_count})"))
                .clicked()
            {
                session.apply(Command::SetTrackKeyswitches {
                    track_id: ctx.track_id,
                    keyswitches: crate::session_articulation::default_keyswitches_for_family(
                        ks_fam,
                    ),
                });
                ui.close_menu();
            }
            if ks_count > 0 && ui.button("Clear Keyswitches").clicked() {
                session.apply(Command::SetTrackKeyswitches {
                    track_id: ctx.track_id,
                    keyswitches: Vec::new(),
                });
                ui.close_menu();
            }
            ui.separator();
            if ui.button("Clear Articulation Locks").clicked() {
                session.apply(Command::ClearClipArticulationLocks {
                    track_id: ctx.track_id,
                    clip_idx: ctx.clip_idx,
                });
                ui.close_menu();
            }
        });
        ui.separator();
        ui.label(RichText::new("Transpose").small().color(pal.text_muted));
        for (label, semitones, tip) in [
            ("-1", -1, "Transpose clip down 1 semitone"),
            ("+1", 1, "Transpose clip up 1 semitone"),
            ("-Oct", -12, "Transpose clip down 1 octave"),
            ("+Oct", 12, "Transpose clip up 1 octave"),
        ] {
            if ui.small_button(label).on_hover_text(tip).clicked() {
                session.apply(Command::TransposeClip {
                    track_id: ctx.track_id,
                    clip_idx: ctx.clip_idx,
                    semitones,
                });
            }
        }
        ui.separator();
        let harm_id = egui::Id::new("pr_show_harmony");
        let mut show_harmony = ui.data_mut(|d| d.get_temp::<bool>(harm_id)).unwrap_or(true);
        if ui
            .selectable_label(show_harmony, RichText::new("Harmony").small())
            .on_hover_text("Toggle real-time chord identification and Roman numeral overlay")
            .clicked()
        {
            show_harmony = !show_harmony;
            ui.data_mut(|d| d.insert_temp(harm_id, show_harmony));
        }
        ui.separator();
        ui.label(
            RichText::new(if *ctx.scale_fold {
                "Scale-folded view - Active notes always stay visible"
            } else {
                "Click or drag to paint notes - Highlighted rows are in scale"
            })
            .small()
            .color(pal.text_muted),
        );
    });

    piano_roll_tools::show_selection_bar(
        ui,
        session,
        ctx.track_id,
        ctx.clip_idx,
        ctx.clip.steps.len(),
        &mut selected_steps,
    );
    ui.data_mut(|d| d.insert_temp(sel_steps_id, selected_steps.clone()));

    let show_harmony = ui
        .data_mut(|d| d.get_temp::<bool>(egui::Id::new("pr_show_harmony")))
        .unwrap_or(true);
    let step_chords: Vec<Option<crate::session_chords::IdentifiedChord>> = if show_harmony {
        ctx.clip
            .steps
            .iter()
            .map(|s| crate::session_chords::identify_step_chord(s, ctx.root_note, ctx.scale_type))
            .collect()
    } else {
        Vec::new()
    };

    let base_note = ((*ctx.base_octave + 1) * 12).clamp(0, 127 - VISIBLE_SEMITONES);
    let mut visible_notes: Vec<i32> = Vec::with_capacity(VISIBLE_SEMITONES as usize);
    for row in 0..VISIBLE_SEMITONES {
        let midi = base_note + (VISIBLE_SEMITONES - 1 - row);
        let in_scale = catalog::is_note_in_scale(midi, ctx.root_note, ctx.scale_type);
        let has_active_note = ctx.clip.steps.iter().any(|s| {
            s.active
                && !s.muted
                && ((s.note.round() as i32) == midi
                    || s.chord_notes.iter().any(|&cn| (cn.round() as i32) == midi))
        });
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
            if show_harmony {
                piano_roll_tools::show_harmony_inspector(
                    ui,
                    session,
                    ctx.track_id,
                    ctx.clip_idx,
                    ctx.clip,
                    ctx.root_note,
                    ctx.scale_type,
                    &step_chords,
                    grid_w,
                    KEY_W,
                    COL_W,
                );
            }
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
                if let Some(ks) = session
                    .project
                    .tracks
                    .iter()
                    .find(|t| t.id == ctx.track_id)
                    .and_then(|t| t.keyswitches.iter().find(|k| k.note as i32 == midi))
                {
                    let badge_rect = Rect::from_min_size(
                        Pos2::new(key_rect.right() - 18.0, key_rect.top() + 2.0),
                        egui::vec2(16.0, ROW_H - 4.0),
                    );
                    p.rect_filled(badge_rect, Rounding::same(2.0), pal.mute_amber);
                    p.text(
                        badge_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "KS",
                        egui::FontId::monospace(7.5),
                        pal.on_accent,
                    );
                    let _ = ks;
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
                        if !step.param_locks.is_empty() {
                            p.circle_filled(
                                Pos2::new(nrect.right() - 3.0, nrect.top() + 3.0),
                                1.8,
                                pal.play_green,
                            );
                        }
                    }
                    // Render stacked polyphonic chord notes for this step
                    for &cn in &step.chord_notes {
                        let cmidi = cn.round() as i32;
                        if let Some(row) = visible_notes.iter().position(|&m| m == cmidi) {
                            let y = full_rect.top() + row as f32 * ROW_H;
                            let crect = Rect::from_min_size(
                                Pos2::new(x + 2.0, y + 1.5),
                                egui::vec2(COL_W - 4.0, ROW_H - 3.0),
                            );
                            let alpha = (115.0 + step.velocity.clamp(0.0, 1.0) * 100.0) as u8;
                            let cfill = Color32::from_rgba_unmultiplied(
                                ctx.track_color.r(),
                                ctx.track_color.g(),
                                ctx.track_color.b(),
                                alpha,
                            );
                            p.rect_filled(crect, Rounding::same(3.0), cfill);
                            p.rect_stroke(
                                crect,
                                Rounding::same(3.0),
                                Stroke::new(1.0_f32, pal.accent),
                            );
                            p.text(
                                crect.center(),
                                egui::Align2::CENTER_CENTER,
                                catalog::midi_note_name(cmidi as f64),
                                egui::FontId::monospace(8.5),
                                pal.on_accent,
                            );
                        }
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
            let active_marquee = if select_mode {
                if resp.drag_started() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        if pos.x >= full_rect.left() + KEY_W && pos.y >= full_rect.top() {
                            ui.data_mut(|d| d.insert_temp(marquee_id, pos));
                        }
                    }
                }
                let start = ui.data_mut(|d| d.get_temp::<Pos2>(marquee_id));
                let cur = ui.input(|i| i.pointer.hover_pos());
                if let (Some(s), Some(e)) = (start, cur) {
                    Some(Rect::from_two_pos(s, e))
                } else {
                    None
                }
            } else {
                None
            };
            piano_roll_tools::draw_selection_highlights(
                ui.painter(),
                full_rect,
                KEY_W,
                COL_W,
                grid_h,
                &selected_steps,
                active_marquee,
                pal.accent,
            );
            if select_mode {
                if resp.clicked() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        if pos.x >= full_rect.left() + KEY_W && pos.y >= full_rect.top() {
                            let si =
                                ((pos.x - (full_rect.left() + KEY_W)) / COL_W).floor() as isize;
                            if si >= 0 && (si as usize) < ctx.clip.steps.len() {
                                let sidx = si as usize;
                                if let Some(p) = selected_steps.iter().position(|&v| v == sidx) {
                                    selected_steps.remove(p);
                                } else {
                                    selected_steps.push(sidx);
                                    selected_steps.sort_unstable();
                                }
                                ui.data_mut(|d| d.insert_temp(sel_steps_id, selected_steps.clone()));
                            }
                        }
                    }
                }
                if resp.drag_stopped() {
                    if let (Some(s), Some(e)) = (
                        ui.data_mut(|d| d.get_temp::<Pos2>(marquee_id)),
                        resp.interact_pointer_pos(),
                    ) {
                        let mrect = Rect::from_two_pos(s, e);
                        let mut picked = Vec::new();
                        for (si, st) in ctx.clip.steps.iter().enumerate() {
                            let sx = full_rect.left() + KEY_W + (si as f32 + 0.5) * COL_W;
                            if sx < mrect.left() || sx > mrect.right() {
                                continue;
                            }
                            let hit = st.active
                                && (std::iter::once(st.note)
                                    .chain(st.chord_notes.iter().copied())
                                    .any(|note| {
                                        let m = note.round() as i32;
                                        visible_notes.iter().position(|&vm| vm == m).is_some_and(
                                            |row| {
                                                let sy = full_rect.top()
                                                    + (row as f32 + 0.5) * ROW_H;
                                                sy >= mrect.top() && sy <= mrect.bottom()
                                            },
                                        )
                                    }));
                            if hit {
                                picked.push(si);
                            }
                        }
                        selected_steps = picked;
                        ui.data_mut(|d| {
                            d.insert_temp(sel_steps_id, selected_steps.clone());
                            d.remove::<Pos2>(marquee_id);
                        });
                    }
                }
            } else if (resp.is_pointer_button_down_on() || (pointer_down && resp.hovered()))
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
                            let shift_held = ui.input(|i| i.modifiers.shift);
                            if (chord_mode || shift_held) && resp.clicked() {
                                session.apply(Command::ToggleStepChordNote {
                                    track_id: ctx.track_id,
                                    clip_idx: ctx.clip_idx,
                                    step_idx,
                                    note: midi as f64,
                                });
                                *ctx.audition_note = Some(midi.clamp(0, 127) as u8);
                            } else if !(chord_mode || shift_held) {
                                let step = &ctx.clip.steps[step_idx];
                                let is_same_note =
                                    step.active && (step.note.round() as i32) == midi;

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

            // Velocity / Gate / Probability / Expression lane directly beneath the note grid
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Lane").small().color(pal.text_muted));
                let modes = [
                    (LaneMode::Velocity, "Edit step velocity (5% - 100%)"),
                    (LaneMode::Gate, "Edit step gate length (5% - 100%)"),
                    (LaneMode::Probability, "Edit step probability (0% - 100%)"),
                    (
                        LaneMode::MicroTiming,
                        "Edit step micro-timing offset (-50 early .. +50 late; right-click to reset)",
                    ),
                    (
                        LaneMode::Expression,
                        "Edit acoustic articulation / param lock lane (right-click bar to clear)",
                    ),
                ];
                for (idx, (mode, tip)) in modes.into_iter().enumerate() {
                    if idx > 0 {
                        ui.label(RichText::new("|").small().color(pal.text_muted));
                    }
                    let active = lane_mode == mode;
                    let fill = if active {
                        mode.color(ctx.track_color, &pal)
                    } else {
                        pal.surface
                    };
                    let btn = egui::Button::new(
                        RichText::new(mode.button_label())
                            .small()
                            .strong()
                            .color(if active { pal.on_accent } else { pal.text }),
                    )
                    .small()
                    .fill(fill);
                    if ui.add(btn).on_hover_text(tip).clicked() {
                        lane_mode = mode;
                        ui.data_mut(|d| d.insert_temp(lane_id, lane_mode));
                    }
                }
                if lane_mode == LaneMode::Expression {
                    let options = collect_expr_param_options(
                        ctx.track_instrument_kind,
                        ctx.clip,
                        &expr_param,
                    );
                    ui.separator();
                    for (key, lbl) in options {
                        if ui.selectable_label(expr_param == key, lbl).clicked() {
                            expr_param = key;
                            ui.data_mut(|d| d.insert_temp(expr_param_id, expr_param.clone()));
                        }
                    }
                    ui.separator();
                    ui.label(RichText::new("Tool").small().color(pal.text_muted));
                    for &tool in crate::session_chords::LaneCurveShape::DRAW_TOOLS {
                        if ui
                            .selectable_label(curve_tool == tool, tool.label())
                            .clicked()
                        {
                            curve_tool = tool;
                            curve_anchor = None;
                            ui.data_mut(|d| {
                                d.insert_temp(curve_tool_id, curve_tool);
                                d.remove::<Option<(usize, f32)>>(curve_anchor_id);
                            });
                        }
                    }
                    if curve_tool != crate::session_chords::LaneCurveShape::Freehand
                        && ui
                            .small_button("Apply All")
                            .on_hover_text("Apply selected curve across all steps in this clip")
                            .clicked()
                    {
                        let target = match lane_mode {
                            LaneMode::Velocity => crate::session_chords::LaneTarget::Velocity,
                            LaneMode::Gate => crate::session_chords::LaneTarget::Gate,
                            LaneMode::Probability => crate::session_chords::LaneTarget::Probability,
                            LaneMode::MicroTiming => crate::session_chords::LaneTarget::MicroTiming,
                            LaneMode::Expression => {
                                crate::session_chords::LaneTarget::Expression(expr_param.clone())
                            }
                        };
                        let end_step = ctx.clip.steps.len().saturating_sub(1);
                        let (v0, v1) = match curve_tool {
                            crate::session_chords::LaneCurveShape::AccentBeats => (0.95, 0.55),
                            crate::session_chords::LaneCurveShape::SineArch
                            | crate::session_chords::LaneCurveShape::Triangle => (0.25, 0.95),
                            _ => (0.25, 0.95),
                        };
                        session.apply(Command::ApplyLaneCurve {
                            track_id: ctx.track_id,
                            clip_idx: ctx.clip_idx,
                            target,
                            start_step: 0,
                            end_step,
                            start_val: v0,
                            end_val: v1,
                            shape: curve_tool,
                        });
                    }
                } else {
                    ui.separator();
                    ui.label(RichText::new("Tool").small().color(pal.text_muted));
                    for &tool in crate::session_chords::LaneCurveShape::DRAW_TOOLS {
                        if ui
                            .selectable_label(curve_tool == tool, tool.label())
                            .clicked()
                        {
                            curve_tool = tool;
                            curve_anchor = None;
                            ui.data_mut(|d| {
                                d.insert_temp(curve_tool_id, curve_tool);
                                d.remove::<Option<(usize, f32)>>(curve_anchor_id);
                            });
                        }
                    }
                    if curve_tool != crate::session_chords::LaneCurveShape::Freehand
                        && ui
                            .small_button("Apply All")
                            .on_hover_text("Apply selected curve across all steps in this clip")
                            .clicked()
                    {
                        let target = match lane_mode {
                            LaneMode::Velocity => crate::session_chords::LaneTarget::Velocity,
                            LaneMode::Gate => crate::session_chords::LaneTarget::Gate,
                            LaneMode::Probability => crate::session_chords::LaneTarget::Probability,
                            LaneMode::MicroTiming => crate::session_chords::LaneTarget::MicroTiming,
                            LaneMode::Expression => {
                                crate::session_chords::LaneTarget::Expression(expr_param.clone())
                            }
                        };
                        let end_step = ctx.clip.steps.len().saturating_sub(1);
                        let (v0, v1) = match curve_tool {
                            crate::session_chords::LaneCurveShape::AccentBeats => (0.95, 0.55),
                            _ => (0.25, 0.95),
                        };
                        session.apply(Command::ApplyLaneCurve {
                            track_id: ctx.track_id,
                            clip_idx: ctx.clip_idx,
                            target,
                            start_step: 0,
                            end_step,
                            start_val: v0,
                            end_val: v1,
                            shape: curve_tool,
                        });
                    }
                }
            });

            let (expr_min, expr_max) =
                crate::session_articulation::AcousticFamily::expression_param_range(&expr_param);
            let expr_span = (expr_max - expr_min).max(1e-6);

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
                if lane_mode == LaneMode::Expression {
                    let short = crate::session_articulation::AcousticFamily::ALL
                        .iter()
                        .flat_map(|f| f.expression_params().iter())
                        .find(|&&(k, _, _, _)| k == expr_param.as_str())
                        .map(|&(_, lbl, _, _)| lbl)
                        .unwrap_or("EXPR");
                    short
                } else {
                    lane_mode.tag()
                },
                egui::FontId::monospace(9.0),
                if lane_mode == LaneMode::Velocity {
                    pal.text_muted
                } else {
                    lane_mode.color(ctx.track_color, &pal)
                },
            );
            let max_bar_h = (vel_rect.height() - 6.0).max(1.0);
            for (si, step) in ctx.clip.steps.iter().enumerate() {
                let x = vel_rect.left() + KEY_W + si as f32 * COL_W;
                let (norm, has_lock) = if lane_mode == LaneMode::Expression {
                    if let Some(&v) = step.param_locks.get(&expr_param) {
                        (((v - expr_min) / expr_span).clamp(0.0, 1.0), true)
                    } else {
                        (0.0, false)
                    }
                } else {
                    (lane_mode.step_value(step), false)
                };
                let bar_h = (max_bar_h * norm).max(if norm > 0.0 || has_lock { 2.0 } else { 1.5 });
                let brect = Rect::from_min_max(
                    Pos2::new(x + 6.0, vel_rect.bottom() - 3.0 - bar_h),
                    Pos2::new(x + COL_W - 6.0, vel_rect.bottom() - 3.0),
                );
                let fill = if step.muted {
                    pal.mute_amber
                } else if lane_mode == LaneMode::Expression {
                    if has_lock {
                        pal.play_green
                    } else {
                        pal.surface
                    }
                } else if step.active {
                    lane_mode.color(ctx.track_color, &pal)
                } else {
                    pal.surface
                };
                if lane_mode == LaneMode::MicroTiming {
                    let mid_y = vel_rect.center().y;
                    let off = (step.micro_shift.clamp(-50, 50) as f32 / 50.0) * (max_bar_h * 0.5);
                    let (y0, y1) = if off >= 0.0 {
                        (mid_y - off, mid_y)
                    } else {
                        (mid_y, mid_y - off)
                    };
                    let trect = Rect::from_min_max(
                        Pos2::new(x + 6.0, y0.min(y1 - 1.5)),
                        Pos2::new(x + COL_W - 6.0, y1.max(y0 + 1.5)),
                    );
                    vp.rect_filled(trect, Rounding::same(2.0), fill);
                } else {
                    vp.rect_filled(brect, Rounding::same(2.0), fill);
                }
            }
            if curve_tool == crate::session_chords::LaneCurveShape::Freehand {
                if vel_resp.clicked() || vel_resp.dragged() {
                    if let Some(pos) = vel_resp.interact_pointer_pos() {
                        if pos.x >= vel_rect.left() + KEY_W {
                            let si = ((pos.x - (vel_rect.left() + KEY_W)) / COL_W).floor() as isize;
                            if si >= 0 && (si as usize) < ctx.clip.steps.len() {
                                let val =
                                    ((vel_rect.bottom() - 3.0 - pos.y) / max_bar_h).clamp(0.0, 1.0);
                                if lane_mode == LaneMode::Expression {
                                    let mapped =
                                        (expr_min + val * expr_span).clamp(expr_min, expr_max);
                                    session.apply(Command::SetStepParamLock {
                                        track_id: ctx.track_id,
                                        clip_idx: ctx.clip_idx,
                                        step_idx: si as usize,
                                        param: expr_param.clone(),
                                        value: Some(mapped),
                                    });
                                } else {
                                    apply_lane_edit(
                                        session,
                                        lane_mode,
                                        ctx.track_id,
                                        ctx.clip_idx,
                                        si as usize,
                                        val,
                                    );
                                }
                            }
                        }
                    }
                }
            } else {
                let step_from_pos = |pos: Pos2| -> Option<(usize, f32)> {
                    if pos.x < vel_rect.left() + KEY_W || ctx.clip.steps.is_empty() {
                        return None;
                    }
                    let si = (((pos.x - (vel_rect.left() + KEY_W)) / COL_W).floor() as isize)
                        .clamp(0, ctx.clip.steps.len() as isize - 1)
                        as usize;
                    let val = ((vel_rect.bottom() - 3.0 - pos.y) / max_bar_h).clamp(0.0, 1.0);
                    Some((si, val))
                };
                if vel_resp.drag_started() {
                    if let Some(pos) = vel_resp.interact_pointer_pos() {
                        curve_anchor = step_from_pos(pos);
                        ui.data_mut(|d| d.insert_temp(curve_anchor_id, curve_anchor));
                    }
                }
                if let (Some((s0, v0)), Some(pos)) = (curve_anchor, vel_resp.interact_pointer_pos())
                {
                    if let Some((s1, v1)) = step_from_pos(pos) {
                        let (lo, hi, a0, a1) = if s0 <= s1 {
                            (s0, s1, v0, v1)
                        } else {
                            (s1, s0, v1, v0)
                        };
                        let span = (hi - lo) as f32;
                        let mut pts = Vec::with_capacity(hi - lo + 1);
                        for si in lo..=hi {
                            let t = if span > 0.0 {
                                (si - lo) as f32 / span
                            } else {
                                1.0
                            };
                            let nv = curve_tool.evaluate(t, a0, a1, si);
                            let px = vel_rect.left() + KEY_W + (si as f32 + 0.5) * COL_W;
                            let py = vel_rect.bottom() - 3.0 - nv * max_bar_h;
                            pts.push(Pos2::new(px, py));
                        }
                        if pts.len() >= 2 {
                            vp.add(egui::Shape::line(pts, Stroke::new(2.0_f32, pal.accent)));
                        }
                        if vel_resp.drag_stopped() {
                            let target = match lane_mode {
                                LaneMode::Velocity => crate::session_chords::LaneTarget::Velocity,
                                LaneMode::Gate => crate::session_chords::LaneTarget::Gate,
                                LaneMode::Probability => {
                                    crate::session_chords::LaneTarget::Probability
                                }
                                LaneMode::MicroTiming => {
                                    crate::session_chords::LaneTarget::MicroTiming
                                }
                                LaneMode::Expression => {
                                    crate::session_chords::LaneTarget::Expression(
                                        expr_param.clone(),
                                    )
                                }
                            };
                            session.apply(Command::ApplyLaneCurve {
                                track_id: ctx.track_id,
                                clip_idx: ctx.clip_idx,
                                target,
                                start_step: s0,
                                end_step: s1,
                                start_val: v0,
                                end_val: v1,
                                shape: curve_tool,
                            });
                            ui.data_mut(|d| d.remove::<Option<(usize, f32)>>(curve_anchor_id));
                        }
                    }
                }
            }
            if (lane_mode == LaneMode::Expression || lane_mode == LaneMode::MicroTiming)
                && vel_resp.secondary_clicked()
            {
                if let Some(pos) = vel_resp.interact_pointer_pos() {
                    if pos.x >= vel_rect.left() + KEY_W {
                        let si = ((pos.x - (vel_rect.left() + KEY_W)) / COL_W).floor() as isize;
                        if si >= 0 && (si as usize) < ctx.clip.steps.len() {
                            if lane_mode == LaneMode::MicroTiming {
                                session.apply(Command::SetStepMicroShift {
                                    track_id: ctx.track_id,
                                    clip_idx: ctx.clip_idx,
                                    step_idx: si as usize,
                                    micro_shift: 0,
                                });
                            } else {
                                session.apply(Command::SetStepParamLock {
                                    track_id: ctx.track_id,
                                    clip_idx: ctx.clip_idx,
                                    step_idx: si as usize,
                                    param: expr_param.clone(),
                                    value: None,
                                });
                            }
                        }
                    }
                }
            }
            vel_resp.on_hover_text(if lane_mode == LaneMode::Expression {
                "Click or drag bars to paint parameter locks; right-click to clear"
            } else {
                "Click or drag bars to edit the selected lane"
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::{starter_project, track_clip};

    #[test]
    fn lane_edit_updates_velocity_gate_and_probability() {
        let mut session = Session::new(starter_project(), None);
        let track_id = session.project.tracks[0].id;
        apply_lane_edit(&mut session, LaneMode::Velocity, track_id, 0, 0, 0.55);
        apply_lane_edit(&mut session, LaneMode::Gate, track_id, 0, 0, 0.42);
        apply_lane_edit(&mut session, LaneMode::Probability, track_id, 0, 0, 0.0);

        let step = &track_clip(&session.project.tracks[0], 0).unwrap().steps[0];
        assert!((step.velocity - 0.55).abs() < 1e-4);
        assert!((step.gate - 0.42).abs() < 1e-4);
        assert!((step.probability - 0.0).abs() < 1e-4);

        apply_lane_edit(&mut session, LaneMode::Probability, track_id, 0, 0, 0.75);
        let step = &track_clip(&session.project.tracks[0], 0).unwrap().steps[0];
        assert!((step.probability - 0.75).abs() < 1e-4);
    }

    #[test]
    fn piano_roll_renders_toolbar_and_lane_selector_headless() {
        let ctx = egui::Context::default();
        theme::apply(&ctx, theme::ThemeMode::Dark);
        let mut session = Session::new(starter_project(), None);
        let track = &session.project.tracks[0];
        let track_id = track.id;
        let clip = track_clip(track, 0).unwrap().clone();
        let mut base_octave = 3;
        let mut scale_fold = false;
        let mut paint_state = None;
        let mut audition_note = None;

        let out = ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 800.0))),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    show(
                        ui,
                        &mut session,
                        PianoRollCtx {
                            track_id,
                            clip_idx: 0,
                            clip: &clip,
                            track_color: Color32::LIGHT_BLUE,
                            track_instrument_kind: Some("Violin"),
                            root_note: 0,
                            scale_type: "Minor",
                            playhead_step: Some(0),
                            base_octave: &mut base_octave,
                            scale_fold: &mut scale_fold,
                            paint_state: &mut paint_state,
                            audition_note: &mut audition_note,
                        },
                    );
                });
            },
        );
        assert!(!out.shapes.is_empty());
    }
}

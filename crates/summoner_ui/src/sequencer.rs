// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Sequencer view: `timeline` on top, Steps / Piano Roll / Automation editor below.

use crate::automation_view::{self, AutoViewState};
use crate::catalog;
use crate::command::Command;
use crate::patterns::PatternPreset;
use crate::piano_roll::{self, PianoRollCtx};
use crate::session::{self, Session};
use crate::step_grid;
use crate::theme;
use crate::timeline::{self, TimelineParams};
use egui::{RichText, Ui};
use summoner_project::schema::AutomationCurve;

/// Active bottom-panel editing mode inside the Sequencer view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeqEditMode {
    StepGrid,
    PianoRoll,
    Automation,
}

/// Ephemeral view parameters for the Sequencer.
pub struct SequencerParams<'a> {
    pub selected_track_id: &'a mut Option<u64>,
    pub selected_clip_idx: &'a mut usize,
    pub px_per_beat: &'a mut f32,
    pub current_beat: f64,
    pub seek_beat: &'a mut Option<f64>,
    pub edit_mode: &'a mut SeqEditMode,
    pub piano_roll_octave: &'a mut i32,
    pub piano_roll_fold: &'a mut bool,
    pub paint_state: &'a mut Option<bool>,
    pub show_step_expr: &'a mut bool,
    pub plock_param: &'a mut String,
    pub auto_target_key: &'a mut String,
    pub auto_curve: &'a mut AutomationCurve,
    pub rng_seed: &'a mut u64,
    pub clip_clipboard: &'a mut Option<Vec<summoner_project::schema::TrackerStepConfig>>,
    pub audition_note: &'a mut Option<u8>,
}

const DIVISIONS: &[(&str, f64)] = &[
    ("1/16", 0.25),
    ("1/16T", 1.0 / 6.0),
    ("1/8", 0.5),
    ("1/8T", 1.0 / 3.0),
    ("1/4", 1.0),
    ("1/2", 2.0),
    ("1 bar", 4.0),
];

/// Render the Sequencer view inside the central panel.
pub fn show(ui: &mut Ui, session: &mut Session, mut params: SequencerParams<'_>) {
    let avail_h = ui.available_height();
    let timeline_h = (avail_h * 0.38).clamp(150.0, 290.0);

    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), timeline_h),
        egui::Layout::top_down(egui::Align::LEFT),
        |ui| {
            let mut tl = TimelineParams {
                selected_track_id: params.selected_track_id,
                selected_clip_idx: params.selected_clip_idx,
                px_per_beat: params.px_per_beat,
                current_beat: params.current_beat,
                seek_beat: params.seek_beat,
            };
            timeline::show(ui, session, &mut tl);
        },
    );

    ui.separator();

    show_clip_editor(ui, session, &mut params);
}

fn show_clip_editor(ui: &mut Ui, session: &mut Session, params: &mut SequencerParams<'_>) {
    let pal = theme::palette(ui.ctx());
    let Some(track_id) = *params.selected_track_id else {
        ui.centered_and_justified(|ui| {
            ui.label(RichText::new("Select or add a track to edit steps.").color(pal.text_muted));
        });
        return;
    };

    let Some(t_idx) = session.project.tracks.iter().position(|t| t.id == track_id) else {
        ui.label("Selected track not found.");
        return;
    };

    let t_col = theme::track_color(&session.project.tracks[t_idx], t_idx);
    let track_name = session.project.tracks[t_idx].name.clone();
    let audio_clips = session.project.tracks[t_idx].audio_clips.clone();
    crate::audio_clip_bar::show(ui, session, track_id, &audio_clips, t_col);

    let clip_count = session::track_clip_count(&session.project.tracks[t_idx]);
    if clip_count == 0 {
        ui.centered_and_justified(|ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(format!("No clips on '{track_name}' yet.")).color(pal.text_muted),
                );
                if ui
                    .add(egui::Button::new(
                        RichText::new("+ Create 16-Step Clip").strong(),
                    ))
                    .clicked()
                {
                    add_new_clip_and_select(session, t_idx, track_id, params.selected_clip_idx);
                }
            });
        });
        return;
    }

    if *params.selected_clip_idx >= clip_count {
        *params.selected_clip_idx = clip_count - 1;
    }
    let mut clip_idx = *params.selected_clip_idx;

    // Header: track name, mode switcher, clip picker, inline rename, timing & steps
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(&track_name).strong().color(t_col));

        for (mode, label) in [
            (SeqEditMode::StepGrid, "Steps"),
            (SeqEditMode::PianoRoll, "Piano Roll"),
            (SeqEditMode::Automation, "Auto"),
        ] {
            let active = *params.edit_mode == mode;
            let btn = egui::Button::new(RichText::new(label).strong().color(if active {
                pal.on_accent
            } else {
                pal.text
            }))
            .fill(if active { pal.accent } else { pal.surface });
            if ui.add(btn).clicked() {
                *params.edit_mode = mode;
            }
        }

        if clip_count > 1 {
            egui::ComboBox::from_id_source("clip_picker")
                .selected_text(format!("Clip {}", clip_idx + 1))
                .width(80.0)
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

        let Some(clip) = session::track_clip(&session.project.tracks[t_idx], clip_idx) else {
            return;
        };
        let mut clip_name_buf = clip
            .clip_name
            .clone()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| clip.name.clone());
        let name_resp = ui
            .add(
                egui::TextEdit::singleline(&mut clip_name_buf)
                    .desired_width(96.0)
                    .hint_text("Clip name"),
            )
            .on_hover_text("Rename clip");
        if name_resp.changed() {
            session.apply(Command::RenameClip {
                track_id,
                clip_idx,
                name: clip_name_buf,
            });
        }

        if ui.button("Dup").on_hover_text("Duplicate clip").clicked() {
            session.apply(Command::DuplicateClip { track_id, clip_idx });
        }
        if ui.button("Del").on_hover_text("Delete clip").clicked() {
            session.apply(Command::RemoveClip { track_id, clip_idx });
            return;
        }
        if ui
            .button("+ New")
            .on_hover_text("Add a new 16-step clip after existing clips")
            .clicked()
        {
            clip_idx = add_new_clip_and_select(session, t_idx, track_id, params.selected_clip_idx);
        }

        let Some(clip) = session::track_clip(&session.project.tracks[t_idx], clip_idx) else {
            return;
        };
        let mut start_beat = clip.start_beat;
        let step_div = clip.step_division;
        let mut num_steps = clip.steps.len();
        let mut fade_in = clip.fade_in;
        let mut fade_out = clip.fade_out;
        let mut is_reversed = clip.is_reversed;
        let mut time_stretch = if clip.time_stretch > 0.0 {
            clip.time_stretch
        } else {
            1.0
        };
        let mut clip_gain = clip.gain;
        let mut clip_pitch = clip.pitch_offset;
        let mut trim_start = clip.trim_start;
        let mut trim_end = clip.trim_end;
        let mut swing_pct = clip.steps.get(1).map(|s| s.swing * 100.0).unwrap_or(0.0);

        ui.separator();
        ui.label(RichText::new("Start").small().color(pal.text_muted));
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

        ui.label(RichText::new("Div").small().color(pal.text_muted));
        let div_label = DIVISIONS
            .iter()
            .find(|(_, d)| (*d - step_div).abs() < 1e-4)
            .map(|(l, _)| *l)
            .unwrap_or("Custom");
        egui::ComboBox::from_id_source("step_div_combo")
            .selected_text(div_label)
            .width(64.0)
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

        ui.label(RichText::new("Steps").small().color(pal.text_muted));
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
        ui.menu_button("Len v", |ui| {
            for len in [5usize, 7, 9, 12, 16, 24, 32] {
                if ui
                    .selectable_label(num_steps == len, format!("{len} steps"))
                    .clicked()
                {
                    session.apply(Command::ResizeClipSteps {
                        track_id,
                        clip_idx,
                        num_steps: len,
                    });
                    ui.close_menu();
                }
            }
        });

        ui.separator();
        if ui
            .button("Loop")
            .on_hover_text("Set transport loop to this clip")
            .clicked()
        {
            let clip_end = start_beat + (num_steps as f64 * step_div.max(0.0625)).max(0.25);
            session.apply(Command::SetLoopRange {
                start: start_beat,
                end: clip_end,
            });
            session.apply(Command::SetLoopEnabled(true));
        }
        if ui
            .add(
                egui::DragValue::new(&mut swing_pct)
                    .range(-50.0..=50.0)
                    .speed(1.0)
                    .fixed_decimals(0)
                    .prefix("Sw ")
                    .suffix("%"),
            )
            .on_hover_text("Clip groove swing on off-steps (-50%..+50%)")
            .changed()
        {
            session.apply(Command::SetClipSwing {
                track_id,
                clip_idx,
                swing: swing_pct / 100.0,
            });
        }
        if ui
            .add(
                egui::DragValue::new(&mut fade_in)
                    .range(0.0..=8.0)
                    .speed(0.05)
                    .prefix("FI ")
                    .fixed_decimals(2),
            )
            .on_hover_text("Clip fade-in length (beats)")
            .changed()
            || ui
                .add(
                    egui::DragValue::new(&mut fade_out)
                        .range(0.0..=8.0)
                        .speed(0.05)
                        .prefix("FO ")
                        .fixed_decimals(2),
                )
                .on_hover_text("Clip fade-out length (beats)")
                .changed()
            || ui
                .toggle_value(&mut is_reversed, "Rev")
                .on_hover_text("Reverse clip playback order")
                .changed()
        {
            session.apply(Command::SetClipFx {
                track_id,
                clip_idx,
                fade_in,
                fade_out,
                is_reversed,
            });
        }
        let str_resp = ui
            .add(
                egui::DragValue::new(&mut time_stretch)
                    .range(0.25..=4.0)
                    .speed(0.05)
                    .fixed_decimals(2)
                    .prefix("Str ")
                    .suffix("×"),
            )
            .on_hover_text("Non-destructive clip time stretch (0.5× = double-time, 2.0× = half-time, double-click resets)");
        if str_resp.double_clicked() {
            session.apply(Command::SetClipTimeStretch {
                track_id,
                clip_idx,
                time_stretch: 1.0,
            });
        } else if str_resp.changed() {
            session.apply(Command::SetClipTimeStretch {
                track_id,
                clip_idx,
                time_stretch,
            });
        }
        let cg_resp = ui
            .add(
                egui::DragValue::new(&mut clip_gain)
                    .range(0.0..=2.0)
                    .speed(0.02)
                    .fixed_decimals(2)
                    .prefix("G "),
            )
            .on_hover_text("Non-destructive clip velocity multiplier (double-click resets to 1.0)");
        let cp_resp = ui
            .add(
                egui::DragValue::new(&mut clip_pitch)
                    .range(-24.0..=24.0)
                    .speed(0.25)
                    .fixed_decimals(1)
                    .prefix("Pt ")
                    .suffix("st"),
            )
            .on_hover_text("Non-destructive clip pitch offset in semitones (double-click resets to 0)");
        if cg_resp.double_clicked() {
            session.apply(Command::SetClipGainAndPitch {
                track_id,
                clip_idx,
                gain: 1.0,
                pitch_offset: clip_pitch,
            });
        } else if cp_resp.double_clicked() {
            session.apply(Command::SetClipGainAndPitch {
                track_id,
                clip_idx,
                gain: clip_gain,
                pitch_offset: 0.0,
            });
        } else if cg_resp.changed() || cp_resp.changed() {
            session.apply(Command::SetClipGainAndPitch {
                track_id,
                clip_idx,
                gain: clip_gain,
                pitch_offset: clip_pitch,
            });
        }
        let ts_resp = ui
            .add(
                egui::DragValue::new(&mut trim_start)
                    .range(0.0..=64.0)
                    .speed(0.25)
                    .fixed_decimals(2)
                    .prefix("TS "),
            )
            .on_hover_text("Non-destructive clip trim start (beats, double-click resets)");
        let te_resp = ui
            .add(
                egui::DragValue::new(&mut trim_end)
                    .range(0.0..=64.0)
                    .speed(0.25)
                    .fixed_decimals(2)
                    .prefix("TE "),
            )
            .on_hover_text("Non-destructive clip trim end (beats, 0 = full length, double-click resets)");
        if ts_resp.double_clicked() {
            session.apply(Command::SetClipTrim {
                track_id,
                clip_idx,
                trim_start: 0.0,
                trim_end,
            });
        } else if te_resp.double_clicked() {
            session.apply(Command::SetClipTrim {
                track_id,
                clip_idx,
                trim_start,
                trim_end: 0.0,
            });
        } else if ts_resp.changed() || te_resp.changed() {
            session.apply(Command::SetClipTrim {
                track_id,
                clip_idx,
                trim_start,
                trim_end,
            });
        }
    });

    // Harmony, tuning & 1-click pattern tools
    let track_ref = &session.project.tracks[t_idx];
    let mut root_note = track_ref.root_note;
    let mut scale_type = track_ref.scale_type.clone();
    let mut scale_lock = track_ref.scale_lock;
    let mut follow_chords = track_ref.follow_chord_track;
    let mut transpose = track_ref.midi_transpose;
    let edo_opt = track_ref.tuning_edo;
    let scl_opt = track_ref.tuning_scl_path.clone();
    let root_hz_opt = track_ref.tuning_root_hz;

    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Key").small().color(pal.text_muted));
        egui::ComboBox::from_id_source("seq_key_root")
            .selected_text(catalog::NOTE_NAMES[(root_note % 12) as usize])
            .width(48.0)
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
            .width(92.0)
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
                scale_type: scale_type.clone(),
                scale_lock,
            });
        }
        if ui
            .small_button("All")
            .on_hover_text("Apply this root, scale & lock to all instrument/audio tracks")
            .clicked()
        {
            session.apply(Command::ApplyHarmonyToAllTracks {
                root_note,
                scale_type: scale_type.clone(),
                scale_lock,
            });
        }
        if ui
            .checkbox(&mut follow_chords, "Chords")
            .on_hover_text("Transpose notes to follow Timeline chord track")
            .changed()
        {
            session.apply(Command::SetTrackFollowChords {
                track_id,
                follow: follow_chords,
            });
        }
        if ui
            .add(
                egui::DragValue::new(&mut transpose)
                    .range(-24..=24)
                    .prefix("Tr ")
                    .suffix(" st"),
            )
            .on_hover_text("Track MIDI transpose (semitones)")
            .changed()
        {
            session.apply(Command::SetTrackTranspose {
                track_id,
                semitones: transpose,
            });
        }

        ui.label(RichText::new("Tuning").small().color(pal.text_muted));
        let tuning_label = catalog::active_track_tuning_label(
            edo_opt,
            scl_opt.as_deref(),
            session.project.tuning_file.as_deref(),
        );
        egui::ComboBox::from_id_source("seq_tuning")
            .selected_text(tuning_label)
            .width(96.0)
            .show_ui(ui, |ui| {
                for tc in catalog::TUNING_CHOICES {
                    let active = edo_opt == tc.edo && scl_opt.as_deref() == tc.scl_preset;
                    if ui.selectable_label(active, tc.label).clicked() {
                        session.apply(Command::SetTrackTuningPreset {
                            track_id,
                            edo: tc.edo,
                            scl_path: tc.scl_preset.map(|s| s.to_string()),
                            root_hz: root_hz_opt,
                        });
                    }
                }
                ui.separator();
                if ui.button("Load Track .scl...").clicked() {
                    if let Some(p) = crate::file_dialog::open_scl_file() {
                        session.apply(Command::SetTrackTuningPreset {
                            track_id,
                            edo: None,
                            scl_path: Some(p.to_string_lossy().to_string()),
                            root_hz: root_hz_opt,
                        });
                    }
                    ui.close_menu();
                }
                if ui.button("Load Project .scl...").clicked() {
                    if let Some(p) = crate::file_dialog::open_scl_file() {
                        session.apply(Command::SetProjectTuningFile(Some(
                            p.to_string_lossy().to_string(),
                        )));
                    }
                    ui.close_menu();
                }
                if session.project.tuning_file.is_some()
                    && ui.button("Clear Project .scl").clicked()
                {
                    session.apply(Command::SetProjectTuningFile(None));
                    ui.close_menu();
                }
            });
        let mut fine = session.project.tracks[t_idx].fine_tune_cents;
        let fine_resp = ui
            .add(
                egui::DragValue::new(&mut fine)
                    .range(-100.0..=100.0)
                    .speed(0.5)
                    .fixed_decimals(1)
                    .suffix(" c"),
            )
            .on_hover_text("Track fine tune (cents; double-click to reset)");
        if fine_resp.double_clicked() {
            session.apply(Command::SetTrackFineTuneCents {
                track_id,
                cents: 0.0,
            });
        } else if fine_resp.changed() {
            session.apply(Command::SetTrackFineTuneCents {
                track_id,
                cents: fine,
            });
        }

        ui.separator();
        ui.menu_button("Fill v", |ui| {
            for &preset in PatternPreset::ALL {
                if ui.button(preset.label()).clicked() {
                    session.apply(Command::GeneratePattern {
                        track_id,
                        clip_idx,
                        preset,
                    });
                    ui.close_menu();
                }
            }
        });
        ui.menu_button("Euclid v", |ui| {
            let cur_len = session::track_clip(&session.project.tracks[t_idx], clip_idx)
                .map(|c| c.steps.len())
                .unwrap_or(16);
            for &pulses in &[3usize, 4, 5, 7, 9, 11, 13] {
                if pulses > cur_len {
                    continue;
                }
                ui.menu_button(format!("{pulses} / {cur_len}"), |ui| {
                    for rot in 0isize..=3 {
                        if ui.button(format!("Rotate +{rot}")).clicked() {
                            session.apply(Command::GenerateEuclidean {
                                track_id,
                                clip_idx,
                                pulses,
                                rotation: rot,
                            });
                            ui.close_menu();
                        }
                    }
                });
            }
        });
        ui.menu_button("Gen v", |ui| {
            use crate::command::GenerativeAlgo;
            if ui
                .button("Markov2 Mutate")
                .on_hover_text("2nd-order Markov melody mutation (matches summon generate-pattern)")
                .clicked()
            {
                *params.rng_seed = params
                    .rng_seed
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                session.apply(Command::GenerateClipPattern {
                    track_id,
                    clip_idx,
                    algo: GenerativeAlgo::Markov2,
                    seed: *params.rng_seed,
                });
                ui.close_menu();
            }
            if ui
                .button("Generate Melody (ONNX)")
                .on_hover_text(
                    "Neural melody generator from seed notes (matches summon generate-melody)",
                )
                .clicked()
            {
                *params.rng_seed = params
                    .rng_seed
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                session.apply(Command::GenerateClipPattern {
                    track_id,
                    clip_idx,
                    algo: GenerativeAlgo::OnnxMelody,
                    seed: *params.rng_seed,
                });
                ui.close_menu();
            }
            ui.separator();
            for (rule, label) in [
                (30u8, "CA Rule 30 (chaotic)"),
                (90u8, "CA Rule 90 (fractal)"),
                (110u8, "CA Rule 110 (complex)"),
            ] {
                if ui.button(label).clicked() {
                    session.apply(Command::GenerateClipPattern {
                        track_id,
                        clip_idx,
                        algo: GenerativeAlgo::CellularAutomata {
                            rule,
                            generations: 4,
                        },
                        seed: *params.rng_seed,
                    });
                    ui.close_menu();
                }
            }
        });
        if ui
            .small_button("Dice")
            .on_hover_text("Generate deterministic in-scale variation")
            .clicked()
        {
            *params.rng_seed = params
                .rng_seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            session.apply(Command::RandomizeClip {
                track_id,
                clip_idx,
                seed: *params.rng_seed,
            });
        }
        if ui
            .small_button("Copy")
            .on_hover_text("Copy clip steps to clipboard")
            .clicked()
        {
            if let Some(c) = session::track_clip(&session.project.tracks[t_idx], clip_idx) {
                *params.clip_clipboard = Some(c.steps.clone());
            }
        }
        if let Some(ref saved) = *params.clip_clipboard {
            if ui
                .small_button("Paste")
                .on_hover_text("Replace clip steps from clipboard")
                .clicked()
            {
                let steps = saved.clone();
                session.apply(Command::PasteClipSteps {
                    track_id,
                    clip_idx,
                    steps,
                });
            }
        }
        if ui
            .small_button("<")
            .on_hover_text("Rotate steps left")
            .clicked()
        {
            session.apply(Command::RotateClipSteps {
                track_id,
                clip_idx,
                delta: -1,
            });
        }
        if ui
            .small_button(">")
            .on_hover_text("Rotate steps right")
            .clicked()
        {
            session.apply(Command::RotateClipSteps {
                track_id,
                clip_idx,
                delta: 1,
            });
        }
        if ui
            .small_button("-Oct")
            .on_hover_text("Transpose down 1 octave")
            .clicked()
        {
            session.apply(Command::TransposeClip {
                track_id,
                clip_idx,
                semitones: -12,
            });
        }
        if ui
            .small_button("+Oct")
            .on_hover_text("Transpose up 1 octave")
            .clicked()
        {
            session.apply(Command::TransposeClip {
                track_id,
                clip_idx,
                semitones: 12,
            });
        }
        if ui
            .small_button("-1°")
            .on_hover_text("Transpose down 1 scale degree (diatonic)")
            .clicked()
        {
            session.apply(Command::TransposeClipDiatonic {
                track_id,
                clip_idx,
                degrees: -1,
            });
        }
        if ui
            .small_button("+1°")
            .on_hover_text("Transpose up 1 scale degree (diatonic)")
            .clicked()
        {
            session.apply(Command::TransposeClipDiatonic {
                track_id,
                clip_idx,
                degrees: 1,
            });
        }
        let cur_steps = session::track_clip(&session.project.tracks[t_idx], clip_idx)
            .map(|c| c.steps.len())
            .unwrap_or(0);
        if ui
            .add_enabled(cur_steps < 64, egui::Button::new("×2").small())
            .on_hover_text("Double clip length (duplicate bar for variation)")
            .clicked()
        {
            session.apply(Command::DoubleClip { track_id, clip_idx });
        }
        if ui
            .add_enabled(cur_steps >= 2, egui::Button::new("Split").small())
            .on_hover_text("Split clip into two adjacent halves")
            .clicked()
        {
            session.apply(Command::SplitClip { track_id, clip_idx });
        }
        if ui
            .small_button("Dup >")
            .on_hover_text("Duplicate clip onto the next bar")
            .clicked()
        {
            session.apply(Command::DuplicateClipToNextBar { track_id, clip_idx });
        }
        if ui
            .small_button("Rev")
            .on_hover_text("Reverse step order")
            .clicked()
        {
            session.apply(Command::ReverseClip { track_id, clip_idx });
        }
        if ui
            .small_button("Inv")
            .on_hover_text("Invert melody pitches around clip center")
            .clicked()
        {
            session.apply(Command::InvertClipPitch { track_id, clip_idx });
        }
        if ui
            .small_button("Hum")
            .on_hover_text("Humanize velocity & micro-timing on active steps")
            .clicked()
        {
            *params.rng_seed = params.rng_seed.wrapping_add(1);
            session.apply(Command::HumanizeClip {
                track_id,
                clip_idx,
                seed: *params.rng_seed,
            });
        }
        let has_muted_steps = session::track_clip(&session.project.tracks[t_idx], clip_idx)
            .is_some_and(|c| c.steps.iter().any(|s| s.muted));
        if has_muted_steps
            && ui
                .add(
                    egui::Button::new(RichText::new("Unmute").small().color(pal.on_accent))
                        .fill(pal.mute_amber),
                )
                .on_hover_text("Unmute all muted steps in this clip")
                .clicked()
        {
            session.apply(Command::UnmuteAllClipSteps { track_id, clip_idx });
        }
        if ui
            .small_button("Clear")
            .on_hover_text("Clear all active steps")
            .clicked()
        {
            session.apply(Command::ClearClipSteps { track_id, clip_idx });
        }
        if *params.edit_mode == SeqEditMode::StepGrid {
            ui.toggle_value(params.show_step_expr, "Expr")
                .on_hover_text("Show probability, ratchet, micro-shift & P-lock rows");
        }
    });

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

    match *params.edit_mode {
        SeqEditMode::StepGrid => step_grid::show(
            ui,
            session,
            step_grid::StepGridCtx {
                track_id,
                clip_idx,
                clip_snapshot: &clip_snapshot,
                track_color: t_col,
                playhead_step,
                paint_state: params.paint_state,
                show_expr: *params.show_step_expr,
                plock_param: params.plock_param,
                audition_note: params.audition_note,
            },
        ),
        SeqEditMode::PianoRoll => {
            let track_instrument_kind = session.project.tracks[t_idx]
                .nodes
                .first()
                .map(|n| n.kind.clone());
            piano_roll::show(
                ui,
                session,
                PianoRollCtx {
                    track_id,
                    clip_idx,
                    clip: &clip_snapshot,
                    track_color: t_col,
                    track_instrument_kind: track_instrument_kind.as_deref(),
                    root_note,
                    scale_type: &scale_type,
                    playhead_step,
                    base_octave: params.piano_roll_octave,
                    scale_fold: params.piano_roll_fold,
                    paint_state: params.paint_state,
                    audition_note: params.audition_note,
                },
            );
        }
        SeqEditMode::Automation => automation_view::show(
            ui,
            session,
            AutoViewState {
                track_id,
                track_color: t_col,
                target_key: params.auto_target_key,
                curve_shape: params.auto_curve,
                current_beat: params.current_beat,
            },
        ),
    }
}

fn add_new_clip_and_select(
    session: &mut Session,
    track_idx: usize,
    track_id: u64,
    selected_clip_idx: &mut usize,
) -> usize {
    let start_beat = session.project.tracks[track_idx]
        .all_sequences()
        .into_iter()
        .map(|seq| seq.start_beat + seq.steps.len() as f64 * seq.step_division.max(0.0625))
        .fold(0.0_f64, f64::max);
    if session.apply(Command::AddClip {
        track_id,
        start_beat,
        steps: 16,
        step_division: 0.25,
    }) {
        let new_count = session::track_clip_count(&session.project.tracks[track_idx]);
        *selected_clip_idx = new_count.saturating_sub(1);
    }
    *selected_clip_idx
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::starter_project;

    #[test]
    fn add_new_clip_places_after_existing_and_selects_new_clip() {
        let mut session = Session::new(starter_project(), None);
        let track_id = session.project.tracks[0].id;
        let initial_count = session::track_clip_count(&session.project.tracks[0]);
        assert!(initial_count >= 1);

        let expected_start = session.project.tracks[0]
            .all_sequences()
            .into_iter()
            .map(|seq| seq.start_beat + seq.steps.len() as f64 * seq.step_division.max(0.0625))
            .fold(0.0_f64, f64::max);

        let mut selected_clip_idx = 0;
        let new_idx = add_new_clip_and_select(&mut session, 0, track_id, &mut selected_clip_idx);
        assert_eq!(new_idx, initial_count);
        assert_eq!(selected_clip_idx, initial_count);
        assert_eq!(
            session::track_clip_count(&session.project.tracks[0]),
            initial_count + 1
        );
        let new_clip = session::track_clip(&session.project.tracks[0], new_idx).unwrap();
        assert!((new_clip.start_beat - expected_start).abs() < 1e-6);
        assert_eq!(new_clip.steps.len(), 16);
    }
}

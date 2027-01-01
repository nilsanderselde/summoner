// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Arrangement timeline panel with beat ruler, chord strip, and draggable clips.

use crate::catalog;
use crate::command::Command;
use crate::session::{self, Session};
use crate::theme;
use egui::{Color32, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui};

const CHORD_QUALITIES: &[&str] = &["Maj", "min", "min7", "dom7", "sus4"];
const MARKER_NAMES: &[&str] = &[
    "Intro",
    "Verse",
    "Pre-Chorus",
    "Chorus",
    "Bridge",
    "Drop",
    "Break",
    "Outro",
];

/// Ephemeral parameters for the timeline panel.
pub struct TimelineParams<'a> {
    pub selected_track_id: &'a mut Option<u64>,
    pub selected_clip_idx: &'a mut usize,
    pub px_per_beat: &'a mut f32,
    pub current_beat: f64,
    pub seek_beat: &'a mut Option<f64>,
}

/// Render the top arrangement timeline inside the Sequencer view.
pub fn show(ui: &mut Ui, session: &mut Session, params: &mut TimelineParams<'_>) {
    let pal = theme::palette(ui.ctx());
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("TIMELINE")
                .small()
                .strong()
                .color(pal.text_muted),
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
            if ui
                .small_button("+ Take")
                .on_hover_text("Create a new comping take pass lane on the selected track")
                .clicked()
            {
                let (sb, db) = default_take_window(session);
                session.apply(Command::CreateRecordTakePass {
                    track_id: tid,
                    name: None,
                    start_beat: sb,
                    duration_beats: db,
                    file_path: None,
                });
            }
        }
        ui.menu_button("+ Chord v", |ui| {
            let insert_beat = session
                .project
                .transport
                .chord_track
                .last()
                .map(|c| c.beat + c.duration_beats)
                .unwrap_or(0.0);
            let active_root = *params
                .selected_track_id
                .as_ref()
                .and_then(|id| session.project.tracks.iter().find(|t| t.id == *id))
                .map(|t| &t.root_note)
                .unwrap_or(&0);
            let bar_beats = catalog::beats_per_bar(&session.project.transport.time_signature);
            let (active_lbl, sug_root, sug_qual) =
                crate::session_timeline::suggest_next_harmony_chord(&session.project, active_root);
            let sug_name = catalog::NOTE_NAMES[sug_root as usize % 12];
            if ui
                .button(RichText::new(format!("Suggest Next: {sug_name} {sug_qual}")).strong())
                .on_hover_text(format!(
                    "Global Harmonic Bus cadence suggestion (active: {active_lbl}; matches summon harmony-suggest)"
                ))
                .clicked()
            {
                session.apply(Command::SuggestNextChord {
                    fallback_root: active_root,
                    duration_beats: bar_beats,
                });
                ui.close_menu();
            }
            ui.separator();
            ui.menu_button(RichText::new("Progressions >").strong(), |ui| {
                for prog in catalog::QUICK_CHORD_PROGRESSIONS {
                    if ui.button(prog.label).clicked() {
                        session.apply(Command::ApplyChordProgression {
                            root_note: active_root,
                            chords: prog
                                .chords
                                .iter()
                                .map(|(off, q)| (*off, (*q).to_string()))
                                .collect(),
                            bar_beats,
                        });
                        ui.close_menu();
                    }
                }
            });
            ui.menu_button(RichText::new("Voice-Led >").strong(), |ui| {
                for (style_id, label) in [
                    ("idm-modal", "IDM Modal"),
                    ("dark-techno", "Dark Techno"),
                    ("neo-soul", "Neo-Soul"),
                    ("cinematic-dorian", "Cinematic Dorian"),
                    ("bohlen-pierce-alien", "Bohlen-Pierce Alien"),
                ] {
                    if ui.button(label).clicked() {
                        let seed_id = egui::Id::new("tl_harmonize_seed");
                        let seed = ui
                            .data_mut(|d| d.get_temp::<u64>(seed_id))
                            .unwrap_or(42)
                            .wrapping_add(1);
                        ui.data_mut(|d| d.insert_temp(seed_id, seed));
                        session.apply(Command::HarmonizeTimeline {
                            style: style_id.to_string(),
                            tonic: active_root,
                            bars: 4,
                            seed,
                        });
                        ui.close_menu();
                    }
                }
            });
            if !session.project.transport.chord_track.is_empty()
                && ui.button("Clear Chord Track").clicked()
            {
                session.apply(Command::ClearChordTrack);
                ui.close_menu();
            }
            ui.separator();
            for (r_idx, r_name) in catalog::NOTE_NAMES.iter().enumerate() {
                ui.menu_button(
                    if r_idx as u8 == active_root {
                        RichText::new(*r_name).strong().color(pal.accent)
                    } else {
                        RichText::new(*r_name)
                    },
                    |ui| {
                        for &qual in CHORD_QUALITIES {
                            if ui.button(format!("{r_name} {qual}")).clicked() {
                                session.apply(Command::AddChordEvent {
                                    beat: insert_beat,
                                    duration_beats: 4.0,
                                    root_note: r_idx as u8,
                                    quality: qual.to_string(),
                                });
                                ui.close_menu();
                            }
                        }
                    },
                );
            }
        });
        ui.menu_button("+ Mark v", |ui| {
            let beat = (params.current_beat * 4.0).round() / 4.0;
            for &label in MARKER_NAMES {
                if ui.button(label).clicked() {
                    session.apply(Command::AddMarker {
                        name: label.to_string(),
                        beat,
                    });
                    ui.close_menu();
                }
            }
            ui.separator();
            if ui.button("Add Standard Form").clicked() {
                for (name, b) in [
                    ("Intro", 0.0),
                    ("Verse", 8.0),
                    ("Chorus", 24.0),
                    ("Bridge", 40.0),
                    ("Outro", 48.0),
                ] {
                    session.apply(Command::AddMarker {
                        name: name.to_string(),
                        beat: b,
                    });
                }
                ui.close_menu();
            }
            if !session.project.markers.is_empty() {
                ui.separator();
                if ui.button("Clear All Markers").clicked() {
                    session.apply(Command::ClearMarkers);
                    ui.close_menu();
                }
            }
        });
        ui.menu_button("+ Key v", |ui| {
            let beat = (params.current_beat * 4.0).round() / 4.0;
            const KEY_SCALES: &[&str] = &[
                "Major",
                "Minor",
                "Dorian",
                "Phrygian",
                "Lydian",
                "Mixolydian",
                "HarmonicMinor",
                "PentatonicMinor",
            ];
            let kps = session.project.transport.key_points.clone();
            if !kps.is_empty() {
                for (ki, kp) in kps.iter().enumerate() {
                    let rn = catalog::NOTE_NAMES[(kp.root_note % 12) as usize];
                    ui.horizontal(|ui| {
                        ui.label(format!("{:.1}b: {rn} {}", kp.beat, kp.scale_type));
                        if ui.small_button("×").clicked() {
                            session.apply(Command::RemoveKeyPoint { index: ki });
                        }
                    });
                }
                if ui.button("Clear All Keys").clicked() {
                    session.apply(Command::ClearKeyPoints);
                    ui.close_menu();
                }
                ui.separator();
            }
            for (r_idx, r_name) in catalog::NOTE_NAMES.iter().enumerate() {
                ui.menu_button(*r_name, |ui| {
                    for &sc in KEY_SCALES {
                        if ui.button(format!("{r_name} {sc}")).clicked() {
                            session.apply(Command::UpsertKeyPoint {
                                beat,
                                root_note: r_idx as u8,
                                scale_type: sc.to_string(),
                            });
                            ui.close_menu();
                        }
                    }
                });
            }
        });
        ui.menu_button("+ Tempo v", |ui| {
            let beat = (params.current_beat * 4.0).round() / 4.0;
            let cur_bpm = session.project.transport.bpm;
            let tps = session.project.transport.tempo_points.clone();
            if !tps.is_empty() {
                for (ti, tp) in tps.iter().enumerate() {
                    let desc = if tp.curve.eq_ignore_ascii_case("ramp") {
                        format!(
                            "{:.1}b: {:.0}>{:.0} ({:.0}b)",
                            tp.beat,
                            tp.bpm,
                            tp.target_bpm.unwrap_or(tp.bpm),
                            tp.ramp_length_beats
                        )
                    } else {
                        format!("{:.1}b: {:.0} BPM", tp.beat, tp.bpm)
                    };
                    ui.horizontal(|ui| {
                        ui.label(desc);
                        if ui.small_button("×").clicked() {
                            session.apply(Command::RemoveTempoPoint { index: ti });
                        }
                    });
                }
                if ui.button("Clear Tempo Map").clicked() {
                    session.apply(Command::ClearTempoPoints);
                    ui.close_menu();
                }
                ui.separator();
            }
            let ramp_id = egui::Id::new("timeline_tempo_ramp_4b");
            let mut ramp_4b = ui
                .data_mut(|d| d.get_temp::<bool>(ramp_id))
                .unwrap_or(false);
            ui.checkbox(&mut ramp_4b, "Ramp 4b");
            ui.data_mut(|d| d.insert_temp(ramp_id, ramp_4b));
            let ramp_len = if ramp_4b { 4.0 } else { 0.0 };
            let custom_bpm_id = egui::Id::new("timeline_custom_bpm");
            let custom_ramp_id = egui::Id::new("timeline_custom_ramp_beats");
            let mut custom_bpm = ui
                .data_mut(|d| d.get_temp::<f64>(custom_bpm_id))
                .unwrap_or(cur_bpm);
            let mut custom_ramp = ui
                .data_mut(|d| d.get_temp::<f64>(custom_ramp_id))
                .unwrap_or(ramp_len);
            ui.horizontal(|ui| {
                ui.add(
                    egui::DragValue::new(&mut custom_bpm)
                        .range(20.0..=300.0)
                        .speed(1.0)
                        .suffix(" BPM"),
                );
                ui.add(
                    egui::DragValue::new(&mut custom_ramp)
                        .range(0.0..=32.0)
                        .speed(0.5)
                        .prefix("Ramp ")
                        .suffix("b"),
                );
                if ui.small_button("Add").clicked() {
                    session.apply(Command::UpsertTempoPoint {
                        beat,
                        bpm: custom_bpm,
                        ramp_length_beats: custom_ramp,
                    });
                    ui.close_menu();
                }
            });
            ui.data_mut(|d| {
                d.insert_temp(custom_bpm_id, custom_bpm);
                d.insert_temp(custom_ramp_id, custom_ramp);
            });
            ui.separator();
            for preset_bpm in [90.0, 110.0, 120.0, 128.0, 140.0, 160.0, 174.0] {
                if ui.button(format!("{preset_bpm:.0} BPM")).clicked() {
                    session.apply(Command::UpsertTempoPoint {
                        beat,
                        bpm: preset_bpm,
                        ramp_length_beats: ramp_len,
                    });
                    ui.close_menu();
                }
            }
            ui.separator();
            if ui.button("Half-time").clicked() {
                session.apply(Command::UpsertTempoPoint {
                    beat,
                    bpm: (cur_bpm * 0.5).clamp(20.0, 300.0),
                    ramp_length_beats: ramp_len,
                });
                ui.close_menu();
            }
            if ui.button("Double-time").clicked() {
                session.apply(Command::UpsertTempoPoint {
                    beat,
                    bpm: (cur_bpm * 2.0).clamp(20.0, 300.0),
                    ramp_length_beats: ramp_len,
                });
                ui.close_menu();
            }
        });
        ui.menu_button("+ Meter v", |ui| {
            let beat = (params.current_beat * 4.0).round() / 4.0;
            let mps = session.project.transport.meter_points.clone();
            if !mps.is_empty() {
                for (mi, mp) in mps.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(format!(
                            "{:.1}b: {}/{}",
                            mp.beat, mp.numerator, mp.denominator
                        ));
                        if ui.small_button("×").clicked() {
                            session.apply(Command::RemoveMeterPoint { index: mi });
                        }
                    });
                }
                if ui.button("Clear Meter Map").clicked() {
                    session.apply(Command::ClearMeterPoints);
                    ui.close_menu();
                }
                ui.separator();
            }
            for (num, den) in [(3, 4), (4, 4), (5, 4), (6, 8), (7, 8), (9, 8), (11, 8)] {
                if ui.button(format!("{num}/{den}")).clicked() {
                    session.apply(Command::UpsertMeterPoint {
                        beat,
                        numerator: num,
                        denominator: den,
                    });
                    ui.close_menu();
                }
            }
        });
        let mut rm_meter: Option<usize> = None;
        for (mi, mp) in session
            .project
            .transport
            .meter_points
            .iter()
            .take(4)
            .enumerate()
        {
            let resp = ui
                .small_button(
                    RichText::new(format!("{}/{}", mp.numerator, mp.denominator))
                        .small()
                        .color(pal.text),
                )
                .on_hover_text(format!(
                    "Meter at beat {:.1} — click: jump • right-click: remove",
                    mp.beat
                ));
            if resp.secondary_clicked() {
                rm_meter = Some(mi);
            } else if resp.clicked() {
                *params.seek_beat = Some(mp.beat);
            }
        }
        if let Some(mi) = rm_meter {
            session.apply(Command::RemoveMeterPoint { index: mi });
        }
        let mut rm_key: Option<usize> = None;
        for (ki, kp) in session
            .project
            .transport
            .key_points
            .iter()
            .take(4)
            .enumerate()
        {
            let rn = catalog::NOTE_NAMES[(kp.root_note % 12) as usize];
            let resp = ui
                .small_button(
                    RichText::new(format!("{rn} {}", kp.scale_type))
                        .small()
                        .color(pal.accent),
                )
                .on_hover_text(format!(
                    "Key at beat {:.1} — click: jump • right-click: remove",
                    kp.beat
                ));
            if resp.secondary_clicked() {
                rm_key = Some(ki);
            } else if resp.clicked() {
                *params.seek_beat = Some(kp.beat);
            }
        }
        if let Some(ki) = rm_key {
            session.apply(Command::RemoveKeyPoint { index: ki });
        }
        let mut rm_tempo: Option<usize> = None;
        for (ti, tp) in session
            .project
            .transport
            .tempo_points
            .iter()
            .take(4)
            .enumerate()
        {
            let lbl = if tp.curve.eq_ignore_ascii_case("ramp") {
                format!(">{:.0}", tp.target_bpm.unwrap_or(tp.bpm))
            } else {
                format!("{:.0}", tp.bpm)
            };
            let resp = ui
                .small_button(
                    RichText::new(format!("{lbl}bpm"))
                        .small()
                        .color(pal.play_green),
                )
                .on_hover_text(format!(
                    "Tempo at beat {:.1} — click: jump • right-click: remove",
                    tp.beat
                ));
            if resp.secondary_clicked() {
                rm_tempo = Some(ti);
            } else if resp.clicked() {
                *params.seek_beat = Some(tp.beat);
            }
        }
        if let Some(ti) = rm_tempo {
            session.apply(Command::RemoveTempoPoint { index: ti });
        }
        ui.separator();
        ui.label(RichText::new("Zoom").small().color(pal.text_muted));
        ui.add(egui::Slider::new(params.px_per_beat, 24.0..=120.0).show_value(false));
        if ui
            .small_button("Fit")
            .on_hover_text("Fit full song width into timeline view")
            .clicked()
        {
            let tb = session.total_beats().max(16.0);
            let avail_w = ui.available_width().max(320.0);
            *params.px_per_beat = (avail_w / (tb + 2.0) as f32).clamp(24.0, 120.0);
        }
        if session.project.loop_enabled {
            ui.separator();
            ui.label(RichText::new("Loop").small().color(pal.text_muted));
            let mut start = session.project.loop_start_beat;
            let mut end = session.project.loop_end_beat;
            let s_resp = ui
                .add(
                    egui::DragValue::new(&mut start)
                        .range(0.0..=(end - 0.5).max(0.0))
                        .speed(0.5)
                        .prefix("S ")
                        .suffix("b"),
                )
                .on_hover_text("Loop start beat");
            let e_resp = ui
                .add(
                    egui::DragValue::new(&mut end)
                        .range((start + 0.5)..=256.0)
                        .speed(0.5)
                        .prefix("E ")
                        .suffix("b"),
                )
                .on_hover_text("Loop end beat");
            if s_resp.changed() || e_resp.changed() {
                session.apply(Command::SetLoopRange { start, end });
            }
        }
        let punch_active =
            session.project.punch_in_beat.is_some() || session.project.punch_out_beat.is_some();
        let punch_btn = egui::Button::new(RichText::new("Punch").small().color(if punch_active {
            pal.on_accent
        } else {
            pal.text_muted
        }))
        .fill(if punch_active {
            Color32::from_rgb(0xef, 0x44, 0x44)
        } else {
            pal.surface
        });
        if ui
            .add(punch_btn)
            .on_hover_text("Toggle Punch In/Out recording bracket range")
            .clicked()
        {
            if punch_active {
                session.apply(Command::SetPunchRange {
                    punch_in: None,
                    punch_out: None,
                });
            } else {
                let (pi, po) = if session.project.loop_enabled {
                    (
                        session.project.loop_start_beat,
                        session
                            .project
                            .loop_end_beat
                            .max(session.project.loop_start_beat + 0.5),
                    )
                } else {
                    (0.0, 4.0)
                };
                session.apply(Command::SetPunchRange {
                    punch_in: Some(pi),
                    punch_out: Some(po),
                });
            }
        }
        let comp_mode = session.project.loop_record_comp;
        let rec_mode_lbl = if comp_mode {
            "LoopRec: Comp"
        } else {
            "LoopRec: Overdub"
        };
        let rec_btn = egui::Button::new(RichText::new(rec_mode_lbl).small().color(if comp_mode {
            pal.on_accent
        } else {
            pal.text_muted
        }))
        .fill(if comp_mode {
            pal.play_green
        } else {
            pal.surface
        });
        if ui
            .add(rec_btn)
            .on_hover_text("Switch loop recording between Overdub and new Comp Take lane per pass")
            .clicked()
        {
            session.apply(Command::SetLoopRecordComp(!comp_mode));
        }
    });

    crate::timeline_markers::show_section_nav(ui, session, params.current_beat, params.seek_beat);

    const TRACK_HDR_W: f32 = 104.0;
    let total_beats = session.total_beats().max(16.0);
    let px = *params.px_per_beat;
    let width = (TRACK_HDR_W + (total_beats + 4.0) as f32 * px).max(ui.available_width());
    let row_h = 34.0;
    let ruler_h = 24.0;
    let chord_h = 22.0;
    let mut pending_move: Option<(u64, usize, f64, f64)> = None;
    let mut pending_audio_move: Option<(u64, usize, f64, f64)> = None;
    let mut pending_audio_mute: Option<(u64, usize, f32, f64, f64, bool, bool)> = None;
    let mut pending_toggle_mute: Option<u64> = None;
    let mut pending_toggle_solo: Option<u64> = None;
    let mut pending_remove_chord: Option<usize> = None;
    let mut pending_remove_marker: Option<usize> = None;
    let mut pending_move_marker: Option<(usize, f64)> = None;
    let mut pending_tm = crate::timeline_markers::TempoMeterPending::default();
    let mut pending_punch: Option<(Option<f64>, Option<f64>)> = None;

    egui::ScrollArea::both()
        .id_source("timeline_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Beat ruler (click/drag to seek)
            let (ruler_rect, ruler_resp) =
                ui.allocate_exact_size(egui::vec2(width, ruler_h), Sense::click_and_drag());
            let ruler_grid_left = ruler_rect.left() + TRACK_HDR_W;
            let p = ui.painter();
            p.rect_filled(ruler_rect, Rounding::same(2.0), pal.bg);
            p.text(
                Pos2::new(ruler_rect.left() + 8.0, ruler_rect.center().y),
                egui::Align2::LEFT_CENTER,
                "TRACK",
                egui::FontId::monospace(9.5),
                pal.text_muted,
            );
            p.line_segment(
                [
                    Pos2::new(ruler_grid_left, ruler_rect.top()),
                    Pos2::new(ruler_grid_left, ruler_rect.bottom()),
                ],
                Stroke::new(1.0_f32, pal.border),
            );

            if session.project.loop_enabled {
                let lx0 = ruler_grid_left + session.project.loop_start_beat as f32 * px;
                let lx1 = ruler_grid_left + session.project.loop_end_beat as f32 * px;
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
                    Stroke::new(2.0_f32, pal.accent),
                );
            }

            let bpb = catalog::beats_per_bar(&session.project.transport.time_signature).max(0.5);
            let beats_int = (total_beats + bpb).ceil() as usize;
            let bar_step = bpb.round().max(1.0) as usize;
            for b in 0..=beats_int {
                let x = ruler_grid_left + b as f32 * px;
                let is_bar = b % bar_step == 0;
                let tick_h = if is_bar { ruler_h } else { 8.0 };
                p.line_segment(
                    [
                        Pos2::new(x, ruler_rect.bottom() - tick_h),
                        Pos2::new(x, ruler_rect.bottom()),
                    ],
                    Stroke::new(1.0_f32, if is_bar { pal.border } else { pal.surface }),
                );
                if is_bar {
                    p.text(
                        Pos2::new(x + 4.0, ruler_rect.top() + 3.0),
                        egui::Align2::LEFT_TOP,
                        format!("{}", (b / bar_step) + 1),
                        egui::FontId::monospace(11.0),
                        pal.text_muted,
                    );
                }
            }

            if (ruler_resp.clicked() || ruler_resp.dragged()) && px > 0.0 {
                if let Some(pos) = ruler_resp.interact_pointer_pos() {
                    if pos.x >= ruler_grid_left {
                        let beat = ((pos.x - ruler_grid_left) / px).max(0.0) as f64;
                        *params.seek_beat = Some((beat * 4.0).round() / 4.0);
                    }
                }
            }

            // Draggable, color-coded section markers along the ruler
            for (mi, marker) in session.project.markers.iter().enumerate() {
                let mx = ruler_grid_left + marker.beat as f32 * px;
                let mcol = crate::timeline_markers::marker_color(&marker.name, &pal);
                let tag_rect = Rect::from_min_size(
                    Pos2::new(mx, ruler_rect.top() + 1.0),
                    egui::vec2((marker.name.len() as f32 * 6.5 + 10.0).max(34.0), 15.0),
                );
                let p = ui.painter();
                p.line_segment(
                    [
                        Pos2::new(mx, ruler_rect.top()),
                        Pos2::new(mx, ruler_rect.bottom()),
                    ],
                    Stroke::new(1.5_f32, mcol),
                );
                p.rect_filled(tag_rect, Rounding::same(2.0), mcol);
                p.text(
                    tag_rect.left_center() + egui::vec2(4.0, 0.0),
                    egui::Align2::LEFT_CENTER,
                    &marker.name,
                    egui::FontId::proportional(9.5),
                    pal.on_accent,
                );
                let m_resp = ui
                    .interact(
                        tag_rect,
                        egui::Id::new(("tl_marker", mi)),
                        Sense::click_and_drag(),
                    )
                    .on_hover_text(format!(
                        "{} @ {:.1}b — Click: jump • Drag: move • Right-click: remove",
                        marker.name, marker.beat
                    ));
                if m_resp.secondary_clicked() {
                    pending_remove_marker = Some(mi);
                } else if m_resp.dragged() && px > 0.0 {
                    if let Some(pos) = m_resp.interact_pointer_pos() {
                        let new_b = (((pos.x - ruler_grid_left) / px).max(0.0) as f64 * 2.0)
                            .round()
                            / 2.0;
                        if (new_b - marker.beat).abs() >= 0.49 {
                            pending_move_marker = Some((mi, new_b));
                        }
                    }
                } else if m_resp.clicked() {
                    *params.seek_beat = Some(marker.beat);
                }
            }

            // Punch In / Out range bar on the ruler with draggable brackets
            let punch_window =
                if session.project.punch_in_beat.is_some() || session.project.punch_out_beat.is_some()
                {
                    let pi = session.project.punch_in_beat.unwrap_or(0.0);
                    let po = session.project.punch_out_beat.unwrap_or(total_beats).max(pi + 0.25);
                    Some((pi, po))
                } else {
                    None
                };
            if let Some((pi, po)) = punch_window {
                let px0 = ruler_grid_left + pi as f32 * px;
                let px1 = ruler_grid_left + po as f32 * px;
                let punch_col = Color32::from_rgb(0xef, 0x44, 0x44);
                let prect = Rect::from_min_max(
                    Pos2::new(px0, ruler_rect.bottom() - 5.0),
                    Pos2::new(px1, ruler_rect.bottom()),
                );
                let p = ui.painter();
                p.rect_filled(
                    prect,
                    Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(0xef, 0x44, 0x44, 0x90),
                );
                p.line_segment(
                    [
                        Pos2::new(px0, ruler_rect.top()),
                        Pos2::new(px0, ruler_rect.bottom()),
                    ],
                    Stroke::new(2.0_f32, punch_col),
                );
                p.line_segment(
                    [
                        Pos2::new(px1, ruler_rect.top()),
                        Pos2::new(px1, ruler_rect.bottom()),
                    ],
                    Stroke::new(2.0_f32, punch_col),
                );
                let in_rect = Rect::from_min_size(
                    Pos2::new(px0 - 5.0, ruler_rect.top()),
                    egui::vec2(10.0, ruler_h),
                );
                let out_rect = Rect::from_min_size(
                    Pos2::new(px1 - 5.0, ruler_rect.top()),
                    egui::vec2(10.0, ruler_h),
                );
                p.rect_filled(in_rect, Rounding::same(2.0), punch_col);
                p.text(
                    in_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "[",
                    egui::FontId::monospace(10.0),
                    pal.on_accent,
                );
                p.rect_filled(out_rect, Rounding::same(2.0), punch_col);
                p.text(
                    out_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "]",
                    egui::FontId::monospace(10.0),
                    pal.on_accent,
                );
                let in_resp = ui
                    .interact(in_rect, egui::Id::new("tl_punch_in"), Sense::drag())
                    .on_hover_text(format!("Drag to move Punch In ({pi:.2}b)"));
                if in_resp.dragged() && px > 0.0 {
                    if let Some(pos) = in_resp.interact_pointer_pos() {
                        let beat = ((pos.x - ruler_grid_left) / px).max(0.0) as f64;
                        let snapped = ((beat * 4.0).round() / 4.0).min(po - 0.25).max(0.0);
                        if (snapped - pi).abs() >= 0.01 {
                            pending_punch = Some((Some(snapped), Some(po)));
                        }
                    }
                }
                let out_resp = ui
                    .interact(out_rect, egui::Id::new("tl_punch_out"), Sense::drag())
                    .on_hover_text(format!("Drag to move Punch Out ({po:.2}b)"));
                if out_resp.dragged() && px > 0.0 {
                    if let Some(pos) = out_resp.interact_pointer_pos() {
                        let beat = ((pos.x - ruler_grid_left) / px).max(0.0) as f64;
                        let snapped = ((beat * 4.0).round() / 4.0).max(pi + 0.25);
                        if (snapped - po).abs() >= 0.01 {
                            pending_punch = Some((Some(pi), Some(snapped)));
                        }
                    }
                }
            }

            // Locators A / B flags on the ruler
            for (lbl, opt_beat) in [
                ("A", session.project.locator_a_beat),
                ("B", session.project.locator_b_beat),
            ] {
                if let Some(lb) = opt_beat {
                    let lx = ruler_grid_left + lb as f32 * px;
                    let frect = Rect::from_min_size(
                        Pos2::new(lx, ruler_rect.bottom() - 14.0),
                        egui::vec2(14.0, 13.0),
                    );
                    let p = ui.painter();
                    p.line_segment(
                        [
                            Pos2::new(lx, ruler_rect.top()),
                            Pos2::new(lx, ruler_rect.bottom()),
                        ],
                        Stroke::new(1.5_f32, pal.solo_cyan),
                    );
                    p.rect_filled(frect, Rounding::same(2.0), pal.solo_cyan);
                    p.text(
                        frect.center(),
                        egui::Align2::CENTER_CENTER,
                        lbl,
                        egui::FontId::monospace(9.0),
                        pal.on_accent,
                    );
                    if ui
                        .interact(frect, egui::Id::new(("tl_loc", lbl)), Sense::click())
                        .on_hover_text(format!("Jump to Locator {lbl} ({lb:.2}b)"))
                        .clicked()
                    {
                        *params.seek_beat = Some(lb);
                    }
                }
            }

            // Optional tempo-ramp & time-signature change strip
            pending_tm = crate::timeline_markers::show_tempo_meter_strip(
                ui,
                session,
                width,
                TRACK_HDR_W,
                total_beats,
                px,
                params.seek_beat,
            );

            // Optional Chord progression strip (visible when chords exist)
            if !session.project.transport.chord_track.is_empty() {
                let (chord_rect, _) =
                    ui.allocate_exact_size(egui::vec2(width, chord_h), Sense::hover());
                let chord_grid_left = chord_rect.left() + TRACK_HDR_W;
                let p = ui.painter();
                p.rect_filled(chord_rect, Rounding::ZERO, pal.surface);
                p.text(
                    Pos2::new(chord_rect.left() + 8.0, chord_rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    "CHORDS",
                    egui::FontId::monospace(9.0),
                    pal.text_muted,
                );
                for (ci, ch) in session.project.transport.chord_track.iter().enumerate() {
                    let x0 = chord_grid_left + ch.beat as f32 * px;
                    let w = (ch.duration_beats.max(0.5) as f32 * px - 2.0).max(20.0);
                    let crect = Rect::from_min_size(
                        Pos2::new(x0 + 1.0, chord_rect.top() + 2.0),
                        egui::vec2(w, chord_h - 4.0),
                    );
                    p.rect_filled(
                        crect,
                        Rounding::same(3.0),
                        Color32::from_rgba_unmultiplied(0xa7, 0x8b, 0xfa, 0x45),
                    );
                    p.rect_stroke(
                        crect,
                        Rounding::same(3.0),
                        Stroke::new(1.0_f32, Color32::from_rgb(0xa7, 0x8b, 0xfa)),
                    );
                    let label = format!(
                        "{} {}",
                        catalog::NOTE_NAMES[(ch.root_note % 12) as usize],
                        ch.quality
                    );
                    p.text(
                        crect.left_center() + egui::vec2(5.0, 0.0),
                        egui::Align2::LEFT_CENTER,
                        label,
                        egui::FontId::proportional(10.5),
                        pal.text,
                    );
                    let c_resp = ui
                        .interact(crect, egui::Id::new(("tl_chord", ci)), Sense::click())
                        .on_hover_text("Right-click to remove chord");
                    if c_resp.secondary_clicked() {
                        pending_remove_chord = Some(ci);
                    }
                }
            }

            // Track clip rows
            let mut row_top = ruler_rect.bottom();
            for (t_idx, track) in session.project.tracks.iter().enumerate() {
                let (row_rect, _) =
                    ui.allocate_exact_size(egui::vec2(width, row_h), Sense::hover());
                let row_grid_left = row_rect.left() + TRACK_HDR_W;
                let is_track_sel = *params.selected_track_id == Some(track.id);
                let row_bg = if is_track_sel {
                    Color32::from_rgba_unmultiplied(0x4f, 0xb3, 0xff, 0x16)
                } else if t_idx % 2 == 0 {
                    pal.panel
                } else {
                    pal.surface
                };
                let t_col = theme::track_color(track, t_idx);
                let p = ui.painter();
                p.rect_filled(row_rect, Rounding::ZERO, row_bg);
                if let Some((pi, po)) = punch_window {
                    let px0 = row_grid_left + pi as f32 * px;
                    let px1 = row_grid_left + po as f32 * px;
                    p.rect_filled(
                        Rect::from_min_max(
                            Pos2::new(px0, row_rect.top()),
                            Pos2::new(px1, row_rect.bottom()),
                        ),
                        Rounding::ZERO,
                        Color32::from_rgba_unmultiplied(0xef, 0x44, 0x44, 0x18),
                    );
                }

                // Left track lane header with color bar, name & inline M/S buttons
                let hdr_rect = Rect::from_min_max(
                    row_rect.left_top(),
                    Pos2::new(row_grid_left, row_rect.bottom()),
                );
                p.rect_filled(
                    hdr_rect,
                    Rounding::ZERO,
                    if is_track_sel { pal.card } else { pal.panel },
                );
                p.rect_filled(
                    Rect::from_min_max(
                        hdr_rect.left_top(),
                        Pos2::new(hdr_rect.left() + 3.0, hdr_rect.bottom()),
                    ),
                    Rounding::ZERO,
                    t_col,
                );
                p.line_segment(
                    [
                        Pos2::new(row_grid_left, row_rect.top()),
                        Pos2::new(row_grid_left, row_rect.bottom()),
                    ],
                    Stroke::new(1.0_f32, pal.border),
                );
                let short_name: String = track.name.chars().take(9).collect();
                p.text(
                    Pos2::new(hdr_rect.left() + 7.0, hdr_rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    short_name,
                    egui::FontId::proportional(10.5),
                    if track.muted { pal.text_muted } else { pal.text },
                );
                let m_rect = Rect::from_min_size(
                    Pos2::new(row_grid_left - 36.0, row_rect.top() + 8.0),
                    egui::vec2(15.0, 18.0),
                );
                let s_rect = Rect::from_min_size(
                    Pos2::new(row_grid_left - 19.0, row_rect.top() + 8.0),
                    egui::vec2(15.0, 18.0),
                );
                p.rect_filled(
                    m_rect,
                    Rounding::same(2.0),
                    if track.muted { pal.mute_amber } else { pal.surface },
                );
                p.text(
                    m_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "M",
                    egui::FontId::monospace(9.5),
                    if track.muted { pal.on_accent } else { pal.text_muted },
                );
                p.rect_filled(
                    s_rect,
                    Rounding::same(2.0),
                    if track.soloed { pal.solo_cyan } else { pal.surface },
                );
                p.text(
                    s_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "S",
                    egui::FontId::monospace(9.5),
                    if track.soloed { pal.on_accent } else { pal.text_muted },
                );
                let name_hit = Rect::from_min_max(
                    hdr_rect.left_top(),
                    Pos2::new(m_rect.left() - 2.0, hdr_rect.bottom()),
                );
                if ui
                    .interact(name_hit, ui.id().with(("tl_hdr", track.id)), Sense::click())
                    .on_hover_text(format!("Select track '{}'", track.name))
                    .clicked()
                {
                    *params.selected_track_id = Some(track.id);
                    *params.selected_clip_idx = 0;
                }
                if ui
                    .interact(m_rect, ui.id().with(("tl_m", track.id)), Sense::click())
                    .on_hover_text("Toggle Mute")
                    .clicked()
                {
                    pending_toggle_mute = Some(track.id);
                }
                if ui
                    .interact(s_rect, ui.id().with(("tl_s", track.id)), Sense::click())
                    .on_hover_text("Toggle Solo")
                    .clicked()
                {
                    pending_toggle_solo = Some(track.id);
                }

                let p = ui.painter();
                for b in (0..=beats_int).step_by(bar_step) {
                    let x = row_grid_left + b as f32 * px;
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

                let count = session::track_clip_count(track);
                for c_idx in 0..count {
                    let Some(clip) = session::track_clip(track, c_idx) else {
                        continue;
                    };
                    let clip_beats =
                        (clip.steps.len() as f64 * clip.step_division.max(0.0625)).max(0.5);
                    let cx0 = row_grid_left + clip.start_beat as f32 * px;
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
                    if is_sel {
                        p.rect_filled(
                            crect.expand(1.5),
                            Rounding::same(5.0),
                            Color32::from_rgba_unmultiplied(t_col.r(), t_col.g(), t_col.b(), 50),
                        );
                    }
                    p.rect_filled(crect, Rounding::same(4.0), bg);
                    // Subtle top specular highlight edge
                    p.line_segment(
                        [
                            Pos2::new(crect.left() + 3.0, crect.top() + 1.0),
                            Pos2::new(crect.right() - 3.0, crect.top() + 1.0),
                        ],
                        Stroke::new(
                            1.0_f32,
                            Color32::from_rgba_unmultiplied(255, 255, 255, 65),
                        ),
                    );
                    p.rect_stroke(
                        crect,
                        Rounding::same(4.0),
                        Stroke::new(if is_sel { 2.0_f32 } else { 1.0_f32 }, t_col),
                    );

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
                        pal.text,
                    );

                    let clip_resp = ui
                        .interact(
                            crect,
                            egui::Id::new(("tl_clip", track.id, c_idx)),
                            Sense::click_and_drag(),
                        )
                        .on_hover_text("Click to edit • Drag horizontally to move");
                    if clip_resp.clicked() || clip_resp.drag_started() {
                        *params.selected_track_id = Some(track.id);
                        *params.selected_clip_idx = c_idx;
                    }
                    if clip_resp.dragged() && px > 0.0 {
                        let delta_beats = clip_resp.drag_delta().x as f64 / px as f64;
                        let new_start = ((clip.start_beat + delta_beats) * 2.0).round() / 2.0;
                        if (new_start - clip.start_beat).abs() >= 0.49 {
                            pending_move =
                                Some((track.id, c_idx, new_start.max(0.0), clip.step_division));
                        }
                    }
                }

                // Interactive audio clips on the arrangement timeline
                let any_lane_solo = track.arranger_lanes.iter().any(|l| l.soloed);
                for (aci, aclip) in track.audio_clips.iter().enumerate() {
                    let lane_silenced = track
                        .arranger_lanes
                        .iter()
                        .find(|l| l.lane_index == aclip.lane_index)
                        .map(|l| l.muted || (any_lane_solo && !l.soloed))
                        .unwrap_or(any_lane_solo);
                    let effectively_muted = aclip.muted || lane_silenced;
                    let ax0 = row_grid_left + aclip.start_beat as f32 * px;
                    let aw = (aclip.duration_beats.max(0.25) as f32 * px).max(16.0);
                    let arect = Rect::from_min_size(
                        Pos2::new(ax0, row_rect.top() + 3.0),
                        egui::vec2(aw, row_h - 6.0),
                    );
                    let aresp = ui
                        .interact(
                            arect,
                            ui.id().with(("tl_aclip", track.id, aci)),
                            Sense::click_and_drag(),
                        )
                        .on_hover_text(format!(
                            "[WAV] {} (beat {:.1}, {:.1}b, L{})\nClick: select • Drag: move • Right-click: mute",
                            aclip.name, aclip.start_beat, aclip.duration_beats, aclip.lane_index + 1
                        ));
                    let p = ui.painter();
                    let audio_col = if effectively_muted {
                        pal.mute_amber
                    } else {
                        pal.play_green
                    };
                    let fill_alpha = if effectively_muted { 0x1e } else { 0x42 };
                    p.rect_filled(
                        arect,
                        Rounding::same(4.0),
                        Color32::from_rgba_unmultiplied(
                            audio_col.r(),
                            audio_col.g(),
                            audio_col.b(),
                            fill_alpha,
                        ),
                    );
                    p.rect_stroke(arect, Rounding::same(4.0), Stroke::new(1.0_f32, audio_col));
                    // Warp marker ticks
                    let dur_safe = aclip.duration_beats.max(1e-4);
                    for wm in &aclip.warp_markers {
                        let frac = (wm.target_beat / dur_safe).clamp(0.0, 1.0) as f32;
                        let mx = arect.left() + frac * aw;
                        p.line_segment(
                            [Pos2::new(mx, arect.top() + 1.0), Pos2::new(mx, arect.bottom() - 1.0)],
                            Stroke::new(1.2_f32, pal.solo_cyan),
                        );
                    }
                    // Gain envelope polyline
                    if aclip.gain_envelope.len() >= 2 {
                        let env_pts: Vec<Pos2> = aclip
                            .gain_envelope
                            .iter()
                            .map(|pt| {
                                let x_frac = (pt.beat_offset / dur_safe).clamp(0.0, 1.0) as f32;
                                let y_frac = (pt.gain / 2.0).clamp(0.0, 1.0);
                                Pos2::new(
                                    arect.left() + x_frac * aw,
                                    arect.bottom() - y_frac * arect.height(),
                                )
                            })
                            .collect();
                        p.add(egui::Shape::line(
                            env_pts,
                            Stroke::new(1.2_f32, pal.accent),
                        ));
                    }
                    if aclip.fade_in_beats > 0.01 {
                        let fi_w = ((aclip.fade_in_beats as f32) * px).clamp(2.0, aw * 0.5);
                        p.line_segment(
                            [arect.left_bottom(), Pos2::new(arect.left() + fi_w, arect.top())],
                            Stroke::new(1.0_f32, pal.text_muted),
                        );
                    }
                    if aclip.fade_out_beats > 0.01 {
                        let fo_w = ((aclip.fade_out_beats as f32) * px).clamp(2.0, aw * 0.5);
                        p.line_segment(
                            [Pos2::new(arect.right() - fo_w, arect.top()), arect.right_bottom()],
                            Stroke::new(1.0_f32, pal.text_muted),
                        );
                    }
                    let mut label = if effectively_muted {
                        format!("[M] {}", aclip.name)
                    } else {
                        format!("[WAV] {}", aclip.name)
                    };
                    if aclip.lane_index > 0 {
                        label.push_str(&format!(" L{}", aclip.lane_index + 1));
                    }
                    if aclip.crossfade_with_clip_id.is_some() {
                        label.push_str(" XF");
                    }
                    if aclip.is_reversed {
                        label.push_str(" Rev");
                    }
                    p.text(
                        arect.left_center() + egui::vec2(5.0, 0.0),
                        egui::Align2::LEFT_CENTER,
                        label,
                        egui::FontId::proportional(10.0),
                        if effectively_muted { pal.text_muted } else { pal.text },
                    );
                    if aresp.clicked() {
                        *params.selected_track_id = Some(track.id);
                    }
                    if aresp.secondary_clicked() {
                        pending_audio_mute = Some((
                            track.id,
                            aci,
                            aclip.pan,
                            aclip.fade_in_beats,
                            aclip.fade_out_beats,
                            aclip.is_reversed,
                            !aclip.muted,
                        ));
                    }
                    if aresp.dragged() {
                        let delta_beats = aresp.drag_delta().x as f64 / px as f64;
                        let new_start = ((aclip.start_beat + delta_beats) * 2.0).round() / 2.0;
                        if (new_start - aclip.start_beat).abs() >= 0.49 {
                            pending_audio_move =
                                Some((track.id, aci, new_start.max(0.0), aclip.duration_beats));
                        }
                    }
                }
                row_top = row_rect.bottom();
            }

            let ph_x = ruler_grid_left + params.current_beat.max(0.0) as f32 * px;
            let ph_bot = row_top.max(ruler_rect.bottom());
            let ph_p = ui.painter();
            // Dual-pass glowing playhead line
            ph_p.line_segment(
                [Pos2::new(ph_x, ruler_rect.top()), Pos2::new(ph_x, ph_bot)],
                Stroke::new(
                    5.0_f32,
                    Color32::from_rgba_unmultiplied(
                        pal.play_green.r(),
                        pal.play_green.g(),
                        pal.play_green.b(),
                        55,
                    ),
                ),
            );
            ph_p.line_segment(
                [Pos2::new(ph_x, ruler_rect.top()), Pos2::new(ph_x, ph_bot)],
                Stroke::new(1.8_f32, pal.play_green),
            );
            // Playhead triangle cap in the ruler
            ph_p.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(ph_x - 5.0, ruler_rect.top()),
                    Pos2::new(ph_x + 5.0, ruler_rect.top()),
                    Pos2::new(ph_x, ruler_rect.top() + 8.0),
                ],
                pal.play_green,
                Stroke::NONE,
            ));
        });

    if let Some(tid) = pending_toggle_mute {
        session.apply(Command::ToggleTrackMute { track_id: tid });
    }
    if let Some(tid) = pending_toggle_solo {
        session.apply(Command::ToggleTrackSolo { track_id: tid });
    }

    if let Some((track_id, clip_idx, start_beat, step_division)) = pending_move {
        session.apply(Command::SetClipTiming {
            track_id,
            clip_idx,
            start_beat,
            step_division,
        });
    }
    if let Some((track_id, clip_idx, start_beat, duration_beats)) = pending_audio_move {
        session.apply(Command::SetAudioClipTiming {
            track_id,
            clip_idx,
            start_beat,
            duration_beats,
        });
    }
    if let Some((track_id, clip_idx, pan, fade_in_beats, fade_out_beats, is_reversed, muted)) =
        pending_audio_mute
    {
        session.apply(Command::SetAudioClipPlayback {
            track_id,
            clip_idx,
            pan,
            fade_in_beats,
            fade_out_beats,
            is_reversed,
            muted,
        });
    }
    if let Some(index) = pending_remove_chord {
        session.apply(Command::RemoveChordEvent { index });
    }
    if let Some(index) = pending_remove_marker {
        session.apply(Command::RemoveMarker { index });
    }
    if let Some((index, beat)) = pending_move_marker {
        session.apply(Command::MoveMarker { index, beat });
    }
    crate::timeline_markers::apply_tempo_meter_pending(session, pending_tm);
    if let Some((punch_in, punch_out)) = pending_punch {
        session.apply(Command::SetPunchRange {
            punch_in,
            punch_out,
        });
    }
}

fn default_take_window(session: &Session) -> (f64, f64) {
    if session.project.punch_in_beat.is_some() || session.project.punch_out_beat.is_some() {
        let s = session.project.punch_in_beat.unwrap_or(0.0).max(0.0);
        let e = session
            .project
            .punch_out_beat
            .unwrap_or(s + 4.0)
            .max(s + 0.25);
        (s, e - s)
    } else if session.project.loop_enabled {
        let s = session.project.loop_start_beat.max(0.0);
        let e = session.project.loop_end_beat.max(s + 0.25);
        (s, e - s)
    } else {
        (0.0, 4.0)
    }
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

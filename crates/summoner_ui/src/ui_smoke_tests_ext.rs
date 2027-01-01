// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Extended headless egui UI smoke tests (split from `ui_smoke_tests.rs` to stay under 1,500 lines).

use crate::command::Command;
use crate::session::{starter_project, Session};
use crate::theme::{self, ThemeMode};

#[test]
fn sprint41_timeline_punch_brackets_and_comping_take_lanes_render_cleanly() {
    let mut session = Session::new(starter_project(), None);
    let tid = session.project.tracks[0].id;
    session.apply(Command::SetPunchRange {
        punch_in: Some(2.0),
        punch_out: Some(6.0),
    });
    session.apply(Command::SetLoopRecordComp(true));
    session.apply(Command::CreateRecordTakePass {
        track_id: tid,
        name: Some("Take A".to_string()),
        start_beat: 0.0,
        duration_beats: 8.0,
        file_path: Some("takes/a.wav".to_string()),
    });
    session.apply(Command::CreateRecordTakePass {
        track_id: tid,
        name: Some("Take B".to_string()),
        start_beat: 0.0,
        duration_beats: 8.0,
        file_path: Some("takes/b.wav".to_string()),
    });

    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        let ctx = egui::Context::default();
        theme::apply(&ctx, mode);
        let mut selected_track_id = Some(tid);
        let mut selected_clip_idx = 0usize;
        let mut px_per_beat = 48.0_f32;
        let mut seek_beat = None;
        let audio_clips = session.project.tracks[0].audio_clips.clone();
        let out = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 800.0),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    crate::timeline::show(
                        ui,
                        &mut session,
                        &mut crate::timeline::TimelineParams {
                            selected_track_id: &mut selected_track_id,
                            selected_clip_idx: &mut selected_clip_idx,
                            px_per_beat: &mut px_per_beat,
                            current_beat: 3.0,
                            seek_beat: &mut seek_beat,
                        },
                    );
                    ui.separator();
                    crate::audio_clip_bar::show(
                        ui,
                        &mut session,
                        tid,
                        &audio_clips,
                        egui::Color32::LIGHT_GREEN,
                    );
                });
            },
        );
        assert!(!out.shapes.is_empty());
    }
}

#[test]
fn sprint42_automation_view_tension_handles_and_tools_render_cleanly() {
    use summoner_project::schema::AutomationCurve;

    let mut session = Session::new(starter_project(), None);
    let tid = session.project.tracks[0].id;
    session.apply(Command::UpsertAutomationPoint {
        track_id: tid,
        node_idx: None,
        param_id: "track.gain".to_string(),
        beat: 0.0,
        value: 0.2,
        curve: AutomationCurve::Linear,
    });
    session.apply(Command::UpsertAutomationPoint {
        track_id: tid,
        node_idx: None,
        param_id: "track.gain".to_string(),
        beat: 4.0,
        value: 0.9,
        curve: AutomationCurve::Bezier,
    });
    session.apply(Command::UpsertAutomationPoint {
        track_id: tid,
        node_idx: None,
        param_id: "track.gain".to_string(),
        beat: 8.0,
        value: 0.4,
        curve: AutomationCurve::Linear,
    });
    session.apply(Command::SetAutomationPointTension {
        track_id: tid,
        node_idx: None,
        param_id: "track.gain".to_string(),
        event_idx: 0,
        tension: 0.5,
    });

    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        let ctx = egui::Context::default();
        theme::apply(&ctx, mode);
        let mut target_key = "track.gain".to_string();
        let mut curve_shape = AutomationCurve::Bezier;
        let out = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 500.0),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    crate::automation_view::show(
                        ui,
                        &mut session,
                        crate::automation_view::AutoViewState {
                            track_id: tid,
                            track_color: egui::Color32::LIGHT_BLUE,
                            target_key: &mut target_key,
                            curve_shape: &mut curve_shape,
                            current_beat: 2.0,
                        },
                    );
                });
            },
        );
        assert!(!out.shapes.is_empty());
    }
}

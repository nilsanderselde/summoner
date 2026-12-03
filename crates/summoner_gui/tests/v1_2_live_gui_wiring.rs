// Summoner - End-to-End GUI Wiring Integration Tests (V1.2)
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

#![cfg(feature = "gui")]

use eframe::egui;
use std::sync::Arc;
use summoner_core::node::NodeEvent;
use summoner_core::param_bus::{ParamBus, ParamId};
use summoner_gui::app::{SummonerApp, ViewMode};
use summoner_gui::views::award_winning_gui_view::AwardWinningGuiView;
use summoner_gui::views::piano_roll::MusicalScaleType;
use summoner_project::create_default_project;
use summoner_project::schema::{AutomationEventConfig, AutomationLaneConfig, AutomationMode};

#[test]
fn test_v1_2_open_loop_slicer_hud_syncs_from_slice_sampler_node() {
    let mut view = AwardWinningGuiView::new();
    // Force mismatch first so sync_from_slice_sampler visibly updates state
    view.loop_slicer_view.slices.clear();
    assert!(!view.is_loop_slicer_hud_open());

    view.open_loop_slicer_hud();
    assert!(view.is_loop_slicer_hud_open());
    assert_eq!(
        view.loop_slicer_view.slices.len(),
        view.loop_slicer_node.slices().len().max(1)
    );
    assert!(view.loop_slicer_view.total_samples > 0);
}

#[test]
fn test_v1_2_chiptune_tracker_param_events_publish_to_param_bus() {
    let mut view = AwardWinningGuiView::new();
    view.device_rack_state.selected_node_kind = Some("ChiptuneTrackerNode".to_string());
    view.device_rack_state
        .node_param_values
        .insert("waveform".to_string(), 3.0);
    view.device_rack_state
        .node_param_values
        .insert("arp_offset_1".to_string(), 5.0);
    view.device_rack_state
        .node_param_values
        .insert("arp_offset_2".to_string(), 9.0);
    view.device_rack_state
        .node_param_values
        .insert("portamento_rate".to_string(), 0.45);
    view.device_rack_state
        .node_param_values
        .insert("vibrato_depth".to_string(), 0.35);

    let bus = Arc::new(ParamBus::new());
    let events = view.sync_chiptune_tracker_params(&bus);
    assert_eq!(events[0], NodeEvent::SetParam { id: 0, value: 3.0 });
    assert_eq!(events[1], NodeEvent::SetParam { id: 1, value: 5.0 });
    assert_eq!(events[2], NodeEvent::SetParam { id: 2, value: 9.0 });
    assert_eq!(bus.get(ParamId(0)), Some(3.0));
    assert_eq!(bus.get(ParamId(1)), Some(5.0));
    assert_eq!(bus.get(ParamId(2)), Some(9.0));
    assert!((bus.get(ParamId(3)).unwrap() - 0.45).abs() < 1e-6);
    assert!((bus.get(ParamId(4)).unwrap() - 0.35).abs() < 1e-6);
}

#[test]
fn test_v1_2_show_with_project_renders_sfz_slicer_and_vocoder_modals() {
    let mut project = create_default_project("V1.2 Modal Wiring");
    let mut view = AwardWinningGuiView::new();
    view.selected_track_idx = 0;
    view.open_sfz_sampler_hud();
    view.open_loop_slicer_hud();
    view.open_vocoder_matrix_hud();

    assert!(view.is_sfz_sampler_hud_open());
    assert!(view.is_loop_slicer_hud_open());
    assert!(view.is_vocoder_matrix_hud_open());

    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            view.show_with_project(ui, &mut project);
        });
    });

    assert!(view.is_sfz_sampler_hud_open());
    assert!(view.is_loop_slicer_hud_open());
    assert!(view.is_vocoder_matrix_hud_open());
}

#[test]
fn test_v1_2_piano_roll_syncs_per_beat_scale_automation_in_app() {
    let mut project = create_default_project("V1.2 PianoRoll Scale Automation");
    project.tracks[0].automation_mode = AutomationMode::Read;
    let track_id = project.tracks[0].id;
    let frames_per_beat =
        ((project.transport.sample_rate as f64 * 60.0) / project.transport.bpm).round() as u64;

    // Automate `track.root_note` at beat 0 (C = 0) and beat 2 (D# = 3)
    project.automation_lanes.push(AutomationLaneConfig {
        track_id,
        param_id: "track.root_note".to_string(),
        events: vec![
            AutomationEventConfig {
                frame: 0,
                value: 0.0,
            },
            AutomationEventConfig {
                frame: frames_per_beat * 2,
                value: 3.0,
            },
        ],
    });
    // Automate `track.scale` to Major (0) at beat 0 and Dorian (4) at beat 2
    project.automation_lanes.push(AutomationLaneConfig {
        track_id,
        param_id: "track.scale".to_string(),
        events: vec![
            AutomationEventConfig {
                frame: 0,
                value: 0.0,
            },
            AutomationEventConfig {
                frame: frames_per_beat * 2,
                value: 4.0,
            },
        ],
    });

    let param_bus = Arc::new(ParamBus::new());
    let mut app = SummonerApp::new(project, param_bus);
    app.show_first_run_wizard = false;
    app.show_crash_recovery_dialog = false;
    app.current_view = ViewMode::PianoRoll(track_id);

    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        app.render_ui_frame(ctx);
    });

    assert!(
        app.piano_roll_state.per_beat_scale_guides.len() >= 4,
        "Expected per-beat scale guides populated from track automation"
    );
    assert_eq!(app.piano_roll_state.per_beat_scale_guides[0].root_note, 0);
    assert_eq!(app.piano_roll_state.per_beat_scale_guides[2].root_note, 3);
    assert_ne!(
        app.piano_roll_state.per_beat_scale_guides[2].scale,
        MusicalScaleType::Major
    );
}

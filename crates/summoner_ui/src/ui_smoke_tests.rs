// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Headless egui frame smoke tests ensuring all 3 main views render without panicking.

use crate::devices::{self, DevicesState};
use crate::mixer::{self, MixerMeters};
use crate::scope::ScopeBuffer;
use crate::sequencer::{self, SeqEditMode, SequencerParams};
use crate::session::{starter_project, Session};
use crate::theme;
use crate::transport::{self, MainView, TransportState};
use std::collections::HashMap;
use summoner_project::schema::AutomationCurve;

fn raw_input_1280x800() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1280.0, 800.0),
        )),
        ..Default::default()
    }
}

#[test]
fn all_main_views_render_cleanly_in_headless_egui() {
    let ctx = egui::Context::default();
    theme::apply(&ctx, theme::ThemeMode::Dark);
    assert_eq!(theme::palette(&ctx), theme::Palette::dark());
    let mut session = Session::new(starter_project(), None);
    session.apply(crate::command::Command::AddChordEvent {
        beat: 0.0,
        duration_beats: 4.0,
        root_note: 0,
        quality: "min".to_string(),
    });
    session.apply(crate::command::Command::AddMarker {
        name: "Intro".to_string(),
        beat: 0.0,
    });
    session.apply(crate::command::Command::AddReturnTrack {
        name: "Verb".to_string(),
        effect_kind: "ReverbNode".to_string(),
    });
    session.apply(crate::command::Command::AddBusTrack {
        name: "Synth Bus".to_string(),
    });
    let ret_id = session.project.tracks[session.project.tracks.len() - 2].id;
    let t0_id = session.project.tracks[0].id;
    let t1_id = session.project.tracks[1].id;
    session.apply(crate::command::Command::SetTrackBusTarget {
        track_id: t0_id,
        bus_target: Some("Synth Bus".to_string()),
    });
    session.apply(crate::command::Command::SetTrackTrimDb {
        track_id: t0_id,
        input_gain_db: 2.0,
        output_gain_db: -1.5,
    });
    session.apply(crate::command::Command::SetTrackPanLaw {
        track_id: t0_id,
        pan_law: summoner_core::panner::PanLaw::EqualPower3dB,
    });
    session.apply(crate::command::Command::SetTrackComments {
        track_id: t0_id,
        comments: "Main lead line".to_string(),
    });
    session.apply(crate::command::Command::SetStepMicroShift {
        track_id: t0_id,
        clip_idx: 0,
        step_idx: 0,
        micro_shift: -6,
    });
    session.apply(crate::command::Command::SetStepPitchOffset {
        track_id: t0_id,
        clip_idx: 0,
        step_idx: 0,
        pitch_offset: 0.5,
    });
    session.apply(crate::command::Command::ToggleStepMute {
        track_id: t0_id,
        clip_idx: 0,
        step_idx: 1,
    });
    session.apply(crate::command::Command::SetStepParamLock {
        track_id: t0_id,
        clip_idx: 0,
        step_idx: 0,
        param: "fx.vol".to_string(),
        value: Some(0.7),
    });
    session.apply(crate::command::Command::SetTrackMidiChannel {
        track_id: t0_id,
        channel: Some(2),
    });
    session.apply(crate::command::Command::SetReferenceTrack(Some(t1_id)));
    session.apply(crate::command::Command::ToggleReferenceAb);
    session.apply(crate::command::Command::SetParamModulation {
        dest_track_id: t1_id,
        dest_node_idx: 0,
        param_id: "gain".to_string(),
        source_track_id: Some(t0_id),
        min: 0.2,
        max: 1.0,
        depth: 0.9,
        inverted: false,
        mode: summoner_project::schema::ModulationLinkMode::EnvelopeFollower,
    });
    session.apply(crate::command::Command::AddMacro {
        name: "Energy".to_string(),
    });
    session.apply(crate::command::Command::BindMacroTarget {
        macro_idx: 0,
        track_id: t1_id,
        node_idx: 0,
        param_id: "gain".to_string(),
        min: 0.1,
        max: 1.0,
        inverted: false,
    });
    session.apply(crate::command::Command::ToggleTrackDcBlock { track_id: t0_id });
    session.apply(crate::command::Command::ToggleTrackSoloSafe { track_id: t1_id });
    session.apply(crate::command::Command::SetTrackSend {
        source_track_id: t0_id,
        target_return_id: ret_id,
        amount: 0.5,
    });
    session.apply(crate::command::Command::ToggleTrackSendPreFader {
        source_track_id: t0_id,
        target_return_id: ret_id,
    });
    session.apply(crate::command::Command::ToggleTrackSendMute {
        source_track_id: t0_id,
        target_return_id: ret_id,
    });
    session.apply(crate::command::Command::SetTrackMuteGroup {
        track_id: t0_id,
        group: Some(1),
    });
    session.apply(crate::command::Command::AddVcaTrack {
        name: "VCA 1".to_string(),
        group: 1,
    });
    session.apply(crate::command::Command::SetTrackVcaGroup {
        track_id: t0_id,
        group: Some(1),
    });
    session.apply(crate::command::Command::SetTrackSoloMode {
        track_id: t0_id,
        mode: summoner_project::schema::SoloMode::Pfl,
    });
    session.apply(crate::command::Command::SetTrackSidechain {
        dest_track_id: t1_id,
        source_track_id: Some(t0_id),
        threshold_db: -20.0,
        ratio: 4.0,
        release_ms: 150.0,
        route_to_aux_input: false,
    });
    session.project.tracks[0]
        .audio_clips
        .push(summoner_project::audio_clip::AudioClipConfig::new(
            "a1",
            "Stem Loop",
            "asset1",
            4.0,
            4.0,
        ));
    let mut show_shortcuts = true;
    let out_help = ctx.run(raw_input_1280x800(), |ctx| {
        crate::shortcuts_modal::show(ctx, &mut show_shortcuts);
    });
    assert!(!out_help.shapes.is_empty());
    let mut view = MainView::Sequencer;
    let mut selected_track_id = Some(1u64);
    let mut selected_clip_idx = 0usize;
    let mut px_per_beat = 56.0f32;
    let mut piano_roll_octave = 3i32;
    let mut piano_roll_fold = true;
    let mut paint_state = None;
    let mut show_step_expr = true;
    let mut plock_param = "fx.vol".to_string();
    let mut auto_target_key = "master.gain".to_string();
    let mut auto_curve = AutomationCurve::Smooth;
    let mut rng_seed = 42u64;
    let mut clip_clipboard = None;
    let mut audition_note = None;
    let mut show_picker = true;
    let mut search = String::new();
    let mut filter = crate::catalog::DeviceBrowserFilter::Space;
    let mut new_param_names = HashMap::new();
    let mut chain_clipboard = Some(session.project.tracks[0].nodes.clone());
    let mut midi_learn_target = None;
    let mut scope = ScopeBuffer::new();
    let mut mixer_snapshots = [
        Some(summoner_project::mixer_snapshots::MixerSnapshot::capture(
            1,
            "A",
            &session.project,
        )),
        Some(summoner_project::mixer_snapshots::MixerSnapshot::capture(
            2,
            "B",
            &session.project,
        )),
        None,
        None,
    ];
    let mut mixer_morph_t = 0.5_f32;
    let collapsed_folders = std::collections::HashSet::new();
    scope.push_slice(&[0.0, 0.3, -0.4, 0.5, -0.2, 0.1]);

    let mut renaming_project = false;
    let mut project_name_buf = String::new();
    let recent_files = vec![std::path::PathBuf::from("demo_session.toml")];
    for mode in [
        SeqEditMode::StepGrid,
        SeqEditMode::PianoRoll,
        SeqEditMode::Automation,
    ] {
        let mut edit_mode = mode;
        let out = ctx.run(raw_input_1280x800(), |ctx| {
            egui::TopBottomPanel::top("transport").show(ctx, |ui| {
                let _ = transport::show(
                    ui,
                    &mut session,
                    &mut view,
                    TransportState {
                        is_playing: true,
                        metronome_enabled: true,
                        metronome_gain: 0.85,
                        count_in_bars: 1,
                        theme_mode: theme::ThemeMode::Dark,
                        current_beat: 1.5,
                        meter_l: 0.4,
                        meter_r: 0.35,
                        master_lufs: -14.2,
                        cpu_load_pct: 4.5,
                        midi_active: true,
                        keys_mode: true,
                        record_armed: true,
                        renaming_project: &mut renaming_project,
                        project_name_buf: &mut project_name_buf,
                        recent_files: &recent_files,
                    },
                );
            });
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut seek_beat = None;
                sequencer::show(
                    ui,
                    &mut session,
                    SequencerParams {
                        selected_track_id: &mut selected_track_id,
                        selected_clip_idx: &mut selected_clip_idx,
                        px_per_beat: &mut px_per_beat,
                        current_beat: 1.5,
                        seek_beat: &mut seek_beat,
                        edit_mode: &mut edit_mode,
                        piano_roll_octave: &mut piano_roll_octave,
                        piano_roll_fold: &mut piano_roll_fold,
                        paint_state: &mut paint_state,
                        show_step_expr: &mut show_step_expr,
                        plock_param: &mut plock_param,
                        auto_target_key: &mut auto_target_key,
                        auto_curve: &mut auto_curve,
                        rng_seed: &mut rng_seed,
                        clip_clipboard: &mut clip_clipboard,
                        audition_note: &mut audition_note,
                    },
                );
            });
        });
        assert!(!out.shapes.is_empty());

        // Verify Export Options modal renders cleanly in headless egui
        let mut open = true;
        let mut eopts = crate::export_settings::ExportOptions::default();
        let out_exp = ctx.run(raw_input_1280x800(), |ctx| {
            let _ = crate::export_settings::show(ctx, &mut open, &mut eopts);
        });
        assert!(!out_exp.shapes.is_empty());
    }

    // Mixer frame
    let out_mix = ctx.run(raw_input_1280x800(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let _ = mixer::show(
                ui,
                &mut session,
                &mut selected_track_id,
                MixerMeters {
                    track_peaks: &[(0.4, 0.3), (0.6, 0.5)],
                    master_peaks: (0.7, 0.65),
                    master_lufs: -12.4,
                    telemetry: summoner_engine::MasterTelemetrySnapshot::default(),
                    scope: &scope,
                    snapshots: &mut mixer_snapshots,
                    morph_t: &mut mixer_morph_t,
                    collapsed_folders: &collapsed_folders,
                    midi_learn_target: &mut midi_learn_target,
                },
            );
        });
    });
    assert!(!out_mix.shapes.is_empty());

    // Devices frame (track & master)
    for master in [false, true] {
        let mut target_master = master;
        let out_dev = ctx.run(raw_input_1280x800(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let _ = devices::show(
                    ui,
                    &mut session,
                    DevicesState {
                        selected_track_id,
                        target_master: &mut target_master,
                        show_picker: &mut show_picker,
                        search: &mut search,
                        filter: &mut filter,
                        new_param_names: &mut new_param_names,
                        chain_clipboard: &mut chain_clipboard,
                        midi_learn_target: &mut midi_learn_target,
                    },
                );
            });
        });
        assert!(!out_dev.shapes.is_empty());
    }

    // Verify minimum supported viewport size (960x620) renders Mixer + Sidebar cleanly
    let mut track_filter = String::new();
    let mut target_master_sb = false;
    let mut renaming_track_id = None;
    let mut rename_buf = String::new();
    let min_input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(960.0, 620.0),
        )),
        ..Default::default()
    };
    let out_min = ctx.run(min_input, |ctx| {
        egui::SidePanel::left("sb_smoke").show(ctx, |ui| {
            let _ = crate::sidebar::show(
                ui,
                &mut session,
                crate::sidebar::SidebarState {
                    selected_track_id: &mut selected_track_id,
                    selected_clip_idx: &mut selected_clip_idx,
                    device_target_master: &mut target_master_sb,
                    renaming_track_id: &mut renaming_track_id,
                    rename_buf: &mut rename_buf,
                    track_filter: &mut track_filter,
                    track_peaks: &[(0.4, 0.3), (0.6, 0.5)],
                    collapsed_folders: &collapsed_folders,
                },
            );
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let _ = mixer::show(
                ui,
                &mut session,
                &mut selected_track_id,
                MixerMeters {
                    track_peaks: &[(0.4, 0.3), (0.6, 0.5)],
                    master_peaks: (0.7, 0.65),
                    master_lufs: -12.4,
                    telemetry: summoner_engine::MasterTelemetrySnapshot::default(),
                    scope: &scope,
                    snapshots: &mut mixer_snapshots,
                    morph_t: &mut mixer_morph_t,
                    collapsed_folders: &collapsed_folders,
                    midi_learn_target: &mut midi_learn_target,
                },
            );
        });
    });
    assert!(!out_min.shapes.is_empty());

    // Render ClubGroove (return track + sends) and MicrotonalAmbient (3/4 + Bohlen-Pierce)
    for tpl in [
        crate::session_starter::SessionTemplate::ClubGroove,
        crate::session_starter::SessionTemplate::MicrotonalAmbient,
    ] {
        let mut tpl_session = Session::new(tpl.build(), None);
        let mut sel = tpl_session.project.tracks.first().map(|t| t.id);
        let out_tpl = ctx.run(raw_input_1280x800(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let _ = mixer::show(
                    ui,
                    &mut tpl_session,
                    &mut sel,
                    MixerMeters {
                        track_peaks: &[(0.5, 0.4), (0.3, 0.3), (0.4, 0.4), (0.2, 0.2)],
                        master_peaks: (0.6, 0.6),
                        master_lufs: -13.0,
                        telemetry: summoner_engine::MasterTelemetrySnapshot::default(),
                        scope: &scope,
                        snapshots: &mut mixer_snapshots,
                        morph_t: &mut mixer_morph_t,
                        collapsed_folders: &collapsed_folders,
                        midi_learn_target: &mut midi_learn_target,
                    },
                );
            });
        });
        assert!(!out_tpl.shapes.is_empty());
    }

    // Exercise Light theme palette across transport & all 3 views
    theme::apply(&ctx, theme::ThemeMode::Light);
    assert_eq!(theme::palette(&ctx), theme::Palette::light());
    let mut light_mode = SeqEditMode::StepGrid;
    let mut target_master = false;
    let out_light = ctx.run(raw_input_1280x800(), |ctx| {
        egui::TopBottomPanel::top("transport_light").show(ctx, |ui| {
            let _ = transport::show(
                ui,
                &mut session,
                &mut view,
                TransportState {
                    is_playing: false,
                    metronome_enabled: true,
                    metronome_gain: 0.7,
                    count_in_bars: 2,
                    theme_mode: theme::ThemeMode::Light,
                    current_beat: 0.0,
                    meter_l: 0.2,
                    meter_r: 0.2,
                    master_lufs: -18.0,
                    cpu_load_pct: 2.0,
                    midi_active: false,
                    keys_mode: false,
                    record_armed: false,
                    renaming_project: &mut renaming_project,
                    project_name_buf: &mut project_name_buf,
                    recent_files: &recent_files,
                },
            );
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut seek_beat = None;
            sequencer::show(
                ui,
                &mut session,
                SequencerParams {
                    selected_track_id: &mut selected_track_id,
                    selected_clip_idx: &mut selected_clip_idx,
                    px_per_beat: &mut px_per_beat,
                    current_beat: 0.0,
                    seek_beat: &mut seek_beat,
                    edit_mode: &mut light_mode,
                    piano_roll_octave: &mut piano_roll_octave,
                    piano_roll_fold: &mut piano_roll_fold,
                    paint_state: &mut paint_state,
                    show_step_expr: &mut show_step_expr,
                    plock_param: &mut plock_param,
                    auto_target_key: &mut auto_target_key,
                    auto_curve: &mut auto_curve,
                    rng_seed: &mut rng_seed,
                    clip_clipboard: &mut clip_clipboard,
                    audition_note: &mut audition_note,
                },
            );
            let _ = devices::show(
                ui,
                &mut session,
                DevicesState {
                    selected_track_id,
                    target_master: &mut target_master,
                    show_picker: &mut show_picker,
                    search: &mut search,
                    filter: &mut filter,
                    new_param_names: &mut new_param_names,
                    chain_clipboard: &mut chain_clipboard,
                    midi_learn_target: &mut midi_learn_target,
                },
            );
        });
    });
    assert!(!out_light.shapes.is_empty());
}

#[test]
fn mini_keyboard_and_dsp_catalog_defaults_render_cleanly() {
    let ctx = egui::Context::default();
    theme::apply(&ctx, theme::ThemeMode::Dark);
    let mut oct = 4_i32;
    let held = [60_u8, 64, 67];
    let out = ctx.run(raw_input_1280x800(), |ctx| {
        egui::TopBottomPanel::bottom("mini_kb_test")
            .exact_height(66.0)
            .show(ctx, |ui| {
                let _ = crate::mini_keyboard::show(ui, &mut oct, &held, 0, "Minor", true);
            });
    });
    assert!(!out.shapes.is_empty());

    // Verify Export Options modal renders cleanly in headless egui
    let mut open = true;
    let mut eopts = crate::export_settings::ExportOptions::default();
    let out_exp = ctx.run(raw_input_1280x800(), |ctx| {
        let _ = crate::export_settings::show(ctx, &mut open, &mut eopts);
    });
    assert!(!out_exp.shapes.is_empty());

    // Verify expanded DSP catalog defaults populate real knobs immediately
    for kind in [
        "AetherSynth",
        "AtmosphericPadSynth",
        "CyberpunkSubSynth",
        "OscPulse",
        "OscWavetable",
        "FilterComb",
        "BiquadFilter",
        "EffectFlanger",
        "NoiseGateNode",
        "DeesserNode",
        "HarmonicExciterNode",
    ] {
        assert!(
            !crate::catalog::default_params_for_kind(kind).is_empty(),
            "expected non-empty default params for {kind}"
        );
    }
}

#[test]
fn master_insert_automation_targets_and_view_render_cleanly() {
    use crate::command::{AutomationShape, Command, DeviceTarget};
    use summoner_project::schema::{AutomationEventConfig, AutomationLaneConfig};

    let mut session = Session::new(starter_project(), None);
    let track_id = session.project.tracks[0].id;
    assert!(session.apply(Command::AddDevice {
        target: DeviceTarget::Master,
        kind: "FilterSVF".to_string(),
    }));
    assert!(session.apply(Command::AddDevice {
        target: DeviceTarget::Master,
        kind: "GainNode".to_string(),
    }));

    let infos = crate::automation_view::collect_target_infos(&session, track_id);
    assert!(infos.iter().any(|(k, _, tid, nidx, pid)| {
        k == "track.gain" && *tid == track_id && nidx.is_none() && pid == "track.gain"
    }));
    assert!(infos.iter().any(|(k, _, tid, nidx, pid)| {
        k == "track.pan" && *tid == track_id && nidx.is_none() && pid == "track.pan"
    }));
    assert!(infos.iter().any(|(k, _, tid, nidx, pid)| {
        k == "master.gain" && *tid == 0 && nidx.is_none() && pid == "master.gain"
    }));
    assert!(infos
        .iter()
        .any(|(k, _, tid, nidx, _)| k.starts_with("node.0.")
            && *tid == track_id
            && *nidx == Some(0)));

    assert!(infos.iter().any(|(k, label, tid, nidx, pid)| {
        k == "master.node.0.cutoff"
            && label == "Master · FilterSVF · cutoff"
            && *tid == 0
            && *nidx == Some(0)
            && pid == "cutoff"
    }));
    assert!(infos.iter().any(|(k, label, tid, nidx, pid)| {
        k == "master.node.1.gain"
            && label == "Master · GainNode · gain"
            && *tid == 0
            && *nidx == Some(1)
            && pid == "gain"
    }));

    let ctx = egui::Context::default();
    theme::apply(&ctx, theme::ThemeMode::Dark);
    let mut target_key = "master.node.0.cutoff".to_string();
    let mut curve_shape = AutomationCurve::Linear;

    let mut render_auto = |session: &mut Session, key: &mut String| {
        ctx.run(raw_input_1280x800(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                crate::automation_view::show(
                    ui,
                    session,
                    crate::automation_view::AutoViewState {
                        track_id,
                        track_color: egui::Color32::from_rgb(100, 180, 255),
                        target_key: key,
                        curve_shape: &mut curve_shape,
                        current_beat: 1.0,
                    },
                );
            });
        })
    };

    // Empty master insert lane renders cleanly and preserves selected key
    let out_empty = render_auto(&mut session, &mut target_key);
    assert!(!out_empty.shapes.is_empty());
    assert_eq!(target_key, "master.node.0.cutoff");

    // Exercise Fade, Shape, Invert, Thin, Upsert/Remove, and Clear on target_track_id: 0
    assert!(session.apply(Command::ApplyAutomationFade {
        track_id: 0,
        node_idx: Some(0),
        param_id: "cutoff".to_string(),
        start_beat: 0.0,
        end_beat: 4.0,
        from_value: 200.0,
        to_value: 2000.0,
        curve: AutomationCurve::Linear,
    }));
    assert!(session.apply(Command::InvertAutomationLane {
        track_id: 0,
        node_idx: Some(0),
        param_id: "cutoff".to_string(),
        min: 20.0,
        max: 20000.0,
    }));
    assert!(session.apply(Command::UpsertAutomationPoint {
        track_id: 0,
        node_idx: Some(0),
        param_id: "cutoff".to_string(),
        beat: 1.0,
        value: 5000.0,
        curve: AutomationCurve::Linear,
    }));
    assert!(session.apply(Command::UpsertAutomationPoint {
        track_id: 0,
        node_idx: Some(0),
        param_id: "cutoff".to_string(),
        beat: 2.0,
        value: 5000.0,
        curve: AutomationCurve::Linear,
    }));
    assert!(session.apply(Command::UpsertAutomationPoint {
        track_id: 0,
        node_idx: Some(0),
        param_id: "cutoff".to_string(),
        beat: 3.0,
        value: 5000.0,
        curve: AutomationCurve::Linear,
    }));
    assert!(session.apply(Command::ThinAutomationLane {
        track_id: 0,
        node_idx: Some(0),
        param_id: "cutoff".to_string(),
        tolerance: 1e-4,
    }));
    assert!(session.apply(Command::ApplyAutomationShape {
        track_id: 0,
        node_idx: Some(0),
        param_id: "cutoff".to_string(),
        start_beat: 0.0,
        end_beat: 4.0,
        min: 200.0,
        max: 4000.0,
        shape: AutomationShape::Sine1Bar,
        seed: 7,
    }));
    let out_populated = render_auto(&mut session, &mut target_key);
    assert!(!out_populated.shapes.is_empty());

    // GraphRunner compiles master_nodes automation cleanly
    let _runner = summoner_engine::GraphRunner::new(&session.project);

    assert!(session.apply(Command::ClearAutomationLane {
        track_id: 0,
        node_idx: Some(0),
        param_id: "cutoff".to_string(),
    }));

    // Legacy prefix-form `"master.node.1.gain"` also renders cleanly
    session.project.automation_lanes.push(AutomationLaneConfig {
        param_id: "master.node.1.gain".to_string(),
        track_id: 0,
        node_idx: None,
        events: vec![
            AutomationEventConfig::at_beat(0.0, 0.5),
            AutomationEventConfig::at_beat(4.0, 1.0),
        ],
    });
    let mut legacy_key = "master.node.1.gain".to_string();
    let out_legacy = render_auto(&mut session, &mut legacy_key);
    assert!(!out_legacy.shapes.is_empty());
    assert_eq!(legacy_key, "master.node.1.gain");
}

#[test]
fn master_device_automate_param_routes_without_clobbering_selected_track() {
    use crate::command::{Command, DeviceTarget};
    use crate::devices::DeviceAction;

    let mut session = Session::new(starter_project(), None);
    let track_id = session.project.tracks[0].id;
    let other_track_id = session
        .project
        .tracks
        .get(1)
        .map(|t| t.id)
        .unwrap_or(track_id);
    assert!(session.apply(Command::AddDevice {
        target: DeviceTarget::Master,
        kind: "FilterSVF".to_string(),
    }));

    let mut selected_track_id = Some(track_id);
    let mut auto_target_key = "track.gain".to_string();
    let mut seq_mode = SeqEditMode::StepGrid;
    let mut view = MainView::Devices;

    let leftover = crate::app::route_device_action(
        DeviceAction::AutomateParam {
            target: DeviceTarget::Master,
            node_idx: 0,
            param_id: "cutoff".to_string(),
        },
        &mut selected_track_id,
        &mut auto_target_key,
        &mut seq_mode,
        &mut view,
    );
    assert!(leftover.is_none());
    assert_eq!(selected_track_id, Some(track_id));
    assert_eq!(auto_target_key, "master.node.0.cutoff");
    assert_eq!(seq_mode, SeqEditMode::Automation);
    assert_eq!(view, MainView::Sequencer);

    let infos = crate::automation_view::collect_target_infos(&session, track_id);
    assert!(infos.iter().any(|(k, _, tid, nidx, pid)| {
        k == &auto_target_key && *tid == 0 && *nidx == Some(0) && pid == "cutoff"
    }));

    // Track-targeted AutomateParam still updates selected_track_id and uses node.<idx>.<param>.
    let leftover = crate::app::route_device_action(
        DeviceAction::AutomateParam {
            target: DeviceTarget::Track(other_track_id),
            node_idx: 0,
            param_id: "gain".to_string(),
        },
        &mut selected_track_id,
        &mut auto_target_key,
        &mut seq_mode,
        &mut view,
    );
    assert!(leftover.is_none());
    assert_eq!(selected_track_id, Some(other_track_id));
    assert_eq!(auto_target_key, "node.0.gain");
    assert_eq!(seq_mode, SeqEditMode::Automation);
    assert_eq!(view, MainView::Sequencer);
}

#[test]
fn sprint22_modals_plugins_and_light_dark_themes_render_cleanly() {
    use crate::command::{Command, DeviceTarget};
    use crate::devices::{self, DevicesState};
    use std::collections::HashMap;

    let mut session = Session::new(starter_project(), None);
    let tid = session.project.tracks[0].id;
    let fake_plugin = summoner_engine::DiscoveredPlugin {
        name: "SmokeVerb".to_string(),
        vendor: "SmokeAudio".to_string(),
        format: "CLAP".to_string(),
        path: std::path::PathBuf::from("SmokeVerb.clap"),
        category: "Reverb".to_string(),
    };
    session.apply(Command::InsertDeviceNode {
        target: DeviceTarget::Track(tid),
        node: summoner_engine::node_config_for_plugin(&fake_plugin),
    });
    session.apply(Command::AddLuaScript {
        name: "Smoke Script".to_string(),
        script: "bpm * 2".to_string(),
    });

    for mode in [
        crate::theme::ThemeMode::Dark,
        crate::theme::ThemeMode::Light,
    ] {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, mode);

        let mut target_master = false;
        let mut show_picker = true;
        let mut search = String::new();
        let mut filter = crate::catalog::DeviceBrowserFilter::Experimental;
        let mut new_param_names = HashMap::new();
        let mut chain_clipboard = None;
        let mut midi_learn_target = None;
        let mut show_shortcuts = true;
        let mut show_export = true;
        let mut export_opts = crate::export_settings::ExportOptions::default();
        let mut show_lua = true;
        let mut lua_state = crate::lua_modal::LuaModalState::default();

        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let _ = devices::show(
                    ui,
                    &mut session,
                    DevicesState {
                        selected_track_id: Some(tid),
                        target_master: &mut target_master,
                        show_picker: &mut show_picker,
                        search: &mut search,
                        filter: &mut filter,
                        new_param_names: &mut new_param_names,
                        chain_clipboard: &mut chain_clipboard,
                        midi_learn_target: &mut midi_learn_target,
                    },
                );
            });
            crate::shortcuts_modal::show(ctx, &mut show_shortcuts);
            let _ = crate::export_settings::show(ctx, &mut show_export, &mut export_opts);
            crate::lua_modal::show(
                ctx,
                &mut show_lua,
                &mut session,
                &mut lua_state,
                Some(tid),
                0,
            );
        });
    }
}

#[test]
fn sprint23_audio_clip_warp_env_xfade_and_lanes_render_cleanly() {
    use crate::command::Command;
    use summoner_project::audio_clip::{ClipWarpMarker, GainEnvelopePoint};

    let mut session = Session::new(starter_project(), None);
    let tid = session.project.tracks[0].id;
    session.apply(Command::ImportAudioClip {
        track_id: tid,
        file_path: "take_a.wav".to_string(),
        name: "Take A".to_string(),
        start_beat: 0.0,
        duration_beats: 4.0,
    });
    session.apply(Command::ImportAudioClip {
        track_id: tid,
        file_path: "take_b.wav".to_string(),
        name: "Take B".to_string(),
        start_beat: 3.0,
        duration_beats: 4.0,
    });
    session.apply(Command::SetAudioClipWarpMarkers {
        track_id: tid,
        clip_idx: 0,
        warp_markers: vec![ClipWarpMarker {
            source_frame: 22_050,
            target_beat: 1.5,
            transient_strength: 1.0,
            locked: false,
        }],
    });
    session.apply(Command::SetAudioClipGainEnvelope {
        track_id: tid,
        clip_idx: 0,
        points: vec![
            GainEnvelopePoint {
                beat_offset: 0.0,
                gain: 0.25,
            },
            GainEnvelopePoint {
                beat_offset: 4.0,
                gain: 1.0,
            },
        ],
    });
    session.apply(Command::CrossfadeAudioClips {
        track_id: tid,
        clip_a_idx: 0,
        clip_b_idx: 1,
        crossfade_beats: 1.0,
    });
    session.apply(Command::SetAudioClipLane {
        track_id: tid,
        clip_idx: 1,
        lane_index: 1,
    });

    for mode in [
        crate::theme::ThemeMode::Dark,
        crate::theme::ThemeMode::Light,
    ] {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, mode);
        let mut sel_tid = Some(tid);
        let mut sel_clip = 0usize;
        let mut px_per_beat = 56.0f32;
        let mut seek_beat = None;
        let clips = session.project.tracks[0].audio_clips.clone();

        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                crate::audio_clip_bar::show(
                    ui,
                    &mut session,
                    tid,
                    &clips,
                    egui::Color32::from_rgb(100, 180, 255),
                );
                crate::timeline::show(
                    ui,
                    &mut session,
                    &mut crate::timeline::TimelineParams {
                        selected_track_id: &mut sel_tid,
                        selected_clip_idx: &mut sel_clip,
                        px_per_beat: &mut px_per_beat,
                        current_beat: 0.5,
                        seek_beat: &mut seek_beat,
                    },
                );
            });
        });
    }
}

#[test]
fn sprint24_patch_graph_and_package_menu_render_cleanly() {
    use crate::command::{Command, DeviceTarget};
    use crate::devices::{self, DevicesState};
    use std::collections::HashMap;

    let mut session = Session::new(starter_project(), None);
    let tid = session.project.tracks[0].id;
    session.apply(Command::ApplyDeviceChain {
        target: DeviceTarget::Track(tid),
        kinds: vec![
            "OscSine".to_string(),
            "FilterSVF".to_string(),
            "GainNode".to_string(),
        ],
    });
    session.apply(Command::ApplyTrackGraphPreset {
        track_id: tid,
        parallel: true,
    });

    for mode in [
        crate::theme::ThemeMode::Dark,
        crate::theme::ThemeMode::Light,
    ] {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, mode);
        let mut target_master = false;
        let mut show_picker = false;
        let mut search = String::new();
        let mut filter = crate::catalog::DeviceBrowserFilter::All;
        let mut new_param_names = HashMap::new();
        let mut chain_clipboard = None;
        let mut midi_learn_target = None;

        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let _ = devices::show(
                    ui,
                    &mut session,
                    DevicesState {
                        selected_track_id: Some(tid),
                        target_master: &mut target_master,
                        show_picker: &mut show_picker,
                        search: &mut search,
                        filter: &mut filter,
                        new_param_names: &mut new_param_names,
                        chain_clipboard: &mut chain_clipboard,
                        midi_learn_target: &mut midi_learn_target,
                    },
                );
            });
        });
    }
}

#[test]
fn sprint25_assets_modal_renders_cleanly_in_dark_and_light() {
    use crate::command::Command;
    let mut session = Session::new(starter_project(), None);
    let tid = session.project.tracks[0].id;
    session
        .project
        .assets
        .push(summoner_project::schema::AssetConfig {
            id: "kick_loop".to_string(),
            hash: "deadbeef0123456789abcdef".to_string(),
            path: "missing/kick_loop.wav".to_string(),
            auto_slice: false,
            slice_threshold: 0.15,
        });
    session.apply(Command::AddLibraryMount {
        name: "demo_lib".to_string(),
        path: "missing/demo.spack".to_string(),
        read_only: true,
    });
    session.apply(Command::SetTrackInstrumentPreset {
        track_id: tid,
        preset_uri: Some("pack://demo/presets/kit.preset.toml".to_string()),
    });

    for mode in [
        crate::theme::ThemeMode::Dark,
        crate::theme::ThemeMode::Light,
    ] {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, mode);
        let mut open = true;
        let mut state = crate::assets_modal::AssetsModalState {
            verify_report: crate::session_assets::verify_project_assets(&session.project),
            cached_packs: Some(Vec::new()),
            status_line: "Verified 0/1 asset(s) OK".to_string(),
            last_mounts_len: session.project.library_mounts.len(),
        };
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            crate::assets_modal::show(ctx, &mut open, &mut session, &mut state, Some(tid));
        });
    }
}

#[test]
fn sprint26_audio_settings_with_latency_probe_renders_cleanly() {
    let session = Session::new(starter_project(), None);
    let report = summoner_engine::run_loopback_matrix_diagnostic(48_000, 128, 12.0);
    for mode in [
        crate::theme::ThemeMode::Dark,
        crate::theme::ThemeMode::Light,
    ] {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, mode);
        ctx.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("audio_settings_input_devices"),
                Vec::<summoner_engine::AudioDeviceInfo>::new(),
            );
            d.insert_temp(
                egui::Id::new("audio_settings_midi_out_ports"),
                Vec::<summoner_engine::MidiPortInfo>::new(),
            );
            d.insert_temp(egui::Id::new("audio_settings_probe_report"), report.clone());
        });
        let mut open = true;
        let mut settings = summoner_engine::AudioEngineSettings::default();
        let mut cached_devs = Some(Vec::new());
        let mut cached_midi = Some(Vec::new());
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            let _ = crate::audio_settings::show(
                ctx,
                &mut open,
                &mut settings,
                &mut cached_devs,
                &mut cached_midi,
                crate::audio_settings::EngineStats {
                    cpu_load_pct: 4.2,
                    xruns: 0,
                    reconnects: 0,
                    project: &session.project,
                    project_path: None,
                },
            );
        });
    }
}

#[test]
fn sprint27_export_options_interop_buttons_render_cleanly() {
    for mode in [
        crate::theme::ThemeMode::Dark,
        crate::theme::ThemeMode::Light,
    ] {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, mode);
        let mut open = true;
        let mut opts = crate::export_settings::ExportOptions::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            let _ = crate::export_settings::show(ctx, &mut open, &mut opts);
        });
    }
}

#[test]
fn sprint28_history_and_project_doctor_modal_renders_cleanly() {
    for mode in [
        crate::theme::ThemeMode::Dark,
        crate::theme::ThemeMode::Light,
    ] {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, mode);
        let mut session = Session::new(
            starter_project(),
            Some(std::path::PathBuf::from("session.toml")),
        );
        let mut dag =
            summoner_project::git_dag::GitSessionDag::new(session.project.clone(), "producer");
        let mut next = session.project.clone();
        next.transport.bpm = 132.0;
        dag.create_friendly_milestone("Chorus lift", next);
        let patch = dag.export_patch();

        let mut state = crate::history_modal::HistoryModalState {
            dag: Some(dag),
            warnings: Some(vec![
                "Legacy schema version 1.0 detected — run Migrate Schema to upgrade to 1.1.0"
                    .to_string(),
            ]),
            repo_status: Some(Ok(summoner_project::git_dag::GitRepoStatus {
                branch: "master".to_string(),
                branches: vec!["master".to_string(), "patch/idea-1".to_string()],
                commits: vec![summoner_project::git_dag::GitCommitSummary {
                    id: "abcdef1234567890".to_string(),
                    short_id: "abcdef123456".to_string(),
                    author: "Summoner DAW".to_string(),
                    timestamp: 0,
                    message: "Initial session".to_string(),
                }],
            })),
            patch_preview: Some(patch),
            status: Some("Ready.".to_string()),
            ..Default::default()
        };
        let mut open = true;
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            crate::history_modal::show(ctx, &mut open, &mut session, &mut state);
        });
    }
}

#[test]
fn sprint29_piano_roll_articulation_matrix_and_expr_lane_render_cleanly() {
    for mode in [
        crate::theme::ThemeMode::Dark,
        crate::theme::ThemeMode::Light,
    ] {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, mode);
        use crate::command::Command;
        let mut session = Session::new(starter_project(), None);
        session.apply(Command::AddTrack {
            name: "Solo Violin".to_string(),
            instrument: "Violin".to_string(),
        });
        let tid = session.project.tracks.last().unwrap().id;
        session.apply(Command::AddClip {
            track_id: tid,
            start_beat: 0.0,
            steps: 16,
            step_division: 0.25,
        });
        session.apply(Command::SetStepActive {
            track_id: tid,
            clip_idx: 0,
            step_idx: 0,
            active: true,
        });
        session.apply(Command::ApplyArticulationGesture {
            track_id: tid,
            clip_idx: 0,
            preset: crate::session_articulation::ArticulationGesturePreset::StringsPonticelloSweep,
        });
        let clip = crate::session::track_clip(session.project.tracks.last().unwrap(), 0)
            .unwrap()
            .clone();
        let mut base_octave = 4;
        let mut scale_fold = false;
        let mut paint_state = None;
        let mut audition_note = None;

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
                    crate::piano_roll::show(
                        ui,
                        &mut session,
                        crate::piano_roll::PianoRollCtx {
                            track_id: tid,
                            clip_idx: 0,
                            clip: &clip,
                            track_color: egui::Color32::LIGHT_BLUE,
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

#[test]
fn sprint35_piano_roll_polyphonic_chords_and_curve_tools_render_cleanly() {
    use crate::command::Command;
    use crate::session_chords::{ChordVoicingPreset, LaneCurveShape, LaneTarget};
    for mode in [theme::ThemeMode::Dark, theme::ThemeMode::Light] {
        let ctx = egui::Context::default();
        theme::apply(&ctx, mode);
        let mut session = Session::new(starter_project(), None);
        session.apply(Command::AddTrack {
            name: "Piano Chords".to_string(),
            instrument: "ConcertGrandPiano".to_string(),
        });
        let tid = session.project.tracks.last().unwrap().id;
        session.apply(Command::AddClip {
            track_id: tid,
            start_beat: 0.0,
            steps: 16,
            step_division: 0.25,
        });
        session.apply(Command::SetStepActive {
            track_id: tid,
            clip_idx: 0,
            step_idx: 0,
            active: true,
        });
        session.apply(Command::SetStepNote {
            track_id: tid,
            clip_idx: 0,
            step_idx: 0,
            note: 60.0,
        });
        session.apply(Command::ApplyClipChordVoicing {
            track_id: tid,
            clip_idx: 0,
            preset: ChordVoicingPreset::Seventh,
        });
        session.apply(Command::ApplyLaneCurve {
            track_id: tid,
            clip_idx: 0,
            target: LaneTarget::Velocity,
            start_step: 0,
            end_step: 15,
            start_val: 0.25,
            end_val: 0.95,
            shape: LaneCurveShape::SineArch,
        });
        let clip = crate::session::track_clip(session.project.tracks.last().unwrap(), 0)
            .unwrap()
            .clone();
        let mut base_octave = 4;
        let mut scale_fold = false;
        let mut paint_state = None;
        let mut audition_note = None;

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
                    crate::piano_roll::show(
                        ui,
                        &mut session,
                        crate::piano_roll::PianoRollCtx {
                            track_id: tid,
                            clip_idx: 0,
                            clip: &clip,
                            track_color: egui::Color32::LIGHT_BLUE,
                            track_instrument_kind: Some("ConcertGrandPiano"),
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

#[test]
fn sprint36_mixer_fft_spectrum_lufs_history_and_k_system_render_cleanly() {
    let mut scope = crate::scope::ScopeBuffer::new();
    scope.set_sample_rate(48_000);
    let sig: Vec<f32> = (0..1024)
        .map(|i| {
            let t = i as f32 / 48_000.0;
            (std::f32::consts::TAU * 440.0 * t).sin() * 0.45
                + (std::f32::consts::TAU * 2000.0 * t).sin() * 0.25
        })
        .collect();
    scope.push_slice(&sig[..512]);
    scope.push_slice(&sig[512..]);
    for i in 0..80 {
        let m = -18.0 + (i as f32 * 0.15).sin() * 4.5;
        scope.push_loudness(m, m - 0.8);
    }

    let telemetry = summoner_engine::MasterTelemetrySnapshot {
        peak_l: 0.72,
        peak_r: 0.68,
        true_peak_db: -1.2,
        momentary_lufs: -14.2,
        short_term_lufs: -14.8,
        integrated_lufs: -15.1,
        phase_correlation: 0.84,
    };

    for mode in [theme::ThemeMode::Dark, theme::ThemeMode::Light] {
        let ctx = egui::Context::default();
        theme::apply(&ctx, mode);
        let mut session = Session::new(starter_project(), None);
        session.project.k_system_scale = Some("K-14".to_string());
        let mut selected = session.project.tracks.first().map(|t| t.id);
        let mut snapshots = [None, None, None, None];
        let mut morph_t = 0.0;
        let collapsed = std::collections::HashSet::new();
        let mut midi_learn = None;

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
                    let _ = mixer::show(
                        ui,
                        &mut session,
                        &mut selected,
                        MixerMeters {
                            track_peaks: &[(0.5, 0.45), (0.4, 0.35)],
                            master_peaks: (0.72, 0.68),
                            master_lufs: -14.2,
                            telemetry,
                            scope: &scope,
                            snapshots: &mut snapshots,
                            morph_t: &mut morph_t,
                            collapsed_folders: &collapsed,
                            midi_learn_target: &mut midi_learn,
                        },
                    );
                });
            },
        );
        assert!(!out.shapes.is_empty());
    }
}

#[test]
fn sprint37_orchestral_templates_and_keyswitch_piano_roll_render_cleanly() {
    use crate::session_starter::SessionTemplate;
    let scope = crate::scope::ScopeBuffer::new();
    let telemetry = summoner_engine::MasterTelemetrySnapshot::default();
    for mode in [theme::ThemeMode::Dark, theme::ThemeMode::Light] {
        let ctx = egui::Context::default();
        theme::apply(&ctx, mode);
        let mut session = Session::new(SessionTemplate::ChamberPianoTrio.build(), None);
        let tid = session.project.tracks[0].id;
        let clip = crate::session::track_clip(&session.project.tracks[0], 0)
            .unwrap()
            .clone();
        for mut base_octave in [0i32, 4i32] {
            let mut scale_fold = false;
            let mut paint_state = None;
            let mut audition_note = None;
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
                        crate::piano_roll::show(
                            ui,
                            &mut session,
                            crate::piano_roll::PianoRollCtx {
                                track_id: tid,
                                clip_idx: 0,
                                clip: &clip,
                                track_color: egui::Color32::GOLD,
                                track_instrument_kind: Some("ConcertGrandPiano"),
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
        let mut selected = Some(tid);
        let mut snapshots = [None, None, None, None];
        let mut morph_t = 0.0;
        let collapsed = std::collections::HashSet::new();
        let mut midi_learn = None;
        let out_mix = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 800.0),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let _ = mixer::show(
                        ui,
                        &mut session,
                        &mut selected,
                        MixerMeters {
                            track_peaks: &[(0.4, 0.4), (0.3, 0.25), (0.3, 0.35), (0.2, 0.2)],
                            master_peaks: (0.55, 0.52),
                            master_lufs: -18.0,
                            telemetry,
                            scope: &scope,
                            snapshots: &mut snapshots,
                            morph_t: &mut morph_t,
                            collapsed_folders: &collapsed,
                            midi_learn_target: &mut midi_learn,
                        },
                    );
                });
            },
        );
        assert!(!out_mix.shapes.is_empty());
    }
}

// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Extended headless egui UI smoke tests (split from `ui_smoke_tests.rs`).

use crate::command::Command;
use crate::mixer::{self, MixerMeters};
use crate::session::{starter_project, Session};
use crate::theme::{self, ThemeMode};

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
            ..Default::default()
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

#[test]
fn sprint44_piano_roll_chord_id_and_harmony_inspector_render_cleanly() {
    let mut session = Session::new(starter_project(), None);
    let tid = session.project.tracks[0].id;
    session.apply(Command::AddChordEvent {
        beat: 0.0,
        duration_beats: 4.0,
        root_note: 2,
        quality: "min7".to_string(),
    });
    let t0 = &mut session.project.tracks[0];
    if let Some(clip) = t0.clips.first_mut().or(t0.sequence.as_mut()) {
        if clip.steps.len() >= 9 {
            clip.steps[0].active = true;
            clip.steps[0].note = 50.0;
            clip.steps[0].chord_notes = vec![53.0, 57.0, 60.0, 64.0]; // Dm9
            clip.steps[4].active = true;
            clip.steps[4].note = 55.0;
            clip.steps[4].chord_notes = vec![59.0, 62.0, 65.0, 69.0, 76.0]; // G13
            clip.steps[8].active = true;
            clip.steps[8].note = 48.0;
            clip.steps[8].chord_notes = vec![52.0, 55.0, 59.0]; // Cmaj7
        }
    }
    let clip = session.project.tracks[0]
        .clips
        .first()
        .or(session.project.tracks[0].sequence.as_ref())
        .expect("clip")
        .clone();
    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        let ctx = egui::Context::default();
        theme::apply(&ctx, mode);
        let mut base_octave = 3i32;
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
                            scale_type: "Major",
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
fn sprint45_timeline_draggable_markers_tempo_ramps_and_meters_render_cleanly() {
    let mut session = Session::new(starter_project(), None);
    let tid = session.project.tracks[0].id;
    for (name, beat) in [
        ("Intro", 0.0),
        ("Verse", 8.0),
        ("Chorus", 16.0),
        ("Bridge", 24.0),
        ("Outro", 32.0),
    ] {
        session.apply(Command::AddMarker {
            name: name.to_string(),
            beat,
        });
    }
    session.apply(Command::UpsertTempoPoint {
        beat: 8.0,
        bpm: 148.0,
        ramp_length_beats: 4.0,
    });
    session.apply(Command::UpsertMeterPoint {
        beat: 16.0,
        numerator: 5,
        denominator: 4,
    });
    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        let ctx = egui::Context::default();
        theme::apply(&ctx, mode);
        let mut selected_track_id = Some(tid);
        let mut selected_clip_idx = 0usize;
        let mut px_per_beat = 42.0_f32;
        let mut seek_beat = None;
        let out = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 600.0),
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
                            current_beat: 10.0,
                            seek_beat: &mut seek_beat,
                        },
                    );
                });
            },
        );
        assert!(!out.shapes.is_empty());
    }
}

#[test]
fn sprint47_piano_roll_selection_bar_and_micro_timing_lane_render_cleanly() {
    let mut session = Session::new(starter_project(), None);
    let tid = session.project.tracks[0].id;
    let t0 = &mut session.project.tracks[0];
    if let Some(clip) = t0.clips.first_mut().or(t0.sequence.as_mut()) {
        if clip.steps.len() >= 4 {
            clip.steps[0].active = true;
            clip.steps[0].micro_shift = -12;
            clip.steps[2].active = true;
            clip.steps[2].micro_shift = 18;
        }
    }
    let clip = session.project.tracks[0]
        .clips
        .first()
        .or(session.project.tracks[0].sequence.as_ref())
        .expect("clip")
        .clone();
    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        let ctx = egui::Context::default();
        theme::apply(&ctx, mode);
        ctx.data_mut(|d| {
            d.insert_temp(
                egui::Id::new(("pr_selected_steps", tid, 0usize)),
                vec![0usize, 2usize],
            );
        });
        let mut base_octave = 3i32;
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
                            scale_type: "Major",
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
fn sprint49_mixer_routing_matrix_and_sidechain_patchbay_render_cleanly() {
    let mut session = Session::new(starter_project(), None);
    let t0_id = session.project.tracks[0].id;
    let t1_id = session.project.tracks[1].id;
    session.apply(Command::AddBusTrack {
        name: "Drum Bus".to_string(),
    });
    let bus_id = session.project.tracks.last().unwrap().id;
    session.apply(Command::AddReturnTrack {
        name: "Verb".to_string(),
        effect_kind: "ReverbNode".to_string(),
    });
    let ret_id = session.project.tracks.last().unwrap().id;

    session.apply(Command::SetTrackBusTarget {
        track_id: t0_id,
        bus_target: Some("Drum Bus".to_string()),
    });
    session.apply(Command::SetTrackSend {
        source_track_id: t0_id,
        target_return_id: ret_id,
        amount: 0.45,
    });
    session.apply(Command::ToggleTrackSendPreFader {
        source_track_id: t0_id,
        target_return_id: ret_id,
    });
    session.apply(Command::SetTrackSend {
        source_track_id: t1_id,
        target_return_id: ret_id,
        amount: 0.25,
    });
    session.apply(Command::ToggleTrackSendMute {
        source_track_id: t1_id,
        target_return_id: ret_id,
    });
    session.apply(Command::SetTrackSidechain {
        dest_track_id: t1_id,
        source_track_id: Some(t0_id),
        threshold_db: -18.0,
        ratio: 4.0,
        release_ms: 120.0,
        route_to_aux_input: false,
    });
    session.apply(Command::SetTrackSidechain {
        dest_track_id: bus_id,
        source_track_id: Some(t1_id),
        threshold_db: -20.0,
        ratio: 3.0,
        release_ms: 100.0,
        route_to_aux_input: true,
    });

    let scope = crate::scope::ScopeBuffer::default();
    let mut snapshots = [None, None, None, None];
    let mut morph_t = 0.0_f32;
    let collapsed_folders = std::collections::HashSet::new();
    let mut midi_learn_target = None;
    let mut selected_track_id = Some(t0_id);
    let peaks = [(0.85_f32, 0.80_f32), (0.4, 0.35), (0.2, 0.2), (0.1, 0.1)];

    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        for tab in [0u8, 1, 2] {
            let ctx = egui::Context::default();
            theme::apply(&ctx, mode);
            ctx.data_mut(|d| {
                d.insert_temp(egui::Id::new("mixer_show_routing_matrix"), true);
                d.insert_temp(egui::Id::new("mixer_routing_tab"), tab);
            });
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
                        let _ = crate::mixer::show(
                            ui,
                            &mut session,
                            &mut selected_track_id,
                            crate::mixer::MixerMeters {
                                track_peaks: &peaks,
                                master_peaks: (0.7, 0.65),
                                master_lufs: -13.0,
                                telemetry: summoner_engine::MasterTelemetrySnapshot::default(),
                                scope: &scope,
                                snapshots: &mut snapshots,
                                morph_t: &mut morph_t,
                                collapsed_folders: &collapsed_folders,
                                midi_learn_target: &mut midi_learn_target,
                            },
                        );
                    });
                },
            );
            assert!(!out.shapes.is_empty());
        }
    }
}

#[test]
fn sprint51_preset_browser_ab_compare_and_assets_filter_render_cleanly() {
    let mut session = Session::new(starter_project(), None);
    let tid = session.project.tracks[0].id;
    let mut target_master = false;
    let mut show_picker = false;
    let mut search = String::new();
    let mut filter = crate::catalog::DeviceBrowserFilter::All;
    let mut new_param_names = std::collections::HashMap::new();
    let mut chain_clipboard = None;
    let mut midi_learn_target = None;

    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        let ctx = egui::Context::default();
        theme::apply(&ctx, mode);
        ctx.data_mut(|d| {
            d.insert_temp(egui::Id::new("dev_show_preset_browser"), true);
            d.insert_temp(
                egui::Id::new("dev_preset_favorites_store"),
                crate::preset_catalog::PresetFavoritesStore::default(),
            );
        });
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
                    let _ = crate::devices::show(
                        ui,
                        &mut session,
                        crate::devices::DevicesState {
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
            },
        );
        assert!(!out.shapes.is_empty());

        let mut assets_open = true;
        let mut assets_state = crate::assets_modal::AssetsModalState {
            favorites: Some(crate::preset_catalog::PresetFavoritesStore::default()),
            ..Default::default()
        };
        let out_assets = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 800.0),
                )),
                ..Default::default()
            },
            |ctx| {
                crate::assets_modal::show(
                    ctx,
                    &mut assets_open,
                    &mut session,
                    &mut assets_state,
                    Some(tid),
                );
            },
        );
        assert!(!out_assets.shapes.is_empty());
    }
}

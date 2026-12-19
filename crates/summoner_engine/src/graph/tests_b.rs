// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use super::factory::*;
use super::runner::*;
use super::schedule::*;
use summoner_core::node::NodeEvent;
use summoner_project::create_default_project;

#[test]
fn test_scale_lock_and_chord_track_in_schedule_and_smooth_automation() {
    use summoner_project::schema::{
        AutomationEventConfig, AutomationLaneConfig, AutomationMode, ChordEventConfig,
        KeyPointConfig, SequenceConfig, TrackConfig, TrackerStepConfig, TransportConfig,
    };

    let mut transport = TransportConfig {
        sample_rate: 44100,
        bpm: 120.0,
        ..Default::default()
    };
    transport.key_points.push(KeyPointConfig {
        beat: 0.0,
        root_note: 0, // C Major
        scale_type: "Major".to_string(),
    });
    transport.chord_track.push(ChordEventConfig {
        beat: 2.0,
        duration_beats: 2.0,
        root_note: 5, // F (+5 from C)
        quality: "Maj".to_string(),
        bass_note: None,
    });

    let mut tc = TrackConfig {
        id: 7,
        scale_lock: true,
        follow_chord_track: true,
        automation_mode: AutomationMode::Read,
        ..Default::default()
    };
    tc.sequence = Some(SequenceConfig {
        start_beat: 0.0,
        step_division: 2.0,
        steps: vec![
            TrackerStepConfig {
                note: 61.0,
                velocity: 0.9,
                active: true,
                ..Default::default()
            },
            TrackerStepConfig {
                note: 60.0,
                velocity: 0.9,
                active: true,
                ..Default::default()
            },
        ],
        ..Default::default()
    });

    let lanes = vec![AutomationLaneConfig {
        param_id: "cutoff".to_string(),
        track_id: 7,
        node_idx: None,
        events: vec![
            AutomationEventConfig::at_frame(0, 0.0),
            AutomationEventConfig::at_frame(256, 1.0),
        ],
    }];

    let sched = build_schedule_with_transport(&tc, &lanes, &transport);
    let note_ons: Vec<u8> = sched
        .iter()
        .filter_map(|s| match s.event {
            NodeEvent::NoteOn { note, .. } => Some(note),
            _ => None,
        })
        .collect();
    assert_eq!(note_ons.len(), 2);
    assert!(matches!(note_ons[0] % 12, 0 | 2 | 4 | 5 | 7 | 9 | 11));
    assert_eq!(note_ons[1], 65);

    let interp_params: Vec<(u64, f32)> = sched
        .iter()
        .filter_map(|s| match s.event {
            NodeEvent::SetParam { id: 0, value } => Some((s.frame, value)),
            _ => None,
        })
        .collect();
    assert_eq!(interp_params.len(), 5);
    assert!(interp_params
        .iter()
        .any(|&(f, v)| f == 128 && (v - 0.5).abs() < 1e-5));
}

#[test]
fn test_frozen_track_playback_zero_alloc_and_mixer_automation() {
    use summoner_core::allocator::AllocGuard;
    use summoner_project::schema::{
        AutomationEventConfig, AutomationLaneConfig, AutomationMode, TrackConfig,
    };

    let mut project = create_default_project("Frozen Track Test");
    project.tracks.clear();
    project.tracks.push(TrackConfig {
        id: 1,
        name: "Frozen Synth".to_string(),
        channels: 2,
        gain: 1.0,
        is_frozen: true,
        frozen_buffer: Some(vec![0.4f32; 512 * 2]),
        automation_mode: AutomationMode::Read,
        ..Default::default()
    });
    project.automation_lanes.push(AutomationLaneConfig {
        param_id: "track.gain".to_string(),
        track_id: 1,
        node_idx: None,
        events: vec![
            AutomationEventConfig::at_frame(0, 0.25),
            AutomationEventConfig::at_frame(200, 0.75),
        ],
    });

    let mut runner = GraphRunner::new(&project);
    let mut out_l = [0.0f32; 128];
    let mut out_r = [0.0f32; 128];
    let ctx = summoner_core::node::ProcessContext::new(44100, 120.0, 100);
    {
        let _guard = AllocGuard::new();
        runner.process_block(128, &ctx, &mut [&mut out_l, &mut out_r]);
    }
    assert!((out_l[0] - 0.2).abs() < 1e-4, "got {}", out_l[0]);
    assert!((out_r[0] - 0.2).abs() < 1e-4);
}

#[test]
fn test_folder_stack_and_bus_solo_propagation_and_pan_laws() {
    use summoner_core::allocator::AllocGuard;
    use summoner_core::panner::PanLaw;
    use summoner_project::schema::TrackConfig;

    let mut project = create_default_project("Folder & Pan Law Test");
    project.tracks.clear();

    let child_id = 1;
    let folder_id = 2;
    let bus_id = 3;

    project.tracks.push(TrackConfig {
        id: child_id,
        name: "Child Osc".to_string(),
        parent_folder_id: Some(folder_id),
        pan: 0.0,
        pan_law: PanLaw::EqualPower3dB,
        is_frozen: true,
        frozen_buffer: Some(vec![1.0f32; 256 * 2]),
        ..Default::default()
    });
    project.tracks.push(TrackConfig {
        id: folder_id,
        name: "Synth Folder".to_string(),
        is_folder_track: true,
        bus_target: Some("Main Bus".to_string()),
        soloed: true,
        ..Default::default()
    });
    project.tracks.push(TrackConfig {
        id: bus_id,
        name: "Main Bus".to_string(),
        is_bus_track: true,
        ..Default::default()
    });

    let mut runner = GraphRunner::new(&project);
    let mut out_l = [0.0f32; 64];
    let mut out_r = [0.0f32; 64];
    let ctx = summoner_core::node::ProcessContext::new(44100, 120.0, 0);
    {
        let _guard = AllocGuard::new();
        runner.process_block(64, &ctx, &mut [&mut out_l, &mut out_r]);
    }

    // Soloing folder keeps child and destination Main Bus audible with -3dB EqualPower (~0.7071)
    let expected = std::f32::consts::FRAC_1_SQRT_2;
    assert!((out_l[0] - expected).abs() < 1e-4, "got {}", out_l[0]);
    assert!((out_r[0] - expected).abs() < 1e-4, "got {}", out_r[0]);
    assert!(runner.track_telemetry[2][0].peak > 0.5);
}

#[test]
fn test_sidechain_matrix_ducking_and_reference_track_ab_zero_alloc() {
    use summoner_core::allocator::AllocGuard;
    use summoner_project::schema::{SidechainRouteConfig, SoloMode, TrackConfig};

    let mut project = create_default_project("Sidechain Matrix & Ref A/B");
    project.tracks.clear();

    // Track 1: Kick key source (loud constant trigger)
    project.tracks.push(TrackConfig {
        id: 1,
        name: "Kick".to_string(),
        is_frozen: true,
        frozen_buffer: Some(vec![0.8f32; 256 * 2]),
        ..Default::default()
    });
    // Track 2: Bass target ducked by Kick
    project.tracks.push(TrackConfig {
        id: 2,
        name: "Bass".to_string(),
        is_frozen: true,
        frozen_buffer: Some(vec![1.0f32; 256 * 2]),
        ..Default::default()
    });
    // Track 3: Reference mix track
    project.tracks.push(TrackConfig {
        id: 3,
        name: "Reference".to_string(),
        is_frozen: true,
        frozen_buffer: Some(vec![0.33f32; 256 * 2]),
        ..Default::default()
    });

    project.sidechain_routes.push(SidechainRouteConfig {
        source_track_id: 1,
        dest_track_id: 2,
        send_gain: 1.0,
        hpf_hz: 0.0,
        lpf_hz: 20000.0,
        threshold_db: -20.0,
        ratio: 8.0,
        attack_ms: 0.1,
        release_ms: 50.0,
        enabled: true,
        ..Default::default()
    });
    project.reference_track_id = Some(3);
    project.reference_ab_active = false;

    let mut runner = GraphRunner::new(&project);
    let mut out_l = [0.0f32; 64];
    let mut out_r = [0.0f32; 64];
    let ctx = summoner_core::node::ProcessContext::new(44100, 120.0, 0);
    {
        let _guard = AllocGuard::new();
        runner.process_block(64, &ctx, &mut [&mut out_l, &mut out_r]);
    }

    // Gain reduction must engage on Bass route
    assert!(runner.sidechain_routes[0].current_gr_db < -1.0);
    // Combined output should be less than un-ducked 0.8 + 1.0 = 1.8
    assert!(out_l[63] < 1.6, "expected ducked mix, got {}", out_l[63]);

    // Engage Reference A/B: outputs Track 3 cleanly at unity (0.33) with zero allocations
    runner.reference_ab_active = true;
    {
        let _guard = AllocGuard::new();
        runner.process_block(64, &ctx, &mut [&mut out_l, &mut out_r]);
    }
    assert!((out_l[0] - 0.33).abs() < 1e-4, "got {}", out_l[0]);

    // Verify PFL solo bypasses normal channel fader
    runner.reference_ab_active = false;
    runner.tracks[0].soloed = true;
    runner.tracks[0].gain = 0.0;
    runner.track_meta[0].solo_mode = SoloMode::Pfl;
    {
        let _guard = AllocGuard::new();
        runner.process_block(64, &ctx, &mut [&mut out_l, &mut out_r]);
    }
    assert!((out_l[0] - 0.8).abs() < 1e-4, "PFL should ignore fader=0");
}

#[test]
fn test_m2_work_stealing_scheduler_and_200_track_zero_alloc_soak() {
    let report = GraphRunner::run_zero_alloc_soak_and_fuzz(200, 16, 128)
        .expect("200-track zero-alloc soak & fuzz should succeed");
    assert_eq!(report.num_tracks, 200);
    assert_eq!(report.blocks_rendered, 16);
    assert_eq!(report.frames_rendered, 2048);
    assert!(!report.nan_or_inf_detected);
    assert!(report.deterministic_parity);
    assert!(report.peak_abs_sample > 0.0);
    // 1 warm-up block + 16 soak blocks across 200 tracks = 3400 stage tasks dispatched
    assert_eq!(report.tasks_dispatched, 200 * 17);
}

#[test]
fn test_m2_full_cross_bus_folder_sidechain_pdc_phase_alignment() {
    use summoner_core::allocator::AllocGuard;
    use summoner_core::audio::Sample;
    use summoner_core::node::{AudioNode, ProcessContext};
    use summoner_project::schema::TrackConfig;

    struct FixedDelayTestNode {
        latency: usize,
        ring_l: [f32; 256],
        ring_r: [f32; 256],
        pos: usize,
    }

    impl FixedDelayTestNode {
        fn new(latency: usize) -> Self {
            Self {
                latency,
                ring_l: [0.0; 256],
                ring_r: [0.0; 256],
                pos: 0,
            }
        }
    }

    impl AudioNode for FixedDelayTestNode {
        fn name(&self) -> &str {
            "FixedDelayTestNode"
        }

        fn latency_samples(&self) -> usize {
            self.latency
        }

        fn process(
            &mut self,
            input: &[&[Sample]],
            output: &mut [&mut [Sample]],
            _ctx: &ProcessContext,
        ) {
            let len = output[0].len();
            for i in 0..len {
                let in_l = input.first().and_then(|c| c.get(i)).copied().unwrap_or(0.0);
                let in_r = input.get(1).and_then(|c| c.get(i)).copied().unwrap_or(in_l);
                let read = (self.pos + 256 - self.latency) % 256;
                output[0][i] = self.ring_l[read];
                if output.len() > 1 {
                    output[1][i] = self.ring_r[read];
                }
                self.ring_l[self.pos] = in_l;
                self.ring_r[self.pos] = in_r;
                self.pos = (self.pos + 1) % 256;
            }
        }
    }

    let mut project = create_default_project("M2 Topological PDC Test");
    project.tracks.clear();

    let mut impulse_buf = vec![0.0f32; 256 * 2];
    impulse_buf[0] = 1.0;
    impulse_buf[1] = 1.0;

    // Track 0: feeds Folder 3 -> Bus 4 (Stage 0 node latency = 20 samples)
    project.tracks.push(TrackConfig {
        id: 1,
        name: "Synth Child".to_string(),
        parent_folder_id: Some(3),
        pan_law: summoner_core::panner::PanLaw::Linear0dB,
        is_frozen: false,
        ..Default::default()
    });
    // Track 1: Direct to Master (Stage 0 node latency = 15 samples)
    project.tracks.push(TrackConfig {
        id: 2,
        name: "Direct Parallel".to_string(),
        pan_law: summoner_core::panner::PanLaw::Linear0dB,
        is_frozen: false,
        ..Default::default()
    });
    // Track 2: Folder 3 -> Bus 4 (Folder latency = 10 samples)
    project.tracks.push(TrackConfig {
        id: 3,
        name: "Synth Folder".to_string(),
        is_folder_track: true,
        bus_target: Some("Drum Bus".to_string()),
        pan_law: summoner_core::panner::PanLaw::Linear0dB,
        ..Default::default()
    });
    // Track 3: Subgroup Bus 4 (Bus latency = 50 samples)
    project.tracks.push(TrackConfig {
        id: 4,
        name: "Drum Bus".to_string(),
        is_bus_track: true,
        pan_law: summoner_core::panner::PanLaw::Linear0dB,
        ..Default::default()
    });

    let mut runner = GraphRunner::new(&project);
    // Inject impulse at frame 0 into both Track 0 and Track 1 clips/buffers via nodes with fixed latency
    struct ImpulsePrefixNode(bool, usize, [f32; 256], [f32; 256], usize);
    impl AudioNode for ImpulsePrefixNode {
        fn name(&self) -> &str {
            "ImpulsePrefixNode"
        }
        fn latency_samples(&self) -> usize {
            self.1
        }
        fn process(
            &mut self,
            _input: &[&[Sample]],
            output: &mut [&mut [Sample]],
            _ctx: &ProcessContext,
        ) {
            if !self.0 {
                output[0][0] = 0.5;
                if output.len() > 1 {
                    output[1][0] = 0.5;
                }
                self.0 = true;
            }
            let len = output[0].len();
            for i in 0..len {
                let in_l = output[0][i];
                let in_r = if output.len() > 1 { output[1][i] } else { in_l };
                let read = (self.4 + 256 - self.1) % 256;
                output[0][i] = self.2[read];
                if output.len() > 1 {
                    output[1][i] = self.3[read];
                }
                self.2[self.4] = in_l;
                self.3[self.4] = in_r;
                self.4 = (self.4 + 1) % 256;
            }
        }
    }

    runner.tracks[0].add_node(Box::new(ImpulsePrefixNode(
        false, 20, [0.0; 256], [0.0; 256], 0,
    )));
    runner.tracks[1].add_node(Box::new(ImpulsePrefixNode(
        false, 15, [0.0; 256], [0.0; 256], 0,
    )));
    runner.tracks[2].add_node(Box::new(FixedDelayTestNode::new(10)));
    runner.tracks[3].add_node(Box::new(FixedDelayTestNode::new(50)));

    runner.recalculate_pdc();

    // Total system path: Child(20) + Folder(10) + Bus(50) = 80 samples
    assert_eq!(runner.total_pdc_latency_samples(), 80);
    assert_eq!(runner.track_pdc_delay_samples(0), 0);
    assert_eq!(runner.track_pdc_delay_samples(1), 65);
    assert_eq!(runner.track_pdc_delay_samples(2), 0);
    assert_eq!(runner.track_pdc_delay_samples(3), 0);

    let mut out_l = [0.0f32; 128];
    let mut out_r = [0.0f32; 128];
    let ctx = ProcessContext::new(48000, 120.0, 0);
    {
        let _guard = AllocGuard::new();
        runner.process_block(128, &ctx, &mut [&mut out_l, &mut out_r]);
    }

    // Both impulses (0.5 each) must sum constructively on the exact same sample frame 80 (~1.0),
    // with zero smearing or offset elsewhere in the block!
    assert!(
        (out_l[80] - 1.0).abs() < 1e-4,
        "Expected constructive PDC alignment at sample 80, got {} (other nonzero: {:?})",
        out_l[80],
        out_l
            .iter()
            .enumerate()
            .filter(|&(_, v)| v.abs() > 1e-4)
            .collect::<Vec<_>>()
    );
}

#[test]
fn test_node_factory_sf2_slice_sampler_chiptune_vocoder_and_model_aliases() {
    let kinds = [
        "Sf2SoundFont",
        "SoundFontNode",
        "SfzSampler",
        "SliceSampler",
        "SliceSamplerNode",
        "LoopSlicer",
        "LoopSlicerNode",
        "SampleSlicerNode",
        "ChiptuneSynth",
        "ChiptuneTracker",
        "ChiptuneTrackerNode",
        "Vocoder",
        "VocoderNode",
        "VocoderMatrix",
        "VocoderMatrixNode",
        "GrandPianoModel",
        "ElectricPianoModel",
        "TonewheelOrganModel",
        "RotarySpeakerModel",
        "SitarModel",
        "PipeOrganModel",
        "ClavinetModel",
        "BowedStringModel",
        "ShakuhachiModel",
        "WaveguideBrassModel",
        "WoodwindJetModel",
        "TurkishNeyModel",
        "SteelpanModel",
        "GamelanGender",
        "BbdChorusNode",
        "ThroughZeroFlangerNode",
        "FilterBiquad",
        "StateVariableFilterNode",
    ];

    for kind in kinds {
        let cfg = summoner_project::schema::NodeConfig {
            kind: kind.to_string(),
            params: std::collections::HashMap::new(),
            plugin_state: None,
        };
        let node = NodeFactory::create_node_with_rate(&cfg, 44100);
        assert!(node.is_some(), "NodeFactory should instantiate '{}'", kind);
    }

    // Verify audio synthesis on NoteOn for the core new instruments
    let ctx = summoner_core::node::ProcessContext::new(44100, 120.0, 0);
    for playable in ["Sf2SoundFont", "SliceSampler", "ChiptuneTracker", "Vocoder"] {
        let cfg = summoner_project::schema::NodeConfig {
            kind: playable.to_string(),
            params: std::collections::HashMap::new(),
            plugin_state: None,
        };
        let mut node = NodeFactory::create_node_with_rate(&cfg, 44100).unwrap();
        node.handle_event(
            &NodeEvent::NoteOn {
                note: 38,
                velocity: 1.0,
            },
            &ctx,
        );
        let mut in_mod = vec![0.35f32; 512];
        for (i, s) in in_mod.iter_mut().enumerate() {
            *s = (2.0 * std::f32::consts::PI * 300.0 * i as f32 / 44100.0).sin() * 0.5;
        }
        let mut out_l = vec![0.0f32; 512];
        let mut out_r = vec![0.0f32; 512];
        let ins = [in_mod.as_slice()];
        let mut outs = [out_l.as_mut_slice(), out_r.as_mut_slice()];
        node.process(&ins, &mut outs, &ctx);
        let energy: f32 = out_l.iter().map(|s| s * s).sum();
        assert!(
            energy > 1e-5,
            "'{}' should emit audio after NoteOn",
            playable
        );
    }
}

#[test]
fn test_per_track_dynamic_scale_and_root_automation() {
    use summoner_project::schema::{
        AutomationEventConfig, AutomationLaneConfig, AutomationMode, SequenceConfig, TrackConfig,
        TrackerStepConfig, TransportConfig,
    };

    let sample_rate = 44100u32;
    let bpm = 120.0f64;
    // 1 beat at 120 BPM = 0.5s = 22050 frames
    let beat4_frame = sample_rate as u64 * 2;
    let transport = TransportConfig {
        sample_rate,
        bpm,
        ..Default::default()
    };

    // Two steps of D#4 (63): beat 0 and beat 4.
    let make_step = |note: f64| TrackerStepConfig {
        active: true,
        note,
        velocity: 0.9,
        gate: 0.5,
        ..Default::default()
    };
    let tc = TrackConfig {
        id: 42,
        name: "Dynamic Scale Track".to_string(),
        automation_mode: AutomationMode::Read,
        scale_lock: true,
        root_note: 0,
        scale_type: "Major".to_string(),
        sequence: Some(SequenceConfig {
            start_beat: 0.0,
            step_division: 4.0,
            steps: vec![make_step(63.0), make_step(63.0)],
            ..Default::default()
        }),
        ..Default::default()
    };

    // Automate track.scale from 0 (Major -> D#4 snaps away from Eb4 to D4=62 or E4=64)
    // at beat 0 to 1 (Minor -> D#4/Eb4 IS in C Minor = 63) before beat 4, and ensure zero
    // spurious SetParam events are generated for track.scale/track.root_note.
    let lanes = vec![
        AutomationLaneConfig {
            param_id: "track.root_note".to_string(),
            track_id: 42,
            node_idx: None,
            events: vec![
                AutomationEventConfig::at_frame(0, 0.0),           // C
                AutomationEventConfig::at_frame(beat4_frame, 0.0), // C
            ],
        },
        AutomationLaneConfig {
            param_id: "track.scale".to_string(),
            track_id: 42,
            node_idx: None,
            events: vec![
                AutomationEventConfig::at_frame(0, 0.0),           // Major
                AutomationEventConfig::at_frame(beat4_frame, 1.0), // Minor
            ],
        },
    ];

    let scheduled = build_schedule_with_transport(&tc, &lanes, &transport);
    let note_ons: Vec<(u64, u8)> = scheduled
        .iter()
        .filter_map(|ev| match ev.event {
            NodeEvent::NoteOn { note, .. } => Some((ev.frame, note)),
            _ => None,
        })
        .collect();
    assert_eq!(note_ons.len(), 2);
    // Beat 0 in C Major: 63 (D#) is outside C Major -> snapped to 62 (D) or 64 (E)
    assert_ne!(note_ons[0].1, 63);
    // Beat 4 in C Minor: 63 (Eb) is in C Minor -> stays 63
    assert_eq!(note_ons[1].1, 63);

    // No SetParam events emitted for track.scale or track.root_note
    let spurious_set_params = scheduled
        .iter()
        .filter(|ev| matches!(ev.event, NodeEvent::SetParam { .. }))
        .count();
    assert_eq!(spurious_set_params, 0);
}

#[test]
fn test_catalog_alias_tables_are_sorted_and_non_passthrough() {
    use super::catalog_aliases_a::CATALOG_ALIASES_A;
    use super::catalog_aliases_b::CATALOG_ALIASES_B;

    let canonicals: std::collections::HashSet<&'static str> =
        NodeFactory::registered_kinds().into_iter().collect();

    for (table_name, table) in [
        ("CATALOG_ALIASES_A", CATALOG_ALIASES_A),
        ("CATALOG_ALIASES_B", CATALOG_ALIASES_B),
    ] {
        assert!(!table.is_empty(), "{table_name} must not be empty");
        for pair in table.windows(2) {
            assert!(
                pair[0].0 < pair[1].0,
                "{table_name} not strictly sorted: {:?} >= {:?}",
                pair[0].0,
                pair[1].0
            );
        }
        for &(alias, target) in table {
            assert_ne!(
                target, "PassthroughNode",
                "Catalog alias {alias} must not target PassthroughNode"
            );
            assert!(
                canonicals.contains(target),
                "Catalog alias {alias} targets unknown canonical {target}"
            );
            assert_eq!(
                NodeFactory::resolve_canonical(alias),
                Some(target),
                "resolve_canonical mismatch for {alias}"
            );
        }
    }

    // Verify local aliases in NODE_REGISTRY also resolve properly
    for reg in NODE_REGISTRY {
        assert_eq!(
            NodeFactory::resolve_canonical(reg.canonical),
            Some(reg.canonical)
        );
        for &alias in reg.aliases {
            assert_eq!(NodeFactory::resolve_canonical(alias), Some(reg.canonical));
        }
    }

    assert!(NodeFactory::resolve_canonical("CompletelyUnknownNodeKind123").is_none());
}

#[test]
fn test_two_independent_filters_on_single_synth_track_with_beats_and_curves() {
    use summoner_core::allocator::AllocGuard;
    use summoner_core::node::NodeEvent;
    use summoner_project::schema::{
        AutomationCurve, AutomationEventConfig, AutomationLaneConfig, AutomationMode, NodeConfig,
        SequenceConfig, TrackConfig, TrackerStepConfig, TransportConfig,
    };

    let mut project = create_default_project("Dual Filter Independent Automation");
    project.transport = TransportConfig {
        sample_rate: 48000,
        bpm: 120.0, // 24,000 frames/beat
        time_signature: "4/4".to_string(),
        ..Default::default()
    };
    project.tracks.clear();

    let mut tc = TrackConfig {
        id: 1,
        name: "Dual Filter Synth".to_string(),
        channels: 2,
        gain: 1.0,
        automation_mode: AutomationMode::Read,
        send_to_master: true,
        nodes: vec![
            NodeConfig {
                kind: "OscSaw".to_string(),
                params: Default::default(),
                plugin_state: None,
            },
            NodeConfig {
                kind: "FilterLadder".to_string(),
                params: Default::default(),
                plugin_state: None,
            },
            NodeConfig {
                kind: "FilterSVF".to_string(),
                params: Default::default(),
                plugin_state: None,
            },
        ],
        sequence: Some(SequenceConfig {
            start_beat: 0.0,
            step_division: 1.0,
            steps: vec![TrackerStepConfig {
                note: 48.0,
                velocity: 0.9,
                gate: 4.0,
                active: true,
                ..Default::default()
            }],
            ..Default::default()
        }),
        ..Default::default()
    };

    // Filter A (node_idx = 1): exponential cutoff sweep 200 Hz -> 3200 Hz over beats 0..2
    // Filter B (node.2.cutoff prefix): Hold curve jumping from 6000 Hz at beat 0 to 500 Hz at beat 2
    // Track mixer gain: beat-stamped Bezier fade-in over beats 0..2
    project.automation_lanes = vec![
        AutomationLaneConfig {
            track_id: 1,
            node_idx: Some(1),
            param_id: "cutoff".to_string(),
            events: vec![
                AutomationEventConfig::at_beat(0.0, 200.0).with_curve(AutomationCurve::Exponential),
                AutomationEventConfig::at_beat(2.0, 3200.0),
            ],
        },
        AutomationLaneConfig {
            track_id: 1,
            node_idx: None,
            param_id: "node.2.cutoff".to_string(),
            events: vec![
                AutomationEventConfig::at_beat(0.0, 6000.0).with_curve(AutomationCurve::Hold),
                AutomationEventConfig::at_beat(2.0, 500.0),
            ],
        },
        AutomationLaneConfig {
            track_id: 1,
            node_idx: None,
            param_id: "track.gain".to_string(),
            events: vec![
                AutomationEventConfig::at_beat(0.0, 0.2).with_bezier(0.8, 0.9),
                AutomationEventConfig::at_beat(2.0, 1.0),
            ],
        },
    ];

    let sched = build_schedule_with_transport(&tc, &project.automation_lanes, &project.transport);

    // 1. Zero SetParam events may target node 0 (SubSynth) or broadcast untargeted!
    assert!(
        !sched
            .iter()
            .any(|s| matches!(s.event, NodeEvent::SetParam { .. })
                && s.target_node != Some(1)
                && s.target_node != Some(2)),
        "targeted filter automation must not broadcast to node 0 (synth)"
    );

    // 2. Node 1 exponential sweep midpoint (beat 1.0 = frame 24,000): sqrt(200 * 3200) = 800 Hz
    let node1_mid = sched
        .iter()
        .filter(|s| s.target_node == Some(1))
        .min_by_key(|s| s.frame.abs_diff(24_000))
        .expect("node 1 midpoint event");
    if let NodeEvent::SetParam { id: 0, value } = node1_mid.event {
        assert!(
            (value - 800.0).abs() < 15.0,
            "expected ~800 Hz exponential midpoint, got {value}"
        );
    } else {
        panic!("expected SetParam id 0 for node 1");
    }

    // 3. Node 2 Hold curve must emit ONLY the two breakpoint events (frame 0 and frame 48,000)
    let node2_events: Vec<(u64, f32)> = sched
        .iter()
        .filter(|s| s.target_node == Some(2))
        .filter_map(|s| match s.event {
            NodeEvent::SetParam { id: 0, value } => Some((s.frame, value)),
            _ => None,
        })
        .collect();
    assert_eq!(node2_events, vec![(0, 6000.0), (48_000, 500.0)]);

    // 4. Changing BPM to 240.0 halves the beat-resolved frame positions automatically
    let mut fast_transport = project.transport.clone();
    fast_transport.bpm = 240.0;
    let fast_sched = build_schedule_with_transport(&tc, &project.automation_lanes, &fast_transport);
    let fast_node2: Vec<(u64, f32)> = fast_sched
        .iter()
        .filter(|s| s.target_node == Some(2))
        .filter_map(|s| match s.event {
            NodeEvent::SetParam { id: 0, value } => Some((s.frame, value)),
            _ => None,
        })
        .collect();
    assert_eq!(fast_node2, vec![(0, 6000.0), (24_000, 500.0)]);

    // 5. Full GraphRunner execution is audible and strictly zero-allocation on the RT thread
    tc.gain = 1.0;
    project.tracks.push(tc);
    let mut runner = GraphRunner::new(&project);
    let mut out_l = [0.0f32; 256];
    let mut out_r = [0.0f32; 256];
    let mut peak = 0.0f32;
    for blk in 0..8u64 {
        let ctx = summoner_core::node::ProcessContext::new(48000, 120.0, blk * 256);
        {
            let _guard = AllocGuard::new();
            runner.process_block(256, &ctx, &mut [&mut out_l, &mut out_r]);
        }
        for &s in out_l.iter().chain(out_r.iter()) {
            assert!(s.is_finite());
            peak = peak.max(s.abs());
        }
    }
    assert!(peak > 1e-4, "dual-filter track must produce audible signal");
}

#[test]
fn test_dynamic_tempo_map_schedules_notes_and_automation() {
    use summoner_project::schema::{
        AutomationEventConfig, AutomationLaneConfig, SequenceConfig, TempoPointConfig, TrackConfig,
        TrackerStepConfig,
    };

    let mut project = summoner_project::create_default_project("TempoMapTest");
    project.transport.sample_rate = 48_000;
    project.transport.bpm = 120.0;
    // Beat 0..2 at 120 BPM = 1.0 s (48_000 frames); Beat 2..4 at 240 BPM = 0.5 s (24_000 frames)
    project.transport.tempo_points = vec![
        TempoPointConfig {
            beat: 0.0,
            bpm: 120.0,
            curve: "jump".into(),
            target_bpm: None,
            ramp_length_beats: 0.0,
        },
        TempoPointConfig {
            beat: 2.0,
            bpm: 240.0,
            curve: "jump".into(),
            target_bpm: None,
            ramp_length_beats: 0.0,
        },
    ];
    let tc = TrackConfig {
        id: 1,
        name: "Lead".into(),
        channels: 2,
        gain: 1.0,
        sequence: Some(SequenceConfig {
            start_beat: 4.0,
            steps: vec![TrackerStepConfig::default()],
            ..Default::default()
        }),
        ..Default::default()
    };
    let lane = AutomationLaneConfig {
        track_id: 1,
        node_idx: Some(0),
        param_id: "cutoff".into(),
        events: vec![AutomationEventConfig::at_beat(4.0, 1200.0)],
    };
    let sched = build_schedule_with_transport(&tc, &[lane], &project.transport);
    let note_on_frame = sched
        .iter()
        .find_map(|s| matches!(s.event, NodeEvent::NoteOn { .. }).then_some(s.frame))
        .expect("scheduled NoteOn");
    let auto_frame = sched
        .iter()
        .find_map(|s| matches!(s.event, NodeEvent::SetParam { id: 0, .. }).then_some(s.frame))
        .expect("scheduled automation");
    assert_eq!(
        note_on_frame, 72_000,
        "beat 4 must land at 1.5s = 72000 frames"
    );
    assert_eq!(
        auto_frame, 72_000,
        "beat 4 automation must land at 72000 frames"
    );
}

#[test]
fn test_stereo_bus_compressor_preserves_stereo_width() {
    use summoner_project::schema::{NodeConfig, TrackConfig};

    let mut project = summoner_project::create_default_project("StereoBusComp");
    project.transport.sample_rate = 48_000;
    project.transport.bpm = 120.0;
    project.tracks = vec![
        TrackConfig {
            id: 1,
            name: "LeftOsc".into(),
            channels: 2,
            gain: 0.9,
            pan: -0.9,
            bus_target: Some("CompBus".into()),
            send_to_master: false,
            nodes: vec![NodeConfig {
                kind: "OscSine".into(),
                params: [("freq".into(), 220.0)].into_iter().collect(),
                plugin_state: None,
            }],
            ..Default::default()
        },
        TrackConfig {
            id: 2,
            name: "RightOsc".into(),
            channels: 2,
            gain: 0.9,
            pan: 0.9,
            bus_target: Some("CompBus".into()),
            send_to_master: false,
            nodes: vec![NodeConfig {
                kind: "OscSine".into(),
                params: [("freq".into(), 330.0)].into_iter().collect(),
                plugin_state: None,
            }],
            ..Default::default()
        },
        TrackConfig {
            id: 3,
            name: "CompBus".into(),
            channels: 2,
            gain: 1.0,
            is_bus_track: true,
            send_to_master: true,
            nodes: vec![NodeConfig {
                kind: "CompressorNode".into(),
                params: Default::default(),
                plugin_state: None,
            }],
            ..Default::default()
        },
    ];
    let mut runner = GraphRunner::new(&project);
    let mut out_l = [0.0f32; 512];
    let mut out_r = [0.0f32; 512];
    let ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
    runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);
    let side_energy: f32 = out_l
        .iter()
        .zip(out_r.iter())
        .map(|(l, r)| (l - r) * (l - r))
        .sum();
    assert!(
        side_energy > 0.1,
        "Bus CompressorNode must preserve stereo width, side_energy={side_energy}"
    );
}

#[test]
fn test_master_nodes_insert_chain_zero_alloc_and_audible() {
    use summoner_project::schema::{NodeConfig, TrackConfig};

    let mut project = summoner_project::create_default_project("MasterNodesTest");
    project.transport.sample_rate = 48_000;
    project.tracks = vec![TrackConfig {
        id: 1,
        name: "Tone".into(),
        channels: 2,
        gain: 0.9,
        send_to_master: true,
        nodes: vec![NodeConfig {
            kind: "OscSine".into(),
            params: [("freq".into(), 220.0)].into_iter().collect(),
            plugin_state: None,
        }],
        ..Default::default()
    }];
    // Add a master bus MultibandCompressor8Node + StereoCompressorNode insert chain
    project.master_nodes = vec![
        NodeConfig {
            kind: "CompressorNode".into(),
            params: Default::default(),
            plugin_state: None,
        },
        NodeConfig {
            kind: "MultibandCompressor8Node".into(),
            params: [("drive_db".into(), 6.0)].into_iter().collect(),
            plugin_state: None,
        },
    ];
    let mut runner = GraphRunner::new(&project);
    let mut out_l = [0.0f32; 256];
    let mut out_r = [0.0f32; 256];
    let ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
    let _guard = summoner_core::allocator::AllocGuard::new();
    runner.process_block(256, &ctx, &mut [&mut out_l, &mut out_r]);
    drop(_guard);
    let peak = out_l
        .iter()
        .chain(out_r.iter())
        .fold(0.0f32, |m, &x| m.max(x.abs()));
    assert!(
        peak > 0.05 && out_l.iter().chain(out_r.iter()).all(|x| x.is_finite()),
        "master_nodes chain must process audio cleanly, peak={peak}"
    );
}

#[test]
fn test_step_param_locks_modulate_synth_deterministically() {
    use summoner_project::schema::{
        NodeConfig, ProjectConfig, SequenceConfig, TrackConfig, TrackerStepConfig,
    };

    let build_proj = |lock_cutoff: bool| {
        let mut step = TrackerStepConfig {
            note: 60.0,
            velocity: 0.9,
            gate: 1.0,
            active: true,
            ..Default::default()
        };
        if lock_cutoff {
            step.param_locks.insert("freq".into(), 880.0);
        }
        let mut project = ProjectConfig::default();
        project.transport.sample_rate = 48_000;
        project.transport.bpm = 120.0;
        project.tracks = vec![TrackConfig {
            id: 1,
            name: "PLockTone".into(),
            channels: 2,
            gain: 0.8,
            send_to_master: true,
            nodes: vec![NodeConfig {
                kind: "OscSine".into(),
                params: [("freq".into(), 220.0)].into_iter().collect(),
                plugin_state: None,
            }],
            sequence: Some(SequenceConfig {
                start_beat: 0.0,
                step_division: 1.0,
                steps: vec![step],
                ..Default::default()
            }),
            ..Default::default()
        }];
        project
    };

    let render = |proj: &ProjectConfig| {
        let mut runner = GraphRunner::new(proj);
        let mut out_l = [0.0f32; 512];
        let mut out_r = [0.0f32; 512];
        let mut ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
        ctx.is_playing = true;
        runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);
        out_l
    };

    let unlocked = render(&build_proj(false));
    let locked = render(&build_proj(true));
    let max_diff = unlocked
        .iter()
        .zip(locked.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(
        max_diff > 0.2,
        "param_locks freq=880 must audibly override OscSine freq=220, max_diff={max_diff}"
    );
}

#[test]
fn test_vocoder_dual_input_sidechain_carrier_routing() {
    use summoner_project::schema::{NodeConfig, ProjectConfig, SidechainRouteConfig, TrackConfig};

    let build_proj = |route_carrier: bool| {
        let mut project = ProjectConfig::default();
        project.transport.sample_rate = 48_000;
        project.transport.bpm = 120.0;
        project.tracks = vec![
            TrackConfig {
                id: 1,
                name: "Modulator".into(),
                channels: 2,
                gain: 0.9,
                send_to_master: false,
                bus_target: Some("VocBus".into()),
                nodes: vec![NodeConfig {
                    kind: "OscSaw".into(),
                    params: [("freq".into(), 220.0)].into_iter().collect(),
                    plugin_state: None,
                }],
                ..Default::default()
            },
            TrackConfig {
                id: 2,
                name: "Carrier".into(),
                channels: 2,
                gain: 0.9,
                send_to_master: false,
                nodes: vec![NodeConfig {
                    kind: "OscSine".into(),
                    params: [("freq".into(), 880.0)].into_iter().collect(),
                    plugin_state: None,
                }],
                ..Default::default()
            },
            TrackConfig {
                id: 3,
                name: "VocBus".into(),
                channels: 2,
                gain: 1.0,
                is_bus_track: true,
                send_to_master: true,
                nodes: vec![NodeConfig {
                    kind: "Vocoder".into(),
                    params: Default::default(),
                    plugin_state: None,
                }],
                ..Default::default()
            },
        ];
        if route_carrier {
            project.sidechain_routes.push(SidechainRouteConfig {
                source_track_id: 2,
                dest_track_id: 3,
                send_gain: 1.0,
                route_to_aux_input: true,
                ..Default::default()
            });
        }
        project
    };

    let render = |proj: &ProjectConfig| {
        let mut runner = GraphRunner::new(proj);
        let mut out_l = [0.0f32; 512];
        let mut out_r = [0.0f32; 512];
        let mut ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
        ctx.is_playing = true;
        let _guard = summoner_core::allocator::AllocGuard::new();
        for b in 0..4 {
            ctx.frame_position = b * 512;
            runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);
        }
        drop(_guard);
        out_l
    };

    let without_carrier = render(&build_proj(false));
    let with_carrier = render(&build_proj(true));
    let max_diff = without_carrier
        .iter()
        .zip(with_carrier.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(
        max_diff > 0.02 && with_carrier.iter().all(|s| s.is_finite()),
        "Vocoder aux carrier routing must audibly change output under AllocGuard, max_diff={max_diff}"
    );
}

#[test]
fn test_macro_binding_fans_out_to_multiple_tracks_and_nodes_zero_alloc() {
    use summoner_project::schema::{
        AutomationEventConfig, AutomationLaneConfig, MacroBindingConfig, MacroTargetConfig,
        NodeConfig, ProjectConfig, TrackConfig,
    };

    let build_proj = |macro_val: f32| {
        let mut project = ProjectConfig::default();
        project.transport.sample_rate = 48_000;
        project.transport.bpm = 120.0;
        project.tracks = vec![
            TrackConfig {
                id: 1,
                name: "T1".into(),
                channels: 2,
                gain: 0.5,
                send_to_master: true,
                nodes: vec![NodeConfig {
                    kind: "OscSine".into(),
                    params: [("freq".into(), 220.0)].into_iter().collect(),
                    plugin_state: None,
                }],
                ..Default::default()
            },
            TrackConfig {
                id: 2,
                name: "T2".into(),
                channels: 2,
                gain: 0.5,
                send_to_master: true,
                nodes: vec![NodeConfig {
                    kind: "OscSine".into(),
                    params: [("freq".into(), 220.0)].into_iter().collect(),
                    plugin_state: None,
                }],
                ..Default::default()
            },
        ];
        project.macro_bindings.push(MacroBindingConfig {
            name: "tone".into(),
            value: 0.0,
            targets: vec![
                MacroTargetConfig {
                    track_id: 1,
                    node_idx: Some(0),
                    param_id: "freq".into(),
                    min: 220.0,
                    max: 880.0,
                    inverted: false,
                },
                MacroTargetConfig {
                    track_id: 2,
                    node_idx: Some(0),
                    param_id: "freq".into(),
                    min: 110.0,
                    max: 440.0,
                    inverted: true,
                },
            ],
        });
        project.automation_lanes.push(AutomationLaneConfig {
            track_id: 1,
            param_id: "macro.tone".into(),
            node_idx: None,
            events: vec![AutomationEventConfig::at_frame(0, macro_val)],
        });
        project
    };

    let render = |proj: &ProjectConfig| {
        let mut runner = GraphRunner::new(proj);
        let mut out_l = [0.0f32; 512];
        let mut out_r = [0.0f32; 512];
        let mut ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
        ctx.is_playing = true;
        let _guard = summoner_core::allocator::AllocGuard::new();
        runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);
        drop(_guard);
        out_l
    };

    let lo = render(&build_proj(0.0));
    let hi = render(&build_proj(1.0));
    let max_diff = lo
        .iter()
        .zip(hi.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(
        max_diff > 0.2,
        "macro.tone fan-out must audibly modulate both tracks under AllocGuard, max_diff={max_diff}"
    );
}

#[test]
fn test_dynamic_mid_song_tuning_morphing() {
    use summoner_project::schema::{
        AutomationCurve, AutomationEventConfig, AutomationLaneConfig, NodeConfig, ProjectConfig,
        SequenceConfig, TrackConfig, TrackerStepConfig,
    };

    let mut project = ProjectConfig::default();
    project.transport.sample_rate = 48_000;
    project.transport.bpm = 120.0; // 24,000 frames / beat
    let tc = TrackConfig {
        id: 1,
        name: "MicroMorph".into(),
        channels: 2,
        gain: 0.8,
        send_to_master: true,
        nodes: vec![NodeConfig {
            kind: "OscSine".into(),
            params: Default::default(),
            plugin_state: None,
        }],
        sequence: Some(SequenceConfig {
            start_beat: 0.0,
            step_division: 1.0,
            steps: vec![
                TrackerStepConfig {
                    note: 60.0,
                    velocity: 0.9,
                    gate: 0.9,
                    active: true,
                    ..Default::default()
                },
                TrackerStepConfig {
                    note: 60.0,
                    velocity: 0.9,
                    gate: 0.9,
                    active: true,
                    ..Default::default()
                },
            ],
            ..Default::default()
        }),
        ..Default::default()
    };
    let lanes = vec![
        AutomationLaneConfig {
            track_id: 1,
            param_id: "track.tuning_edo".into(),
            node_idx: None,
            events: vec![
                AutomationEventConfig::at_frame(0, 12.0).with_curve(AutomationCurve::Hold),
                AutomationEventConfig::at_frame(24_000, 19.0).with_curve(AutomationCurve::Hold),
            ],
        },
        AutomationLaneConfig {
            track_id: 1,
            param_id: "track.tuning_root_hz".into(),
            node_idx: None,
            events: vec![
                AutomationEventConfig::at_frame(0, 440.0).with_curve(AutomationCurve::Hold),
                AutomationEventConfig::at_frame(24_000, 432.0).with_curve(AutomationCurve::Hold),
            ],
        },
    ];
    let sched = build_schedule_with_transport(&tc, &lanes, &project.transport);
    let freqs: Vec<f32> = sched
        .iter()
        .filter_map(|ev| match ev.event {
            summoner_core::node::NodeEvent::SetParam { id: 0, value } => Some(value),
            _ => None,
        })
        .collect();
    assert_eq!(freqs.len(), 2, "Expected 2 tuning-morphed note frequencies");
    let expected_12 = 440.0 * 2.0f32.powf((60.0 - 69.0) / 12.0);
    let expected_19 = 432.0 * 2.0f32.powf((60.0 - 69.0) / 19.0);
    assert!(
        (freqs[0] - expected_12).abs() < 0.1,
        "step 0 expected {expected_12}, got {}",
        freqs[0]
    );
    assert!(
        (freqs[1] - expected_19).abs() < 0.1,
        "step 1 expected {expected_19}, got {}",
        freqs[1]
    );
}

#[test]
fn test_cross_track_modulation_link_envelope_follower_zero_alloc() {
    use summoner_project::schema::{
        ModulationLinkConfig, ModulationLinkMode, NodeConfig, ProjectConfig, TrackConfig,
    };

    let build_proj = |mod_enabled: bool| {
        let mut project = ProjectConfig::default();
        project.transport.sample_rate = 48_000;
        project.transport.bpm = 120.0;
        project.tracks = vec![
            TrackConfig {
                id: 1,
                name: "ModSource".into(),
                channels: 2,
                gain: 0.9,
                send_to_master: false,
                nodes: vec![NodeConfig {
                    kind: "OscSine".into(),
                    params: [("freq".into(), 110.0)].into_iter().collect(),
                    plugin_state: None,
                }],
                ..Default::default()
            },
            TrackConfig {
                id: 2,
                name: "ModTarget".into(),
                channels: 2,
                gain: 0.8,
                send_to_master: true,
                nodes: vec![NodeConfig {
                    kind: "OscSine".into(),
                    params: [("freq".into(), 220.0)].into_iter().collect(),
                    plugin_state: None,
                }],
                ..Default::default()
            },
        ];
        if mod_enabled {
            project.modulation_links.push(ModulationLinkConfig {
                source_track_id: 1,
                dest_track_id: 2,
                dest_node_idx: Some(0),
                param_id: "freq".into(),
                min: 220.0,
                max: 880.0,
                attack_ms: 1.0,
                release_ms: 40.0,
                depth: 1.5,
                inverted: false,
                mode: ModulationLinkMode::EnvelopeFollower,
                enabled: true,
            });
        }
        project
    };

    let render = |proj: &ProjectConfig| {
        let mut runner = GraphRunner::new(proj);
        let mut out_l = [0.0f32; 512];
        let mut out_r = [0.0f32; 512];
        let mut ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
        ctx.is_playing = true;
        let _guard = summoner_core::allocator::AllocGuard::new();
        for b in 0..4 {
            ctx.frame_position = b * 512;
            runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);
        }
        drop(_guard);
        (out_l, runner.modulation_links.first().map(|l| l.last_value))
    };

    let (base, _) = render(&build_proj(false));
    let (modded, last_freq) = render(&build_proj(true));
    let max_diff = base
        .iter()
        .zip(modded.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    let lf = last_freq.expect("Expected compiled modulation link");
    assert!(
        lf > 400.0 && max_diff > 0.2,
        "EnvelopeFollower mod link must sweep target freq above 400 Hz under AllocGuard, last_freq={lf}, max_diff={max_diff}"
    );
}

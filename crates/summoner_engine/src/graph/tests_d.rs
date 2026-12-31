// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::runner::*;
use std::f32::consts::TAU;
use std::fs;
use summoner_core::allocator::AllocGuard;
use summoner_project::schema::{
    AutomationEventConfig, AutomationLaneConfig, MacroBindingConfig, MacroTargetConfig,
    ModulationLinkConfig, ModulationLinkMode, NodeConfig, ProjectConfig, SequenceConfig,
    TrackConfig, TrackerStepConfig,
};

#[test]
fn test_instrument_preset_shifts_node_indices_for_automation_macro_and_modulation() {
    let temp_dir = std::env::temp_dir().join("summoner_engine_preset_node_offset_test");
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).unwrap();

    let wav_path = temp_dir.join("tone.wav");
    {
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 48_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut w = hound::WavWriter::create(&wav_path, spec).unwrap();
        for i in 0..9_600 {
            let s = ((TAU * 440.0 * i as f32 / 48_000.0).sin() * 24_000.0) as i16;
            w.write_sample(s).unwrap();
        }
        w.finalize().unwrap();
    }
    let sfz_path = temp_dir.join("tone.sfz");
    fs::write(
        &sfz_path,
        "<region> sample=tone.wav lokey=0 hikey=127 pitch_keycenter=60 loop_mode=loop_continuous\n",
    )
    .unwrap();

    let base_track = || TrackConfig {
        id: 1,
        name: "PresetWithInserts".into(),
        channels: 2,
        gain: 1.0,
        send_to_master: true,
        instrument_preset: Some(sfz_path.to_string_lossy().to_string()),
        // Schema indices 0 and 1 live at runtime indices 1 and 2 because instrument_preset is at 0.
        nodes: vec![
            NodeConfig {
                kind: "EffectDelay".into(),
                params: [("mix".into(), 0.0)].into_iter().collect(),
                plugin_state: None,
            },
            NodeConfig {
                kind: "GainNode".into(),
                params: [("gain".into(), 1.0)].into_iter().collect(),
                plugin_state: None,
            },
        ],
        sequence: Some(SequenceConfig {
            start_beat: 0.0,
            step_division: 1.0,
            steps: vec![TrackerStepConfig {
                note: 60.0,
                velocity: 1.0,
                gate: 1.0,
                active: true,
                ..Default::default()
            }],
            ..Default::default()
        }),
        ..Default::default()
    };

    let render_peak = |proj: &ProjectConfig| {
        let mut runner = GraphRunner::new(proj);
        assert_eq!(
            runner.tracks[0].nodes.len(),
            3,
            "instrument_preset + 2 insert nodes must yield 3 runtime nodes"
        );
        let mut out_l = [0.0f32; 512];
        let mut out_r = [0.0f32; 512];
        let mut ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
        ctx.is_playing = true;
        let _guard = AllocGuard::new();
        for b in 0..4 {
            ctx.frame_position = b * 512;
            runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);
        }
        drop(_guard);
        out_l
            .iter()
            .chain(out_r.iter())
            .fold(0.0f32, |m, &x| m.max(x.abs()))
    };

    // Baseline: unautomated preset + GainNode(1.0) is clearly audible.
    let mut baseline = ProjectConfig::default();
    baseline.transport.sample_rate = 48_000;
    baseline.transport.bpm = 120.0;
    baseline.tracks = vec![base_track()];
    let baseline_peak = render_peak(&baseline);
    assert!(
        baseline_peak > 0.1,
        "baseline preset+inserts must be audible, got peak={baseline_peak}"
    );

    // 1. Direct AutomationLane targeting schema node_idx=1 (GainNode) must shift to runtime index 2.
    let mut auto_proj = baseline.clone();
    auto_proj.automation_lanes.push(AutomationLaneConfig {
        track_id: 1,
        node_idx: Some(1),
        param_id: "gain".into(),
        events: vec![AutomationEventConfig::at_frame(0, 0.0)],
    });
    let auto_peak = render_peak(&auto_proj);
    assert!(
        auto_peak < 1e-5,
        "automation on shifted GainNode(node_idx=1 -> runtime 2) must mute audio, got {auto_peak}"
    );

    // 2. MacroBinding targeting schema node_idx=1 (GainNode) must shift to runtime index 2.
    let mut macro_proj = baseline.clone();
    macro_proj.macro_bindings.push(MacroBindingConfig {
        name: "insert_gain".into(),
        value: 0.0,
        targets: vec![MacroTargetConfig {
            track_id: 1,
            node_idx: Some(1),
            param_id: "gain".into(),
            min: 0.0,
            max: 1.0,
            inverted: false,
        }],
    });
    let macro_peak = render_peak(&macro_proj);
    assert!(
        macro_peak < 1e-5,
        "macro binding on shifted GainNode(node_idx=1 -> runtime 2) must mute audio, got {macro_peak}"
    );

    // 3. Cross-track ModulationLink targeting dest_node_idx=1 (GainNode) must shift to runtime index 2.
    let mut mod_proj = baseline.clone();
    mod_proj.tracks.push(TrackConfig {
        id: 2,
        name: "ModSrc".into(),
        channels: 2,
        gain: 1.0,
        send_to_master: false,
        nodes: vec![NodeConfig {
            kind: "OscSine".into(),
            params: [("freq".into(), 110.0)].into_iter().collect(),
            plugin_state: None,
        }],
        ..Default::default()
    });
    mod_proj.modulation_links.push(ModulationLinkConfig {
        source_track_id: 2,
        dest_track_id: 1,
        dest_node_idx: Some(1),
        param_id: "gain".into(),
        min: 0.0,
        max: 0.0,
        attack_ms: 1.0,
        release_ms: 20.0,
        depth: 1.0,
        inverted: false,
        mode: ModulationLinkMode::EnvelopeFollower,
        enabled: true,
    });
    let mod_runner = GraphRunner::new(&mod_proj);
    assert_eq!(
        mod_runner.modulation_links[0].dest_node_idx,
        Some(2),
        "ModulationLink dest_node_idx=1 must be offset to runtime node 2"
    );
    let mod_peak = render_peak(&mod_proj);
    assert!(
        mod_peak < 1e-5,
        "ModulationLink on shifted GainNode(dest_node_idx=1 -> runtime 2) must mute audio, got {mod_peak}"
    );

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_master_nodes_automation_and_macro_alter_audio_zero_alloc() {
    let build_base = || {
        let mut project = ProjectConfig::default();
        project.transport.sample_rate = 48_000;
        project.transport.bpm = 120.0;
        project.tracks = vec![TrackConfig {
            id: 1,
            name: "Tone2k".into(),
            channels: 2,
            gain: 0.8,
            send_to_master: true,
            nodes: vec![NodeConfig {
                kind: "OscSine".into(),
                params: [("freq".into(), 2000.0)].into_iter().collect(),
                plugin_state: None,
            }],
            ..Default::default()
        }];
        project.master_nodes = vec![
            NodeConfig {
                kind: "FilterBiquad".into(),
                params: [("cutoff".into(), 10_000.0), ("resonance".into(), 0.707)]
                    .into_iter()
                    .collect(),
                plugin_state: None,
            },
            NodeConfig {
                kind: "GainNode".into(),
                params: [("gain".into(), 1.0)].into_iter().collect(),
                plugin_state: None,
            },
        ];
        project
    };

    let render_tail_rms = |proj: &ProjectConfig| {
        let mut runner = GraphRunner::new(proj);
        let mut out_l = [0.0f32; 512];
        let mut out_r = [0.0f32; 512];
        let mut ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
        ctx.is_playing = true;
        let _guard = AllocGuard::new();
        for b in 0..4 {
            ctx.frame_position = b * 512;
            runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);
        }
        drop(_guard);
        (out_l.iter().map(|s| s * s).sum::<f32>() / out_l.len() as f32).sqrt()
    };

    let baseline_rms = render_tail_rms(&build_base());
    assert!(
        baseline_rms > 0.4,
        "baseline 2kHz tone through open master nodes must be loud, rms={baseline_rms}"
    );

    // 1. Direct master automation lane targeting master_nodes[0] (FilterBiquad cutoff -> 200 Hz).
    let mut filter_auto = build_base();
    filter_auto.automation_lanes.push(AutomationLaneConfig {
        track_id: 0,
        node_idx: Some(0),
        param_id: "cutoff".into(),
        events: vec![AutomationEventConfig::at_frame(0, 200.0)],
    });
    let filtered_rms = render_tail_rms(&filter_auto);
    assert!(
        filtered_rms < baseline_rms * 0.05,
        "master_nodes[0] cutoff=200Hz automation must strongly attenuate 2kHz tone: base={baseline_rms}, filtered={filtered_rms}"
    );

    // 2. Prefix form `"master.node.1.gain"` also routes to master_nodes[1].
    let mut prefix_auto = build_base();
    prefix_auto.automation_lanes.push(AutomationLaneConfig {
        track_id: 0,
        node_idx: None,
        param_id: "master.node.1.gain".into(),
        events: vec![AutomationEventConfig::at_frame(0, 0.5)],
    });
    let prefix_rms = render_tail_rms(&prefix_auto);
    assert!(
        (prefix_rms - baseline_rms * 0.5).abs() < 0.02,
        "master.node.1.gain=0.5 must scale output to 50%: base={baseline_rms}, prefix={prefix_rms}"
    );

    // 3. Macro binding targeting master_nodes[1] (GainNode gain -> 0.25).
    let mut macro_gain = build_base();
    macro_gain.macro_bindings.push(MacroBindingConfig {
        name: "master_trim_macro".into(),
        value: 0.25,
        targets: vec![MacroTargetConfig {
            track_id: 0,
            node_idx: Some(1),
            param_id: "gain".into(),
            min: 0.0,
            max: 1.0,
            inverted: false,
        }],
    });
    let macro_rms = render_tail_rms(&macro_gain);
    assert!(
        (macro_rms - baseline_rms * 0.25).abs() < 0.02,
        "master_nodes[1] macro gain=0.25 must scale output to 25%: base={baseline_rms}, macro={macro_rms}"
    );
}

#[test]
fn test_macro_binding_targeting_track_gain_with_tempo_map_alters_audio() {
    use summoner_project::schema::{AutomationCurve, TempoPointConfig};

    let build_proj = |macro_val: f32, automated_macro: bool| {
        let mut project = ProjectConfig::default();
        project.transport.sample_rate = 48_000;
        project.transport.bpm = 120.0;
        project.transport.tempo_points = vec![
            TempoPointConfig {
                beat: 0.0,
                bpm: 60.0,
                curve: "jump".into(),
                target_bpm: None,
                ramp_length_beats: 0.0,
            },
            TempoPointConfig {
                beat: 1.0,
                bpm: 60.0,
                curve: "jump".into(),
                target_bpm: None,
                ramp_length_beats: 0.0,
            },
        ];
        project.tracks = vec![TrackConfig {
            id: 1,
            name: "GainMacroTrack".into(),
            channels: 2,
            gain: 1.0,
            send_to_master: true,
            nodes: vec![NodeConfig {
                kind: "OscSine".into(),
                params: [("freq".into(), 440.0)].into_iter().collect(),
                plugin_state: None,
            }],
            ..Default::default()
        }];
        project.macro_bindings.push(MacroBindingConfig {
            name: "track_vol".into(),
            value: macro_val,
            targets: vec![MacroTargetConfig {
                track_id: 1,
                node_idx: None,
                param_id: "track.gain".into(),
                min: 0.0,
                max: 1.0,
                inverted: false,
            }],
        });
        if automated_macro {
            // Beat 1.0 at 60 BPM = frame 48_000 (whereas constant 120 BPM would be 24_000).
            project.automation_lanes.push(AutomationLaneConfig {
                track_id: 1,
                node_idx: None,
                param_id: "macro.track_vol".into(),
                events: vec![
                    AutomationEventConfig::at_beat(0.0, 1.0).with_curve(AutomationCurve::Hold),
                    AutomationEventConfig::at_beat(1.0, 0.25).with_curve(AutomationCurve::Hold),
                ],
            });
        }
        project
    };

    let render_block_rms = |proj: &ProjectConfig, frame: u64| {
        let mut runner = GraphRunner::new(proj);
        let mut out_l = [0.0f32; 512];
        let mut out_r = [0.0f32; 512];
        let mut ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, frame);
        ctx.is_playing = true;
        let _guard = AllocGuard::new();
        runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);
        drop(_guard);
        (out_l.iter().map(|s| s * s).sum::<f32>() / out_l.len() as f32).sqrt()
    };

    let full_rms = render_block_rms(&build_proj(1.0, false), 0);
    let half_rms = render_block_rms(&build_proj(0.5, false), 0);
    assert!(full_rms > 0.4, "full gain must be audible, got {full_rms}");
    assert!(
        (half_rms - full_rms * 0.5).abs() < 0.02,
        "macro targeting track.gain=0.5 must halve RMS: full={full_rms}, half={half_rms}"
    );

    // Tempo-map accuracy: beat 1.0 at 60 BPM is frame 48_000, NOT 24_000.
    let auto_proj = build_proj(1.0, true);
    let at_24k = render_block_rms(&auto_proj, 24_000);
    let at_48k = render_block_rms(&auto_proj, 48_000);
    assert!(
        (at_24k - full_rms).abs() < 0.02,
        "before beat 1.0 (frame 24_000 at 60 BPM) macro gain must remain 1.0: got {at_24k} vs {full_rms}"
    );
    assert!(
        (at_48k - full_rms * 0.25).abs() < 0.02,
        "at beat 1.0 (frame 48_000 under tempo_map) macro gain must drop to 0.25: got {at_48k}"
    );
}

#[test]
fn test_master_tune_cents_alters_pitch_and_zero_is_bit_exact() {
    let build_proj = |master_tune_cents: f32| {
        let mut project = ProjectConfig::default();
        project.transport.sample_rate = 48_000;
        project.transport.bpm = 120.0;
        project.transport.master_tune_cents = master_tune_cents;
        project.tracks = vec![TrackConfig {
            id: 1,
            name: "TuneSynth".into(),
            channels: 2,
            gain: 1.0,
            send_to_master: true,
            nodes: vec![NodeConfig {
                kind: "OscSine".into(),
                params: [("freq".into(), 440.0)].into_iter().collect(),
                plugin_state: None,
            }],
            sequence: Some(SequenceConfig {
                start_beat: 0.0,
                step_division: 1.0,
                steps: vec![TrackerStepConfig {
                    note: 69.0, // A4 = 440 Hz
                    velocity: 1.0,
                    gate: 1.0,
                    active: true,
                    ..Default::default()
                }],
                ..Default::default()
            }),
            ..Default::default()
        }];
        project
    };

    let render = |proj: &ProjectConfig| {
        let mut runner = GraphRunner::new(proj);
        let mut out_l = vec![0.0f32; 512];
        let mut out_r = vec![0.0f32; 512];
        let mut ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
        ctx.is_playing = true;
        let _guard = AllocGuard::new();
        runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);
        drop(_guard);
        out_l
    };

    let zero_a = render(&build_proj(0.0));
    let zero_b = render(&build_proj(0.0));
    let sub_eps = render(&build_proj(1e-7));
    assert_eq!(zero_a, zero_b);
    assert_eq!(
        zero_a.iter().map(|s| s.to_bits()).collect::<Vec<_>>(),
        sub_eps.iter().map(|s| s.to_bits()).collect::<Vec<_>>(),
        "master_tune_cents within 1e-6 of 0.0 must be bit-exact"
    );

    // +1200 cents (+1 octave): 440 Hz -> 880 Hz alters rendered audio and doubles frequency.
    let octave_up = render(&build_proj(1200.0));
    let max_diff = zero_a
        .iter()
        .zip(octave_up.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(
        max_diff > 0.5,
        "master_tune_cents=1200 must significantly alter rendered audio, max_diff={max_diff}"
    );
}

#[test]
fn test_fx_glide_short_gate_legato_overlap_and_scale_tempo_map() {
    use super::schedule::build_schedule_with_transport;
    use summoner_core::node::NodeEvent;
    use summoner_project::harmony_lane::MpePitchPoint;
    use summoner_project::schema::{AutomationCurve, TempoPointConfig, TransportConfig, VoiceMode};

    // 1. fx.glide must never emit events at or after NoteOff even when off - on < 64.
    let mut s0 = TrackerStepConfig {
        note: 69.0,
        velocity: 1.0,
        gate: 1.0,
        active: true,
        ..Default::default()
    };
    let mut s1 = TrackerStepConfig {
        note: 81.0,
        velocity: 1.0,
        gate: 0.01, // 0.01 * 500ms = 5ms -> at 8000 Hz, 40 frames (< 64)
        active: true,
        ..Default::default()
    };
    s1.param_locks.insert("fx.glide".into(), 200.0);
    let short_transport = TransportConfig {
        sample_rate: 8_000,
        bpm: 120.0,
        ..Default::default()
    };
    let short_tc = TrackConfig {
        id: 1,
        sequence: Some(SequenceConfig {
            start_beat: 0.0,
            step_division: 1.0,
            steps: vec![s0.clone(), s1],
            ..Default::default()
        }),
        ..Default::default()
    };
    let glide_sched = build_schedule_with_transport(&short_tc, &[], &short_transport);
    let note1_off = glide_sched
        .iter()
        .find_map(|e| match e.event {
            NodeEvent::NoteOff { note: 81 } => Some(e.frame),
            _ => None,
        })
        .unwrap();
    assert!(note1_off - 4_000 < 64);
    assert!(
        glide_sched
            .iter()
            .filter(|e| e.frame >= 4_000 && matches!(e.event, NodeEvent::SetParam { id: 0, .. }))
            .all(|e| e.frame < note1_off),
        "fx.glide must never schedule events on or after NoteOff ({note1_off})"
    );

    // 2. VoiceMode::Legato must truncate previous note's trailing pitch_events at next note onset.
    s0.gate = 1.5;
    s0.mpe_pitch_curve = vec![
        MpePitchPoint {
            time_norm: 0.0,
            semitones: 0.0,
        },
        MpePitchPoint {
            time_norm: 1.0,
            semitones: 2.0,
        },
    ];
    let s2 = TrackerStepConfig {
        note: 72.0,
        velocity: 1.0,
        gate: 1.0,
        active: true,
        ..Default::default()
    };
    let legato_tc = TrackConfig {
        id: 1,
        voice_mode: VoiceMode::Legato,
        sequence: Some(SequenceConfig {
            start_beat: 0.0,
            step_division: 1.0,
            steps: vec![s0, s2],
            ..Default::default()
        }),
        ..Default::default()
    };
    let transport_48k = TransportConfig {
        sample_rate: 48_000,
        bpm: 120.0,
        ..Default::default()
    };
    let legato_sched = build_schedule_with_transport(&legato_tc, &[], &transport_48k);
    let at_onset: Vec<f32> = legato_sched
        .iter()
        .filter(|e| e.frame == 24_000)
        .filter_map(|e| match e.event {
            NodeEvent::SetParam { id: 0, value } => Some(value),
            _ => None,
        })
        .collect();
    assert_eq!(at_onset.len(), 1, "expected single onset pitch at 24_000");
    assert!((at_onset[0] - 523.251).abs() < 0.5);
    assert!(
        legato_sched
            .iter()
            .all(|e| e.frame <= 24_000 || !matches!(e.event, NodeEvent::SetParam { id: 0, .. })),
        "Legato must truncate previous note's trailing pitch_events after pn.on (24_000)"
    );

    // 3. track.root_note & track.scale lanes must resolve beats via tempo_map.
    let tempo_transport = TransportConfig {
        sample_rate: 48_000,
        bpm: 120.0,
        tempo_points: vec![
            TempoPointConfig {
                beat: 0.0,
                bpm: 60.0,
                curve: "jump".into(),
                target_bpm: None,
                ramp_length_beats: 0.0,
            },
            TempoPointConfig {
                beat: 1.0,
                bpm: 60.0,
                curve: "jump".into(),
                target_bpm: None,
                ramp_length_beats: 0.0,
            },
        ],
        ..Default::default()
    };
    let scale_tc = TrackConfig {
        id: 1,
        scale_lock: true,
        root_note: 0,
        scale_type: "Major".into(),
        sequence: Some(SequenceConfig {
            start_beat: 0.0,
            step_division: 0.75,
            steps: vec![
                TrackerStepConfig {
                    note: 61.0,
                    velocity: 1.0,
                    gate: 0.5,
                    active: true,
                    ..Default::default()
                },
                TrackerStepConfig {
                    note: 61.0,
                    velocity: 1.0,
                    gate: 0.5,
                    active: true,
                    ..Default::default()
                },
                TrackerStepConfig {
                    note: 61.0,
                    velocity: 1.0,
                    gate: 0.5,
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
            param_id: "track.root_note".into(),
            node_idx: None,
            events: vec![
                AutomationEventConfig::at_beat(0.0, 0.0).with_curve(AutomationCurve::Hold),
                AutomationEventConfig::at_beat(1.0, 1.0).with_curve(AutomationCurve::Hold),
            ],
        },
        AutomationLaneConfig {
            track_id: 1,
            param_id: "track.scale".into(),
            node_idx: None,
            events: vec![
                AutomationEventConfig::at_beat(0.0, 0.0).with_curve(AutomationCurve::Hold),
                AutomationEventConfig::at_beat(1.0, 0.0).with_curve(AutomationCurve::Hold),
            ],
        },
    ];
    let scale_sched = build_schedule_with_transport(&scale_tc, &lanes, &tempo_transport);
    let notes: Vec<u8> = scale_sched
        .iter()
        .filter_map(|e| match e.event {
            NodeEvent::NoteOn { note, .. } => Some(note),
            _ => None,
        })
        .collect();
    assert_eq!(notes, vec![60, 60, 61]);
}

#[test]
fn test_sidechain_route_dest_node_offset_with_instrument_preset() {
    use summoner_project::schema::SidechainRouteConfig;

    let temp_dir = std::env::temp_dir().join("summoner_engine_sidechain_dest_offset_test");
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).unwrap();

    let wav_path = temp_dir.join("tone.wav");
    {
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 48_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut w = hound::WavWriter::create(&wav_path, spec).unwrap();
        for i in 0..4_800 {
            let s = ((TAU * 440.0 * i as f32 / 48_000.0).sin() * 20_000.0) as i16;
            w.write_sample(s).unwrap();
        }
        w.finalize().unwrap();
    }
    let sfz_path = temp_dir.join("tone.sfz");
    fs::write(
        &sfz_path,
        "<region> sample=tone.wav lokey=0 hikey=127 pitch_keycenter=60 loop_mode=loop_continuous\n",
    )
    .unwrap();

    let mut proj = ProjectConfig::default();
    proj.transport.sample_rate = 48_000;
    proj.transport.bpm = 120.0;
    proj.tracks = vec![
        TrackConfig {
            id: 1,
            name: "PresetWithComp".into(),
            channels: 2,
            gain: 1.0,
            send_to_master: true,
            instrument_preset: Some(sfz_path.to_string_lossy().to_string()),
            // Schema index 0 lives at runtime index 1 because instrument_preset occupies slot 0.
            nodes: vec![NodeConfig {
                kind: "CompressorNode".into(),
                params: Default::default(),
                plugin_state: None,
            }],
            ..Default::default()
        },
        TrackConfig {
            id: 2,
            name: "KeySrc".into(),
            channels: 2,
            gain: 1.0,
            send_to_master: false,
            nodes: vec![NodeConfig {
                kind: "OscSine".into(),
                params: [("freq".into(), 110.0)].into_iter().collect(),
                plugin_state: None,
            }],
            ..Default::default()
        },
    ];
    proj.sidechain_routes.push(SidechainRouteConfig {
        source_track_id: 2,
        dest_track_id: 1,
        dest_node_idx: Some(0),
        send_gain: 1.0,
        is_pre_fader: false,
        hpf_hz: 0.0,
        lpf_hz: 0.0,
        threshold_db: -18.0,
        ratio: 4.0,
        attack_ms: 1.0,
        release_ms: 50.0,
        route_to_aux_input: true,
        enabled: true,
    });

    let runner = GraphRunner::new(&proj);
    assert_eq!(runner.tracks[0].nodes.len(), 2);
    assert_eq!(
        runner.sidechain_routes.len(),
        1,
        "expected compiled sidechain route"
    );
    assert_eq!(
        runner.sidechain_routes[0].dest_node_idx,
        Some(1),
        "sidechain route dest_node_idx=0 must be offset to runtime node 1"
    );

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_fx_glide_and_arp_skip_non_pitch_physical_models() {
    use super::schedule::build_schedule_with_transport_and_offset;
    use summoner_core::node::NodeEvent;
    use summoner_project::schema::TransportConfig;

    let transport = TransportConfig {
        sample_rate: 48_000,
        bpm: 120.0,
        ..Default::default()
    };

    for kind in [
        "PipeOrganNode",
        "WaveguideBrassNode",
        "VocalTractNode",
        "ShakuhachiNode",
        "HurdyGurdyNode",
        "GlassArmonicaNode",
        "FreeReedNode",
        "Clavinet",
        "Acid303Synth",
    ] {
        let mut step0 = TrackerStepConfig {
            note: 69.0,
            velocity: 0.9,
            gate: 0.5,
            active: true,
            ..Default::default()
        };
        step0.param_locks.insert("fx.arp".into(), 0x37 as f32);

        let mut step1 = TrackerStepConfig {
            note: 81.0,
            velocity: 0.9,
            gate: 0.5,
            active: true,
            ..Default::default()
        };
        step1.param_locks.insert("fx.glide".into(), 100.0);

        let tc = TrackConfig {
            id: 1,
            name: kind.into(),
            channels: 2,
            gain: 1.0,
            send_to_master: true,
            nodes: vec![NodeConfig {
                kind: kind.into(),
                params: Default::default(),
                plugin_state: None,
            }],
            sequence: Some(SequenceConfig {
                start_beat: 0.0,
                step_division: 1.0,
                steps: vec![step0, step1],
                ..Default::default()
            }),
            ..Default::default()
        };

        let sched = build_schedule_with_transport_and_offset(&tc, &[], &transport, 0);
        let pitch_events: Vec<_> = sched
            .iter()
            .filter(|e| matches!(e.event, NodeEvent::SetParam { id: 0, .. }))
            .collect();
        assert!(
            pitch_events.is_empty(),
            "{kind} must not receive fx.glide/fx.arp SetParam {{ id: 0, value: hz }}, got {pitch_events:?}"
        );
    }
}

#[test]
fn test_sidechain_ducking_honors_is_pre_fader_for_muted_and_fader_zero_sources() {
    use summoner_project::schema::SidechainRouteConfig;

    let render_dest_rms =
        |src_muted: bool, src_gain: f32, is_pre_fader: bool, reverse_order: bool| {
            let mut proj = ProjectConfig::default();
            proj.transport.sample_rate = 48_000;
            proj.transport.bpm = 120.0;

            let src = TrackConfig {
                id: 1,
                name: "KeySrc".into(),
                channels: 2,
                gain: src_gain,
                muted: src_muted,
                send_to_master: false,
                nodes: vec![NodeConfig {
                    kind: "OscSine".into(),
                    params: [("freq".into(), 220.0)].into_iter().collect(),
                    plugin_state: None,
                }],
                ..Default::default()
            };
            let dest = TrackConfig {
                id: 2,
                name: "BassDest".into(),
                channels: 2,
                gain: 1.0,
                send_to_master: true,
                nodes: vec![NodeConfig {
                    kind: "OscSine".into(),
                    params: [("freq".into(), 440.0)].into_iter().collect(),
                    plugin_state: None,
                }],
                ..Default::default()
            };

            proj.tracks = if reverse_order {
                vec![dest, src]
            } else {
                vec![src, dest]
            };
            proj.sidechain_routes.push(SidechainRouteConfig {
                source_track_id: 1,
                dest_track_id: 2,
                dest_node_idx: None,
                send_gain: 1.0,
                is_pre_fader,
                hpf_hz: 0.0,
                lpf_hz: 0.0,
                threshold_db: -36.0,
                ratio: 8.0,
                attack_ms: 0.5,
                release_ms: 50.0,
                route_to_aux_input: false,
                enabled: true,
            });

            let mut runner = GraphRunner::new(&proj);
            let mut out_l = [0.0f32; 512];
            let mut out_r = [0.0f32; 512];
            let mut ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
            ctx.is_playing = true;
            let _guard = AllocGuard::new();
            for b in 0..4 {
                ctx.frame_position = b * 512;
                runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);
            }
            drop(_guard);
            (out_l.iter().map(|s| s * s).sum::<f32>() / out_l.len() as f32).sqrt()
        };

    for reverse_order in [false, true] {
        // Unmuted fader-1 post-fader baseline MUST duck.
        let unmuted_post_rms = render_dest_rms(false, 1.0, false, reverse_order);
        let muted_post_rms = render_dest_rms(true, 1.0, false, reverse_order);
        let fader0_post_rms = render_dest_rms(false, 0.0, false, reverse_order);
        let muted_pre_rms = render_dest_rms(true, 1.0, true, reverse_order);
        let fader0_pre_rms = render_dest_rms(false, 0.0, true, reverse_order);

        assert!(
            muted_post_rms > 0.6,
            "muted source with is_pre_fader=false must NOT duck (rev={reverse_order}): {muted_post_rms}"
        );
        assert!(
            fader0_post_rms > 0.6,
            "fader-0 source with is_pre_fader=false must NOT duck (rev={reverse_order}): {fader0_post_rms}"
        );
        assert!(
            unmuted_post_rms < muted_post_rms * 0.35,
            "unmuted fader-1 source with is_pre_fader=false MUST duck (rev={reverse_order}): active={unmuted_post_rms}, muted={muted_post_rms}"
        );
        assert!(
            muted_pre_rms < muted_post_rms * 0.35,
            "muted source with is_pre_fader=true MUST duck (rev={reverse_order}): pre={muted_pre_rms}, post={muted_post_rms}"
        );
        assert!(
            fader0_pre_rms < fader0_post_rms * 0.35,
            "fader-0 source with is_pre_fader=true MUST duck (rev={reverse_order}): pre={fader0_pre_rms}, post={fader0_post_rms}"
        );
    }
}

#[test]
fn test_aux_sidechain_route_preserves_bus_right_channel() {
    use summoner_project::schema::SidechainRouteConfig;

    let mut proj = ProjectConfig::default();
    proj.transport.sample_rate = 48_000;
    proj.transport.bpm = 120.0;
    proj.tracks = vec![
        // Track 1: hard-right stereo signal routed into BusTrack.
        TrackConfig {
            id: 1,
            name: "RightSignal".into(),
            channels: 2,
            gain: 1.0,
            pan: 1.0,
            send_to_master: false,
            bus_target: Some("StereoBus".into()),
            nodes: vec![NodeConfig {
                kind: "OscSine".into(),
                params: [("freq".into(), 440.0)].into_iter().collect(),
                plugin_state: None,
            }],
            ..Default::default()
        },
        // Track 2: silent aux-input sidechain source targeting StereoBus.
        TrackConfig {
            id: 2,
            name: "SilentAuxSrc".into(),
            channels: 2,
            gain: 0.0,
            muted: true,
            send_to_master: false,
            nodes: vec![NodeConfig {
                kind: "OscSine".into(),
                params: [("freq".into(), 220.0)].into_iter().collect(),
                plugin_state: None,
            }],
            ..Default::default()
        },
        // Track 3: passthrough bus track receiving stereo audio from stage 0 and aux route.
        TrackConfig {
            id: 3,
            name: "StereoBus".into(),
            channels: 2,
            gain: 1.0,
            is_bus_track: true,
            send_to_master: true,
            ..Default::default()
        },
    ];
    proj.sidechain_routes.push(SidechainRouteConfig {
        source_track_id: 2,
        dest_track_id: 3,
        dest_node_idx: None,
        send_gain: 1.0,
        is_pre_fader: false,
        hpf_hz: 0.0,
        lpf_hz: 0.0,
        threshold_db: -18.0,
        ratio: 4.0,
        attack_ms: 1.0,
        release_ms: 50.0,
        route_to_aux_input: true,
        enabled: true,
    });

    let mut runner = GraphRunner::new(&proj);
    let mut out_l = [0.0f32; 512];
    let mut out_r = [0.0f32; 512];
    let mut ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
    ctx.is_playing = true;
    let _guard = AllocGuard::new();
    for b in 0..2 {
        ctx.frame_position = b * 512;
        runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);
    }
    drop(_guard);

    let rms_l = (out_l.iter().map(|s| s * s).sum::<f32>() / out_l.len() as f32).sqrt();
    let rms_r = (out_r.iter().map(|s| s * s).sum::<f32>() / out_r.len() as f32).sqrt();
    assert!(
        rms_l < 1e-5,
        "hard-right signal on bus must stay silent on L, got rms_l={rms_l}"
    );
    assert!(
        rms_r > 0.5,
        "aux-input sidechain route must NOT clobber bus R channel, got rms_r={rms_r}"
    );
}

#[test]
fn test_sprint20_fine_tune_scl_split_layers_and_sc_audition() {
    use std::collections::HashMap;
    use summoner_project::schema::{
        NodeConfig, ProjectConfig, SequenceConfig, SidechainRouteConfig, TrackConfig,
        TrackerStepConfig, TransportConfig,
    };

    let make_step = |note: f64| TrackerStepConfig {
        active: true,
        note,
        velocity: 0.9,
        gate: 1.0,
        ..Default::default()
    };

    // 1. fine_tune_cents shifts scheduled note pitch (SetParam id 0) by 2^(cents/1200)
    let mut tc_tuned = TrackConfig {
        id: 1,
        name: "Tuned".into(),
        fine_tune_cents: 100.0, // +1 semitone
        ..Default::default()
    };
    tc_tuned.nodes.push(NodeConfig {
        kind: "OscSine".into(),
        params: HashMap::new(),
        plugin_state: None,
    });
    tc_tuned.sequence = Some(SequenceConfig {
        start_beat: 0.0,
        step_division: 0.5,
        steps: vec![make_step(69.0)], // A4 = 440 -> +100c = ~466.16 Hz
        ..Default::default()
    });
    let sched = super::schedule::build_schedule_with_transport_offset_and_tuning(
        &tc_tuned,
        &[],
        &TransportConfig::default(),
        0,
        None,
    );
    let hz_ev = sched.iter().find_map(|e| match e.event {
        summoner_core::node::NodeEvent::SetParam { id: 0, value } => Some(value),
        _ => None,
    });
    let hz = hz_ev.expect("expected fine-tune pitch SetParam event");
    assert!(
        (hz - 466.1638).abs() < 0.25,
        "expected A#4 ~466.16 Hz for A4+100c, got {hz}"
    );

    // 2. project.tuning_file Scala .scl fallback applies when track.tuning_scl_path is None
    let tmp_scl = std::env::temp_dir().join("summoner_sprint20_test.scl");
    std::fs::write(&tmp_scl, "! sprint20\nTest 1-step\n1\n!\n1200.0\n").unwrap();
    let sched_scl = super::schedule::build_schedule_with_transport_offset_and_tuning(
        &TrackConfig {
            id: 2,
            name: "Scl".into(),
            sequence: Some(SequenceConfig {
                start_beat: 0.0,
                step_division: 0.5,
                steps: vec![make_step(70.0)], // 1 step above 69 in 1-note/octave scale = 880 Hz
                ..Default::default()
            }),
            ..Default::default()
        },
        &[],
        &TransportConfig::default(),
        0,
        Some(&tmp_scl.to_string_lossy()),
    );
    let _ = std::fs::remove_file(&tmp_scl);
    let scl_hz = sched_scl
        .iter()
        .find_map(|e| match e.event {
            summoner_core::node::NodeEvent::SetParam { id: 0, value } => Some(value),
            _ => None,
        })
        .expect("expected project.tuning_file SetParam pitch event");
    assert!(
        (scl_hz - 880.0).abs() < 0.5,
        "expected 880 Hz from 1-step 1200c .scl fallback, got {scl_hz}"
    );

    // 3. split_key & layer_target_ids route live notes with zero alloc + SC audition fallback
    let mut t_low = TrackConfig {
        id: 10,
        name: "Low".into(),
        split_key: Some(60),
        layer_target_ids: vec![20],
        sidechain_audition: true,
        ..Default::default()
    };
    t_low.nodes.push(NodeConfig {
        kind: "OscSine".into(),
        params: HashMap::new(),
        plugin_state: None,
    });

    let mut t_high = TrackConfig {
        id: 20,
        name: "High".into(),
        ..Default::default()
    };
    t_high.nodes.push(NodeConfig {
        kind: "OscSine".into(),
        params: HashMap::new(),
        plugin_state: None,
    });
    let proj = ProjectConfig {
        tracks: vec![t_low, t_high],
        sidechain_routes: vec![SidechainRouteConfig {
            source_track_id: 20,
            dest_track_id: 10,
            enabled: true,
            ..Default::default()
        }],
        ..ProjectConfig::default()
    };
    let mut runner = GraphRunner::new(&proj);
    assert_eq!(
        runner.track_meta[0].sidechain_source_track_id,
        Some(20),
        "sidechain_audition must fall back to project.sidechain_routes"
    );
    let ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
    {
        let _guard = AllocGuard::new();
        runner.send_live_note(0, 64, 0.8, true, &ctx); // >= split 60 -> routes to track 1 (High)
        runner.send_live_note(0, 64, 0.0, false, &ctx);
    }
}

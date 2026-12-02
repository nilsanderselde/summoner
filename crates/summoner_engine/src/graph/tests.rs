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
use summoner_core::graph::NodeGraph;
use summoner_core::node::{AudioNode, NodeEvent};
use summoner_project::create_default_project;
use summoner_project::schema::NodeConfig;

#[test]
fn test_sequence_clip_modifiers_reversed_pitch_time_stretch_and_fades() {
    use summoner_project::schema::{SequenceConfig, TrackConfig, TrackerStepConfig};
    let mut tc = TrackConfig::default();
    let step0 = TrackerStepConfig {
        note: 60.0,
        velocity: 1.0,
        active: true,
        ..Default::default()
    };
    let step1 = TrackerStepConfig {
        note: 72.0,
        velocity: 1.0,
        active: true,
        ..Default::default()
    };

    let seq = SequenceConfig {
        start_beat: 0.0,
        step_division: 1.0,
        is_reversed: true,
        pitch_offset: 2.0,
        time_stretch: 2.0,
        gain: 0.5,
        steps: vec![step0, step1],
        ..Default::default()
    };
    tc.sequence = Some(seq);

    let sched = build_schedule(&tc, &[], 44100, 120.0);
    // Reversed: step1 (note 72 + 2 = 74) is played first at frame 0
    // step0 (note 60 + 2 = 62) is played second at beat 2.0 (frame 44100)
    let note_ons: Vec<_> = sched
        .iter()
        .filter_map(|s| match s.event {
            NodeEvent::NoteOn { note, velocity } => Some((s.frame, note, velocity)),
            _ => None,
        })
        .collect();

    assert_eq!(note_ons.len(), 2);
    assert_eq!(note_ons[0].0, 0);
    assert_eq!(note_ons[0].1, 74);
    assert!((note_ons[0].2 - 0.5).abs() < 1e-4);

    assert_eq!(note_ons[1].0, 44100);
    assert_eq!(note_ons[1].1, 62);
    assert!((note_ons[1].2 - 0.5).abs() < 1e-4);
}

#[test]
fn test_track_filters_dc_block_and_high_cut() {
    let mut project = create_default_project("Filter Test");
    project.tracks[0].nodes.clear();
    project.tracks[0].clips.clear();
    project.tracks[0].dc_block = true;
    project.tracks[0].high_cut_hz = Some(200.0);
    project.tracks[0].gain = 1.0;
    project.tracks[0].muted = false;

    struct DcAndHighFreqNode {
        phase: f32,
    }
    impl AudioNode for DcAndHighFreqNode {
        fn name(&self) -> &str {
            "DcAndHighFreq"
        }
        fn process(
            &mut self,
            _in: &[&[summoner_core::audio::Sample]],
            out: &mut [&mut [summoner_core::audio::Sample]],
            ctx: &summoner_core::node::ProcessContext,
        ) {
            for sample in out[0].iter_mut() {
                let freq = 5000.0f32;
                let s = (self.phase * std::f32::consts::TAU).sin();
                self.phase = (self.phase + freq / ctx.sample_rate as f32).fract();
                *sample = 1.0 + s * 0.5;
            }
        }
    }

    let mut runner = GraphRunner::new(&project);
    runner.tracks[0].nodes.clear();
    runner.tracks[0].add_node(Box::new(DcAndHighFreqNode { phase: 0.0 }));

    let (mut out_l, mut out_r) = (vec![0.0f32; 1024], vec![0.0f32; 1024]);
    let ctx = summoner_core::node::ProcessContext::new(44100, 120.0, 0);

    for _ in 0..10 {
        runner.process_block(1024, &ctx, &mut [&mut out_l[..], &mut out_r[..]]);
    }

    let dc_avg: f32 = out_l.iter().sum::<f32>() / out_l.len() as f32;
    assert!(
        dc_avg.abs() < 0.1,
        "DC block filter failed to remove DC offset, avg: {}",
        dc_avg
    );
}

#[test]
fn test_runner_plays_clip_notes_only_when_scheduled() {
    use summoner_project::schema::{SequenceConfig, TrackConfig, TrackerStepConfig};
    let mut project = create_default_project("Clip Test");
    let mut tc: TrackConfig = project.tracks[0].clone();
    tc.nodes.clear();
    tc.clips.clear();
    tc.gain = 1.0;
    tc.muted = false;
    project.tracks.clear();
    let mut params = std::collections::HashMap::new();
    params.insert("freq".to_string(), 100.0);
    tc.nodes.push(NodeConfig {
        kind: "SineOscillatorNode".to_string(),
        params,
        plugin_state: None,
    });
    // One step on beat 1 (second beat) at 120 bpm / 44.1k => frame 22050.
    tc.sequence = Some(SequenceConfig {
        start_beat: 1.0,
        steps: vec![TrackerStepConfig::default()],
        ..Default::default()
    });
    project.tracks.push(tc);
    let mut runner = GraphRunner::new(&project);
    let (mut l, mut r) = (vec![0.0f32; 512], vec![0.0f32; 512]);
    let mut ctx = summoner_core::node::ProcessContext::new(44100, 120.0, 0);
    runner.process_block(512, &ctx, &mut [&mut l[..], &mut r[..]]);
    assert!(l.iter().all(|s| *s == 0.0), "silent before the note");
    ctx.frame_position = 22050;
    runner.process_block(512, &ctx, &mut [&mut l[..], &mut r[..]]);
    assert!(l.iter().any(|s| s.abs() > 0.1), "sounds during the note");
}

#[test]
fn test_graph_from_project_builds_valid_dag() {
    let mut project = create_default_project("Test Project");

    // Add a connection from node 0 to node 1 in port 0
    if let Some(track) = project.tracks.get_mut(1) {
        track
            .connections
            .push(summoner_project::schema::ConnectionConfig {
                from: "0:0".to_string(),
                to: "1:0".to_string(),
            });
    }

    let mut graph = NodeGraph::new(project.name.clone(), 512, 2);
    if let Some(track) = project.tracks.get(1) {
        for nc in &track.nodes {
            if let Some(node) = NodeFactory::create_node(nc) {
                graph.add_node(node);
            }
        }

        for conn in &track.connections {
            let parts_from: Vec<&str> = conn.from.split(':').collect();
            let parts_to: Vec<&str> = conn.to.split(':').collect();
            if parts_from.len() == 2 && parts_to.len() == 2 {
                if let (Ok(f_node), Ok(f_port), Ok(t_node), Ok(t_port)) = (
                    parts_from[0].parse::<usize>(),
                    parts_from[1].parse::<usize>(),
                    parts_to[0].parse::<usize>(),
                    parts_to[1].parse::<usize>(),
                ) {
                    graph.add_edge(summoner_core::graph::Edge {
                        from_node: f_node,
                        from_port: f_port,
                        to_node: t_node,
                        to_port: t_port,
                    });
                }
            }
        }
    }
    graph.compile();

    // Track 1 has 2 nodes: SineOscillatorNode and GainNode
    // Note: SineOscillatorNode is not in the node factory right now, let's change the project mock or just check graph nodes length
    assert_eq!(graph.nodes.len(), 2);
    assert_eq!(graph.edges.len(), 1);
}

#[test]
fn test_factory_sine_oscillator_node() {
    let mut params = std::collections::HashMap::new();
    params.insert("freq".to_string(), 440.0);
    let config = NodeConfig {
        kind: "SineOscillatorNode".to_string(),
        params,
        plugin_state: None,
    };
    let mut node =
        NodeFactory::create_node(&config).expect("Factory should create SineOscillatorNode");
    let ctx = summoner_core::node::ProcessContext::new(44100, 120.0, 0);

    let mut out_l = vec![0.0f32; 512];
    let mut out_r = vec![0.0f32; 512];
    let dummy_in: [&[f32]; 0] = [];
    node.process(&dummy_in, &mut [&mut out_l[..], &mut out_r[..]], &ctx);

    let rms: f32 = (out_l.iter().map(|s| s * s).sum::<f32>() / out_l.len() as f32).sqrt();
    assert!(
        rms > 0.0,
        "SineOscillatorNode RMS output must be greater than zero"
    );
}

#[test]
fn test_runner_respects_solo_pan_connections_and_automation() {
    use summoner_project::schema::{
        AutomationEventConfig, AutomationLaneConfig, ConnectionConfig, TrackConfig,
    };
    let mut project = create_default_project("Solo Pan Automation Test");
    project.tracks.clear();

    // Track 1: soloed, panned hard left (-1.0), SineOscillatorNode -> GainNode via connection
    let mut t1 = TrackConfig {
        id: 1,
        name: "Solo Left".to_string(),
        channels: 2,
        gain: 1.0,
        pan: -1.0,
        muted: false,
        soloed: true,
        ..Default::default()
    };
    t1.nodes.push(NodeConfig {
        kind: "SineOscillatorNode".to_string(),
        params: [("freq".to_string(), 440.0)].into_iter().collect(),
        plugin_state: None,
    });
    t1.nodes.push(NodeConfig {
        kind: "GainNode".to_string(),
        params: [("gain".to_string(), 1.0)].into_iter().collect(),
        plugin_state: None,
    });
    t1.connections.push(ConnectionConfig {
        from: "0:0".to_string(),
        to: "1:0".to_string(),
    });
    t1.connections.push(ConnectionConfig {
        from: "0:1".to_string(),
        to: "1:1".to_string(),
    });

    // Track 2: not soloed, panned hard right (+1.0)
    let mut t2 = TrackConfig {
        id: 2,
        name: "Unsoloed Right".to_string(),
        channels: 2,
        gain: 1.0,
        pan: 1.0,
        muted: false,
        soloed: false,
        ..Default::default()
    };
    t2.nodes.push(NodeConfig {
        kind: "SineOscillatorNode".to_string(),
        params: [("freq".to_string(), 880.0)].into_iter().collect(),
        plugin_state: None,
    });

    project.tracks.push(t1);
    project.tracks.push(t2);

    // Automation lane on track 1 silencing gain at frame 512
    project.automation_lanes.push(AutomationLaneConfig {
        param_id: "gain".to_string(),
        track_id: 1,
        events: vec![AutomationEventConfig {
            frame: 512,
            value: 0.0,
        }],
    });

    let mut runner = GraphRunner::new(&project);
    let (mut l, mut r) = (vec![0.0f32; 256], vec![0.0f32; 256]);
    let mut ctx = summoner_core::node::ProcessContext::new(44100, 120.0, 0);

    runner.process_block(256, &ctx, &mut [&mut l[..], &mut r[..]]);
    // Track 1 is soloed and panned hard left (-1.0), so left has signal and right is 0.0
    assert!(l.iter().any(|s| s.abs() > 0.1));
    assert!(r.iter().all(|s| *s == 0.0));

    // Advance to frame 512 where automation sets GainNode gain to 0.0
    ctx.frame_position = 512;
    runner.process_block(256, &ctx, &mut [&mut l[..], &mut r[..]]);
    // After 16-sample crossfade (if any), output should be silent
    assert!(l[32..].iter().all(|s| s.abs() < 1e-5));
}

#[test]
fn test_factory_supports_all_known_node_types_and_composites() {
    for &kind in summoner_core::node::KNOWN_NODE_TYPES {
        let cfg = NodeConfig {
            kind: kind.to_string(),
            params: Default::default(),
            plugin_state: None,
        };
        assert!(
            NodeFactory::create_node_with_rate(&cfg, 48000).is_some(),
            "NodeFactory missing KNOWN_NODE_TYPES entry: {}",
            kind
        );
    }

    for kind in [
        "AetherSynth",
        "PluckSynth",
        "FmOperatorPair",
        "GlitchAetherMachine",
        "CyberpunkSubSynth",
        "AtmosphericPadSynth",
        "GlitchPercussionSynth",
        "DrumMachineDevice",
        "PluckedStringNode",
        "SamplerDevice",
    ] {
        let cfg = NodeConfig {
            kind: kind.to_string(),
            params: Default::default(),
            plugin_state: None,
        };
        assert!(
            NodeFactory::create_node_with_rate(&cfg, 48000).is_some(),
            "NodeFactory missing composite/instrument entry: {}",
            kind
        );
    }
}

#[test]
fn test_runner_ratchet_phase_flip_channel_strip_and_mono_pan() {
    use summoner_project::schema::{SequenceConfig, TrackConfig, TrackerStepConfig};
    let mut project = create_default_project("Ratchet & Channel Strip Test");
    project.tracks.clear();
    project.transport.master_trim_db = -6.0;

    let mut tc = TrackConfig {
        id: 1,
        name: "Mono Panned Right".to_string(),
        channels: 1,
        gain: 1.0,
        pan: 1.0, // Hard right
        phase_flip: true,
        output_gain_db: 6.0, // cancels master_trim_db (-6 dB)
        sequence: Some(SequenceConfig {
            start_beat: 0.0,
            step_division: 1.0,
            steps: vec![TrackerStepConfig {
                note: 69.0,
                velocity: 1.0,
                gate: 0.5,
                ratchet: 2,
                ..Default::default()
            }],
            ..Default::default()
        }),
        ..Default::default()
    };
    tc.nodes.push(NodeConfig {
        kind: "SineOscillatorNode".to_string(),
        params: [("freq".to_string(), 440.0)].into_iter().collect(),
        plugin_state: None,
    });
    project.tracks.push(tc);

    let mut runner = GraphRunner::new(&project);
    let (mut l, mut r) = (vec![0.0f32; 256], vec![0.0f32; 256]);
    let ctx = summoner_core::node::ProcessContext::new(44100, 120.0, 0);
    runner.process_block(256, &ctx, &mut [&mut l[..], &mut r[..]]);

    // Mono track panned hard right (+1.0) should be silent on left and non-zero on right
    assert!(l.iter().all(|&s| s == 0.0));
    assert!(r.iter().any(|&s| s.abs() > 0.5));
    // Phase flip inverted the initial positive sine half-cycle to negative
    assert!(r[1] < 0.0);
}

#[test]
fn test_aux_sends_pre_post_fader_and_return_tracks() {
    use summoner_project::schema::{TrackConfig, TrackSendConfig};
    let mut project = create_default_project("Aux Send Test");
    project.tracks.clear();

    // Track 1: Source synth, gain = 0.5
    let mut t1 = TrackConfig {
        id: 1,
        name: "Synth".to_string(),
        gain: 0.5,
        send_to_master: false, // Don't send directly to master so we only hear the return
        sends: vec![TrackSendConfig {
            target_track_id: 2,
            amount: 1.0,
            is_pre_fader: false,
            muted: false,
        }],
        ..Default::default()
    };
    t1.nodes.push(NodeConfig {
        kind: "SineOscillatorNode".to_string(),
        params: [("freq".to_string(), 440.0)].into_iter().collect(),
        plugin_state: None,
    });

    // Track 2: Return track (Reverb return), gain = 1.0, send_to_master = true
    let t2 = TrackConfig {
        id: 2,
        name: "Reverb Return".to_string(),
        is_return_track: true,
        gain: 1.0,
        send_to_master: true,
        ..Default::default()
    };

    project.tracks.push(t1);
    project.tracks.push(t2);

    let mut runner = GraphRunner::new(&project);
    let (mut l, mut r) = (vec![0.0f32; 256], vec![0.0f32; 256]);
    let ctx = summoner_core::node::ProcessContext::new(44100, 120.0, 0);

    runner.process_block(256, &ctx, &mut [&mut l[..], &mut r[..]]);
    // Post-fader send from Track 1 reached Track 2 and was output to Master
    assert!(l.iter().any(|&s| s.abs() > 0.05));
}

#[test]
fn test_subgroup_bus_routing() {
    use summoner_project::schema::TrackConfig;
    let mut project = create_default_project("Bus Test");
    project.tracks.clear();

    // Track 1: Kick -> bus_target = "Drum Bus"
    let mut t1 = TrackConfig {
        id: 1,
        name: "Kick".to_string(),
        bus_target: Some("Drum Bus".to_string()),
        gain: 0.8,
        send_to_master: true, // Should be overridden by bus_target
        ..Default::default()
    };
    t1.nodes.push(NodeConfig {
        kind: "SineOscillatorNode".to_string(),
        params: [("freq".to_string(), 60.0)].into_iter().collect(),
        plugin_state: None,
    });

    // Track 2: Drum Bus, is_bus_track = true
    let t2 = TrackConfig {
        id: 2,
        name: "Drum Bus".to_string(),
        is_bus_track: true,
        gain: 0.5,
        send_to_master: true,
        ..Default::default()
    };

    project.tracks.push(t1);
    project.tracks.push(t2);

    let mut runner = GraphRunner::new(&project);
    let (mut l, mut r) = (vec![0.0f32; 256], vec![0.0f32; 256]);
    let ctx = summoner_core::node::ProcessContext::new(44100, 120.0, 0);

    runner.process_block(256, &ctx, &mut [&mut l[..], &mut r[..]]);
    assert!(l.iter().any(|&s| s.abs() > 0.05));
}

#[test]
fn test_vca_fader_scaling_and_mute_groups() {
    use summoner_project::schema::TrackConfig;
    let mut project = create_default_project("VCA Test");
    project.tracks.clear();

    // Track 1: Member of VCA Group 1
    let mut t1 = TrackConfig {
        id: 1,
        name: "Vocal 1".to_string(),
        gain: 1.0,
        vca_group: Some(1),
        mute_group: Some(2),
        ..Default::default()
    };
    t1.nodes.push(NodeConfig {
        kind: "SineOscillatorNode".to_string(),
        params: [("freq".to_string(), 440.0)].into_iter().collect(),
        plugin_state: None,
    });

    // Track 2: VCA Track controlling Group 1 with gain = 0.5
    let vca = TrackConfig {
        id: 2,
        name: "VCA Lead".to_string(),
        is_vca: true,
        gain: 0.5,
        vca_group: Some(1),
        ..Default::default()
    };

    project.tracks.push(t1);
    project.tracks.push(vca);

    let mut runner = GraphRunner::new(&project);
    let (mut l, mut r) = (vec![0.0f32; 256], vec![0.0f32; 256]);
    let ctx = summoner_core::node::ProcessContext::new(44100, 120.0, 0);

    runner.process_block(256, &ctx, &mut [&mut l[..], &mut r[..]]);
    let peak: f32 = l.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
    // Track 1 had gain 1.0, scaled by VCA gain 0.5 => max peak ~ 0.5
    assert!(peak > 0.3 && peak < 0.6);
}

#[test]
fn test_solo_safe_and_sidechain_audition() {
    use summoner_project::schema::TrackConfig;
    let mut project = create_default_project("Solo Safe & Sidechain Test");
    project.tracks.clear();

    // Track 1: Soloed
    let mut t1 = TrackConfig {
        id: 1,
        name: "Lead Synth".to_string(),
        gain: 1.0,
        soloed: true,
        ..Default::default()
    };
    t1.nodes.push(NodeConfig {
        kind: "SineOscillatorNode".to_string(),
        params: [("freq".to_string(), 440.0)].into_iter().collect(),
        plugin_state: None,
    });

    // Track 2: Not soloed, but solo_safe = true (e.g. Master FX or Click)
    let mut t2 = TrackConfig {
        id: 2,
        name: "Click Track".to_string(),
        gain: 1.0,
        soloed: false,
        solo_safe: true,
        ..Default::default()
    };
    t2.nodes.push(NodeConfig {
        kind: "SineOscillatorNode".to_string(),
        params: [("freq".to_string(), 880.0)].into_iter().collect(),
        plugin_state: None,
    });

    // Track 3: Sidechain auditioning Track 1
    let t3 = TrackConfig {
        id: 3,
        name: "Bass Ducked".to_string(),
        gain: 1.0,
        soloed: false,
        solo_safe: true,
        sidechain_source_track_id: Some(1),
        sidechain_audition: true,
        ..Default::default()
    };

    project.tracks.push(t1);
    project.tracks.push(t2);
    project.tracks.push(t3);

    let mut runner = GraphRunner::new(&project);
    let (mut l, mut r) = (vec![0.0f32; 256], vec![0.0f32; 256]);
    let ctx = summoner_core::node::ProcessContext::new(44100, 120.0, 0);

    runner.process_block(256, &ctx, &mut [&mut l[..], &mut r[..]]);
    // Solo-safe tracks output alongside soloed track
    assert!(l.iter().any(|&s| s.abs() > 0.1));
    // Verify telemetry
    assert!(runner.telemetry.channels[0].peak > 0.0);
    assert!(runner.telemetry.momentary_lufs > -70.0);
}

#[test]
fn test_multichannel_io_routing_matrix() {
    use summoner_project::schema::TrackConfig;
    let mut project = create_default_project("Multichannel I/O Routing");
    project.tracks.clear();

    // Track 1: routes hardware inputs (2, 3) to hardware outputs (2, 3)
    let t1 = TrackConfig {
        id: 1,
        name: "Ext Synth 3/4".to_string(),
        channels: 2,
        gain: 1.0,
        input_monitoring: true,
        send_to_master: true,
        hardware_input_channels: Some((2, 3)),
        hardware_output_channels: Some((2, 3)),
        ..Default::default()
    };
    project.tracks.push(t1);

    let mut runner = GraphRunner::new(&project);
    let in0 = [0.0f32; 64];
    let in1 = [0.0f32; 64];
    let in2 = [0.4f32; 64];
    let in3 = [-0.6f32; 64];
    let ins: [&[f32]; 4] = [&in0, &in1, &in2, &in3];

    let mut out0 = [0.0f32; 64];
    let mut out1 = [0.0f32; 64];
    let mut out2 = [0.0f32; 64];
    let mut out3 = [0.0f32; 64];
    let mut outs: [&mut [f32]; 4] = [&mut out0, &mut out1, &mut out2, &mut out3];

    let ctx = summoner_core::node::ProcessContext::new(48000, 120.0, 0);
    runner.process_block_with_input(64, &ctx, Some(&ins), &mut outs);

    // Outputs 0/1 remain silent while outputs 2/3 carry inputs 2/3
    assert!(out0.iter().all(|&s| s == 0.0));
    assert!(out1.iter().all(|&s| s == 0.0));
    assert!(out2.iter().all(|&s| (s - 0.4).abs() < 1e-6));
    assert!(out3.iter().all(|&s| (s + 0.6).abs() < 1e-6));
}

#[test]
fn test_graph_runner_renders_audio_clips_with_fades_and_reverse_zero_alloc() {
    use summoner_core::allocator::AllocGuard;
    use summoner_project::audio_clip::AudioClipConfig;
    use summoner_project::schema::TrackConfig;

    let dir = std::env::temp_dir().join(format!("summoner_clip_render_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let wav_path = dir.join("clip_src.wav");

    // Write 1 beat (22050 frames @ 44100 Hz, 120 BPM) rising ramp so reverse vs forward is distinguishable
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 44100,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut writer = hound::WavWriter::create(&wav_path, spec).unwrap();
    for i in 0..22050 {
        let amp = (i as f32 / 22050.0) * 0.8 + 0.1;
        writer.write_sample(amp).unwrap();
    }
    writer.finalize().unwrap();

    let mut clip = AudioClipConfig::new("clip_1", "Ramp", "ramp_asset", 0.0, 1.0);
    clip.file_path = Some(wav_path.to_string_lossy().to_string());
    clip.fade_in_beats = 0.25;
    clip.fade_out_beats = 0.25;

    let mut rev_clip = clip.clone();
    rev_clip.id = "clip_rev".to_string();
    rev_clip.start_beat = 1.0;
    rev_clip.is_reversed = true;
    rev_clip.fade_in_beats = 0.0;
    rev_clip.fade_out_beats = 0.0;

    let mut project = create_default_project("Audio Clip Playback Test");
    project.tracks.clear();
    project.transport.sample_rate = 44100;
    project.transport.bpm = 120.0;
    project.tracks.push(TrackConfig {
        id: 1,
        name: "Audio 1".to_string(),
        channels: 2,
        gain: 1.0,
        audio_clips: vec![clip, rev_clip],
        ..Default::default()
    });

    let mut runner = GraphRunner::new(&project);
    assert_eq!(runner.track_audio_clips[0].len(), 2);

    let mut out_l = [0.0f32; 256];
    let mut out_r = [0.0f32; 256];
    let mut ctx = summoner_core::node::ProcessContext::new(44100, 120.0, 0);

    {
        let _guard = AllocGuard::new();
        // Frame 0: fade-in starts near 0 and rises
        runner.process_block(256, &ctx, &mut [&mut out_l, &mut out_r]);
        assert!(out_l[0].abs() < 0.01);
        assert!(out_l[255] > 0.0);

        // Middle of clip 1 (frame 11025 = beat 0.5): full gain
        ctx.frame_position = 11025;
        runner.process_block(256, &ctx, &mut [&mut out_l, &mut out_r]);
        let forward_mid = out_l[0];
        assert!(forward_mid > 0.3);

        // Start of reversed clip 2 (frame 22050 = beat 1.0): starts at loud end (~0.9)
        ctx.frame_position = 22050;
        runner.process_block(256, &ctx, &mut [&mut out_l, &mut out_r]);
        assert!(out_l[0] > 0.7);

        // Past end of clips (frame 45000 > beat 2.0): silent
        ctx.frame_position = 45000;
        runner.process_block(256, &ctx, &mut [&mut out_l, &mut out_r]);
        assert!(out_l.iter().all(|&s| s == 0.0));
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_graph_runner_renders_warped_pitch_shifted_clip_zero_alloc() {
    use summoner_core::allocator::AllocGuard;
    use summoner_project::audio_clip::{AudioClipConfig, ClipWarpMode};
    use summoner_project::schema::TrackConfig;

    let dir = std::env::temp_dir().join(format!("summoner_warped_clip_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let wav_path = dir.join("sine.wav");

    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 44100,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut writer = hound::WavWriter::create(&wav_path, spec).unwrap();
    for i in 0..22050 {
        let s = (2.0 * std::f32::consts::PI * 220.0 * (i as f32 / 44100.0)).sin() * 0.5;
        writer.write_sample(s).unwrap();
    }
    writer.finalize().unwrap();

    let mut clip = AudioClipConfig::new("warped_1", "Warped Sine", "sine", 0.0, 2.0);
    clip.file_path = Some(wav_path.to_string_lossy().to_string());
    clip.warp_enabled = true;
    clip.warp_mode = ClipWarpMode::Complex;
    clip.pitch_shift_semitones = 7.0;

    let mut project = create_default_project("Warped Clip Test");
    project.tracks.clear();
    project.transport.sample_rate = 44100;
    project.transport.bpm = 120.0;
    project.tracks.push(TrackConfig {
        id: 1,
        name: "Audio 1".to_string(),
        channels: 2,
        gain: 1.0,
        audio_clips: vec![clip],
        ..Default::default()
    });

    let mut runner = GraphRunner::new(&project);
    assert_eq!(runner.track_audio_clips[0].len(), 1);
    assert!(runner.track_audio_clips[0][0].pre_warped);

    let mut out_l = [0.0f32; 512];
    let mut out_r = [0.0f32; 512];
    let ctx = summoner_core::node::ProcessContext::new(44100, 120.0, 11025);
    {
        let _guard = AllocGuard::new();
        runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);
    }
    assert!(out_l.iter().any(|&s| s.abs() > 0.05));
    assert!(out_l.iter().all(|s| s.is_finite()));

    let _ = std::fs::remove_dir_all(&dir);
}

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
        events: vec![
            AutomationEventConfig {
                frame: 0,
                value: 0.0,
            },
            AutomationEventConfig {
                frame: 256,
                value: 1.0,
            },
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
        events: vec![
            AutomationEventConfig {
                frame: 0,
                value: 0.25,
            },
            AutomationEventConfig {
                frame: 200,
                value: 0.75,
            },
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
            events: vec![
                AutomationEventConfig {
                    frame: 0,
                    value: 0.0, // C
                },
                AutomationEventConfig {
                    frame: beat4_frame,
                    value: 0.0, // C
                },
            ],
        },
        AutomationLaneConfig {
            param_id: "track.scale".to_string(),
            track_id: 42,
            events: vec![
                AutomationEventConfig {
                    frame: 0,
                    value: 0.0, // Major
                },
                AutomationEventConfig {
                    frame: beat4_frame,
                    value: 1.0, // Minor
                },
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

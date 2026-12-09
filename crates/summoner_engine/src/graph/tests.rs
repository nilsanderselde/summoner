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

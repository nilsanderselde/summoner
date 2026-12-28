// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::runner::*;
use super::schedule::*;
use summoner_core::node::NodeEvent;
use summoner_project::schema::{SequenceConfig, TrackConfig, TrackerStepConfig, TransportConfig};

#[test]
fn test_tracker_fx_arp_glide_and_vol_commands() {
    let transport = TransportConfig {
        sample_rate: 48_000,
        bpm: 120.0,
        ..Default::default()
    };

    // Step 0: minor-triad 50 Hz chip arp (`0x37` = 55.0) + half volume (`fx.vol = 0.5`).
    let mut step0 = TrackerStepConfig {
        note: 69.0, // A4 = 440 Hz
        velocity: 0.8,
        gate: 0.5, // 250 ms = ~12 arp ticks at 50 Hz
        active: true,
        ..Default::default()
    };
    step0.param_locks.insert("fx.arp".into(), 0x37 as f32);
    step0.param_locks.insert("fx.vol".into(), 0.5);

    // Step 1: portamento glide over 100 ms from A4 (440 Hz) to A5 (880 Hz).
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
        name: "ChipFX".into(),
        channels: 2,
        gain: 1.0,
        send_to_master: true,
        sequence: Some(SequenceConfig {
            start_beat: 0.0,
            step_division: 1.0,
            steps: vec![step0, step1],
            ..Default::default()
        }),
        ..Default::default()
    };

    let sched = build_schedule_with_transport(&tc, &[], &transport);

    // Verify fx.vol scaled Step 0 NoteOn velocity (0.8 * 0.5 = 0.4)
    let first_vel = sched.iter().find_map(|ev| match ev.event {
        NodeEvent::NoteOn { velocity, .. } => Some(velocity),
        _ => None,
    });
    assert!(
        (first_vel.unwrap_or(0.0) - 0.4).abs() < 1e-4,
        "Expected fx.vol scaled velocity 0.4, got {first_vel:?}"
    );

    // Verify fx.arp emits A4 (440), C5 (~523.25), E5 (~659.25) across Step 0 ticks
    let arp_freqs: Vec<f32> = sched
        .iter()
        .filter(|ev| ev.frame < 24_000)
        .filter_map(|ev| match ev.event {
            NodeEvent::SetParam { id: 0, value } => Some(value),
            _ => None,
        })
        .collect();
    assert!(
        arp_freqs.len() >= 6,
        "Expected >=6 arp ticks, got {}",
        arp_freqs.len()
    );
    assert!((arp_freqs[0] - 440.0).abs() < 0.2);
    assert!((arp_freqs[1] - 440.0 * 2.0f32.powf(3.0 / 12.0)).abs() < 0.5);
    assert!((arp_freqs[2] - 440.0 * 2.0f32.powf(7.0 / 12.0)).abs() < 0.5);

    // Verify fx.glide interpolates smoothly from ~440 Hz toward 880 Hz across Step 1
    let glide_freqs: Vec<f32> = sched
        .iter()
        .filter(|ev| ev.frame >= 24_000)
        .filter_map(|ev| match ev.event {
            NodeEvent::SetParam { id: 0, value } => Some(value),
            _ => None,
        })
        .collect();
    assert!(glide_freqs.len() >= 10, "Expected smooth glide events");
    assert!((*glide_freqs.first().unwrap() - 440.0).abs() < 1.0);
    assert!((*glide_freqs.last().unwrap() - 880.0).abs() < 1.0);
}

#[test]
fn test_voice_mode_mono_legato_and_fx_offset() {
    use summoner_project::schema::{NodeConfig, VoiceMode};

    let transport = TransportConfig {
        sample_rate: 48_000,
        bpm: 120.0,
        ..Default::default()
    };

    // Overlapping notes: step 0 lasts 1.5 beats, step 1 begins at beat 1.0.
    let mut step0 = TrackerStepConfig {
        note: 60.0,
        velocity: 0.9,
        gate: 1.5,
        active: true,
        ..Default::default()
    };
    step0.param_locks.insert("fx.offset".into(), 0.5);
    let step1 = TrackerStepConfig {
        note: 67.0,
        velocity: 0.85,
        gate: 1.0,
        active: true,
        ..Default::default()
    };

    let base_nodes = vec![
        NodeConfig {
            kind: "SamplerNode".into(),
            params: Default::default(),
            plugin_state: None,
        },
        NodeConfig {
            kind: "EffectFilter".into(),
            params: Default::default(),
            plugin_state: None,
        },
    ];

    let make_track = |voice_mode: VoiceMode| TrackConfig {
        id: 1,
        name: "MonoTest".into(),
        channels: 2,
        gain: 1.0,
        send_to_master: true,
        nodes: base_nodes.clone(),
        voice_mode,
        sequence: Some(SequenceConfig {
            start_beat: 0.0,
            step_division: 1.0,
            steps: vec![step0.clone(), step1.clone()],
            ..Default::default()
        }),
        ..Default::default()
    };

    // Mono: step 0 NoteOff is clamped to beat 1.0 (frame 24_000) before step 1 NoteOn.
    let mono_sched = build_schedule_with_transport(&make_track(VoiceMode::Mono), &[], &transport);
    let note_offs_mono: Vec<(u64, u8)> = mono_sched
        .iter()
        .filter_map(|e| match e.event {
            NodeEvent::NoteOff { note } if note != 0 => Some((e.frame, note)),
            _ => None,
        })
        .collect();
    assert_eq!(note_offs_mono.len(), 2);
    assert_eq!(note_offs_mono[0], (24_000, 60));

    // fx.offset targets ONLY node index 0 (SamplerNode), never index 1 (EffectFilter).
    let offset_evs: Vec<(Option<usize>, f32)> = mono_sched
        .iter()
        .filter_map(|e| match e.event {
            NodeEvent::SetParam { id: 1, value } => Some((e.target_node, value)),
            _ => None,
        })
        .collect();
    assert_eq!(offset_evs, vec![(Some(0), 0.5)]);

    // Legato: single NoteOn + single NoteOff spanning both notes, pitch updated via SetParam id=0.
    let legato_sched =
        build_schedule_with_transport(&make_track(VoiceMode::Legato), &[], &transport);
    let on_count = legato_sched
        .iter()
        .filter(|e| matches!(e.event, NodeEvent::NoteOn { .. }))
        .count();
    let off_count = legato_sched
        .iter()
        .filter(|e| matches!(e.event, NodeEvent::NoteOff { note } if note != 0))
        .count();
    assert_eq!(on_count, 1, "Legato must not retrigger overlapping NoteOn");
    assert_eq!(
        off_count, 1,
        "Legato must emit a single NoteOff at phrase end"
    );
    let retune = legato_sched
        .iter()
        .find_map(|e| match e.event {
            NodeEvent::SetParam { id: 0, value } if e.frame == 24_000 => Some(value),
            _ => None,
        })
        .expect("Legato should emit SetParam id=0 at overlapping note onset");
    assert!(
        (retune - 391.995).abs() < 0.5,
        "Expected G4 Hz, got {retune}"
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

#[test]
fn test_node_config_params_wire_filter_bitcrusher_compressor_and_limiter() {
    use std::collections::HashMap;
    use summoner_project::schema::{NodeConfig, ProjectConfig, TrackConfig};

    let render_chain = |effect: NodeConfig| {
        let mut project = ProjectConfig::default();
        project.transport.sample_rate = 48_000;
        project.transport.bpm = 120.0;
        project.tracks = vec![TrackConfig {
            id: 1,
            name: "ParamWireTest".into(),
            channels: 2,
            gain: 1.0,
            send_to_master: true,
            nodes: vec![
                NodeConfig {
                    kind: "OscSaw".into(),
                    params: [("freq".into(), 220.0)].into_iter().collect(),
                    plugin_state: None,
                },
                effect,
            ],
            ..Default::default()
        }];
        let mut runner = GraphRunner::new(&project);
        let mut out_l = vec![0.0f32; 1024];
        let mut out_r = vec![0.0f32; 1024];
        let ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
        runner.process_block(1024, &ctx, &mut [&mut out_l, &mut out_r]);
        out_l
    };

    let max_diff = |a: &[f32], b: &[f32]| -> f32 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f32, f32::max)
    };

    // 1. FilterSVF accepts "resonance" alias for "res"
    let svf_default = render_chain(NodeConfig {
        kind: "FilterSVF".into(),
        params: [("cutoff".into(), 800.0)].into_iter().collect(),
        plugin_state: None,
    });
    let svf_resonant = render_chain(NodeConfig {
        kind: "FilterSVF".into(),
        params: [("cutoff".into(), 800.0), ("resonance".into(), 4.5)]
            .into_iter()
            .collect(),
        plugin_state: None,
    });
    let svf_diff = max_diff(&svf_default, &svf_resonant);
    assert!(
        svf_diff > 0.05,
        "FilterSVF resonance alias must alter audio, diff={svf_diff}"
    );

    // 2. FilterLadder accepts "resonance" alias for "res"
    let ladder_default = render_chain(NodeConfig {
        kind: "FilterLadder".into(),
        params: [("cutoff".into(), 800.0)].into_iter().collect(),
        plugin_state: None,
    });
    let ladder_resonant = render_chain(NodeConfig {
        kind: "FilterLadder".into(),
        params: [("cutoff".into(), 800.0), ("resonance".into(), 3.2)]
            .into_iter()
            .collect(),
        plugin_state: None,
    });
    let ladder_diff = max_diff(&ladder_default, &ladder_resonant);
    assert!(
        ladder_diff > 0.05,
        "FilterLadder resonance alias must alter audio, diff={ladder_diff}"
    );

    // 3. BitcrusherNode accepts "bits" and "downsample" aliases
    let crush_default = render_chain(NodeConfig {
        kind: "BitcrusherNode".into(),
        params: HashMap::new(),
        plugin_state: None,
    });
    let crush_custom = render_chain(NodeConfig {
        kind: "BitcrusherNode".into(),
        params: [("bits".into(), 2.0), ("downsample".into(), 16.0)]
            .into_iter()
            .collect(),
        plugin_state: None,
    });
    let crush_diff = max_diff(&crush_default, &crush_custom);
    assert!(
        crush_diff > 0.05,
        "BitcrusherNode bits/downsample aliases must alter audio, diff={crush_diff}"
    );

    // 4. CompressorNode wires threshold, ratio, attack, release
    let comp_default = render_chain(NodeConfig {
        kind: "CompressorNode".into(),
        params: HashMap::new(),
        plugin_state: None,
    });
    let comp_heavy = render_chain(NodeConfig {
        kind: "CompressorNode".into(),
        params: [
            ("threshold".into(), -36.0),
            ("ratio".into(), 12.0),
            ("attack".into(), 0.5),
            ("release".into(), 25.0),
        ]
        .into_iter()
        .collect(),
        plugin_state: None,
    });
    let comp_diff = max_diff(&comp_default, &comp_heavy);
    assert!(
        comp_diff > 0.05,
        "CompressorNode params must alter audio, diff={comp_diff}"
    );

    // 5. LimiterNode wires threshold / ceiling and release
    let lim_default = render_chain(NodeConfig {
        kind: "LimiterNode".into(),
        params: HashMap::new(),
        plugin_state: None,
    });
    let lim_low_thresh = render_chain(NodeConfig {
        kind: "LimiterNode".into(),
        params: [("threshold".into(), -18.0), ("release".into(), 20.0)]
            .into_iter()
            .collect(),
        plugin_state: None,
    });
    let lim_low_ceiling = render_chain(NodeConfig {
        kind: "LimiterNode".into(),
        params: [("ceiling".into(), 0.15), ("release".into(), 20.0)]
            .into_iter()
            .collect(),
        plugin_state: None,
    });
    let lim_thresh_diff = max_diff(&lim_default, &lim_low_thresh);
    let lim_ceil_diff = max_diff(&lim_default, &lim_low_ceiling);
    assert!(
        lim_thresh_diff > 0.1 && lim_ceil_diff > 0.1,
        "LimiterNode threshold/ceiling/release params must alter audio, thresh_diff={lim_thresh_diff}, ceil_diff={lim_ceil_diff}"
    );
    let peak_default = lim_default
        .iter()
        .skip(128)
        .fold(0.0f32, |m, &x| m.max(x.abs()));
    let peak_ceil = lim_low_ceiling
        .iter()
        .skip(128)
        .fold(0.0f32, |m, &x| m.max(x.abs()));
    assert!(
        peak_default > 0.5 && peak_ceil < 0.25,
        "LimiterNode ceiling=0.15 must strongly limit peaks compared to default, peak_default={peak_default}, peak_ceil={peak_ceil}"
    );
}

#[test]
fn test_factory_saturation_distortion_eq_and_aliases_wiring() {
    use std::collections::HashMap;
    use summoner_project::schema::{NodeConfig, ProjectConfig, TrackConfig};

    let render_chain = |effect: NodeConfig| {
        let mut project = ProjectConfig::default();
        project.transport.sample_rate = 48_000;
        project.transport.bpm = 120.0;
        project.tracks = vec![TrackConfig {
            id: 1,
            name: "FactoryWireTest".into(),
            channels: 2,
            gain: 1.0,
            send_to_master: true,
            nodes: vec![
                NodeConfig {
                    kind: "OscSaw".into(),
                    params: [("freq".into(), 220.0)].into_iter().collect(),
                    plugin_state: None,
                },
                effect,
            ],
            ..Default::default()
        }];
        let mut runner = GraphRunner::new(&project);
        let mut out_l = vec![0.0f32; 2048];
        let mut out_r = vec![0.0f32; 2048];
        let ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
        runner.process_block(2048, &ctx, &mut [&mut out_l, &mut out_r]);
        out_l
    };

    let max_diff = |a: &[f32], b: &[f32]| -> f32 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f32, f32::max)
    };

    // TapeSaturationNode: mix/dry_wet, tone, output_gain, warmth->saturation
    let tape_dry = render_chain(NodeConfig {
        kind: "TapeSaturationNode".into(),
        params: [("mix".into(), 0.0)].into_iter().collect(),
        plugin_state: None,
    });
    let tape_wet_low = render_chain(NodeConfig {
        kind: "TapeSaturationNode".into(),
        params: [
            ("dry_wet".into(), 1.0),
            ("tone".into(), 0.1),
            ("output_gain".into(), 0.25),
            ("warmth".into(), 0.95),
        ]
        .into_iter()
        .collect(),
        plugin_state: None,
    });
    let tape_wet_loud = render_chain(NodeConfig {
        kind: "TapeSaturationNode".into(),
        params: [
            ("dry_wet".into(), 1.0),
            ("tone".into(), 1.0),
            ("output_gain".into(), 1.8),
            ("warmth".into(), 0.1),
        ]
        .into_iter()
        .collect(),
        plugin_state: None,
    });
    assert!(max_diff(&tape_dry, &tape_wet_low) > 0.1);
    assert!(max_diff(&tape_wet_low, &tape_wet_loud) > 0.1);

    // TubeSaturationNode: mix/dry_wet and output_gain
    let tube_dry = render_chain(NodeConfig {
        kind: "TubeSaturationNode".into(),
        params: [("mix".into(), 0.0)].into_iter().collect(),
        plugin_state: None,
    });
    let tube_quiet = render_chain(NodeConfig {
        kind: "TubeSaturationNode".into(),
        params: [("dry_wet".into(), 1.0), ("output_gain".into(), 0.2)]
            .into_iter()
            .collect(),
        plugin_state: None,
    });
    let tube_loud = render_chain(NodeConfig {
        kind: "TubeSaturationNode".into(),
        params: [("dry_wet".into(), 1.0), ("output_gain".into(), 1.8)]
            .into_iter()
            .collect(),
        plugin_state: None,
    });
    assert!(max_diff(&tube_dry, &tube_quiet) > 0.1);
    assert!(max_diff(&tube_quiet, &tube_loud) > 0.1);

    // DistortionNode: mix/dry_wet, tone, bit_depth, sample_reduction
    let dist_dry = render_chain(NodeConfig {
        kind: "DistortionNode".into(),
        params: [("drive".into(), 6.0), ("mix".into(), 0.0)]
            .into_iter()
            .collect(),
        plugin_state: None,
    });
    let dist_dark = render_chain(NodeConfig {
        kind: "DistortionNode".into(),
        params: [
            ("drive".into(), 6.0),
            ("dry_wet".into(), 1.0),
            ("tone".into(), 0.1),
            ("bit_depth".into(), 4.0),
            ("sample_reduction".into(), 8.0),
        ]
        .into_iter()
        .collect(),
        plugin_state: None,
    });
    let dist_bright = render_chain(NodeConfig {
        kind: "DistortionNode".into(),
        params: [
            ("drive".into(), 6.0),
            ("dry_wet".into(), 1.0),
            ("tone".into(), 1.0),
        ]
        .into_iter()
        .collect(),
        plugin_state: None,
    });
    assert!(max_diff(&dist_dry, &dist_bright) > 0.05);
    assert!(max_diff(&dist_dark, &dist_bright) > 0.05);

    // ParametricEqNode: band_0..7_freq and band_0..7_gain
    let eq_cut = render_chain(NodeConfig {
        kind: "ParametricEqNode".into(),
        params: [
            ("band_0_freq".into(), 220.0),
            ("band_0_gain".into(), -18.0),
            ("band_3_freq".into(), 440.0),
            ("band_3_gain".into(), -18.0),
            ("band_7_freq".into(), 2000.0),
            ("band_7_gain".into(), -12.0),
        ]
        .into_iter()
        .collect(),
        plugin_state: None,
    });
    let eq_boost = render_chain(NodeConfig {
        kind: "ParametricEqNode".into(),
        params: [
            ("band_0_freq".into(), 220.0),
            ("band_0_gain".into(), 18.0),
            ("band_3_freq".into(), 440.0),
            ("band_3_gain".into(), 18.0),
            ("band_7_freq".into(), 2000.0),
            ("band_7_gain".into(), 12.0),
        ]
        .into_iter()
        .collect(),
        plugin_state: None,
    });
    assert!(max_diff(&eq_cut, &eq_boost) > 0.2);

    // Common dry_wet / size / delay_time_sec / time / threshold_db aliases
    for (kind, alias_a, alias_b) in [
        (
            "EffectDelay",
            vec![("delay_time_sec", 0.01), ("dry_wet", 1.0)],
            vec![("time", 0.05), ("dry_wet", 0.0)],
        ),
        (
            "EffectReverb",
            vec![("size", 0.9), ("dry_wet", 1.0)],
            vec![("size", 0.1), ("dry_wet", 0.0)],
        ),
        (
            "EffectChorus",
            vec![("dry_wet", 1.0)],
            vec![("dry_wet", 0.0)],
        ),
        (
            "EffectFlanger",
            vec![("dry_wet", 1.0)],
            vec![("dry_wet", 0.0)],
        ),
        (
            "EffectPhaser",
            vec![("dry_wet", 1.0)],
            vec![("dry_wet", 0.0)],
        ),
        (
            "WavefolderNode",
            vec![("dry_wet", 1.0), ("drive", 4.0)],
            vec![("dry_wet", 0.0), ("drive", 4.0)],
        ),
        (
            "HarmonicExciterNode",
            vec![("dry_wet", 1.0)],
            vec![("dry_wet", 0.0)],
        ),
        (
            "NoiseGateNode",
            vec![
                ("threshold_db", -60.0),
                ("attack_ms", 1.0),
                ("release_ms", 20.0),
            ],
            vec![
                ("threshold_db", 0.0),
                ("attack_ms", 50.0),
                ("release_ms", 500.0),
            ],
        ),
        (
            "DeesserNode",
            vec![
                ("threshold_db", -45.0),
                ("attack_ms", 1.0),
                ("release_ms", 10.0),
                ("ratio", 12.0),
            ],
            vec![
                ("threshold_db", 0.0),
                ("attack_ms", 20.0),
                ("release_ms", 200.0),
                ("ratio", 1.0),
            ],
        ),
    ] {
        let a = render_chain(NodeConfig {
            kind: kind.into(),
            params: alias_a
                .into_iter()
                .map(|(k, v)| (k.into(), v))
                .collect::<HashMap<_, _>>(),
            plugin_state: None,
        });
        let b = render_chain(NodeConfig {
            kind: kind.into(),
            params: alias_b
                .into_iter()
                .map(|(k, v)| (k.into(), v))
                .collect::<HashMap<_, _>>(),
            plugin_state: None,
        });
        assert!(
            max_diff(&a, &b) > 0.01,
            "{kind} aliases must audibly alter rendered output"
        );
    }
}

#[test]
fn test_param_locks_routing_on_effect_delay_and_effect_reverb() {
    use summoner_project::schema::{
        NodeConfig, ProjectConfig, SequenceConfig, TrackConfig, TrackerStepConfig, TransportConfig,
    };

    let mut step0 = TrackerStepConfig {
        note: 60.0,
        velocity: 0.9,
        gate: 0.5,
        active: true,
        ..Default::default()
    };
    step0.param_locks.insert("delay_time".into(), 0.02);
    step0.param_locks.insert("mix".into(), 0.9);
    step0.param_locks.insert("room_size".into(), 0.95);

    let mut step1 = TrackerStepConfig {
        note: 64.0,
        velocity: 0.9,
        gate: 0.5,
        active: true,
        ..Default::default()
    };
    step1.param_locks.insert("node.1.mix".into(), 0.15);
    step1.param_locks.insert("node.2.room_size".into(), 0.25);

    let tc = TrackConfig {
        id: 1,
        name: "FxLockTrack".into(),
        channels: 2,
        gain: 1.0,
        send_to_master: true,
        nodes: vec![
            NodeConfig {
                kind: "OscSine".into(),
                params: Default::default(),
                plugin_state: None,
            },
            NodeConfig {
                kind: "EffectDelay".into(),
                params: Default::default(),
                plugin_state: None,
            },
            NodeConfig {
                kind: "EffectReverb".into(),
                params: Default::default(),
                plugin_state: None,
            },
        ],
        sequence: Some(SequenceConfig {
            start_beat: 0.0,
            step_division: 1.0,
            steps: vec![step0, step1],
            ..Default::default()
        }),
        ..Default::default()
    };

    let transport = TransportConfig {
        sample_rate: 48_000,
        bpm: 120.0,
        ..Default::default()
    };
    let sched = build_schedule_with_transport(&tc, &[], &transport);

    let step0_locks: Vec<(Option<usize>, u32, f32)> = sched
        .iter()
        .filter(|e| e.frame == 0)
        .filter_map(|e| match e.event {
            NodeEvent::SetParam { id, value } => Some((e.target_node, id, value)),
            _ => None,
        })
        .collect();
    assert!(step0_locks.contains(&(Some(1), 0, 0.02)));
    assert!(step0_locks.contains(&(Some(1), 3, 0.9)));
    assert!(step0_locks.contains(&(Some(2), 2, 0.9)));
    assert!(step0_locks.contains(&(Some(2), 0, 0.95)));
    assert!(
        !step0_locks
            .iter()
            .any(|(t, _, _)| t.is_none() || *t == Some(0)),
        "FX param_locks must not broadcast to OscSine: {step0_locks:?}"
    );

    let step1_locks: Vec<(Option<usize>, u32, f32)> = sched
        .iter()
        .filter(|e| e.frame == 24_000)
        .filter_map(|e| match e.event {
            NodeEvent::SetParam { id, value } => Some((e.target_node, id, value)),
            _ => None,
        })
        .collect();
    assert!(step1_locks.contains(&(Some(1), 3, 0.15)));
    assert!(step1_locks.contains(&(Some(2), 0, 0.25)));

    // Verify audible difference when routing param_locks to EffectReverb mix & room_size.
    let render_with_reverb_mix = |mix_val: f32| {
        let mut step = TrackerStepConfig {
            note: 60.0,
            velocity: 0.9,
            gate: 1.0,
            active: true,
            ..Default::default()
        };
        step.param_locks.insert("mix".into(), mix_val);
        let proj = ProjectConfig {
            transport: transport.clone(),
            tracks: vec![TrackConfig {
                id: 1,
                name: "RevLock".into(),
                channels: 2,
                gain: 1.0,
                send_to_master: true,
                nodes: vec![
                    NodeConfig {
                        kind: "OscSine".into(),
                        params: Default::default(),
                        plugin_state: None,
                    },
                    NodeConfig {
                        kind: "EffectReverb".into(),
                        params: [("room_size".into(), 0.9), ("mix".into(), 0.0)]
                            .into_iter()
                            .collect(),
                        plugin_state: None,
                    },
                ],
                sequence: Some(SequenceConfig {
                    start_beat: 0.0,
                    step_division: 1.0,
                    steps: vec![step],
                    ..Default::default()
                }),
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut runner = GraphRunner::new(&proj);
        let mut out_l = vec![0.0f32; 4096];
        let mut out_r = vec![0.0f32; 4096];
        let mut ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
        ctx.is_playing = true;
        runner.process_block(4096, &ctx, &mut [&mut out_l, &mut out_r]);
        out_l
    };

    let rev_dry = render_with_reverb_mix(0.0);
    let rev_wet = render_with_reverb_mix(1.0);
    let diff = rev_dry
        .iter()
        .zip(rev_wet.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(
        diff > 0.1,
        "param_locks mix on EffectReverb must route to id=2 and alter audio, diff={diff}"
    );
}

#[test]
fn test_biquad_filter_factory_uses_sample_rate_and_cutoff_resonance() {
    use super::factory::NodeFactory;
    use std::f32::consts::TAU;
    use summoner_core::node::ProcessContext;
    use summoner_project::schema::NodeConfig;

    let render_biquad =
        |sample_rate: u32, ctx_sr: u32, cutoff: f32, resonance: f32, tone_hz: f32| {
            let mut params = std::collections::HashMap::new();
            params.insert("cutoff".to_string(), cutoff);
            params.insert("resonance".to_string(), resonance);
            let cfg = NodeConfig {
                kind: "BiquadFilter".to_string(),
                params,
                plugin_state: None,
            };
            let mut node = NodeFactory::create_node_with_rate(&cfg, sample_rate)
                .expect("BiquadFilter must construct");

            let len = 2048;
            let input: Vec<f32> = (0..len)
                .map(|i| (TAU * tone_hz * i as f32 / sample_rate as f32).sin())
                .collect();
            let mut out_l = vec![0.0f32; len];
            let mut out_r = vec![0.0f32; len];
            let ctx = ProcessContext::new(ctx_sr, 120.0, 0);
            node.process(&[&input, &input], &mut [&mut out_l, &mut out_r], &ctx);

            let tail = &out_l[1024..];
            (tail.iter().map(|s| s * s).sum::<f32>() / tail.len() as f32).sqrt()
        };

    // 1) With ctx.sample_rate = 0 (so process_block does not override self.sample_rate),
    // verify the true sample_rate (48_000 Hz) was passed to FilterBiquad instead of cutoff (500 Hz).
    // At sr = 48_000 and cutoff = 500 Hz, a 2_000 Hz tone is well above cutoff and strongly attenuated;
    // at cutoff = 8_000 Hz, a 2_000 Hz tone passes near unity (~0.707 RMS).
    let rms_low_cut = render_biquad(48_000, 0, 500.0, 0.707, 2_000.0);
    let rms_high_cut = render_biquad(48_000, 0, 8_000.0, 0.707, 2_000.0);
    assert!(
        rms_high_cut > 0.6 && rms_low_cut < 0.1,
        "BiquadFilter must use true sample_rate and cutoff: low={rms_low_cut}, high={rms_high_cut}"
    );

    // 2) Verify resonance (Q) responds at 96_000 Hz: at cutoff = 4_000 Hz with a 4_000 Hz tone,
    // high Q=10.0 boosts the resonant peak well above Q=0.707.
    let rms_flat_q = render_biquad(96_000, 96_000, 4_000.0, 0.707, 4_000.0);
    let rms_high_q = render_biquad(96_000, 96_000, 4_000.0, 10.0, 4_000.0);
    assert!(
        rms_high_q > rms_flat_q * 4.0,
        "BiquadFilter must respond to resonance/Q: flat_q={rms_flat_q}, high_q={rms_high_q}"
    );
}

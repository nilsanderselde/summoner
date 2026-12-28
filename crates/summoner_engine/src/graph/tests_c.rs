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

// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::schedule::build_schedule_with_transport;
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

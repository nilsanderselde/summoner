// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Default track palette, empty clip helper, and musical starter project.

use crate::catalog;
use summoner_project::schema::{
    NodeConfig, ProjectConfig, SequenceConfig, TrackConfig, TrackerStepConfig, TransportConfig,
};

pub const TRACK_PALETTE: [[u8; 3]; 8] = [
    [0x4f, 0xb3, 0xff], // sky blue
    [0x34, 0xd3, 0x99], // emerald
    [0xa7, 0x8b, 0xfa], // violet
    [0xfb, 0x92, 0x3c], // orange
    [0xf4, 0x72, 0xb6], // pink
    [0x38, 0xbd, 0xf8], // cyan
    [0xfa, 0xcc, 0x15], // yellow
    [0xf8, 0x71, 0x71], // coral
];

pub fn empty_clip(start_beat: f64, steps: usize, step_division: f64, name: &str) -> SequenceConfig {
    let steps_vec = (0..steps.clamp(1, 64))
        .map(|_| TrackerStepConfig {
            note: 60.0,
            velocity: 0.8,
            gate: 0.75,
            active: false,
            ..Default::default()
        })
        .collect();
    SequenceConfig {
        start_beat: start_beat.max(0.0),
        step_division: step_division.clamp(0.0625, 4.0),
        clip_name: Some(name.to_string()),
        name: name.to_string(),
        steps: steps_vec,
        ..Default::default()
    }
}

/// Clean 2-track musical starter session (no continuous 440 Hz drone).
pub fn starter_project() -> ProjectConfig {
    let lead_notes: [Option<f64>; 16] = [
        Some(60.0),
        None,
        Some(63.0),
        None,
        Some(67.0),
        None,
        Some(70.0),
        None,
        Some(67.0),
        None,
        Some(63.0),
        Some(65.0),
        Some(67.0),
        None,
        Some(63.0),
        None,
    ];
    let lead_steps = lead_notes
        .iter()
        .map(|opt| TrackerStepConfig {
            note: opt.unwrap_or(60.0),
            velocity: if opt.is_some() { 0.82 } else { 0.75 },
            gate: 0.75,
            active: opt.is_some(),
            ..Default::default()
        })
        .collect();

    let bass_notes: [Option<f64>; 16] = [
        Some(36.0),
        None,
        None,
        Some(36.0),
        None,
        None,
        Some(39.0),
        None,
        Some(43.0),
        None,
        None,
        Some(41.0),
        None,
        None,
        Some(39.0),
        None,
    ];
    let bass_steps = bass_notes
        .iter()
        .map(|opt| TrackerStepConfig {
            note: opt.unwrap_or(36.0),
            velocity: if opt.is_some() { 0.88 } else { 0.8 },
            gate: 0.8,
            active: opt.is_some(),
            ..Default::default()
        })
        .collect();

    ProjectConfig {
        name: "Starter Session".to_string(),
        transport: TransportConfig {
            bpm: 120.0,
            sample_rate: 48_000,
            time_signature: "4/4".to_string(),
            ..Default::default()
        },
        loop_enabled: true,
        loop_start_beat: 0.0,
        loop_end_beat: 4.0,
        tracks: vec![
            TrackConfig {
                id: 1,
                name: "Lead".to_string(),
                gain: 0.75,
                pan: -0.1,
                color: Some(TRACK_PALETTE[0]),
                root_note: 0,
                scale_type: "Minor".to_string(),
                nodes: vec![
                    NodeConfig {
                        kind: "AetherSynth".to_string(),
                        params: catalog::default_params_for_kind("AetherSynth"),
                        plugin_state: None,
                    },
                    NodeConfig {
                        kind: "EffectReverb".to_string(),
                        params: catalog::default_params_for_kind("EffectReverb"),
                        plugin_state: None,
                    },
                ],
                clips: vec![SequenceConfig {
                    start_beat: 0.0,
                    step_division: 0.25,
                    clip_name: Some("Lead Pattern".to_string()),
                    name: "Lead Pattern".to_string(),
                    steps: lead_steps,
                    ..Default::default()
                }],
                ..Default::default()
            },
            TrackConfig {
                id: 2,
                name: "Bass".to_string(),
                gain: 0.8,
                pan: 0.05,
                color: Some(TRACK_PALETTE[1]),
                root_note: 0,
                scale_type: "Minor".to_string(),
                nodes: vec![NodeConfig {
                    kind: "CyberpunkSubSynth".to_string(),
                    params: catalog::default_params_for_kind("CyberpunkSubSynth"),
                    plugin_state: None,
                }],
                clips: vec![SequenceConfig {
                    start_beat: 0.0,
                    step_division: 0.25,
                    clip_name: Some("Bass Pattern".to_string()),
                    name: "Bass Pattern".to_string(),
                    steps: bass_steps,
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
        ..Default::default()
    }
}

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

/// Built-in starter project templates accessible from `File -> New Template ▸`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionTemplate {
    Starter,
    ClubGroove,
    MicrotonalAmbient,
    Empty,
}

impl SessionTemplate {
    pub const ALL: &'static [SessionTemplate] = &[
        SessionTemplate::Starter,
        SessionTemplate::ClubGroove,
        SessionTemplate::MicrotonalAmbient,
        SessionTemplate::Empty,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SessionTemplate::Starter => "Starter Session",
            SessionTemplate::ClubGroove => "Club Groove (128 BPM)",
            SessionTemplate::MicrotonalAmbient => "Microtonal Ambient (BP)",
            SessionTemplate::Empty => "Empty Session",
        }
    }

    pub fn build(self) -> ProjectConfig {
        match self {
            SessionTemplate::Starter => starter_project(),
            SessionTemplate::ClubGroove => club_groove_project(),
            SessionTemplate::MicrotonalAmbient => microtonal_ambient_project(),
            SessionTemplate::Empty => empty_project(),
        }
    }
}

fn club_groove_project() -> ProjectConfig {
    let mut proj = ProjectConfig {
        name: "Club Groove".to_string(),
        transport: TransportConfig {
            bpm: 128.0,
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
                name: "Drums".to_string(),
                gain: 0.85,
                color: Some(TRACK_PALETTE[3]),
                nodes: vec![NodeConfig {
                    kind: "DrumMachineDevice".to_string(),
                    params: catalog::default_params_for_kind("DrumMachineDevice"),
                    plugin_state: None,
                }],
                clips: vec![{
                    let mut c = empty_clip(0.0, 16, 0.25, "Kick Pattern");
                    crate::patterns::apply_pattern_preset(
                        &mut c.steps,
                        crate::patterns::PatternPreset::FourOnFloor,
                        0,
                        "Minor",
                    );
                    c
                }],
                ..Default::default()
            },
            TrackConfig {
                id: 2,
                name: "Bass".to_string(),
                gain: 0.78,
                color: Some(TRACK_PALETTE[1]),
                root_note: 5,
                scale_type: "Minor".to_string(),
                nodes: vec![NodeConfig {
                    kind: "CyberpunkSubSynth".to_string(),
                    params: catalog::default_params_for_kind("CyberpunkSubSynth"),
                    plugin_state: None,
                }],
                clips: vec![{
                    let mut c = empty_clip(0.0, 16, 0.25, "Sub Line");
                    crate::patterns::apply_pattern_preset(
                        &mut c.steps,
                        crate::patterns::PatternPreset::Euclid5,
                        5,
                        "Minor",
                    );
                    c
                }],
                ..Default::default()
            },
            TrackConfig {
                id: 3,
                name: "Lead".to_string(),
                gain: 0.65,
                color: Some(TRACK_PALETTE[0]),
                root_note: 5,
                scale_type: "Minor".to_string(),
                nodes: vec![
                    NodeConfig {
                        kind: "AetherSynth".to_string(),
                        params: catalog::default_params_for_kind("AetherSynth"),
                        plugin_state: None,
                    },
                    NodeConfig {
                        kind: "FilterLadder".to_string(),
                        params: catalog::default_params_for_kind("FilterLadder"),
                        plugin_state: None,
                    },
                    NodeConfig {
                        kind: "EffectDelay".to_string(),
                        params: catalog::default_params_for_kind("EffectDelay"),
                        plugin_state: None,
                    },
                ],
                clips: vec![{
                    let mut c = empty_clip(0.0, 16, 0.25, "Lead Hook");
                    crate::patterns::apply_pattern_preset(
                        &mut c.steps,
                        crate::patterns::PatternPreset::ScaleArp,
                        5,
                        "Minor",
                    );
                    c
                }],
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    let ret_id = proj.create_return_track("Reverb Ret");
    if let Some(ret) = proj.tracks.iter_mut().find(|t| t.id == ret_id) {
        ret.color = Some(TRACK_PALETTE[2]);
        let mut p = catalog::default_params_for_kind("EffectReverb");
        p.insert("mix".to_string(), 1.0);
        ret.nodes.push(NodeConfig {
            kind: "EffectReverb".to_string(),
            params: p,
            plugin_state: None,
        });
    }
    proj.add_track_send(3, ret_id, 0.3, false);
    proj
}

fn microtonal_ambient_project() -> ProjectConfig {
    ProjectConfig {
        name: "Microtonal Ambient".to_string(),
        transport: TransportConfig {
            bpm: 84.0,
            sample_rate: 48_000,
            time_signature: "3/4".to_string(),
            ..Default::default()
        },
        loop_enabled: true,
        loop_start_beat: 0.0,
        loop_end_beat: 6.0,
        tracks: vec![
            TrackConfig {
                id: 1,
                name: "Tritave Lead".to_string(),
                gain: 0.7,
                pan: -0.2,
                color: Some(TRACK_PALETTE[2]),
                tuning_edo: Some(13),
                tuning_scl_path: Some("preset:bohlen-pierce".to_string()),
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
                clips: vec![{
                    let mut c = empty_clip(0.0, 12, 0.5, "BP Motif");
                    crate::patterns::apply_pattern_preset(
                        &mut c.steps,
                        crate::patterns::PatternPreset::Euclid5,
                        0,
                        "WholeTone",
                    );
                    c
                }],
                ..Default::default()
            },
            TrackConfig {
                id: 2,
                name: "Pad Drone".to_string(),
                gain: 0.65,
                pan: 0.2,
                color: Some(TRACK_PALETTE[5]),
                tuning_edo: Some(13),
                tuning_scl_path: Some("preset:bohlen-pierce".to_string()),
                nodes: vec![
                    NodeConfig {
                        kind: "AtmosphericPadSynth".to_string(),
                        params: catalog::default_params_for_kind("AtmosphericPadSynth"),
                        plugin_state: None,
                    },
                    NodeConfig {
                        kind: "EffectChorus".to_string(),
                        params: catalog::default_params_for_kind("EffectChorus"),
                        plugin_state: None,
                    },
                ],
                clips: vec![{
                    let mut c = empty_clip(0.0, 6, 1.0, "BP Pad");
                    c.steps[0].active = true;
                    c.steps[0].note = 48.0;
                    c.steps[0].gate = 0.95;
                    c.steps[3].active = true;
                    c.steps[3].note = 55.0;
                    c.steps[3].gate = 0.95;
                    c
                }],
                ..Default::default()
            },
        ],
        ..Default::default()
    }
}

fn empty_project() -> ProjectConfig {
    ProjectConfig {
        name: "Empty Session".to_string(),
        transport: TransportConfig {
            bpm: 120.0,
            sample_rate: 48_000,
            time_signature: "4/4".to_string(),
            ..Default::default()
        },
        loop_enabled: true,
        loop_start_beat: 0.0,
        loop_end_beat: 4.0,
        tracks: vec![TrackConfig {
            id: 1,
            name: "Track 1".to_string(),
            gain: 0.8,
            color: Some(TRACK_PALETTE[0]),
            nodes: vec![NodeConfig {
                kind: "AetherSynth".to_string(),
                params: catalog::default_params_for_kind("AetherSynth"),
                plugin_state: None,
            }],
            clips: vec![empty_clip(0.0, 16, 0.25, "Clip 1")],
            ..Default::default()
        }],
        ..Default::default()
    }
}

/// Built-in showcase songs from `StockContentRegistry` exposed under `File -> Factory Demos ▸`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactoryDemo {
    SynthwaveSunset,
    AmbientDawn,
    IdmCrownJewel,
    Microtonal19Edo,
}

impl FactoryDemo {
    pub const ALL: &'static [FactoryDemo] = &[
        FactoryDemo::SynthwaveSunset,
        FactoryDemo::AmbientDawn,
        FactoryDemo::IdmCrownJewel,
        FactoryDemo::Microtonal19Edo,
    ];

    pub fn label(self) -> &'static str {
        match self {
            FactoryDemo::SynthwaveSunset => "Synthwave Sunset",
            FactoryDemo::AmbientDawn => "Ambient Dawn",
            FactoryDemo::IdmCrownJewel => "IDM Crown Jewel",
            FactoryDemo::Microtonal19Edo => "19-EDO Microtonal IDM",
        }
    }

    pub fn build(self) -> ProjectConfig {
        use summoner_project::stock_content::StockContentRegistry;
        match self {
            FactoryDemo::SynthwaveSunset => StockContentRegistry::demo_synthwave_sunset(),
            FactoryDemo::AmbientDawn => StockContentRegistry::demo_ambient_dawn(),
            FactoryDemo::IdmCrownJewel => StockContentRegistry::demo_idm_crown_jewel(),
            FactoryDemo::Microtonal19Edo => StockContentRegistry::microtonal_19edo_idm_template(),
        }
    }
}

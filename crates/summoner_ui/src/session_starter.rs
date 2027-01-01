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
    StringQuartet,
    ChamberPianoTrio,
    BrassAndWindsEnsemble,
    Empty,
}

impl SessionTemplate {
    pub const ALL: &'static [SessionTemplate] = &[
        SessionTemplate::Starter,
        SessionTemplate::ClubGroove,
        SessionTemplate::MicrotonalAmbient,
        SessionTemplate::StringQuartet,
        SessionTemplate::ChamberPianoTrio,
        SessionTemplate::BrassAndWindsEnsemble,
        SessionTemplate::Empty,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SessionTemplate::Starter => "Starter Session",
            SessionTemplate::ClubGroove => "Club Groove (128 BPM)",
            SessionTemplate::MicrotonalAmbient => "Microtonal Ambient (BP)",
            SessionTemplate::StringQuartet => "String Quartet (92 BPM)",
            SessionTemplate::ChamberPianoTrio => "Chamber Piano Trio (84 BPM)",
            SessionTemplate::BrassAndWindsEnsemble => "Brass & Winds Ensemble (108 BPM)",
            SessionTemplate::Empty => "Empty Session",
        }
    }

    pub fn build(self) -> ProjectConfig {
        match self {
            SessionTemplate::Starter => starter_project(),
            SessionTemplate::ClubGroove => club_groove_project(),
            SessionTemplate::MicrotonalAmbient => microtonal_ambient_project(),
            SessionTemplate::StringQuartet => string_quartet_project(),
            SessionTemplate::ChamberPianoTrio => chamber_piano_trio_project(),
            SessionTemplate::BrassAndWindsEnsemble => brass_and_winds_ensemble_project(),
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

fn add_hall_reverb_return(proj: &mut ProjectConfig, name: &str, track_ids: &[(u64, f32)]) {
    let ret_id = proj.create_return_track(name);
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
    for &(tid, amt) in track_ids {
        proj.add_track_send(tid, ret_id, amt, false);
    }
}

fn melody_clip(
    name: &str,
    step_division: f64,
    notes: &[(usize, f64, f32, f32)],
    steps: usize,
) -> SequenceConfig {
    let mut c = empty_clip(0.0, steps, step_division, name);
    for &(idx, note, vel, gate) in notes {
        if let Some(st) = c.steps.get_mut(idx) {
            st.active = true;
            st.note = note;
            st.velocity = vel;
            st.gate = gate;
        }
    }
    c
}

fn string_quartet_project() -> ProjectConfig {
    use crate::session_articulation::{default_keyswitches_for_family, AcousticFamily};
    let ks = default_keyswitches_for_family(AcousticFamily::BowedStrings);
    let mut proj = ProjectConfig {
        name: "String Quartet".to_string(),
        transport: TransportConfig {
            bpm: 92.0,
            sample_rate: 48_000,
            time_signature: "4/4".to_string(),
            ..Default::default()
        },
        loop_enabled: true,
        loop_start_beat: 0.0,
        loop_end_beat: 8.0,
        k_system_scale: Some("K-20".to_string()),
        tracks: vec![
            TrackConfig {
                id: 1,
                name: "Violin I".to_string(),
                gain: 0.72,
                pan: -0.38,
                color: Some(TRACK_PALETTE[0]),
                root_note: 2,
                scale_type: "Minor".to_string(),
                nodes: vec![NodeConfig {
                    kind: "Violin".to_string(),
                    params: catalog::default_params_for_kind("Violin"),
                    plugin_state: None,
                }],
                clips: vec![melody_clip(
                    "Vln I Cantabile",
                    0.5,
                    &[
                        (0, 74.0, 0.80, 0.92),
                        (2, 77.0, 0.84, 0.92),
                        (4, 79.0, 0.86, 0.92),
                        (6, 76.0, 0.78, 0.88),
                        (8, 74.0, 0.82, 0.92),
                        (10, 72.0, 0.75, 0.90),
                        (12, 74.0, 0.88, 0.95),
                    ],
                    16,
                )],
                keyswitches: ks.clone(),
                ..Default::default()
            },
            TrackConfig {
                id: 2,
                name: "Violin II".to_string(),
                gain: 0.68,
                pan: -0.14,
                color: Some(TRACK_PALETTE[5]),
                root_note: 2,
                scale_type: "Minor".to_string(),
                nodes: vec![NodeConfig {
                    kind: "Violin".to_string(),
                    params: catalog::default_params_for_kind("Violin"),
                    plugin_state: None,
                }],
                clips: vec![melody_clip(
                    "Vln II Harmony",
                    0.5,
                    &[
                        (0, 69.0, 0.72, 0.94),
                        (4, 70.0, 0.74, 0.94),
                        (8, 67.0, 0.70, 0.94),
                        (12, 69.0, 0.76, 0.95),
                    ],
                    16,
                )],
                keyswitches: ks.clone(),
                ..Default::default()
            },
            TrackConfig {
                id: 3,
                name: "Viola".to_string(),
                gain: 0.70,
                pan: 0.16,
                color: Some(TRACK_PALETTE[3]),
                root_note: 2,
                scale_type: "Minor".to_string(),
                nodes: vec![NodeConfig {
                    kind: "Viola".to_string(),
                    params: catalog::default_params_for_kind("Viola"),
                    plugin_state: None,
                }],
                clips: vec![melody_clip(
                    "Viola Inner",
                    0.5,
                    &[
                        (0, 62.0, 0.74, 0.95),
                        (4, 65.0, 0.76, 0.95),
                        (8, 64.0, 0.72, 0.95),
                        (12, 62.0, 0.78, 0.95),
                    ],
                    16,
                )],
                keyswitches: ks.clone(),
                ..Default::default()
            },
            TrackConfig {
                id: 4,
                name: "Cello".to_string(),
                gain: 0.74,
                pan: 0.42,
                color: Some(TRACK_PALETTE[1]),
                root_note: 2,
                scale_type: "Minor".to_string(),
                nodes: vec![NodeConfig {
                    kind: "Cello".to_string(),
                    params: catalog::default_params_for_kind("Cello"),
                    plugin_state: None,
                }],
                clips: vec![melody_clip(
                    "Cello Bass",
                    0.5,
                    &[
                        (0, 50.0, 0.84, 0.96),
                        (4, 46.0, 0.80, 0.96),
                        (8, 48.0, 0.82, 0.96),
                        (12, 50.0, 0.86, 0.96),
                    ],
                    16,
                )],
                keyswitches: ks,
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    add_hall_reverb_return(
        &mut proj,
        "Concert Hall",
        &[(1, 0.28), (2, 0.26), (3, 0.26), (4, 0.24)],
    );
    proj
}

fn chamber_piano_trio_project() -> ProjectConfig {
    use crate::session_articulation::{default_keyswitches_for_family, AcousticFamily};
    let mut piano_params = catalog::default_params_for_kind("ConcertGrandPiano");
    piano_params.insert("duplex_mix".to_string(), 0.42);
    let mut piano_clip = empty_clip(0.0, 12, 0.5, "Grand Chords");
    for (idx, bass, chords, vel) in [
        (0usize, 48.0, &[60.0, 63.0, 67.0][..], 0.82),
        (3, 44.0, &[56.0, 60.0, 63.0], 0.78),
        (6, 46.0, &[58.0, 62.0, 65.0], 0.80),
        (9, 43.0, &[55.0, 59.0, 62.0], 0.84),
    ] {
        let st = &mut piano_clip.steps[idx];
        st.active = true;
        st.note = bass;
        st.chord_notes = chords.to_vec();
        st.velocity = vel;
        st.gate = 0.94;
    }

    let str_ks = default_keyswitches_for_family(AcousticFamily::BowedStrings);
    let mut proj = ProjectConfig {
        name: "Chamber Piano Trio".to_string(),
        transport: TransportConfig {
            bpm: 84.0,
            sample_rate: 48_000,
            time_signature: "3/4".to_string(),
            ..Default::default()
        },
        loop_enabled: true,
        loop_start_beat: 0.0,
        loop_end_beat: 6.0,
        k_system_scale: Some("K-20".to_string()),
        tracks: vec![
            TrackConfig {
                id: 1,
                name: "Concert Grand".to_string(),
                gain: 0.78,
                pan: 0.0,
                color: Some(TRACK_PALETTE[6]),
                root_note: 0,
                scale_type: "Minor".to_string(),
                nodes: vec![NodeConfig {
                    kind: "ConcertGrandPiano".to_string(),
                    params: piano_params,
                    plugin_state: None,
                }],
                clips: vec![piano_clip],
                keyswitches: default_keyswitches_for_family(AcousticFamily::GrandPiano),
                ..Default::default()
            },
            TrackConfig {
                id: 2,
                name: "Solo Violin".to_string(),
                gain: 0.70,
                pan: -0.30,
                color: Some(TRACK_PALETTE[0]),
                root_note: 0,
                scale_type: "Minor".to_string(),
                nodes: vec![NodeConfig {
                    kind: "Violin".to_string(),
                    params: catalog::default_params_for_kind("Violin"),
                    plugin_state: None,
                }],
                clips: vec![melody_clip(
                    "Vln Solo",
                    0.5,
                    &[
                        (0, 72.0, 0.82, 0.92),
                        (2, 75.0, 0.86, 0.92),
                        (3, 74.0, 0.78, 0.90),
                        (6, 70.0, 0.80, 0.92),
                        (9, 71.0, 0.84, 0.94),
                    ],
                    12,
                )],
                keyswitches: str_ks.clone(),
                ..Default::default()
            },
            TrackConfig {
                id: 3,
                name: "Solo Cello".to_string(),
                gain: 0.72,
                pan: 0.32,
                color: Some(TRACK_PALETTE[1]),
                root_note: 0,
                scale_type: "Minor".to_string(),
                nodes: vec![NodeConfig {
                    kind: "Cello".to_string(),
                    params: catalog::default_params_for_kind("Cello"),
                    plugin_state: None,
                }],
                clips: vec![melody_clip(
                    "Cello Counter",
                    0.5,
                    &[
                        (0, 55.0, 0.76, 0.95),
                        (3, 56.0, 0.78, 0.95),
                        (6, 53.0, 0.74, 0.95),
                        (9, 55.0, 0.82, 0.95),
                    ],
                    12,
                )],
                keyswitches: str_ks,
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    add_hall_reverb_return(
        &mut proj,
        "Chamber Hall",
        &[(1, 0.22), (2, 0.28), (3, 0.26)],
    );
    proj
}

fn brass_and_winds_ensemble_project() -> ProjectConfig {
    use crate::session_articulation::{default_keyswitches_for_family, AcousticFamily};
    let brass_ks = default_keyswitches_for_family(AcousticFamily::Brass);
    let wind_ks = default_keyswitches_for_family(AcousticFamily::Woodwinds);
    let mut proj = ProjectConfig {
        name: "Brass & Winds Ensemble".to_string(),
        transport: TransportConfig {
            bpm: 108.0,
            sample_rate: 48_000,
            time_signature: "4/4".to_string(),
            ..Default::default()
        },
        loop_enabled: true,
        loop_start_beat: 0.0,
        loop_end_beat: 8.0,
        k_system_scale: Some("K-20".to_string()),
        tracks: vec![
            TrackConfig {
                id: 1,
                name: "Trumpet".to_string(),
                gain: 0.62,
                pan: -0.32,
                color: Some(TRACK_PALETTE[6]),
                root_note: 10,
                scale_type: "Major".to_string(),
                nodes: vec![NodeConfig {
                    kind: "Trumpet".to_string(),
                    params: catalog::default_params_for_kind("Trumpet"),
                    plugin_state: None,
                }],
                clips: vec![melody_clip(
                    "Tpt Fanfare",
                    0.5,
                    &[
                        (0, 70.0, 0.86, 0.75),
                        (2, 74.0, 0.88, 0.82),
                        (4, 77.0, 0.90, 0.90),
                        (8, 75.0, 0.82, 0.82),
                        (12, 74.0, 0.85, 0.92),
                    ],
                    16,
                )],
                keyswitches: brass_ks.clone(),
                ..Default::default()
            },
            TrackConfig {
                id: 2,
                name: "French Horn".to_string(),
                gain: 0.68,
                pan: -0.12,
                color: Some(TRACK_PALETTE[3]),
                root_note: 10,
                scale_type: "Major".to_string(),
                nodes: vec![NodeConfig {
                    kind: "FrenchHorn".to_string(),
                    params: catalog::default_params_for_kind("FrenchHorn"),
                    plugin_state: None,
                }],
                clips: vec![melody_clip(
                    "Horn Chorale",
                    0.5,
                    &[
                        (0, 62.0, 0.80, 0.94),
                        (4, 65.0, 0.82, 0.94),
                        (8, 63.0, 0.78, 0.94),
                        (12, 62.0, 0.82, 0.94),
                    ],
                    16,
                )],
                keyswitches: brass_ks,
                ..Default::default()
            },
            TrackConfig {
                id: 3,
                name: "Trombone".to_string(),
                gain: 0.66,
                pan: 0.18,
                color: Some(TRACK_PALETTE[7]),
                root_note: 10,
                scale_type: "Major".to_string(),
                nodes: vec![NodeConfig {
                    kind: "Trombone".to_string(),
                    params: catalog::default_params_for_kind("Trombone"),
                    plugin_state: None,
                }],
                clips: vec![melody_clip(
                    "Tbn Tenor",
                    0.5,
                    &[
                        (0, 58.0, 0.78, 0.92),
                        (4, 57.0, 0.76, 0.92),
                        (8, 55.0, 0.78, 0.92),
                        (12, 58.0, 0.80, 0.92),
                    ],
                    16,
                )],
                ..Default::default()
            },
            TrackConfig {
                id: 4,
                name: "Tuba".to_string(),
                gain: 0.70,
                pan: 0.38,
                color: Some(TRACK_PALETTE[4]),
                root_note: 10,
                scale_type: "Major".to_string(),
                nodes: vec![NodeConfig {
                    kind: "Tuba".to_string(),
                    params: catalog::default_params_for_kind("Tuba"),
                    plugin_state: None,
                }],
                clips: vec![melody_clip(
                    "Tuba Foundation",
                    0.5,
                    &[
                        (0, 46.0, 0.85, 0.94),
                        (4, 41.0, 0.82, 0.94),
                        (8, 43.0, 0.84, 0.94),
                        (12, 46.0, 0.86, 0.94),
                    ],
                    16,
                )],
                ..Default::default()
            },
            TrackConfig {
                id: 5,
                name: "Clarinet".to_string(),
                gain: 0.68,
                pan: -0.22,
                color: Some(TRACK_PALETTE[5]),
                root_note: 10,
                scale_type: "Major".to_string(),
                nodes: vec![NodeConfig {
                    kind: "Clarinet".to_string(),
                    params: catalog::default_params_for_kind("Clarinet"),
                    plugin_state: None,
                }],
                clips: vec![melody_clip(
                    "Cla Run",
                    0.5,
                    &[
                        (1, 67.0, 0.74, 0.82),
                        (3, 70.0, 0.78, 0.82),
                        (5, 72.0, 0.80, 0.85),
                        (9, 70.0, 0.76, 0.82),
                        (13, 69.0, 0.78, 0.88),
                    ],
                    16,
                )],
                keyswitches: wind_ks.clone(),
                ..Default::default()
            },
            TrackConfig {
                id: 6,
                name: "Bassoon".to_string(),
                gain: 0.68,
                pan: 0.24,
                color: Some(TRACK_PALETTE[1]),
                root_note: 10,
                scale_type: "Major".to_string(),
                nodes: vec![NodeConfig {
                    kind: "Bassoon".to_string(),
                    params: catalog::default_params_for_kind("Bassoon"),
                    plugin_state: None,
                }],
                clips: vec![melody_clip(
                    "Bsn Line",
                    0.5,
                    &[
                        (0, 50.0, 0.78, 0.90),
                        (4, 53.0, 0.80, 0.90),
                        (8, 51.0, 0.76, 0.90),
                        (12, 50.0, 0.80, 0.90),
                    ],
                    16,
                )],
                keyswitches: wind_ks,
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    add_hall_reverb_return(
        &mut proj,
        "Symphony Hall",
        &[
            (1, 0.26),
            (2, 0.30),
            (3, 0.28),
            (4, 0.22),
            (5, 0.26),
            (6, 0.24),
        ],
    );
    proj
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

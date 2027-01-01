// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Pure headless bridge from `summoner_sequencer` physical-modeling gesture engines
//! into deterministic per-step `param_locks` and articulation shaping on clips.

use summoner_project::schema::ProjectConfig;
use summoner_sequencer::{
    BowingGestureEngine, BowingGesturePattern, GrandPianoGestureEngine, GrandPianoGesturePattern,
    PipeOrganGestureEngine, PipeOrganGesturePattern, PluckGestureEngine, PluckGesturePattern,
    WoodwindFingeringEngine, WoodwindGesturePattern,
};

/// Physically-modeled acoustic instrument family with continuous gesture presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcousticFamily {
    BowedStrings,
    Woodwinds,
    GrandPiano,
    PluckedStrings,
    PipeOrgan,
}

const ALL_EXPRESSION_KEYS: &[&str] = &[
    "bow_force",
    "bow_position",
    "vibrato_depth",
    "string_damping",
    "sympathetic_mix",
    "blowing_pressure",
    "breath_noise",
    "flutter_rate_hz",
    "key_click",
    "register_vent",
    "subtone",
    "sustain_pedal",
    "una_corda_pedal",
    "sostenuto_pedal",
    "unison_detune_cents",
    "duplex_mix",
    "pluck_position",
    "palm_mute",
    "string_stiffness",
    "cutup_ratio",
    "chiff_duration_ms",
    "tracker_speed",
];

impl AcousticFamily {
    pub const ALL: &'static [AcousticFamily] = &[
        Self::BowedStrings,
        Self::Woodwinds,
        Self::GrandPiano,
        Self::PluckedStrings,
        Self::PipeOrgan,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::BowedStrings => "Bowed Strings",
            Self::Woodwinds => "Woodwinds",
            Self::GrandPiano => "Grand Piano",
            Self::PluckedStrings => "Plucked Strings",
            Self::PipeOrgan => "Pipe Organ",
        }
    }

    pub fn detect(node_kind: Option<&str>) -> Option<Self> {
        match node_kind? {
            "BowedString" | "Violin" | "Viola" | "Cello" | "DoubleBass" => Some(Self::BowedStrings),
            "ReedWoodwindNode" | "Clarinet" | "Saxophone" | "Oboe" | "Bassoon" | "WoodwindJet"
            | "Shakuhachi" => Some(Self::Woodwinds),
            "ConcertGrandPiano" => Some(Self::GrandPiano),
            "CommutedPluckedString" | "AcousticGuitar" | "ClassicalGuitar" | "Banjo" => {
                Some(Self::PluckedStrings)
            }
            "PipeOrgan" => Some(Self::PipeOrgan),
            _ => None,
        }
    }

    /// `(param_key, short_label, min, max)` aligned with `schedule_params.rs`.
    pub fn expression_params(self) -> &'static [(&'static str, &'static str, f32, f32)] {
        match self {
            Self::BowedStrings => &[
                ("bow_force", "Force", 0.05, 3.0),
                ("bow_position", "BowPos", 0.02, 0.50),
                ("vibrato_depth", "Vib", 0.0, 2.0),
                ("string_damping", "Damp", 0.0, 1.0),
                ("sympathetic_mix", "Symp", 0.0, 1.0),
            ],
            Self::Woodwinds => &[
                ("blowing_pressure", "Press", 0.05, 3.0),
                ("breath_noise", "Breath", 0.0, 0.50),
                ("vibrato_depth", "Vib", 0.0, 2.0),
                ("flutter_rate_hz", "Flut", 0.0, 40.0),
                ("key_click", "Click", 0.0, 1.0),
                ("register_vent", "Reg", 0.0, 1.0),
                ("subtone", "Sub", 0.0, 1.0),
            ],
            Self::GrandPiano => &[
                ("sustain_pedal", "Sust", 0.0, 1.0),
                ("una_corda_pedal", "UnaC", 0.0, 1.0),
                ("sostenuto_pedal", "Sost", 0.0, 1.0),
                ("unison_detune_cents", "Detune", 0.0, 5.0),
                ("duplex_mix", "Duplex", 0.0, 1.0),
            ],
            Self::PluckedStrings => &[
                ("pluck_position", "Pluck", 0.05, 0.50),
                ("palm_mute", "Mute", 0.0, 1.0),
                ("string_stiffness", "Stiff", 0.0, 1.0),
            ],
            Self::PipeOrgan => &[
                ("cutup_ratio", "Cutup", 0.15, 0.50),
                ("chiff_duration_ms", "Chiff", 5.0, 80.0),
                ("tracker_speed", "Track", 0.0, 1.0),
            ],
        }
    }

    pub fn all_expression_keys() -> &'static [&'static str] {
        ALL_EXPRESSION_KEYS
    }

    pub fn expression_param_range(param: &str) -> (f32, f32) {
        for &fam in Self::ALL {
            for &(key, _, min, max) in fam.expression_params() {
                if key == param {
                    return (min, max);
                }
            }
        }
        let spec = crate::catalog::param_spec(param);
        (spec.min, spec.max)
    }
}

/// 25 expressive acoustic articulation presets (5 per physical-modeling family).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArticulationGesturePreset {
    // Bowed Strings
    StringsLegatoCantabile,
    StringsMartele,
    StringsSpiccato,
    StringsTremolo,
    StringsPonticelloSweep,
    // Woodwinds
    WoodwindLegato,
    WoodwindStaccato,
    WoodwindDoubleTongue,
    WoodwindOverblow,
    WoodwindMeriKari,
    // Grand Piano
    PianoChopinNocturne,
    PianoDebussyUnaCorda,
    PianoHalfPedal,
    PianoSostenuto,
    PianoLisztBravura,
    // Plucked Strings
    PluckFingerstyle,
    PluckPalmMute,
    PluckFlamenco,
    PluckTremolo,
    PluckSlapPop,
    // Pipe Organ
    OrganToccataPlenum,
    OrganBaroqueChorale,
    OrganGothicCrescendo,
    OrganRomanticSymphonic,
    OrganTremulantSwell,
}

const BOWED_PRESETS: &[ArticulationGesturePreset] = &[
    ArticulationGesturePreset::StringsLegatoCantabile,
    ArticulationGesturePreset::StringsMartele,
    ArticulationGesturePreset::StringsSpiccato,
    ArticulationGesturePreset::StringsTremolo,
    ArticulationGesturePreset::StringsPonticelloSweep,
];
const WOODWIND_PRESETS: &[ArticulationGesturePreset] = &[
    ArticulationGesturePreset::WoodwindLegato,
    ArticulationGesturePreset::WoodwindStaccato,
    ArticulationGesturePreset::WoodwindDoubleTongue,
    ArticulationGesturePreset::WoodwindOverblow,
    ArticulationGesturePreset::WoodwindMeriKari,
];
const PIANO_PRESETS: &[ArticulationGesturePreset] = &[
    ArticulationGesturePreset::PianoChopinNocturne,
    ArticulationGesturePreset::PianoDebussyUnaCorda,
    ArticulationGesturePreset::PianoHalfPedal,
    ArticulationGesturePreset::PianoSostenuto,
    ArticulationGesturePreset::PianoLisztBravura,
];
const PLUCK_PRESETS: &[ArticulationGesturePreset] = &[
    ArticulationGesturePreset::PluckFingerstyle,
    ArticulationGesturePreset::PluckPalmMute,
    ArticulationGesturePreset::PluckFlamenco,
    ArticulationGesturePreset::PluckTremolo,
    ArticulationGesturePreset::PluckSlapPop,
];
const ORGAN_PRESETS: &[ArticulationGesturePreset] = &[
    ArticulationGesturePreset::OrganToccataPlenum,
    ArticulationGesturePreset::OrganBaroqueChorale,
    ArticulationGesturePreset::OrganGothicCrescendo,
    ArticulationGesturePreset::OrganRomanticSymphonic,
    ArticulationGesturePreset::OrganTremulantSwell,
];

impl ArticulationGesturePreset {
    #[allow(dead_code)]
    pub fn family(self) -> AcousticFamily {
        match self {
            Self::StringsLegatoCantabile
            | Self::StringsMartele
            | Self::StringsSpiccato
            | Self::StringsTremolo
            | Self::StringsPonticelloSweep => AcousticFamily::BowedStrings,
            Self::WoodwindLegato
            | Self::WoodwindStaccato
            | Self::WoodwindDoubleTongue
            | Self::WoodwindOverblow
            | Self::WoodwindMeriKari => AcousticFamily::Woodwinds,
            Self::PianoChopinNocturne
            | Self::PianoDebussyUnaCorda
            | Self::PianoHalfPedal
            | Self::PianoSostenuto
            | Self::PianoLisztBravura => AcousticFamily::GrandPiano,
            Self::PluckFingerstyle
            | Self::PluckPalmMute
            | Self::PluckFlamenco
            | Self::PluckTremolo
            | Self::PluckSlapPop => AcousticFamily::PluckedStrings,
            Self::OrganToccataPlenum
            | Self::OrganBaroqueChorale
            | Self::OrganGothicCrescendo
            | Self::OrganRomanticSymphonic
            | Self::OrganTremulantSwell => AcousticFamily::PipeOrgan,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::StringsLegatoCantabile => "Legato Cantabile",
            Self::StringsMartele => "Martele Accented",
            Self::StringsSpiccato => "Spiccato Bouncing",
            Self::StringsTremolo => "Tremolo Rapid",
            Self::StringsPonticelloSweep => "Ponticello -> Tasto",
            Self::WoodwindLegato => "Legato Cantabile",
            Self::WoodwindStaccato => "Staccato Tongued",
            Self::WoodwindDoubleTongue => "Double-Tongue Flutter",
            Self::WoodwindOverblow => "Overblow Octave Jump",
            Self::WoodwindMeriKari => "Shakuhachi Meri-Kari",
            Self::PianoChopinNocturne => "Chopin Nocturne",
            Self::PianoDebussyUnaCorda => "Debussy Una Corda",
            Self::PianoHalfPedal => "Half-Pedal Atmosphere",
            Self::PianoSostenuto => "Sostenuto Contrapuntal",
            Self::PianoLisztBravura => "Liszt Bravura",
            Self::PluckFingerstyle => "Fingerstyle Arpeggio",
            Self::PluckPalmMute => "Palm Mute Rhythm",
            Self::PluckFlamenco => "Flamenco Rasgueado",
            Self::PluckTremolo => "Mandolin Tremolo",
            Self::PluckSlapPop => "Slap & Pop",
            Self::OrganToccataPlenum => "Toccata Plenum",
            Self::OrganBaroqueChorale => "Baroque Chorale",
            Self::OrganGothicCrescendo => "Gothic Crescendo",
            Self::OrganRomanticSymphonic => "Romantic Symphonic",
            Self::OrganTremulantSwell => "Tremulant Swell",
        }
    }

    pub fn primary_param(self) -> &'static str {
        match self {
            Self::StringsLegatoCantabile | Self::StringsMartele | Self::StringsSpiccato => {
                "bow_force"
            }
            Self::StringsTremolo => "vibrato_depth",
            Self::StringsPonticelloSweep => "bow_position",
            Self::WoodwindLegato | Self::WoodwindStaccato | Self::WoodwindOverblow => {
                "blowing_pressure"
            }
            Self::WoodwindDoubleTongue => "flutter_rate_hz",
            Self::WoodwindMeriKari => "breath_noise",
            Self::PianoChopinNocturne | Self::PianoHalfPedal | Self::PianoLisztBravura => {
                "sustain_pedal"
            }
            Self::PianoDebussyUnaCorda => "una_corda_pedal",
            Self::PianoSostenuto => "sostenuto_pedal",
            Self::PluckFingerstyle | Self::PluckFlamenco | Self::PluckTremolo => "pluck_position",
            Self::PluckPalmMute => "palm_mute",
            Self::PluckSlapPop => "string_stiffness",
            Self::OrganToccataPlenum | Self::OrganGothicCrescendo => "cutup_ratio",
            Self::OrganBaroqueChorale | Self::OrganTremulantSwell => "chiff_duration_ms",
            Self::OrganRomanticSymphonic => "tracker_speed",
        }
    }

    pub fn presets_for(family: AcousticFamily) -> &'static [Self] {
        match family {
            AcousticFamily::BowedStrings => BOWED_PRESETS,
            AcousticFamily::Woodwinds => WOODWIND_PRESETS,
            AcousticFamily::GrandPiano => PIANO_PRESETS,
            AcousticFamily::PluckedStrings => PLUCK_PRESETS,
            AcousticFamily::PipeOrgan => ORGAN_PRESETS,
        }
    }
}

/// Evaluate a physical-modeling gesture engine across the clip and write deterministic `param_locks`.
pub fn apply_articulation_gesture(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    preset: ArticulationGesturePreset,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = crate::session::track_clip_mut(track, clip_idx) else {
        return false;
    };
    if clip.steps.is_empty() {
        return false;
    }

    let step_div = clip.step_division.max(0.0625);
    let clip_len_beats = (clip.steps.len() as f64 * step_div).max(1.0);

    match preset {
        ArticulationGesturePreset::StringsLegatoCantabile
        | ArticulationGesturePreset::StringsMartele
        | ArticulationGesturePreset::StringsSpiccato
        | ArticulationGesturePreset::StringsTremolo
        | ArticulationGesturePreset::StringsPonticelloSweep => {
            let mut engine = BowingGestureEngine::new();
            engine.loop_length_beats = Some(clip_len_beats);
            engine.pattern = match preset {
                ArticulationGesturePreset::StringsLegatoCantabile => {
                    BowingGesturePattern::LegatoCantabile {
                        stroke_length_beats: (clip_len_beats / 2.0).max(0.5),
                        peak_velocity_mps: 0.48,
                        bow_force_n: 1.25,
                        bridge_proximity_beta: 0.12,
                    }
                }
                ArticulationGesturePreset::StringsMartele => {
                    BowingGesturePattern::MarteleAccented {
                        attack_fraction: 0.25,
                        attack_force_n: 2.2,
                        sustain_force_n: 0.9,
                        peak_velocity_mps: 0.65,
                    }
                }
                ArticulationGesturePreset::StringsSpiccato => {
                    BowingGesturePattern::SpiccatoBouncing {
                        bounce_rate_per_beat: 2.0,
                        contact_fraction: 0.35,
                        strike_force_n: 1.6,
                    }
                }
                ArticulationGesturePreset::StringsTremolo => BowingGesturePattern::TremoloRapid {
                    frequency_hz: 12.0,
                    velocity_amplitude_mps: 0.35,
                    bow_force_n: 0.95,
                    bridge_proximity_beta: 0.08,
                },
                ArticulationGesturePreset::StringsPonticelloSweep => {
                    BowingGesturePattern::PonticelloToTastoSweep {
                        sweep_length_beats: clip_len_beats,
                        min_beta: 0.04,
                        max_beta: 0.32,
                        bow_velocity_mps: 0.42,
                        bow_force_n: 1.15,
                    }
                }
                _ => unreachable!(),
            };
            for (idx, step) in clip.steps.iter_mut().enumerate() {
                let snap = engine.evaluate_beat(idx as f64 * step_div);
                step.param_locks
                    .insert("bow_force".to_string(), snap.bow_force_n.clamp(0.05, 3.0));
                step.param_locks.insert(
                    "bow_position".to_string(),
                    snap.bridge_proximity_beta.clamp(0.02, 0.50),
                );
                step.param_locks.insert(
                    "vibrato_depth".to_string(),
                    snap.vibrato_depth.clamp(0.0, 2.0),
                );
                step.param_locks.insert(
                    "string_damping".to_string(),
                    snap.string_damping.clamp(0.0, 1.0),
                );
                if preset == ArticulationGesturePreset::StringsLegatoCantabile {
                    step.gate = 0.95;
                } else if preset == ArticulationGesturePreset::StringsSpiccato {
                    step.gate = 0.30;
                } else if preset == ArticulationGesturePreset::StringsMartele {
                    step.gate = 0.65;
                }
            }
        }
        ArticulationGesturePreset::WoodwindLegato
        | ArticulationGesturePreset::WoodwindStaccato
        | ArticulationGesturePreset::WoodwindDoubleTongue
        | ArticulationGesturePreset::WoodwindOverblow
        | ArticulationGesturePreset::WoodwindMeriKari => {
            let mut engine = WoodwindFingeringEngine::new();
            engine.loop_length_beats = Some(clip_len_beats);
            engine.pattern = match preset {
                ArticulationGesturePreset::WoodwindLegato => {
                    WoodwindGesturePattern::LegatoCantabile {
                        phrase_length_beats: clip_len_beats,
                        peak_pressure_kpa: 1.45,
                        jet_distance_mm: 7.0,
                        fingering_sequence: vec![0x3F, 0x1F, 0x0F, 0x07, 0x03, 0x01, 0x00],
                    }
                }
                ArticulationGesturePreset::WoodwindStaccato => {
                    WoodwindGesturePattern::StaccatoTongued {
                        tonguing_rate_per_beat: 2.0,
                        pressure_kpa: 1.65,
                        attack_duration_fraction: 0.35,
                        fingering_mask: 0x1F,
                    }
                }
                ArticulationGesturePreset::WoodwindDoubleTongue => {
                    WoodwindGesturePattern::DoubleTongueFlutter {
                        alternation_rate_hz: 8.0,
                        flutter_rate_hz: 24.0,
                        peak_pressure_kpa: 1.80,
                        fingering_mask: 0x0F,
                    }
                }
                ArticulationGesturePreset::WoodwindOverblow => {
                    WoodwindGesturePattern::OverblowOctaveJump {
                        jump_beat: clip_len_beats * 0.5,
                        base_pressure_kpa: 1.15,
                        overblow_pressure_kpa: 2.35,
                        base_fingering: 0x3F,
                    }
                }
                ArticulationGesturePreset::WoodwindMeriKari => {
                    WoodwindGesturePattern::ShakuhachiMeriKari {
                        cycle_length_beats: clip_len_beats,
                        angle_down_rad: -0.25,
                        angle_up_rad: 0.25,
                        pressure_kpa: 1.35,
                        fingering_mask: 0x1F,
                    }
                }
                _ => unreachable!(),
            };
            for (idx, step) in clip.steps.iter_mut().enumerate() {
                let snap = engine.evaluate_beat(idx as f64 * step_div);
                step.param_locks.insert(
                    "blowing_pressure".to_string(),
                    snap.blowing_pressure_kpa.clamp(0.05, 3.0),
                );
                step.param_locks.insert(
                    "breath_noise".to_string(),
                    snap.breath_noise_mix.clamp(0.0, 0.50),
                );
                step.param_locks.insert(
                    "vibrato_depth".to_string(),
                    snap.vibrato_depth.clamp(0.0, 2.0),
                );
                step.param_locks.insert(
                    "flutter_rate_hz".to_string(),
                    snap.flutter_rate_hz.clamp(0.0, 40.0),
                );
                if preset == ArticulationGesturePreset::WoodwindLegato {
                    step.gate = 0.95;
                } else if preset == ArticulationGesturePreset::WoodwindStaccato {
                    step.gate = 0.32;
                }
            }
        }
        ArticulationGesturePreset::PianoChopinNocturne
        | ArticulationGesturePreset::PianoDebussyUnaCorda
        | ArticulationGesturePreset::PianoHalfPedal
        | ArticulationGesturePreset::PianoSostenuto
        | ArticulationGesturePreset::PianoLisztBravura => {
            let pattern = match preset {
                ArticulationGesturePreset::PianoChopinNocturne => {
                    GrandPianoGesturePattern::ChopinRecitalNocturne {
                        phrase_length_beats: clip_len_beats,
                        max_velocity: 0.92,
                    }
                }
                ArticulationGesturePreset::PianoDebussyUnaCorda => {
                    GrandPianoGesturePattern::DebussyImpressionistUnaCorda {
                        phrase_length_beats: clip_len_beats,
                    }
                }
                ArticulationGesturePreset::PianoHalfPedal => {
                    GrandPianoGesturePattern::HalfPedalAtmosphere {
                        phrase_length_beats: clip_len_beats,
                        min_damper: 0.25,
                        max_damper: 0.72,
                    }
                }
                ArticulationGesturePreset::PianoSostenuto => {
                    GrandPianoGesturePattern::SostenutoContrapuntal {
                        phrase_length_beats: clip_len_beats,
                    }
                }
                ArticulationGesturePreset::PianoLisztBravura => {
                    GrandPianoGesturePattern::LisztVirtuosoBravura {
                        phrase_length_beats: clip_len_beats,
                        peak_velocity: 1.0,
                    }
                }
                _ => unreachable!(),
            };
            let engine = GrandPianoGestureEngine::with_pattern(pattern);
            for (idx, step) in clip.steps.iter_mut().enumerate() {
                let snap = engine.evaluate_at_beat(idx as f64 * step_div);
                step.param_locks.insert(
                    "sustain_pedal".to_string(),
                    snap.damper_lift_pos.clamp(0.0, 1.0),
                );
                step.param_locks.insert(
                    "una_corda_pedal".to_string(),
                    snap.una_corda_shift.clamp(0.0, 1.0),
                );
                let sost = if (snap.sostenuto_latch_low
                    | snap.sostenuto_latch_mid
                    | snap.sostenuto_latch_high)
                    != 0
                {
                    1.0
                } else {
                    0.0
                };
                step.param_locks.insert("sostenuto_pedal".to_string(), sost);
                step.param_locks.insert(
                    "unison_detune_cents".to_string(),
                    snap.unison_detune_cents.clamp(0.0, 5.0),
                );
                if step.active {
                    let target = snap.strike_velocity.clamp(0.20, 1.0);
                    step.velocity = (step.velocity * 0.4 + target * 0.6).clamp(0.20, 1.0);
                }
            }
        }
        ArticulationGesturePreset::PluckFingerstyle
        | ArticulationGesturePreset::PluckPalmMute
        | ArticulationGesturePreset::PluckFlamenco
        | ArticulationGesturePreset::PluckTremolo
        | ArticulationGesturePreset::PluckSlapPop => {
            let mut engine = PluckGestureEngine::new();
            engine.loop_length_beats = Some(clip_len_beats);
            engine.pattern = match preset {
                ArticulationGesturePreset::PluckFingerstyle => {
                    PluckGesturePattern::FingerstyleArpeggio {
                        phrase_length_beats: clip_len_beats,
                        base_velocity: 0.65,
                        accent_velocity: 0.90,
                        pluck_position_sweep: 0.12,
                    }
                }
                ArticulationGesturePreset::PluckPalmMute => PluckGesturePattern::PalmMuteRhythm {
                    chug_rate_per_beat: 2.0,
                    mute_amount: 0.78,
                    accent_velocity: 0.92,
                },
                ArticulationGesturePreset::PluckFlamenco => {
                    PluckGesturePattern::FlamencoRasgueado {
                        strum_length_beats: clip_len_beats,
                        spread_duration_fraction: 0.30,
                        peak_velocity: 0.96,
                    }
                }
                ArticulationGesturePreset::PluckTremolo => PluckGesturePattern::TremoloMandolin {
                    tremolo_rate_hz: 14.0,
                    velocity_swell_depth: 0.35,
                    base_position: 0.18,
                },
                ArticulationGesturePreset::PluckSlapPop => {
                    PluckGesturePattern::SlapPopAlternation {
                        slap_rate_per_beat: 2.0,
                        slap_velocity: 0.88,
                        pop_velocity: 0.96,
                    }
                }
                _ => unreachable!(),
            };
            for (idx, step) in clip.steps.iter_mut().enumerate() {
                let snap = engine.evaluate_beat(idx as f64 * step_div);
                step.param_locks.insert(
                    "pluck_position".to_string(),
                    snap.pluck_position_beta.clamp(0.05, 0.50),
                );
                step.param_locks.insert(
                    "palm_mute".to_string(),
                    snap.palm_mute_damping.clamp(0.0, 1.0),
                );
                step.param_locks.insert(
                    "string_stiffness".to_string(),
                    snap.string_stiffness.clamp(0.0, 1.0),
                );
                if step.active {
                    let target = snap.strike_velocity.clamp(0.25, 1.0);
                    step.velocity = (step.velocity * 0.4 + target * 0.6).clamp(0.25, 1.0);
                }
            }
        }
        ArticulationGesturePreset::OrganToccataPlenum
        | ArticulationGesturePreset::OrganBaroqueChorale
        | ArticulationGesturePreset::OrganGothicCrescendo
        | ArticulationGesturePreset::OrganRomanticSymphonic
        | ArticulationGesturePreset::OrganTremulantSwell => {
            let pattern = match preset {
                ArticulationGesturePreset::OrganToccataPlenum => {
                    PipeOrganGesturePattern::ToccataPlenum {
                        phrase_length_beats: clip_len_beats,
                        max_pressure_mmh2o: 105.0,
                    }
                }
                ArticulationGesturePreset::OrganBaroqueChorale => {
                    PipeOrganGesturePattern::BaroqueChorale {
                        phrase_length_beats: clip_len_beats,
                        target_pressure_mmh2o: 75.0,
                    }
                }
                ArticulationGesturePreset::OrganGothicCrescendo => {
                    PipeOrganGesturePattern::GothicCathedral {
                        crescendo_length_beats: clip_len_beats,
                        peak_pressure_mmh2o: 135.0,
                    }
                }
                ArticulationGesturePreset::OrganRomanticSymphonic => {
                    PipeOrganGesturePattern::RomanticSymphonicCrescendo {
                        total_length_beats: clip_len_beats,
                    }
                }
                ArticulationGesturePreset::OrganTremulantSwell => {
                    PipeOrganGesturePattern::TremulantSwell {
                        phrase_length_beats: clip_len_beats,
                        max_depth: 0.35,
                    }
                }
                _ => unreachable!(),
            };
            let engine = PipeOrganGestureEngine::new(pattern);
            for (idx, step) in clip.steps.iter_mut().enumerate() {
                let snap = engine.evaluate_at_beat(idx as f64 * step_div);
                step.param_locks.insert(
                    "cutup_ratio".to_string(),
                    snap.cutup_ratio.clamp(0.15, 0.50),
                );
                step.param_locks.insert(
                    "chiff_duration_ms".to_string(),
                    snap.chiff_duration_ms.clamp(5.0, 80.0),
                );
                step.param_locks.insert(
                    "tracker_speed".to_string(),
                    snap.tracker_velocity.clamp(0.0, 1.0),
                );
            }
        }
    }

    true
}

/// Remove acoustic expression locks from every step of the clip, preserving `fx.*` and other locks.
pub fn clear_articulation_locks(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = crate::session::track_clip_mut(track, clip_idx) else {
        return false;
    };
    let mut removed = false;
    for step in &mut clip.steps {
        for &key in ALL_EXPRESSION_KEYS {
            if step.param_locks.remove(key).is_some() {
                removed = true;
            }
        }
    }
    removed
}

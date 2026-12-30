// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Curated device catalog, parameter ranges, and harmony/tuning helpers.

use std::collections::HashMap;

/// Category for quick-add device chips in the Devices view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceCategory {
    Instrument,
    Effect,
}

/// Curated device preset entry shown in the Devices quick-picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DevicePreset {
    pub kind: &'static str,
    pub label: &'static str,
    pub category: DeviceCategory,
}

/// Curated playable synthesizers and instruments backed by `NodeFactory`.
pub const QUICK_INSTRUMENTS: &[DevicePreset] = &[
    DevicePreset {
        kind: "AetherSynth",
        label: "Aether Synth",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "PluckSynth",
        label: "Pluck Synth",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "FmOperatorPair",
        label: "FM Pair",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "AtmosphericPadSynth",
        label: "Atmospheric Pad",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "CyberpunkSubSynth",
        label: "Sub Bass",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "GlitchPercussionSynth",
        label: "Glitch Perc",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "DrumMachineDevice",
        label: "Drum Machine",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "ElectricPianoNode",
        label: "Electric Piano",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "ConcertGrandPiano",
        label: "Grand Piano",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "TonewheelOrganNode",
        label: "Tonewheel Organ",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "PipeOrgan",
        label: "Pipe Organ",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "FreeReed",
        label: "Accordion / Free Reed",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "Clavinet",
        label: "Clavinet",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "SitarNode",
        label: "Sitar",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "HurdyGurdy",
        label: "Hurdy-Gurdy",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "GlassArmonica",
        label: "Glass Armonica",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "VocalTract",
        label: "Vocal Tract",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "GlottalPulse",
        label: "Glottal Voice",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "PercussionMembrane",
        label: "Timpani & Membrane",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "StruckIdiophoneResonator",
        label: "Marimba & Idiophone",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "ModalSynthesis",
        label: "Modal Resonator",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "BowedString",
        label: "Bowed String",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "Violin",
        label: "Violin",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "Viola",
        label: "Viola",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "Cello",
        label: "Cello",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "DoubleBass",
        label: "Double Bass",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "Clarinet",
        label: "Clarinet",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "Saxophone",
        label: "Saxophone",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "Oboe",
        label: "Oboe",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "Bassoon",
        label: "Bassoon",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "Shakuhachi",
        label: "Shakuhachi",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "WoodwindJet",
        label: "Woodwind Jet",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "Koto",
        label: "Koto",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "AcousticGuitar",
        label: "Acoustic Guitar",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "ClassicalGuitar",
        label: "Classical Guitar",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "Banjo",
        label: "Banjo",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "WaveguideBrass",
        label: "Waveguide Brass",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "GranularSynthNode",
        label: "Granular Synth",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "Acid303Synth",
        label: "Acid 303 Bass",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "ChiptuneSynth",
        label: "Chiptune Tracker",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "DailySubtractiveSynth",
        label: "Analog Polysynth",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "DailyWavetableSynth",
        label: "Daily Wavetable",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "DailyFmSynth",
        label: "Daily FM Synth",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "GlitchAetherMachine",
        label: "Glitch Aether Synth",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "SimdPolyWavetableOscillator",
        label: "Poly Wavetable",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "OscWavetable",
        label: "Wavetable Osc",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "OscPulse",
        label: "Pulse Osc",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "OscSaw",
        label: "Saw Osc",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "MultiSamplerNode",
        label: "SFZ Multi-Sampler",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "Sf2SoundFont",
        label: "SF2 SoundFont",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "SamplerDevice",
        label: "Studio Sampler",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "DailySampler",
        label: "Macro Sampler",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "StreamingSamplerNode",
        label: "Disk Sampler",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "SliceSampler",
        label: "Beat Slicer",
        category: DeviceCategory::Instrument,
    },
];

/// Curated audio effects backed by `NodeFactory`.
pub const QUICK_EFFECTS: &[DevicePreset] = &[
    DevicePreset {
        kind: "FilterSVF",
        label: "SVF Filter",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "FilterLadder",
        label: "Ladder Filter",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "ParametricEqNode",
        label: "Parametric EQ",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "EffectDelay",
        label: "Delay",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "EffectReverb",
        label: "Reverb",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "GranularCloudNode",
        label: "Granular Cloud",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "EffectChorus",
        label: "Chorus",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "EffectPhaser",
        label: "Phaser",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "CompressorNode",
        label: "Compressor",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "LimiterNode",
        label: "Limiter",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "TapeSaturationNode",
        label: "Tape Sat",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "TubeSaturationNode",
        label: "Tube Sat",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "DistortionNode",
        label: "Distortion",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "BitcrusherNode",
        label: "Bitcrusher",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "WavefolderNode",
        label: "Wavefolder",
        category: DeviceCategory::Effect,
    },
];

/// Category tabs for browsing all registered `NodeFactory` devices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceBrowserFilter {
    All,
    Synths,
    Filters,
    Dynamics,
    Space,
    Drive,
}

impl DeviceBrowserFilter {
    pub const ALL: &'static [DeviceBrowserFilter] = &[
        DeviceBrowserFilter::All,
        DeviceBrowserFilter::Synths,
        DeviceBrowserFilter::Filters,
        DeviceBrowserFilter::Dynamics,
        DeviceBrowserFilter::Space,
        DeviceBrowserFilter::Drive,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DeviceBrowserFilter::All => "All",
            DeviceBrowserFilter::Synths => "Synths",
            DeviceBrowserFilter::Filters => "Filters",
            DeviceBrowserFilter::Dynamics => "Dynamics",
            DeviceBrowserFilter::Space => "Space/Mod",
            DeviceBrowserFilter::Drive => "Drive",
        }
    }

    pub fn matches(self, kind: &str) -> bool {
        if self == DeviceBrowserFilter::All {
            return true;
        }
        let low = kind.to_ascii_lowercase();
        match self {
            DeviceBrowserFilter::All => true,
            DeviceBrowserFilter::Synths => {
                low.contains("synth")
                    || low.contains("osc")
                    || low.contains("piano")
                    || low.contains("organ")
                    || low.contains("string")
                    || low.contains("drum")
                    || low.contains("koto")
                    || low.contains("sampler")
                    || low.contains("sitar")
                    || low.contains("clav")
                    || low.contains("flute")
                    || low.contains("brass")
                    || low.contains("vocal")
                    || low.contains("bell")
            }
            DeviceBrowserFilter::Filters => {
                low.contains("filter") || low.contains("eq") || low.contains("formant")
            }
            DeviceBrowserFilter::Dynamics => {
                low.contains("comp")
                    || low.contains("limit")
                    || low.contains("gate")
                    || low.contains("deess")
                    || low.contains("transient")
                    || low.contains("autogain")
            }
            DeviceBrowserFilter::Space => {
                low.contains("reverb")
                    || low.contains("delay")
                    || low.contains("chorus")
                    || low.contains("flanger")
                    || low.contains("phaser")
                    || low.contains("rotary")
                    || low.contains("pitchshift")
            }
            DeviceBrowserFilter::Drive => {
                low.contains("dist")
                    || low.contains("sat")
                    || low.contains("tape")
                    || low.contains("tube")
                    || low.contains("fold")
                    || low.contains("crush")
                    || low.contains("amp")
                    || low.contains("exciter")
            }
        }
    }
}

/// Return all registered canonical device kinds (excluding `PassthroughNode`), sorted alphabetically.
pub fn all_device_kinds() -> Vec<&'static str> {
    let mut kinds: Vec<&'static str> = summoner_engine::NodeFactory::registered_kinds()
        .into_iter()
        .filter(|&k| k != "PassthroughNode")
        .collect();
    kinds.sort_unstable();
    kinds
}

/// Sensible, audible default parameters for a newly added device.
pub fn default_params_for_kind(kind: &str) -> HashMap<String, f32> {
    let mut m = HashMap::new();
    match kind {
        "AetherSynth" | "AtmosphericPadSynth" | "CyberpunkSubSynth" => {
            m.insert("freq".to_string(), 220.0);
            m.insert("cutoff".to_string(), 2400.0);
            m.insert("resonance".to_string(), 0.25);
        }
        "PluckSynth" | "OscSaw" | "OscSine" | "OscTriangle" => {
            m.insert("freq".to_string(), 220.0);
        }
        "PluckedStringNode" => {
            m.insert("freq".to_string(), 440.0);
        }
        "FmOperatorPair" => {
            m.insert("freq".to_string(), 220.0);
            m.insert("ratio".to_string(), 2.0);
        }
        "GlitchPercussionSynth" => {
            m.insert("freq".to_string(), 110.0);
        }
        "DrumMachineDevice" => {
            m.insert("gain".to_string(), 1.0);
            m.insert("kit".to_string(), 0.0);
        }
        "ElectricPianoNode" => {
            m.insert("gain".to_string(), 0.9);
            m.insert("hardness".to_string(), 0.5);
            m.insert("air_gap".to_string(), 1.8);
            m.insert("bark".to_string(), 0.55);
            m.insert("tonebar".to_string(), 0.7);
            m.insert("damper_clunk".to_string(), 0.35);
        }
        "ConcertGrandPiano" => {
            m.insert("profile".to_string(), 0.0);
            m.insert("sustain_pedal".to_string(), 0.0);
            m.insert("una_corda_pedal".to_string(), 0.0);
            m.insert("sostenuto_pedal".to_string(), 0.0);
            m.insert("unison_detune_cents".to_string(), 0.75);
            m.insert("string_inharmonicity_b".to_string(), 0.00018);
            m.insert("gain".to_string(), 1.0);
        }
        "PipeOrgan" => {
            m.insert("gain".to_string(), 0.85);
            m.insert("cutup_ratio".to_string(), 0.25);
            m.insert("chiff_duration_ms".to_string(), 25.0);
            m.insert("tracker_speed".to_string(), 1.0);
        }
        "FreeReed" => {
            m.insert("bellows_pressure".to_string(), 550.0);
            m.insert("cassotto_aperture".to_string(), 0.45);
            m.insert("musette_detune".to_string(), 8.0);
        }
        "Clavinet" => {
            m.insert("gain".to_string(), 0.42);
            m.insert("hardness".to_string(), 0.6);
            m.insert("damping".to_string(), 0.35);
            m.insert("blend".to_string(), 0.5);
            m.insert("wah_mix".to_string(), 0.0);
        }
        "HurdyGurdy" => {
            m.insert("crank_speed".to_string(), 3.2);
            m.insert("chien_clearance".to_string(), 0.35);
            m.insert("wrist_acceleration".to_string(), 0.0);
        }
        "GlassArmonica" => {
            m.insert("spindle_speed".to_string(), 4.5);
            m.insert("water_fill".to_string(), 0.35);
        }
        "VocalTract" => {
            m.insert("vowel_preset".to_string(), 0.0);
            m.insert("tongue_position".to_string(), 0.5);
            m.insert("tongue_height".to_string(), 0.5);
            m.insert("velum_opening".to_string(), 0.0);
            m.insert("lip_opening".to_string(), 0.6);
            m.insert("gain".to_string(), 1.0);
        }
        "GlottalPulse" => {
            m.insert("open_quotient".to_string(), 0.55);
            m.insert("speed_quotient".to_string(), 2.0);
            m.insert("voicing_amplitude".to_string(), 0.9);
        }
        "PercussionMembrane" => {
            m.insert("profile".to_string(), 4.0);
            m.insert("radial_position".to_string(), 0.35);
            m.insert("air_cavity_depth".to_string(), 0.45);
            m.insert("tension_pitch_drop".to_string(), 0.45);
            m.insert("gain".to_string(), 1.6);
        }
        "StruckIdiophoneResonator" => {
            m.insert("profile".to_string(), 0.0);
            m.insert("tube_mix".to_string(), 0.5);
            m.insert("tremolo_depth".to_string(), 0.0);
            m.insert("tremolo_rate_hz".to_string(), 4.2);
        }
        "ModalSynthesis" => {
            m.insert("strike_position".to_string(), 0.3);
            m.insert("mallet_hardness".to_string(), 0.5);
            m.insert("bow_pressure".to_string(), 0.0);
        }
        "TonewheelOrganNode" => {
            m.insert("gain".to_string(), 1.0);
            m.insert("key_click".to_string(), 0.25);
            m.insert("crosstalk".to_string(), 0.1);
        }
        "SitarNode" => {
            m.insert("gain".to_string(), 1.7);
            m.insert("meend".to_string(), 0.0);
            m.insert("jawari_gap".to_string(), 0.35);
            m.insert("tarab_bleed".to_string(), 0.25);
        }
        "BowedString" | "Violin" | "Viola" | "Cello" | "DoubleBass" => {
            m.insert("bow_force".to_string(), 1.2);
            m.insert("bow_position".to_string(), 0.12);
            m.insert("vibrato_depth".to_string(), 0.0);
            m.insert("string_damping".to_string(), 0.15);
            m.insert("body_mix".to_string(), 0.65);
        }
        "ReedWoodwindNode" | "Clarinet" | "Saxophone" | "Oboe" | "Bassoon" => {
            m.insert("pressure".to_string(), 0.85);
            m.insert("reed_stiffness".to_string(), 1.0);
            let default_breath = match kind {
                "Saxophone" => 0.065,
                "Oboe" => 0.035,
                "Bassoon" => 0.040,
                _ => 0.045,
            };
            m.insert("breath_noise".to_string(), default_breath);
            m.insert("vibrato_depth".to_string(), 0.14);
        }
        "Shakuhachi" => {
            m.insert("blowing_pressure".to_string(), 850.0);
            m.insert("meri_kari".to_string(), 0.0);
            m.insert("embouchure_angle".to_string(), 38.0);
            m.insert("murai_iki".to_string(), 0.05);
            m.insert("gain".to_string(), 0.42);
        }
        "WoodwindJet" => {
            m.insert("blowing_pressure".to_string(), 0.85);
            m.insert("breath_noise".to_string(), 0.08);
            m.insert("vibrato_depth".to_string(), 0.12);
            m.insert("flutter_rate_hz".to_string(), 0.0);
        }
        "Koto" => {
            m.insert("oshi_ite".to_string(), 0.0);
            m.insert("hiki_iro".to_string(), 0.0);
            m.insert("bridge_offset".to_string(), 0.0);
        }
        "AcousticGuitar" => {
            m.insert("pluck_position".to_string(), 0.16);
            m.insert("palm_mute".to_string(), 0.0);
            m.insert("string_stiffness".to_string(), 0.25);
        }
        "ClassicalGuitar" => {
            m.insert("pluck_position".to_string(), 0.22);
            m.insert("palm_mute".to_string(), 0.0);
            m.insert("string_stiffness".to_string(), 0.08);
        }
        "Banjo" => {
            m.insert("pluck_position".to_string(), 0.12);
            m.insert("palm_mute".to_string(), 0.0);
            m.insert("string_stiffness".to_string(), 0.22);
        }
        "WaveguideBrass" => {
            m.insert("blowing_pressure".to_string(), 0.85);
            m.insert("lip_tension".to_string(), 1.0);
            m.insert("slide".to_string(), 0.0);
            m.insert("brassiness".to_string(), 0.45);
        }
        "GranularSynthNode" => {
            m.insert("grain_size_ms".to_string(), 80.0);
            m.insert("density".to_string(), 25.0);
            m.insert("spray".to_string(), 0.2);
        }
        "MultiSamplerNode" | "Sf2SoundFont" | "SamplerNode" => {
            m.insert("gain".to_string(), 1.0);
            m.insert("playback_rate".to_string(), 1.0);
        }
        "SamplerDevice" => {
            m.insert("filter_cutoff".to_string(), 1.0);
            m.insert("filter_res".to_string(), 0.2);
            m.insert("attack".to_string(), 0.005);
            m.insert("release".to_string(), 0.4);
            m.insert("gain".to_string(), 0.8);
        }
        "DailySampler" => {
            m.insert("filter_cutoff".to_string(), 0.9);
            m.insert("filter_res".to_string(), 0.1);
            m.insert("tune".to_string(), 0.5);
            m.insert("drive_norm".to_string(), 0.0);
            m.insert("attack_norm".to_string(), 0.005);
            m.insert("decay_norm".to_string(), 0.5);
            m.insert("release_norm".to_string(), 0.35);
            m.insert("volume".to_string(), 0.8);
        }
        "DailySubtractiveSynth" => {
            m.insert("filter_norm".to_string(), 0.7);
            m.insert("res_norm".to_string(), 0.2);
            m.insert("drive_norm".to_string(), 0.15);
            m.insert("sub_level".to_string(), 0.4);
            m.insert("filter_env".to_string(), 0.5);
            m.insert("lfo_wobble".to_string(), 0.1);
            m.insert("attack_norm".to_string(), 0.05);
            m.insert("release_norm".to_string(), 0.3);
        }
        "DailyWavetableSynth" => {
            m.insert("table_pos".to_string(), 0.25);
            m.insert("morph".to_string(), 0.35);
            m.insert("filter_norm".to_string(), 0.75);
            m.insert("res_norm".to_string(), 0.2);
            m.insert("detune_spread".to_string(), 0.3);
            m.insert("drive_norm".to_string(), 0.1);
            m.insert("attack_norm".to_string(), 0.05);
            m.insert("release_norm".to_string(), 0.35);
        }
        "DailyFmSynth" => {
            m.insert("fm_depth".to_string(), 0.4);
            m.insert("harmonic_ratio".to_string(), 0.5);
            m.insert("op2_level".to_string(), 0.5);
            m.insert("op3_level".to_string(), 0.3);
            m.insert("feedback".to_string(), 0.1);
            m.insert("brightness".to_string(), 0.6);
            m.insert("decay_norm".to_string(), 0.4);
            m.insert("release_norm".to_string(), 0.3);
        }
        "ChiptuneSynth" => {
            m.insert("waveform".to_string(), 0.0);
            m.insert("arp_1".to_string(), 0.0);
            m.insert("arp_2".to_string(), 0.0);
            m.insert("portamento".to_string(), 0.0);
            m.insert("vibrato_depth".to_string(), 0.1);
        }
        "GlitchAetherMachine" => {
            m.insert("cutoff".to_string(), 1800.0);
            m.insert("resonance".to_string(), 0.5);
            m.insert("chopper_rate".to_string(), 8.0);
        }
        "SimdPolyWavetableOscillator" => {
            m.insert("morph".to_string(), 0.25);
        }
        "StreamingSamplerNode" => {
            m.insert("gain".to_string(), 1.0);
            m.insert("release".to_string(), 0.015);
        }
        "SliceSampler" => {
            m.insert("slice_mode".to_string(), 0.0);
            m.insert("pitch_semitones".to_string(), 0.0);
            m.insert("one_shot".to_string(), 1.0);
        }
        "GranularCloudNode" => {
            m.insert("grain_duration_ms".to_string(), 80.0);
            m.insert("density".to_string(), 20.0);
            m.insert("scrub_position".to_string(), 0.5);
            m.insert("spray".to_string(), 0.2);
            m.insert("dry_wet".to_string(), 0.5);
            m.insert("freeze".to_string(), 0.0);
            m.insert("feedback".to_string(), 0.2);
            m.insert("reverse_probability".to_string(), 0.0);
            m.insert("stereo_spread".to_string(), 0.5);
        }
        "Acid303Synth" => {
            m.insert("cutoff".to_string(), 900.0);
            m.insert("resonance".to_string(), 0.65);
            m.insert("env_mod".to_string(), 0.6);
            m.insert("decay".to_string(), 0.35);
            m.insert("accent".to_string(), 0.5);
            m.insert("waveform".to_string(), 0.0);
        }
        "OscPulse" => {
            m.insert("freq".to_string(), 220.0);
            m.insert("pw".to_string(), 0.5);
        }
        "OscWavetable" => {
            m.insert("freq".to_string(), 220.0);
            m.insert("morph".to_string(), 0.35);
        }
        "FilterSVF" | "FilterLadder" | "FilterComb" | "BiquadFilter" => {
            m.insert("cutoff".to_string(), 1800.0);
            m.insert("resonance".to_string(), 0.35);
        }
        "ParametricEqNode" => {
            m.insert("band_0_freq".to_string(), 60.0);
            m.insert("band_0_gain".to_string(), 0.0);
            m.insert("band_3_freq".to_string(), 1000.0);
            m.insert("band_3_gain".to_string(), 0.0);
            m.insert("band_5_freq".to_string(), 6000.0);
            m.insert("band_5_gain".to_string(), 0.0);
        }
        "FormantMorphFilterNode" => {
            m.insert("vowel_morph".to_string(), 0.0);
            m.insert("formant_shift".to_string(), 0.0);
            m.insert("resonance".to_string(), 6.0);
            m.insert("mix".to_string(), 1.0);
        }
        "SpectralFreezeNode" => {
            m.insert("freeze".to_string(), 0.0);
            m.insert("shimmer_semitones".to_string(), 0.0);
            m.insert("blur".to_string(), 0.25);
            m.insert("mix".to_string(), 0.5);
        }
        "RotarySpeakerNode" => {
            m.insert("drive".to_string(), 3.0);
            m.insert("horn_drum_balance".to_string(), 50.0);
            m.insert("mix".to_string(), 1.0);
        }
        "RingModulator" => {
            m.insert("freq".to_string(), 100.0);
            m.insert("waveform".to_string(), 0.0);
        }
        "FrequencyShifter" => {
            m.insert("freq".to_string(), 24.0);
        }
        "PitchShifterNode" => {
            m.insert("semitones".to_string(), 0.0);
            m.insert("mix".to_string(), 1.0);
        }
        "MidSideNode" => {
            m.insert("width".to_string(), 1.0);
        }
        "EffectReverb" => {
            m.insert("room_size".to_string(), 0.7);
            m.insert("damp".to_string(), 0.4);
            m.insert("mix".to_string(), 0.3);
        }
        "PlateTank" => {
            m.insert("decay_t60_sec".to_string(), 2.5);
            m.insert("high_damping".to_string(), 0.35);
            m.insert("dispersion_factor".to_string(), 0.5);
            m.insert("wet_mix".to_string(), 0.35);
            m.insert("stereo_width".to_string(), 0.8);
        }
        "SpringLattice" => {
            m.insert("ground_damping".to_string(), 0.05);
            m.insert("duffing_nonlinearity".to_string(), 0.5);
            m.insert("boundary_tension".to_string(), 1.0);
        }
        "EffectDelay" => {
            m.insert("delay_time".to_string(), 0.25);
            m.insert("feedback".to_string(), 0.4);
            m.insert("mix".to_string(), 0.3);
        }
        "EffectChorus" => {
            m.insert("rate".to_string(), 0.8);
            m.insert("depth".to_string(), 0.4);
            m.insert("mix".to_string(), 0.35);
        }
        "EffectFlanger" => {
            m.insert("rate".to_string(), 0.4);
            m.insert("depth".to_string(), 0.5);
            m.insert("feedback".to_string(), 0.35);
            m.insert("mix".to_string(), 0.4);
        }
        "EffectPhaser" => {
            m.insert("rate".to_string(), 0.5);
            m.insert("depth".to_string(), 0.6);
            m.insert("mix".to_string(), 0.4);
        }
        "CompressorNode" => {
            m.insert("threshold".to_string(), -14.0);
            m.insert("ratio".to_string(), 4.0);
            m.insert("attack".to_string(), 10.0);
            m.insert("release".to_string(), 100.0);
        }
        "MultibandCompressorNode" => {
            m.insert("low_mid_freq".to_string(), 200.0);
            m.insert("mid_high_freq".to_string(), 2500.0);
            m.insert("low_threshold".to_string(), -18.0);
            m.insert("mid_threshold".to_string(), -16.0);
            m.insert("high_threshold".to_string(), -14.0);
        }
        "MultibandCompressor8Node" => {
            m.insert("drive_db".to_string(), 0.0);
            m.insert("ceiling_db".to_string(), -0.3);
            m.insert("limiter_release_ms".to_string(), 50.0);
            m.insert("mix".to_string(), 1.0);
            m.insert("output_gain_db".to_string(), 0.0);
        }
        "LimiterNode" => {
            m.insert("threshold".to_string(), -1.0);
            m.insert("release".to_string(), 50.0);
        }
        "NoiseGateNode" => {
            m.insert("threshold".to_string(), -40.0);
            m.insert("ratio".to_string(), 8.0);
            m.insert("attack".to_string(), 5.0);
            m.insert("release".to_string(), 80.0);
        }
        "DeesserNode" => {
            m.insert("freq".to_string(), 6500.0);
            m.insert("threshold".to_string(), -18.0);
            m.insert("ratio".to_string(), 4.0);
        }
        "TapeSaturationNode" | "TubeSaturationNode" => {
            m.insert("drive".to_string(), 1.5);
            m.insert("warmth".to_string(), 0.5);
        }
        "ConsoleEmulationNode" => {
            m.insert("mode".to_string(), 0.0);
            m.insert("drive".to_string(), 1.5);
            m.insert("warmth".to_string(), 0.5);
            m.insert("transformer_iron".to_string(), 0.4);
            m.insert("crosstalk".to_string(), 0.1);
        }
        "HarmonicExciterNode" => {
            m.insert("freq".to_string(), 3200.0);
            m.insert("drive".to_string(), 1.5);
            m.insert("mix".to_string(), 0.35);
        }
        "DistortionNode" => {
            m.insert("drive".to_string(), 2.0);
            m.insert("mix".to_string(), 0.5);
        }
        "BitcrusherNode" => {
            m.insert("bit_depth".to_string(), 8.0);
            m.insert("sample_reduction".to_string(), 4.0);
            m.insert("mix".to_string(), 0.5);
        }
        "WavefolderNode" => {
            m.insert("drive".to_string(), 2.0);
            m.insert("threshold".to_string(), 0.5);
            m.insert("folds".to_string(), 4.0);
            m.insert("mix".to_string(), 0.5);
        }
        "NamAmpNode" => {
            m.insert("drive".to_string(), 1.5);
            m.insert("output_gain".to_string(), 1.0);
            m.insert("gate_threshold".to_string(), -60.0);
        }
        "GainNode" => {
            m.insert("gain".to_string(), 1.0);
        }
        _ => {}
    }
    m
}

pub use crate::catalog_params::{known_params_for_kind, param_spec, ParamSpec};

/// Return `true` when `kind` is a sampler/granular/slicer node that accepts an SFZ, SF2, or audio bank file.
pub fn device_supports_sample_bank(kind: &str) -> bool {
    matches!(
        kind,
        "MultiSamplerNode"
            | "Sf2SoundFont"
            | "SamplerDevice"
            | "DailySampler"
            | "StreamingSamplerNode"
            | "SliceSampler"
            | "GranularCloudNode"
            | "SamplerNode"
    )
}

/// Chromatic pitch-class names.
pub const NOTE_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// Scale choices shown in the Sequencer and Devices harmony controls.
pub const SCALE_TYPES: &[&str] = &[
    "Major",
    "Minor",
    "Dorian",
    "Phrygian",
    "Lydian",
    "Mixolydian",
    "Pentatonic",
    "WholeTone",
    "Chromatic",
];

/// Format a MIDI note number (e.g. `60.0` -> `"C4"`, `60.5` -> `"C4+50c"`).
pub fn midi_note_name(note: f64) -> String {
    let nearest = note.round() as i32;
    let cents = ((note - nearest as f64) * 100.0).round() as i32;
    let pitch_class = nearest.rem_euclid(12) as usize;
    let octave = nearest.div_euclid(12) - 1;
    if cents == 0 {
        format!("{}{}", NOTE_NAMES[pitch_class], octave)
    } else {
        format!("{}{}{:+}c", NOTE_NAMES[pitch_class], octave, cents)
    }
}

fn scale_intervals(scale_type: &str) -> Option<&'static [i32]> {
    match scale_type {
        "Major" => Some(&[0, 2, 4, 5, 7, 9, 11]),
        "Minor" => Some(&[0, 2, 3, 5, 7, 8, 10]),
        "Dorian" => Some(&[0, 2, 3, 5, 7, 9, 10]),
        "Phrygian" => Some(&[0, 1, 3, 5, 7, 8, 10]),
        "Lydian" => Some(&[0, 2, 4, 6, 7, 9, 11]),
        "Mixolydian" => Some(&[0, 2, 4, 5, 7, 9, 10]),
        "Pentatonic" => Some(&[0, 2, 4, 7, 9]),
        "WholeTone" => Some(&[0, 2, 4, 6, 8, 10]),
        "Chromatic" => None,
        _ => Some(&[0, 2, 4, 5, 7, 9, 11]),
    }
}

/// One-click track template entry for `+ Track ▾` menus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackTemplate {
    pub label: &'static str,
    pub default_name: &'static str,
    pub instrument: &'static str,
}

/// Starter track templates shown in Mixer and Track sidebar menus.
pub const QUICK_TRACK_TEMPLATES: &[TrackTemplate] = &[
    TrackTemplate {
        label: "Synth Lead",
        default_name: "Lead",
        instrument: "AetherSynth",
    },
    TrackTemplate {
        label: "Sub Bass",
        default_name: "Bass",
        instrument: "CyberpunkSubSynth",
    },
    TrackTemplate {
        label: "Warm Pad",
        default_name: "Pad",
        instrument: "AtmosphericPadSynth",
    },
    TrackTemplate {
        label: "Drums",
        default_name: "Drums",
        instrument: "DrumMachineDevice",
    },
    TrackTemplate {
        label: "Electric Piano",
        default_name: "Keys",
        instrument: "ElectricPianoNode",
    },
    TrackTemplate {
        label: "Pluck",
        default_name: "Pluck",
        instrument: "PluckSynth",
    },
    TrackTemplate {
        label: "Empty Track",
        default_name: "Track",
        instrument: "",
    },
];

/// One-click device signal chain preset for the Devices picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceChainPreset {
    pub label: &'static str,
    pub kinds: &'static [&'static str],
}

/// Starter instrument+FX chains for tracks.
pub const QUICK_TRACK_CHAINS: &[DeviceChainPreset] = &[
    DeviceChainPreset {
        label: "Acid Lead",
        kinds: &[
            "AetherSynth",
            "FilterLadder",
            "DistortionNode",
            "EffectDelay",
        ],
    },
    DeviceChainPreset {
        label: "Warm Pad",
        kinds: &[
            "AtmosphericPadSynth",
            "FilterSVF",
            "EffectChorus",
            "EffectReverb",
        ],
    },
    DeviceChainPreset {
        label: "Sub Bass",
        kinds: &["CyberpunkSubSynth", "TubeSaturationNode", "CompressorNode"],
    },
    DeviceChainPreset {
        label: "Lo-Fi Keys",
        kinds: &[
            "ElectricPianoNode",
            "BitcrusherNode",
            "TapeSaturationNode",
            "EffectReverb",
        ],
    },
    DeviceChainPreset {
        label: "Punchy Drums",
        kinds: &["DrumMachineDevice", "CompressorNode", "TapeSaturationNode"],
    },
];

/// Starter insert chains for the Master bus.
pub const QUICK_MASTER_CHAINS: &[DeviceChainPreset] = &[
    DeviceChainPreset {
        label: "Master Glue",
        kinds: &["ParametricEqNode", "CompressorNode", "LimiterNode"],
    },
    DeviceChainPreset {
        label: "Tape Warmth",
        kinds: &["TapeSaturationNode", "LimiterNode"],
    },
];

/// Starter FX return track templates shown in Mixer and Track sidebar menus.
pub const QUICK_RETURN_TEMPLATES: &[TrackTemplate] = &[
    TrackTemplate {
        label: "Reverb Return",
        default_name: "Reverb Ret",
        instrument: "EffectReverb",
    },
    TrackTemplate {
        label: "Delay Return",
        default_name: "Delay Ret",
        instrument: "EffectDelay",
    },
    TrackTemplate {
        label: "Chorus Return",
        default_name: "Chorus Ret",
        instrument: "EffectChorus",
    },
];

/// First-class tuning choices combining N-EDO and Scala preset scales.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TuningChoice {
    pub label: &'static str,
    pub edo: Option<u32>,
    pub scl_preset: Option<&'static str>,
}

/// Curated tuning systems exposed in Sequencer and Devices.
pub const TUNING_CHOICES: &[TuningChoice] = &[
    TuningChoice {
        label: "12-TET",
        edo: None,
        scl_preset: None,
    },
    TuningChoice {
        label: "19-EDO",
        edo: Some(19),
        scl_preset: None,
    },
    TuningChoice {
        label: "24-EDO",
        edo: Some(24),
        scl_preset: None,
    },
    TuningChoice {
        label: "31-EDO",
        edo: Some(31),
        scl_preset: None,
    },
    TuningChoice {
        label: "Bohlen-Pierce",
        edo: Some(13),
        scl_preset: Some("preset:bohlen-pierce"),
    },
    TuningChoice {
        label: "5-Limit JI",
        edo: None,
        scl_preset: Some("preset:ji-5limit"),
    },
    TuningChoice {
        label: "Carlos Alpha",
        edo: None,
        scl_preset: Some("preset:carlos-alpha"),
    },
];

/// Return a compact display label for a track's active tuning configuration.
pub fn active_tuning_label(edo: Option<u32>, scl_path: Option<&str>) -> String {
    if let Some(choice) = TUNING_CHOICES
        .iter()
        .find(|c| c.edo == edo && c.scl_preset == scl_path)
    {
        return choice.label.to_string();
    }
    if let Some(p) = scl_path {
        return p.strip_prefix("preset:").unwrap_or(p).to_string();
    }
    if let Some(e) = edo {
        return format!("{e}-EDO");
    }
    "12-TET".to_string()
}

/// Supported time signatures shown in the top transport bar.
pub const TIME_SIGNATURES: &[&str] = &["4/4", "3/4", "5/4", "6/8", "7/8"];

/// Convert a `"N/D"` time signature into quarter-note beats per bar (defaults to `4.0`).
pub fn beats_per_bar(time_sig: &str) -> f64 {
    if let Some((num_s, den_s)) = time_sig.split_once('/') {
        if let (Ok(num), Ok(den)) = (num_s.trim().parse::<u32>(), den_s.trim().parse::<u32>()) {
            if num > 0 && den > 0 {
                return num as f64 * (4.0 / den as f64);
            }
        }
    }
    4.0
}

/// Pitch classes (`0..12`) belonging to `scale_type` rooted at `root_note`.
pub fn scale_pitch_classes(root_note: u8, scale_type: &str) -> Vec<u8> {
    let root = root_note % 12;
    let Some(intervals) = scale_intervals(scale_type) else {
        return (0..12).collect();
    };
    intervals
        .iter()
        .map(|&iv| ((root as i32 + iv).rem_euclid(12)) as u8)
        .collect()
}

/// Returns `true` when `midi_note` belongs to the given scale and root.
pub fn is_note_in_scale(midi_note: i32, root_note: u8, scale_type: &str) -> bool {
    let Some(intervals) = scale_intervals(scale_type) else {
        return true;
    };
    let rel = (midi_note - (root_note % 12) as i32).rem_euclid(12);
    intervals.contains(&rel)
}

/// Snap a MIDI note number to the nearest pitch class in the given scale and root.
pub fn snap_note_to_scale(note: f64, root_note: u8, scale_type: &str) -> f64 {
    let Some(intervals) = scale_intervals(scale_type) else {
        return note;
    };
    let rounded = note.round() as i32;
    let root = (root_note % 12) as i32;
    let rel = (rounded - root).rem_euclid(12);
    let mut best_interval = intervals[0];
    let mut best_dist = 12;
    for &iv in intervals {
        let diff = (rel - iv).abs();
        let dist = diff.min(12 - diff);
        if dist < best_dist {
            best_dist = dist;
            best_interval = iv;
        }
    }
    let mut delta = best_interval - rel;
    if delta > 6 {
        delta -= 12;
    } else if delta < -6 {
        delta += 12;
    }
    (rounded + delta).clamp(0, 127) as f64
}

/// Curated 4-chord progression preset relative to the active key root.
pub struct ChordProgressionPreset {
    pub label: &'static str,
    pub chords: &'static [(u8, &'static str)],
}

/// One-click chord progressions for the timeline Chord Track.
pub const QUICK_CHORD_PROGRESSIONS: &[ChordProgressionPreset] = &[
    ChordProgressionPreset {
        label: "i – VI – III – VII (EDM)",
        chords: &[(0, "min"), (8, "maj"), (3, "maj"), (10, "maj")],
    },
    ChordProgressionPreset {
        label: "i – iv – v – i (Dark Minor)",
        chords: &[(0, "min"), (5, "min"), (7, "min"), (0, "min")],
    },
    ChordProgressionPreset {
        label: "i – VII – VI – V (Andalusian)",
        chords: &[(0, "min"), (10, "maj"), (8, "maj"), (7, "maj")],
    },
    ChordProgressionPreset {
        label: "I – V – vi – IV (Pop)",
        chords: &[(0, "maj"), (7, "maj"), (9, "min"), (5, "maj")],
    },
    ChordProgressionPreset {
        label: "ii – V – I – vi (Jazz)",
        chords: &[(2, "min7"), (7, "dom7"), (0, "maj7"), (9, "min7")],
    },
    ChordProgressionPreset {
        label: "i – III – VII – IV (Ambient)",
        chords: &[(0, "min"), (3, "maj"), (10, "maj"), (5, "maj")],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_instruments_and_effects_have_populated_catalog_params() {
        for preset in QUICK_INSTRUMENTS.iter().chain(QUICK_EFFECTS.iter()) {
            let defaults = default_params_for_kind(preset.kind);
            assert!(
                !defaults.is_empty(),
                "expected non-empty default_params_for_kind for {}",
                preset.kind
            );
            let known = known_params_for_kind(preset.kind);
            assert!(
                !known.is_empty(),
                "expected non-empty known_params_for_kind for {}",
                preset.kind
            );
            for key in defaults.keys() {
                assert!(
                    known.contains(&key.as_str()),
                    "default param '{}' for '{}' missing from known_params_for_kind",
                    key,
                    preset.kind
                );
                let spec = param_spec(key);
                assert!(
                    spec.min < spec.max,
                    "invalid param_spec range for '{}.{}': {}..{}",
                    preset.kind,
                    key,
                    spec.min,
                    spec.max
                );
            }
        }
    }
}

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
    DevicePreset {
        kind: "BiquadFilter",
        label: "Biquad Filter",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "FilterComb",
        label: "Comb Filter",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "MultiChannelSpectralEqualizerNode",
        label: "8-Band Spectral EQ",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "MidSideNode",
        label: "Mid/Side Imager",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "TruePeakLimiter",
        label: "True-Peak Limiter",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "MultibandCompressorNode",
        label: "3-Band Compressor",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "MultibandCompressor8Node",
        label: "8-Band Maximizer",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "MultibandDynamicsProcessor",
        label: "4-Band Master Dyn",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "NoiseGateNode",
        label: "Noise Gate",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "DeesserNode",
        label: "De-Esser",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "ConsoleEmulationNode",
        label: "Analog Console",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "HarmonicExciterNode",
        label: "Harmonic Exciter",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "NamAmpNode",
        label: "NAM Neural Amp",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "ConvolutionReverb",
        label: "Convolution Reverb",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "PlateTank",
        label: "Plate Reverb",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "SpringLattice",
        label: "Spring Reverb",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "SpatialRoomNode",
        label: "3D Spatial Room",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "BinauralSpatialPannerNode",
        label: "3D Binaural Panner",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "RotarySpeakerNode",
        label: "Rotary Speaker",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "EffectFlanger",
        label: "Through-Zero Flanger",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "AutoWah",
        label: "Envelope Auto-Wah",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "FormantMorphFilterNode",
        label: "Formant Morph",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "SpectralFreezeNode",
        label: "Spectral Freeze",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "Vocoder",
        label: "16-Band Vocoder",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "AutoTune",
        label: "Scale Auto-Tune",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "VocalPitchFormantCorrectorNode",
        label: "Vocal Pitch/Formant",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "PitchShifterNode",
        label: "Pitch Shifter",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "FrequencyShifter",
        label: "Frequency Shifter",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "RingModulator",
        label: "Ring Modulator",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "GlitchGate",
        label: "Glitch Chopper",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "GlitchStutter",
        label: "Beat Stutter",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "GlitchShuffle",
        label: "Micro Shuffle",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "TapeStop",
        label: "Tape Stop",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "AudioReverse",
        label: "Reverse Buffer",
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
                    || low.contains("violin")
                    || low.contains("viola")
                    || low.contains("cello")
                    || low.contains("doublebass")
                    || low.contains("clarinet")
                    || low.contains("saxophone")
                    || low.contains("oboe")
                    || low.contains("bassoon")
                    || low.contains("shakuhachi")
                    || low.contains("woodwind")
                    || low.contains("reed")
                    || low.contains("guitar")
                    || low.contains("banjo")
                    || low.contains("hurdy")
                    || low.contains("armonica")
                    || low.contains("glottal")
                    || low.contains("membrane")
                    || low.contains("idiophone")
                    || low.contains("modal")
                    || low.contains("soundfont")
                    || low.contains("sf2")
                    || low.contains("slicer")
                    || low.contains("slicesampler")
                    || low.contains("aether")
                    || low.contains("fmoperator")
            }
            DeviceBrowserFilter::Filters => {
                low.contains("filter")
                    || low.contains("eq")
                    || low.contains("formant")
                    || low.contains("wah")
                    || low.contains("comb")
                    || low.contains("vocoder")
            }
            DeviceBrowserFilter::Dynamics => {
                low.contains("comp")
                    || low.contains("limit")
                    || low.contains("gate")
                    || low.contains("deess")
                    || low.contains("transient")
                    || low.contains("autogain")
                    || low.contains("dynamics")
            }
            DeviceBrowserFilter::Space => {
                low.contains("reverb")
                    || low.contains("delay")
                    || low.contains("chorus")
                    || low.contains("flanger")
                    || low.contains("phaser")
                    || low.contains("rotary")
                    || low.contains("pitchshift")
                    || low.contains("plate")
                    || low.contains("spring")
                    || low.contains("spatial")
                    || low.contains("binaural")
                    || low.contains("midside")
                    || low.contains("granularcloud")
                    || low.contains("spectralfreeze")
                    || low.contains("shifter")
                    || low.contains("ringmod")
                    || low.contains("autotune")
                    || low.contains("pitch")
                    || low.contains("reverse")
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
                    || low.contains("console")
                    || low.contains("glitch")
                    || low.contains("tapestop")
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
        "FilterSVF" | "FilterLadder" => {
            m.insert("cutoff".to_string(), 1800.0);
            m.insert("resonance".to_string(), 0.35);
        }
        "BiquadFilter" => {
            m.insert("cutoff".to_string(), 1800.0);
            m.insert("q".to_string(), 0.707);
            m.insert("gain_db".to_string(), 0.0);
            m.insert("filter_type".to_string(), 0.0);
        }
        "FilterComb" => {
            m.insert("freq".to_string(), 440.0);
            m.insert("feedback".to_string(), 0.5);
        }
        "MultiChannelSpectralEqualizerNode" => {
            for idx in 0..8 {
                m.insert(format!("band_{idx}_gain"), 0.0);
            }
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
            m.insert("speed".to_string(), 0.0);
            m.insert("drive".to_string(), 3.0);
            m.insert("horn_drum_balance".to_string(), 50.0);
            m.insert("mic_spread_deg".to_string(), 120.0);
            m.insert("mix".to_string(), 1.0);
        }
        "ConvolutionReverb" => {
            m.insert("mix".to_string(), 0.3);
        }
        "SpatialRoomNode" => {
            m.insert("rt60".to_string(), 1.8);
            m.insert("mix".to_string(), 0.45);
            m.insert("damping".to_string(), 0.45);
            m.insert("room_width".to_string(), 8.0);
            m.insert("room_depth".to_string(), 10.0);
            m.insert("early_gain".to_string(), 0.8);
            m.insert("late_gain".to_string(), 0.5);
        }
        "BinauralSpatialPannerNode" => {
            m.insert("x".to_string(), 0.0);
            m.insert("y".to_string(), 1.5);
            m.insert("z".to_string(), 0.0);
        }
        "AutoWah" => {
            m.insert("base_freq_hz".to_string(), 280.0);
            m.insert("mix".to_string(), 1.0);
            m.insert("resonance_q".to_string(), 4.5);
            m.insert("sensitivity".to_string(), 1.0);
            m.insert("sweep_range_octaves".to_string(), 3.0);
            m.insert("drive_db".to_string(), 3.0);
        }
        "AutoTune" => {
            m.insert("correction_speed".to_string(), 0.8);
            m.insert("formant_preservation".to_string(), 1.0);
            m.insert("mix".to_string(), 1.0);
        }
        "Vocoder" => {
            m.insert("formant_shift".to_string(), 0.0);
            m.insert("release_ms".to_string(), 45.0);
            m.insert("sibilance_mix".to_string(), 0.25);
            m.insert("freeze".to_string(), 0.0);
            m.insert("mix".to_string(), 1.0);
        }
        "VocalPitchFormantCorrectorNode" => {
            m.insert("correction_speed".to_string(), 0.8);
            m.insert("formant_shift".to_string(), 1.0);
        }
        "GlitchGate" => {
            m.insert("rate_hz".to_string(), 8.0);
            m.insert("pulse_width".to_string(), 0.5);
        }
        "GlitchStutter" => {
            m.insert("active".to_string(), 0.0);
            m.insert("stutter_len_frames".to_string(), 512.0);
        }
        "GlitchShuffle" => {
            m.insert("shuffle_amount".to_string(), 0.3);
        }
        "TapeStop" => {
            m.insert("active".to_string(), 0.0);
            m.insert("stop_time_sec".to_string(), 0.5);
            m.insert("start_time_sec".to_string(), 0.5);
        }
        "AudioReverse" => {
            m.insert("block_size".to_string(), 512.0);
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
        "TruePeakLimiter" => {
            m.insert("threshold_db".to_string(), -1.0);
            m.insert("ceiling_db".to_string(), -0.1);
            m.insert("knee_db".to_string(), 1.5);
            m.insert("release_ms".to_string(), 50.0);
            m.insert("isp_protection".to_string(), 1.0);
        }
        "MultibandDynamicsProcessor" => {
            m.insert("master_output_gain_db".to_string(), 0.0);
            m.insert("master_dry_wet".to_string(), 1.0);
            m.insert("low_mid_freq".to_string(), 120.0);
            m.insert("mid_freq".to_string(), 1200.0);
            m.insert("mid_high_freq".to_string(), 6000.0);
            m.insert("low_threshold".to_string(), -18.0);
            m.insert("low_mid_threshold".to_string(), -16.0);
            m.insert("high_mid_threshold".to_string(), -14.0);
            m.insert("high_threshold".to_string(), -12.0);
            m.insert("saturation_drive".to_string(), 0.15);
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
            | "ConvolutionReverb"
    )
}

pub use crate::catalog_music::*;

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

    #[test]
    fn every_quick_preset_matches_a_category_filter() {
        for preset in QUICK_INSTRUMENTS {
            assert_eq!(
                summoner_engine::NodeFactory::resolve_canonical(preset.kind),
                Some(preset.kind),
                "instrument preset '{}' must resolve to itself",
                preset.kind
            );
            assert!(
                DeviceBrowserFilter::Synths.matches(preset.kind),
                "instrument preset '{}' should match DeviceBrowserFilter::Synths",
                preset.kind
            );
        }
        let fx_filters = [
            DeviceBrowserFilter::Filters,
            DeviceBrowserFilter::Dynamics,
            DeviceBrowserFilter::Space,
            DeviceBrowserFilter::Drive,
        ];
        for preset in QUICK_EFFECTS {
            assert_eq!(
                summoner_engine::NodeFactory::resolve_canonical(preset.kind),
                Some(preset.kind),
                "effect preset '{}' must resolve to itself",
                preset.kind
            );
            assert!(
                fx_filters.iter().any(|f| f.matches(preset.kind)),
                "effect preset '{}' should match at least one effect filter tab",
                preset.kind
            );
        }
    }
}

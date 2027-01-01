// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Curated device catalog, parameter ranges, and harmony/tuning helpers.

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
        kind: "SummonedPiano",
        label: "Summoned Piano",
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
        kind: "SummonedViolin",
        label: "Summoned Violin",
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
    DevicePreset {
        kind: "SpectrogramArtNode",
        label: "Spectrogram Synth",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "WaveguideMesh",
        label: "2D Waveguide Mesh",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "SpectralResynthesisEngine",
        label: "Spectral Resynth",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "QuantumStateVectorOscillator",
        label: "Quantum Oscillator",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "PlasmaArcSynthesizerNode",
        label: "Plasma Arc Synth",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "MolecularVibrationResonatorNode",
        label: "Crystal Lattice",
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
    DevicePreset {
        kind: "RnnoiseNode",
        label: "Neural Denoise",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "AiAutoGainNode",
        label: "AI Auto-Gain",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "DdspTimbreTransferNode",
        label: "DDSP Timbre Transfer",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "VocalHarmonyGeneratorNode",
        label: "Vocal Harmonizer",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "NeuralDereverbNode",
        label: "Neural De-Reverb",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "NeuralSuperResolutionNode",
        label: "Neural Super-Res",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "AutomatedDynamicEqNode",
        label: "Auto Dynamic EQ",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "NeuralTransientShaperNode",
        label: "Neural Transient",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "WsolaTimeStretcher",
        label: "Realtime Elastic Warp",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "NavierStokesFluidNode",
        label: "Fluid Dynamics FX",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "HyperbolicReverbNode",
        label: "Hyperbolic Reverb",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "PluginNode",
        label: "Hosted Plugin (VST3/CLAP)",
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
    Experimental,
}

impl DeviceBrowserFilter {
    pub const ALL: &'static [DeviceBrowserFilter] = &[
        DeviceBrowserFilter::All,
        DeviceBrowserFilter::Synths,
        DeviceBrowserFilter::Filters,
        DeviceBrowserFilter::Dynamics,
        DeviceBrowserFilter::Space,
        DeviceBrowserFilter::Drive,
        DeviceBrowserFilter::Experimental,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DeviceBrowserFilter::All => "All",
            DeviceBrowserFilter::Synths => "Synths",
            DeviceBrowserFilter::Filters => "Filters",
            DeviceBrowserFilter::Dynamics => "Dynamics",
            DeviceBrowserFilter::Space => "Space/Mod",
            DeviceBrowserFilter::Drive => "Drive",
            DeviceBrowserFilter::Experimental => "Experimental",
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
                    || low.contains("spectrogram")
                    || low.contains("waveguidemesh")
                    || low.contains("plasma")
                    || low.contains("quantumstate")
                    || low.contains("molecular")
                    || low.contains("resynthesis")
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
                    || low.contains("harmony")
                    || low.contains("wsola")
                    || low.contains("stretch")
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
            DeviceBrowserFilter::Experimental => {
                low.contains("quantum")
                    || low.contains("plasma")
                    || low.contains("fluid")
                    || low.contains("molecular")
                    || low.contains("navier")
                    || low.contains("relativistic")
                    || low.contains("hyperbolic")
                    || low.contains("levitation")
                    || low.contains("metamaterial")
                    || low.contains("shockwave")
                    || low.contains("gravitational")
                    || low.contains("casimir")
                    || low.contains("cloaking")
                    || low.contains("fusion")
                    || low.contains("sonoluminescence")
                    || low.contains("atmosphericdensity")
                    || low.contains("neuro")
                    || low.contains("bci")
                    || low.contains("cortex")
                    || low.contains("holographic")
                    || low.contains("hologram")
                    || low.contains("audiogram")
                    || low.contains("entrainment")
                    || low.contains("haptic")
                    || low.contains("spectrogram")
                    || low.contains("neural")
                    || low.contains("ddsp")
                    || low.contains("rnnoise")
                    || low.contains("waveguidemesh")
                    || low.contains("gencode")
                    || low.contains("wasm")
                    || low.contains("plugin")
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

pub use crate::catalog_defaults::default_params_for_kind;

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
            DeviceBrowserFilter::Experimental,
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

    #[test]
    fn experimental_filter_discovers_quantum_fluid_neuro_and_neural_nodes() {
        let matches: Vec<&'static str> = all_device_kinds()
            .into_iter()
            .filter(|k| DeviceBrowserFilter::Experimental.matches(k))
            .collect();
        assert!(
            matches.len() >= 25,
            "expected >= 25 experimental/neural nodes, got {}: {:?}",
            matches.len(),
            matches
        );
    }
}

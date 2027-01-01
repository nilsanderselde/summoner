// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Per-device-kind parameter ID resolution matching DSP handle_event arms.

use super::schedule::resolve_param_id;

pub(super) fn resolve_kind_specific_param_id(kind: &str, clean_param: &str) -> Option<u32> {
    let canonical = super::factory::NodeFactory::resolve_canonical(kind).unwrap_or(kind);
    let lower = clean_param.to_lowercase();
    match canonical {
        "OscSine" | "OscSaw" | "OscTriangle" | "OscWavetable" => match lower.as_str() {
            "freq" | "frequency" | "pitch" => Some(0),
            _ => None,
        },
        "OscPulse" => match lower.as_str() {
            "freq" | "frequency" | "pitch" => Some(0),
            "pw" | "pulse_width" => Some(1),
            _ => None,
        },
        "EffectDelay" => match lower.as_str() {
            "delay_time" | "delay_time_sec" | "time" => Some(0),
            "feedback" => Some(1),
            "damp" | "damping" => Some(2),
            "mix" | "dry_wet" => Some(3),
            _ => None,
        },
        "EffectReverb" => match lower.as_str() {
            "room_size" | "size" => Some(0),
            "damp" | "damping" => Some(1),
            "mix" | "dry_wet" => Some(2),
            _ => None,
        },
        "ConvolutionReverb" => match lower.as_str() {
            "mix" | "dry_wet" => Some(0),
            _ => None,
        },
        "EffectChorus" => match lower.as_str() {
            "rate" | "rate_hz" => Some(0),
            "depth" => Some(1),
            "mix" | "dry_wet" => Some(2),
            _ => None,
        },
        "EffectFlanger" => match lower.as_str() {
            "rate" | "rate_hz" => Some(0),
            "depth" => Some(1),
            "feedback" => Some(2),
            "mix" | "dry_wet" => Some(3),
            _ => None,
        },
        "EffectPhaser" => match lower.as_str() {
            "rate" | "rate_hz" => Some(0),
            "depth" => Some(1),
            "feedback" => Some(2),
            "stages" => Some(3),
            "mix" | "dry_wet" => Some(4),
            _ => None,
        },
        "NoiseGateNode" => match lower.as_str() {
            "threshold" | "threshold_db" => Some(0),
            "ratio" => Some(1),
            "attack" | "attack_ms" => Some(2),
            "release" | "release_ms" => Some(3),
            _ => None,
        },
        "DeesserNode" => match lower.as_str() {
            "freq" | "frequency" => Some(0),
            "threshold" | "threshold_db" => Some(1),
            "ratio" => Some(2),
            "attack" | "attack_ms" => Some(3),
            "release" | "release_ms" => Some(4),
            _ => None,
        },
        "HarmonicExciterNode" => match lower.as_str() {
            "freq" | "frequency" => Some(0),
            "drive" => Some(1),
            "blend" | "mix" | "dry_wet" => Some(2),
            _ => None,
        },
        "MultibandCompressorNode" => match lower.as_str() {
            "low_mid_freq" => Some(0),
            "mid_high_freq" => Some(1),
            "low_threshold" => Some(2),
            "mid_threshold" => Some(3),
            "high_threshold" => Some(4),
            _ => None,
        },
        "BiquadFilter" => match lower.as_str() {
            "freq" | "frequency" | "cutoff" => Some(0),
            "q" | "res" | "resonance" => Some(1),
            "gain" | "gain_db" => Some(2),
            "filter_type" | "type" => Some(3),
            _ => None,
        },
        "FilterSVF" | "FilterLadder" | "FilterComb" => match lower.as_str() {
            "cutoff" | "freq" | "frequency" => Some(0),
            "res" | "resonance" | "q" | "feedback" => Some(1),
            _ => None,
        },
        "CompressorNode" => match lower.as_str() {
            "threshold" | "threshold_db" => Some(0),
            "ratio" => Some(1),
            "attack" | "attack_ms" => Some(2),
            "release" | "release_ms" => Some(3),
            "makeup_gain" | "makeup" => Some(4),
            _ => None,
        },
        "LimiterNode" => match lower.as_str() {
            "ceiling" | "ceiling_db" | "threshold" | "threshold_db" => Some(0),
            "release" | "release_time" | "release_ms" => Some(1),
            _ => None,
        },
        "MidSideNode" => match lower.as_str() {
            "width" | "stereo_width" => Some(0),
            _ => None,
        },
        "DistortionNode" => match lower.as_str() {
            "drive" => Some(0),
            "mix" | "dry_wet" => Some(1),
            "tone" => Some(2),
            "bit_depth" => Some(3),
            "sample_reduction" | "sample_rate_reduction" => Some(4),
            _ => None,
        },
        "BitcrusherNode" => match lower.as_str() {
            "bit_depth" | "bits" => Some(0),
            "sample_rate_reduction" | "sample_reduction" | "downsample" => Some(1),
            "mix" | "dry_wet" => Some(2),
            _ => None,
        },
        "WavefolderNode" => match lower.as_str() {
            "drive" => Some(0),
            "threshold" => Some(1),
            "folds" => Some(2),
            "mix" | "dry_wet" => Some(3),
            _ => None,
        },
        "RingModulator" => match lower.as_str() {
            "freq" | "frequency" => Some(0),
            "waveform" => Some(1),
            _ => None,
        },
        "FrequencyShifter" => match lower.as_str() {
            "freq" | "frequency" => Some(0),
            _ => None,
        },
        "PitchShifterNode" => match lower.as_str() {
            "semitones" | "pitch" => Some(0),
            "mix" | "dry_wet" => Some(1),
            _ => None,
        },
        "GlitchGate" => match lower.as_str() {
            "rate" | "rate_hz" => Some(0),
            "pulse_width" | "pw" => Some(1),
            _ => None,
        },
        "GlitchStutter" => match lower.as_str() {
            "active" | "enabled" => Some(0),
            "stutter_len_frames" | "length" => Some(1),
            _ => None,
        },
        "GlitchShuffle" => match lower.as_str() {
            "shuffle_amount" | "amount" | "shuffle" => Some(0),
            _ => None,
        },
        "TapeStop" => match lower.as_str() {
            "active" | "stop" | "trigger" => Some(0),
            "stop_time" | "stop_time_sec" => Some(1),
            "start_time" | "start_time_sec" => Some(2),
            _ => None,
        },
        "AudioReverse" => match lower.as_str() {
            "block_size" => Some(0),
            _ => None,
        },
        "ParametricEqNode" => lower.strip_prefix("band_").and_then(|rest| {
            if let Some(n) = rest.strip_suffix("_gain") {
                n.parse::<u32>().ok().filter(|&i| i < 8)
            } else if let Some(n) = rest.strip_suffix("_freq") {
                n.parse::<u32>().ok().filter(|&i| i < 8).map(|i| 10 + i)
            } else {
                None
            }
        }),
        "MultiChannelSpectralEqualizerNode" => lower
            .strip_prefix("band_")
            .and_then(|rest| rest.strip_suffix("_gain"))
            .and_then(|n| n.parse::<u32>().ok().filter(|&i| i < 128)),
        "NamAmpNode" => match lower.as_str() {
            "drive" => Some(0),
            "output_gain" | "gain" => Some(1),
            "gate_threshold" | "gate" => Some(2),
            _ => None,
        },
        "RnnoiseNode" => match lower.as_str() {
            "suppression_db" | "suppression" => Some(0),
            _ => None,
        },
        "AiAutoGainNode" => match lower.as_str() {
            "target_lufs" | "target" => Some(0),
            _ => None,
        },
        "DdspTimbreTransferNode" => match lower.as_str() {
            "noise_level" | "noise" => Some(0),
            "harmonic_count" | "harmonics" => Some(1),
            _ => None,
        },
        "SpectralNeuralResynthesizerNode" => match lower.as_str() {
            "morph_amount" | "morph" => Some(0),
            _ => None,
        },
        "VocalPitchFormantCorrectorNode" => match lower.as_str() {
            "correction_speed" | "speed" => Some(0),
            "formant_shift" | "formant" => Some(1),
            _ => None,
        },
        "NeuralAudioRepairNode" => match lower.as_str() {
            "click_threshold" | "threshold" => Some(0),
            _ => None,
        },
        "NeuralHarmonicExciterNode" => match lower.as_str() {
            "drive" => Some(0),
            "mix" | "dry_wet" => Some(1),
            _ => None,
        },
        "AutomatedDynamicEqNode" => match lower.as_str() {
            "notch_frequency_hz" | "freq" | "frequency" => Some(0),
            "max_cut_db" | "cut" => Some(1),
            "sidechain_threshold" | "threshold" => Some(2),
            _ => None,
        },
        "NeuralTransientShaperNode" => match lower.as_str() {
            "attack_gain" | "attack" => Some(0),
            "sustain_gain" | "sustain" => Some(1),
            _ => None,
        },
        "NeuralBassGeneratorNode" => match lower.as_str() {
            "sub_octave_mix" | "mix" => Some(0),
            _ => None,
        },
        "TapeSaturationNode" => match lower.as_str() {
            "drive" => Some(0),
            "dry_wet" | "mix" => Some(1),
            "tone" => Some(2),
            "saturation" | "warmth" => Some(3),
            "bias" => Some(4),
            "head_bump" => Some(5),
            "wow_flutter" | "flutter" => Some(6),
            "hysteresis" => Some(7),
            "output_gain" | "gain" => Some(8),
            _ => None,
        },
        "TubeSaturationNode" => match lower.as_str() {
            "drive" => Some(0),
            "dry_wet" | "mix" => Some(1),
            "warmth" => Some(2),
            "sag_compression" | "sag" => Some(3),
            "asymmetry" => Some(4),
            "output_gain" | "gain" => Some(5),
            _ => None,
        },
        "FormantMorphFilterNode" => match lower.as_str() {
            "vowel_morph" | "vowel" | "morph" => Some(0),
            "formant_shift" | "formant" | "shift" => Some(1),
            "resonance" | "res" | "q" => Some(2),
            "mix" | "dry_wet" => Some(3),
            _ => None,
        },
        "SpectralFreezeNode" => match lower.as_str() {
            "freeze" => Some(0),
            "shimmer_semitones" | "shimmer" => Some(1),
            "blur" => Some(2),
            "mix" | "dry_wet" => Some(3),
            _ => None,
        },
        "RotarySpeakerNode" => match lower.as_str() {
            "speed" | "rotary_speed" => Some(0),
            "wet_mix" | "mix" | "dry_wet" => Some(1),
            "horn_drum_balance_pct" | "horn_drum_balance" | "balance" => Some(2),
            "drive_saturation_db" | "drive" => Some(3),
            "mic_spread_deg" | "mic_spread" | "spread" => Some(4),
            _ => None,
        },
        "TonewheelOrganNode" => match lower.as_str() {
            "master_gain" | "gain" => Some(0),
            "key_click" | "key_click_amount" => Some(1),
            "crosstalk" | "crosstalk_amount" | "organ_crosstalk" | "leakage" => Some(2),
            "percussion_enabled" | "percussion" => Some(3),
            "vibrato_mode" | "vibrato" => Some(4),
            other => other
                .strip_prefix("drawbar_")
                .and_then(|n| n.parse::<u32>().ok())
                .filter(|&i| (1..=9).contains(&i))
                .map(|i| 9 + i),
        },
        "SitarNode" => match lower.as_str() {
            "meend" | "meend_pull" => Some(0),
            "master_gain" | "gain" => Some(1),
            "jawari_gap" | "jawari" => Some(2),
            "tarab_bleed" | "tarab" => Some(3),
            _ => None,
        },
        "MultibandCompressor8Node" => match lower.as_str() {
            "drive_db" | "drive" => Some(0),
            "ceiling_db" | "ceiling" => Some(1),
            "limiter_release_ms" | "limiter_release" | "release_ms" | "release" => Some(2),
            "maximizer_enabled" | "maximizer" => Some(3),
            "mix" | "dry_wet" => Some(4),
            "output_gain_db" | "output_gain" | "gain" => Some(5),
            other => {
                if let Some(rest) = other.strip_prefix("band_") {
                    let (idx_str, field_str) = rest.split_once('_')?;
                    let band = idx_str.parse::<u32>().ok().filter(|&i| i < 8)?;
                    let field = match field_str {
                        "threshold_db" | "threshold" => 0,
                        "ratio" => 1,
                        "attack_ms" | "attack" => 2,
                        "release_ms" | "release" => 3,
                        "makeup_db" | "makeup" => 4,
                        "bypass" => 5,
                        _ => return None,
                    };
                    Some(10 + band * 6 + field)
                } else if let Some(rest) = other.strip_prefix("crossover_") {
                    let idx_str = rest.strip_suffix("_hz").unwrap_or(rest);
                    idx_str
                        .parse::<u32>()
                        .ok()
                        .filter(|&i| i < 7)
                        .map(|i| 100 + i)
                } else {
                    None
                }
            }
        },
        "ConsoleEmulationNode" => match lower.as_str() {
            "drive" => Some(0),
            "dry_wet" | "mix" => Some(1),
            "warmth" => Some(2),
            "transformer_iron" | "iron" => Some(3),
            "crosstalk" => Some(4),
            "output_gain" | "gain" => Some(5),
            "mode" => Some(6),
            _ => None,
        },
        "ElectricPianoNode" => match lower.as_str() {
            "gain" | "master_gain" => Some(0),
            "hardness" | "hammer_hardness" => Some(1),
            "air_gap" | "air_gap_mm" => Some(2),
            "bark" | "bark_drive" => Some(3),
            "tonebar" | "tonebar_coupling" => Some(4),
            "damper_clunk" | "damper_clunk_volume" => Some(5),
            _ => None,
        },
        "GlitchAetherMachine" => match lower.as_str() {
            "cutoff" | "filter_cutoff" | "freq" | "frequency" => Some(0),
            "resonance" | "res" | "q" => Some(1),
            "rate" | "rate_hz" | "chopper_rate" => Some(2),
            _ => None,
        },
        "PlateTank" => match lower.as_str() {
            "decay_t60_sec" | "decay_t60" | "decay" => Some(1),
            "high_damping" | "damping" | "damp" => Some(2),
            "dispersion_factor" | "dispersion" => Some(3),
            "wet_mix" | "mix" | "dry_wet" => Some(4),
            "stereo_width" | "width" => Some(5),
            _ => None,
        },
        "SpringLattice" => match lower.as_str() {
            "freq" | "frequency" | "fundamental_hz" => Some(0),
            "ground_damping" | "damping" | "damp" => Some(1),
            "duffing_nonlinearity" | "nonlinearity" | "duffing" => Some(2),
            "boundary_tension" | "tension" => Some(3),
            _ => None,
        },
        "DrumMachineDevice" => match lower.as_str() {
            "gain" | "master_gain" => Some(0),
            _ => None,
        },
        "GlitchPercussionSynth" => match lower.as_str() {
            "freq" | "frequency" | "pitch" => Some(0),
            _ => None,
        },
        "AetherSynth" => match lower.as_str() {
            "osc_mix" | "mix" | "dry_wet" => Some(0),
            "cutoff" | "filter_cutoff" => Some(1),
            "resonance" | "res" | "q" => Some(2),
            "lfo_freq" | "lfo_frequency" | "lfo_rate" | "rate" | "rate_hz" => Some(3),
            _ => None,
        },
        "PluckSynth" => match lower.as_str() {
            "freq" | "frequency" | "pitch" => Some(0),
            "feedback" => Some(1),
            "cutoff" | "filter_cutoff" | "damping" | "damp" => Some(2),
            "resonance" | "res" | "q" => Some(3),
            _ => None,
        },
        "CyberpunkSubSynth" => match lower.as_str() {
            "cutoff" | "filter_cutoff" => Some(0),
            "lfo_freq" | "lfo_frequency" | "lfo_rate" | "rate" | "rate_hz" | "wobble_rate" => {
                Some(1)
            }
            "resonance" | "res" | "q" => Some(2),
            "freq" | "frequency" | "pitch" => Some(3),
            _ => None,
        },
        "AtmosphericPadSynth" => match lower.as_str() {
            "cutoff" | "filter_cutoff" => Some(0),
            "lfo_freq" | "lfo_frequency" | "lfo_rate" | "rate" | "rate_hz" => Some(1),
            "resonance" | "res" | "q" => Some(2),
            "freq" | "frequency" | "pitch" => Some(3),
            _ => None,
        },
        "FmOperatorPair" => match lower.as_str() {
            "freq" | "frequency" | "carrier_freq" | "pitch" => Some(0),
            "ratio" | "mod_ratio" => Some(1),
            _ => None,
        },
        "GranularSynthNode" => match lower.as_str() {
            "grain_size_ms" | "grain_duration_ms" | "grain_size" => Some(0),
            "density" => Some(1),
            "spray" => Some(2),
            _ => None,
        },
        "BowedString" | "Violin" | "SummonedViolin" | "Viola" | "Cello" | "DoubleBass" => {
            match lower.as_str() {
                "bow_force" | "force" => Some(0),
                "bow_position" | "position" => Some(1),
                "vibrato_depth" | "vibrato" => Some(2),
                "string_damping" | "damping" => Some(3),
                "body_mix" | "body" => Some(4),
                "sympathetic_mix" | "sympathetic" => Some(5),
                "articulation" => Some(6),
                "legato_ms" | "portamento_ms" => Some(7),
                _ => None,
            }
        }
        "ReedWoodwindNode" | "Clarinet" | "Saxophone" | "Oboe" | "Bassoon" => {
            match lower.as_str() {
                "freq" | "frequency" => Some(0),
                "pressure" | "blowing_pressure" | "target_pressure" => Some(1),
                "reed_stiffness" | "stiffness" => Some(2),
                "breath_noise" | "breath" | "noise" => Some(3),
                "vibrato_depth" | "vibrato" => Some(4),
                "instrument" => Some(5),
                "key_click" | "click" => Some(6),
                "register_vent" | "register" | "overblow" => Some(7),
                "subtone" => Some(8),
                _ => None,
            }
        }
        "WoodwindJet" | "Flute" | "Recorder" => match lower.as_str() {
            "freq" | "frequency" => Some(0),
            "blowing_pressure" | "pressure" => Some(1),
            "breath_noise" | "breath" | "noise" => Some(2),
            "vibrato_depth" | "vibrato" => Some(3),
            "flutter_rate_hz" | "flutter" => Some(4),
            "overblow" | "register" => Some(5),
            "breath_tilt" | "tilt" => Some(6),
            _ => None,
        },
        "Koto" => match lower.as_str() {
            "oshi_ite" => Some(0),
            "hiki_iro" => Some(1),
            "bridge_offset" => Some(2),
            _ => None,
        },
        "ConcertGrandPiano" | "SummonedPiano" => match lower.as_str() {
            "sustain_pedal" | "sustain" => Some(0),
            "una_corda_pedal" | "una_corda" | "soft_pedal" => Some(1),
            "sostenuto_pedal" | "sostenuto" => Some(2),
            "profile" => Some(3),
            "unison_detune_cents" | "unison_detune" | "detune" => Some(4),
            "string_inharmonicity_b" | "inharmonicity" => Some(5),
            "master_gain" | "gain" => Some(6),
            "duplex_mix" | "duplex" => Some(7),
            "sympathetic_resonance" | "sympathetic" | "sympathetic_mix" => Some(8),
            "mic_perspective" | "perspective" | "audience_mic" => Some(9),
            "damper_resonance" | "release_resonance" | "key_release" => Some(10),
            _ => None,
        },
        "GlottalPulse" => match lower.as_str() {
            "freq" | "frequency" => Some(0),
            "open_quotient" => Some(1),
            "speed_quotient" => Some(2),
            "voicing_amplitude" => Some(3),
            _ => None,
        },
        "PercussionMembrane" => match lower.as_str() {
            "freq" | "frequency" => Some(0),
            "radial_position" => Some(1),
            "air_cavity_depth" => Some(2),
            "tension_pitch_drop" => Some(3),
            "output_gain" | "gain" => Some(4),
            "profile" => Some(5),
            _ => None,
        },
        "StruckIdiophoneResonator"
        | "Marimba"
        | "Vibraphone"
        | "Xylophone"
        | "Glockenspiel"
        | "Kalimba" => match lower.as_str() {
            "freq" | "frequency" => Some(0),
            "tube_mix" => Some(1),
            "tremolo_depth" => Some(2),
            "tremolo_rate_hz" => Some(3),
            "profile" => Some(4),
            "mallet_hardness" | "hardness" => Some(5),
            "strike_position" | "strike_pos" => Some(6),
            "sustain_pedal" | "sustain" => Some(7),
            _ => None,
        },
        "ModalSynthesis" => match lower.as_str() {
            "freq" | "frequency" => Some(0),
            "strike_position" => Some(1),
            "mallet_hardness" => Some(2),
            "bow_pressure" => Some(3),
            _ => None,
        },
        "SamplerNode" | "MultiSamplerNode" | "Sf2SoundFont" => match lower.as_str() {
            "playback_rate" | "rate" => Some(0),
            "start_offset" | "offset" => Some(1),
            "gain" | "master_gain" => Some(2),
            _ => None,
        },
        "SamplerDevice" => match lower.as_str() {
            "filter_cutoff" | "cutoff" => Some(0),
            "filter_res" | "resonance" => Some(1),
            "gain" => Some(2),
            "attack" | "amp_attack" => Some(3),
            "release" | "amp_release" => Some(4),
            _ => None,
        },
        "DailySampler" => match lower.as_str() {
            "filter_cutoff" | "cutoff" => Some(0),
            "filter_res" | "resonance" => Some(1),
            "tune" => Some(2),
            "drive_norm" | "drive" => Some(3),
            "attack_norm" | "attack" => Some(4),
            "decay_norm" | "decay" => Some(5),
            "release_norm" | "release" => Some(6),
            "volume" | "gain" => Some(7),
            _ => None,
        },
        "Acid303Synth" => match lower.as_str() {
            "cutoff" => Some(0),
            "resonance" | "res" => Some(1),
            "env_mod" => Some(2),
            "decay" => Some(3),
            "accent" => Some(4),
            "waveform" => Some(5),
            _ => None,
        },
        "ChiptuneSynth" => match lower.as_str() {
            "waveform" => Some(0),
            "arp_1" => Some(1),
            "arp_2" => Some(2),
            "portamento" | "portamento_rate" => Some(3),
            "vibrato_depth" | "vibrato" => Some(4),
            _ => None,
        },
        "DailySubtractiveSynth" => match lower.as_str() {
            "filter_norm" | "cutoff" => Some(0),
            "res_norm" | "resonance" => Some(1),
            "drive_norm" | "drive" => Some(2),
            "sub_level" => Some(3),
            "filter_env" => Some(4),
            "lfo_wobble" => Some(5),
            "attack_norm" | "attack" => Some(6),
            "release_norm" | "release" => Some(7),
            _ => None,
        },
        "DailyWavetableSynth" => match lower.as_str() {
            "table_pos" => Some(0),
            "morph" => Some(1),
            "filter_norm" | "cutoff" => Some(2),
            "res_norm" | "resonance" => Some(3),
            "detune_spread" => Some(4),
            "drive_norm" | "drive" => Some(5),
            "attack_norm" | "attack" => Some(6),
            "release_norm" | "release" => Some(7),
            _ => None,
        },
        "DailyFmSynth" => match lower.as_str() {
            "fm_depth" => Some(0),
            "harmonic_ratio" => Some(1),
            "op2_level" => Some(2),
            "op3_level" => Some(3),
            "feedback" => Some(4),
            "brightness" => Some(5),
            "decay_norm" | "decay" => Some(6),
            "release_norm" | "release" => Some(7),
            _ => None,
        },
        "SimdPolyWavetableOscillator" => match lower.as_str() {
            "morph" => Some(0),
            _ => None,
        },
        "StreamingSamplerNode" => match lower.as_str() {
            "gain" | "master_gain" => Some(0),
            "release" | "release_sec" => Some(1),
            _ => None,
        },
        "SliceSampler" => match lower.as_str() {
            "slice_mode" | "mode" => Some(0),
            "pitch_semitones" | "semitones" | "pitch" => Some(1),
            "one_shot" => Some(2),
            _ => None,
        },
        "GranularCloudNode" => match lower.as_str() {
            "freq" | "frequency" => Some(0),
            "grain_duration_ms" | "grain_size_ms" => Some(1),
            "density" => Some(2),
            "scrub_position" => Some(3),
            "spray" => Some(4),
            "dry_wet" | "mix" => Some(5),
            "freeze" => Some(6),
            "feedback" => Some(7),
            "reverse_probability" => Some(8),
            "stereo_spread" => Some(9),
            _ => None,
        },
        "PipeOrgan" => match lower.as_str() {
            "master_gain" | "gain" => Some(0),
            "cutup_ratio" | "cutup" => Some(1),
            "chiff_duration_ms" | "chiff_duration" | "chiff" => Some(2),
            "tracker_speed" => Some(3),
            "tremulant_depth" | "tremulant" => Some(4),
            "tremulant_rate_hz" => Some(5),
            "profile" => Some(6),
            "chest_width" | "width" => Some(7),
            _ => None,
        },
        "Shakuhachi" => match lower.as_str() {
            "blowing_pressure" | "pressure" => Some(0),
            "meri_kari" => Some(1),
            "embouchure_angle" | "embouchure" => Some(2),
            "murai_iki" => Some(3),
            "master_gain" | "gain" => Some(4),
            "jet_distance_mm" | "jet_distance" => Some(5),
            "profile" => Some(6),
            _ => None,
        },
        "HurdyGurdy" => match lower.as_str() {
            "crank_speed" => Some(0),
            "chien_clearance" => Some(1),
            "wrist_acceleration" => Some(2),
            _ => None,
        },
        "GlassArmonica" => match lower.as_str() {
            "spindle_speed" => Some(0),
            "water_fill" => Some(1),
            _ => None,
        },
        "FreeReed" => match lower.as_str() {
            "bellows_pressure" | "pressure" => Some(0),
            "cassotto_aperture" | "cassotto" => Some(1),
            "musette_detune" | "musette" => Some(2),
            "register_mask" | "register" => Some(3),
            _ => None,
        },
        "WaveguideBrass" | "Trumpet" | "FrenchHorn" | "Trombone" | "Tuba" => match lower.as_str() {
            "target_pressure" | "blowing_pressure" | "pressure" => Some(0),
            "lip_tension" => Some(1),
            "slide" => Some(2),
            "brassiness" | "cuivre" => Some(3),
            "mute" => Some(4),
            "instrument" => Some(5),
            "vibrato_depth" | "vibrato" => Some(6),
            "gesture" | "lip_flex" => Some(7),
            "bell_angle" => Some(8),
            _ => None,
        },
        "CommutedPluckedString" | "AcousticGuitar" | "ClassicalGuitar" | "Banjo" => {
            match lower.as_str() {
                "freq" | "frequency" => Some(0),
                "pluck_position" | "pluck_pos" => Some(1),
                "palm_mute" | "mute" => Some(2),
                "string_stiffness" | "stiffness" => Some(3),
                "fret_buzz" | "buzz" => Some(4),
                "sympathetic_mix" | "sympathetic" => Some(5),
                "soundboard_mix" | "body_mix" => Some(6),
                _ => None,
            }
        }
        "VocalTract" => match lower.as_str() {
            "vowel_preset" | "vowel" => Some(0),
            "tongue_position" => Some(1),
            "tongue_height" => Some(2),
            "velum_opening" | "velum" => Some(3),
            "lip_opening" | "lip" => Some(4),
            "master_gain" | "gain" => Some(5),
            _ => None,
        },
        "Clavinet" => match lower.as_str() {
            "master_level" | "master_gain" | "gain" => Some(0),
            "anvil_hardness" | "hardness" => Some(1),
            "yarn_damping" | "damping" => Some(2),
            "pickup_blend" | "blend" => Some(3),
            "pickup_phase_deg" | "pickup_phase" | "phase" => Some(4),
            "pickup_mode" => Some(5),
            "auto_wah_enabled" | "wah_enabled" => Some(6),
            "auto_wah_sensitivity" | "wah_sensitivity" => Some(7),
            "auto_wah_base_freq_hz" | "wah_freq" => Some(8),
            "auto_wah_resonance_q" | "wah_q" => Some(9),
            "auto_wah_mix" | "wah_mix" => Some(10),
            "tone_switches" | "tone_switch_mask" => Some(11),
            _ => None,
        },
        "TruePeakLimiter" => match lower.as_str() {
            "threshold_db" | "threshold" => Some(0),
            "ceiling_db" | "ceiling" => Some(1),
            "knee_db" | "knee" => Some(2),
            "release_ms" | "release" => Some(3),
            "isp_protection" | "isp" => Some(4),
            _ => None,
        },
        "MultibandDynamicsProcessor" => match lower.as_str() {
            "master_output_gain_db" | "output_gain_db" | "gain" => Some(0),
            "master_dry_wet" | "mix" | "dry_wet" => Some(1),
            "low_mid_freq" | "crossover_0_hz" => Some(2),
            "mid_freq" | "crossover_1_hz" => Some(3),
            "mid_high_freq" | "crossover_2_hz" => Some(4),
            "low_threshold" => Some(5),
            "low_mid_threshold" => Some(6),
            "high_mid_threshold" => Some(7),
            "high_threshold" => Some(8),
            "saturation_drive" | "drive" => Some(9),
            _ => None,
        },
        "AutoWah" => match lower.as_str() {
            "base_freq_hz" | "freq" | "frequency" | "cutoff" => Some(0),
            "mix" | "dry_wet" => Some(1),
            "resonance_q" | "resonance" | "q" => Some(2),
            "sensitivity" => Some(3),
            "sweep_range_octaves" | "sweep_range" | "range" => Some(4),
            "drive_db" | "drive" => Some(5),
            _ => None,
        },
        "AutoTune" => match lower.as_str() {
            "correction_speed" | "speed" => Some(0),
            "formant_preservation" | "formant" => Some(1),
            "mix" | "dry_wet" => Some(2),
            _ => None,
        },
        "Vocoder" => match lower.as_str() {
            "formant_shift" | "formant" => Some(0),
            "release_ms" | "release" => Some(1),
            "sibilance_mix" | "sibilance" => Some(2),
            "freeze" => Some(3),
            "wet_mix" | "mix" | "dry_wet" => Some(4),
            _ => None,
        },
        "BinauralSpatialPannerNode" => match lower.as_str() {
            "x" | "pos_x" | "azimuth_x" => Some(0),
            "y" | "pos_y" | "depth_y" => Some(1),
            "z" | "pos_z" | "height_z" => Some(2),
            _ => None,
        },
        "SpatialRoomNode" => match lower.as_str() {
            "rt60" | "decay" => Some(0),
            "dry_wet" | "mix" => Some(1),
            "damping" | "damp" => Some(2),
            "room_width" | "width" => Some(3),
            "room_depth" | "depth" => Some(4),
            "early_gain" | "early" => Some(5),
            "late_gain" | "late" => Some(6),
            _ => None,
        },
        "NoiseGen" => match lower.as_str() {
            "noise_type" | "type" => Some(0),
            "gain" | "level" => Some(1),
            _ => None,
        },
        "VocalHarmonyGeneratorNode" => match lower.as_str() {
            "harmony_mix" | "mix" | "dry_wet" => Some(0),
            "harmony_voices" | "voices" => Some(1),
            "interval_1" => Some(2),
            "interval_2" => Some(3),
            _ => None,
        },
        "NeuralDereverbNode" => match lower.as_str() {
            "suppression" | "amount" => Some(0),
            "release" | "decay" => Some(1),
            _ => None,
        },
        "NeuralSuperResolutionNode" => match lower.as_str() {
            "brilliance" | "exciter" => Some(0),
            "mix" | "dry_wet" => Some(1),
            _ => None,
        },
        "SpectrogramArtNode" => match lower.as_str() {
            "min_freq_hz" | "min_freq" => Some(0),
            "max_freq_hz" | "max_freq" => Some(1),
            "pitch_scale" => Some(2),
            _ => None,
        },
        "WaveguideMesh" => match lower.as_str() {
            "courant" => Some(0),
            _ => None,
        },
        "AmbisonicsBinauralConvolver3D" | "ContinuousSpatialPannerDoppler3D" => {
            match lower.as_str() {
                "x" | "pos_x" => Some(0),
                "y" | "pos_y" => Some(1),
                "z" | "pos_z" => Some(2),
                _ => None,
            }
        }
        "SpectralResynthesisEngine" => match lower.as_str() {
            "fundamental_hz" | "freq" | "frequency" => Some(0),
            "morph_amount" | "morph" => Some(1),
            "inharmonicity" => Some(2),
            "odd_even_balance" => Some(3),
            "spectral_tilt_db" => Some(4),
            "formant_shift" => Some(5),
            "noise_residual_gain" | "noise" => Some(6),
            _ => None,
        },
        "WsolaTimeStretcher" => match lower.as_str() {
            "pitch_semitones" | "semitones" => Some(0),
            "stretch_ratio" | "stretch" => Some(1),
            "grain_ms" => Some(2),
            "flux" => Some(3),
            "mix" | "dry_wet" => Some(4),
            "mode" => Some(5),
            _ => None,
        },
        "QuantumStateVectorOscillator" => match lower.as_str() {
            "freq" | "frequency" => Some(0),
            _ => None,
        },
        "SubHarmonicQuantumTunnelingFilter" => match lower.as_str() {
            "barrier_height" | "barrier" => Some(0),
            "subharmonic_ratio" | "ratio" => Some(1),
            _ => None,
        },
        "RelativisticDopplerShiftNode" => match lower.as_str() {
            "beta" => Some(0),
            _ => None,
        },
        "StochasticQuantumDecoherenceNoise" => match lower.as_str() {
            "decoherence_rate" | "rate" => Some(0),
            _ => None,
        },
        "NavierStokesFluidNode" => match lower.as_str() {
            "viscosity" => Some(0),
            "pressure_damping" | "damping" => Some(1),
            "sound_speed" => Some(2),
            _ => None,
        },
        "MolecularVibrationResonatorNode" => match lower.as_str() {
            "fundamental_hz" | "freq" | "frequency" => Some(0),
            "lattice" => Some(1),
            _ => None,
        },
        "PlasmaArcSynthesizerNode" => match lower.as_str() {
            "spark_rate_hz" | "rate" => Some(0),
            "breakdown_voltage_kv" | "voltage" => Some(1),
            "plasma_heat" | "heat" => Some(2),
            _ => None,
        },
        "AtmosphericDensityNode" => match lower.as_str() {
            "pressure_kpa" | "pressure" => Some(0),
            "temperature_c" | "temp" => Some(1),
            "helium_ratio" | "helium" => Some(2),
            _ => None,
        },
        "QuantumDotTransducerNode" => match lower.as_str() {
            "wavelength_nm" | "wavelength" => Some(0),
            "quantum_yield" | "yield" => Some(1),
            _ => None,
        },
        "AcousticLevitationTrapNode" => match lower.as_str() {
            "ultrasound_freq_khz" => Some(0),
            "particle_mass_mg" => Some(1),
            _ => None,
        },
        "SupercriticalFluidNoiseNode" => match lower.as_str() {
            "critical_temp_k" => Some(0),
            "critical_pressure_bar" => Some(1),
            "turbulence_index" => Some(2),
            _ => None,
        },
        "MhdPlasmaWaveModulatorNode" => match lower.as_str() {
            "magnetic_field_tesla" => Some(0),
            "plasma_density" => Some(1),
            "alfven_velocity" => Some(2),
            _ => None,
        },
        "SonoluminescenceSonifierNode" => match lower.as_str() {
            "drive_freq_hz" | "freq" => Some(0),
            "bubble_radius_um" => Some(1),
            _ => None,
        },
        "MetamaterialRefractionFilterNode" => match lower.as_str() {
            "resonance_freq_hz" | "freq" => Some(0),
            "refractive_index" => Some(1),
            _ => None,
        },
        "IsmShockwaveReverbNode" => match lower.as_str() {
            "shock_velocity_kms" => Some(0),
            "blast_radius_pc" => Some(1),
            _ => None,
        },
        "GravitationalWaveChirpNode" => match lower.as_str() {
            "mass1_solar" => Some(0),
            "mass2_solar" => Some(1),
            "chirp_progress" => Some(2),
            _ => None,
        },
        "CasimirVacuumNoiseNode" => match lower.as_str() {
            "plate_distance_nm" => Some(0),
            _ => None,
        },
        "AcousticCloakingSpatializerNode" => match lower.as_str() {
            "cloaking_factor" => Some(0),
            "inner_radius_m" => Some(1),
            "outer_radius_m" => Some(2),
            _ => None,
        },
        "FusionResonanceSynthNode" => match lower.as_str() {
            "ion_temperature_kev" => Some(0),
            "icrf_freq_mhz" => Some(1),
            _ => None,
        },
        "PluginNode" | "VstPluginNode" | "ClapPluginNode" => match lower.as_str() {
            "gain" | "0" => Some(0),
            "cutoff" | "freq" | "1" => Some(1),
            "mix" | "dry_wet" | "2" => Some(2),
            "bypass" | "3" => Some(3),
            _ => None,
        },
        _ => None,
    }
}

/// Resolve a parameter name using node-kind-specific `SetParam` IDs when available,
/// falling back to the global `resolve_param_id` map for all other nodes.
pub(super) fn resolve_param_id_for_kind(node_kind: Option<&str>, clean_param: &str) -> u32 {
    if let Some(kind) = node_kind {
        if let Ok(num) = clean_param.trim().parse::<u32>() {
            return num;
        }
        if let Some(id) = resolve_kind_specific_param_id(kind, clean_param) {
            return id;
        }
    }
    resolve_param_id(clean_param)
}

#[cfg(test)]
mod sprint17_tests {
    use super::*;

    #[test]
    fn sprint17_mastering_and_filter_param_resolution() {
        assert_eq!(
            resolve_param_id_for_kind(Some("TruePeakLimiter"), "threshold_db"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TruePeakLimiter"), "ceiling_db"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TruePeakLimiter"), "knee_db"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TruePeakLimiter"), "release_ms"),
            3
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TruePeakLimiter"), "isp_protection"),
            4
        );

        assert_eq!(
            resolve_param_id_for_kind(Some("MultibandDynamicsProcessor"), "master_output_gain_db"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("MultibandDynamicsProcessor"), "master_dry_wet"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("MultibandDynamicsProcessor"), "low_mid_freq"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("MultibandDynamicsProcessor"), "high_threshold"),
            8
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("MultibandDynamicsProcessor"), "saturation_drive"),
            9
        );

        assert_eq!(resolve_param_id_for_kind(Some("FilterComb"), "freq"), 0);
        assert_eq!(resolve_param_id_for_kind(Some("FilterComb"), "feedback"), 1);
        assert_eq!(
            resolve_param_id_for_kind(Some("ConsoleEmulationNode"), "mode"),
            6
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("MultiChannelSpectralEqualizerNode"), "band_0_gain"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("MultiChannelSpectralEqualizerNode"), "band_7_gain"),
            7
        );
    }

    #[test]
    fn sprint18_spatial_vocal_glitch_param_resolution() {
        assert_eq!(
            resolve_param_id_for_kind(Some("AutoWah"), "base_freq_hz"),
            0
        );
        assert_eq!(resolve_param_id_for_kind(Some("AutoWah"), "drive_db"), 5);
        assert_eq!(
            resolve_param_id_for_kind(Some("AutoTune"), "correction_speed"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("AutoTune"), "formant_preservation"),
            1
        );
        assert_eq!(resolve_param_id_for_kind(Some("AutoTune"), "mix"), 2);
        assert_eq!(
            resolve_param_id_for_kind(Some("Vocoder"), "formant_shift"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("Vocoder"), "sibilance_mix"),
            2
        );
        assert_eq!(resolve_param_id_for_kind(Some("Vocoder"), "mix"), 4);
        assert_eq!(
            resolve_param_id_for_kind(Some("BinauralSpatialPannerNode"), "x"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("BinauralSpatialPannerNode"), "z"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("SpatialRoomNode"), "rt60"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("SpatialRoomNode"), "late_gain"),
            6
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("GlitchShuffle"), "shuffle"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("GlitchShuffle"), "shuffle_amount"),
            0
        );
    }

    #[test]
    fn sprint19_neural_and_experimental_param_resolution() {
        assert_eq!(
            resolve_param_id_for_kind(Some("DdspTimbreTransferNode"), "harmonics"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("VocalHarmonyGeneratorNode"), "harmony_voices"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("NeuralDereverbNode"), "suppression"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("NeuralSuperResolutionNode"), "brilliance"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("SpectrogramArtNode"), "pitch_scale"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("WsolaTimeStretcher"), "stretch_ratio"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("PlasmaArcSynthesizerNode"), "plasma_heat"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("NavierStokesFluidNode"), "viscosity"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("QuantumStateVectorOscillator"), "freq"),
            0
        );
    }
}

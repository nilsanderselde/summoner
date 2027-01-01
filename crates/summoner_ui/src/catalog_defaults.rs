// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Default audible parameter presets for curated DSP devices.

use std::collections::HashMap;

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
        "ConcertGrandPiano" | "SummonedPiano" => {
            m.insert("profile".to_string(), 0.0);
            m.insert("sustain_pedal".to_string(), 0.0);
            m.insert("una_corda_pedal".to_string(), 0.0);
            m.insert("sostenuto_pedal".to_string(), 0.0);
            m.insert("unison_detune_cents".to_string(), 0.75);
            m.insert("string_inharmonicity_b".to_string(), 0.00018);
            m.insert("sympathetic_resonance".to_string(), 0.45);
            m.insert("mic_perspective".to_string(), 0.0);
            m.insert("damper_resonance".to_string(), 0.35);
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
        "BowedString" | "Violin" | "SummonedViolin" | "Viola" | "Cello" | "DoubleBass" => {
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
        "SpectrogramArtNode" => {
            m.insert("min_freq_hz".to_string(), 80.0);
            m.insert("max_freq_hz".to_string(), 12000.0);
            m.insert("pitch_scale".to_string(), 1.0);
        }
        "WaveguideMesh" => {
            m.insert("courant".to_string(), 0.44);
        }
        "SpectralResynthesisEngine" => {
            m.insert("morph_amount".to_string(), 0.35);
            m.insert("inharmonicity".to_string(), 0.02);
            m.insert("odd_even_balance".to_string(), 0.0);
            m.insert("spectral_tilt_db".to_string(), 0.0);
            m.insert("noise_residual_gain".to_string(), 0.05);
        }
        "QuantumStateVectorOscillator" => {
            m.insert("freq".to_string(), 220.0);
        }
        "PlasmaArcSynthesizerNode" => {
            m.insert("spark_rate_hz".to_string(), 120.0);
            m.insert("breakdown_voltage_kv".to_string(), 15.0);
            m.insert("plasma_heat".to_string(), 0.6);
        }
        "MolecularVibrationResonatorNode" => {
            m.insert("fundamental_hz".to_string(), 220.0);
            m.insert("lattice".to_string(), 0.0);
        }
        "RnnoiseNode" => {
            m.insert("suppression_db".to_string(), -18.0);
        }
        "AiAutoGainNode" => {
            m.insert("target_lufs".to_string(), -18.0);
        }
        "DdspTimbreTransferNode" => {
            m.insert("noise_level".to_string(), 0.05);
            m.insert("harmonics".to_string(), 32.0);
        }
        "VocalHarmonyGeneratorNode" => {
            m.insert("harmony_mix".to_string(), 0.4);
            m.insert("harmony_voices".to_string(), 3.0);
            m.insert("interval_1".to_string(), 4.0);
            m.insert("interval_2".to_string(), 7.0);
        }
        "NeuralDereverbNode" => {
            m.insert("suppression".to_string(), 0.3);
            m.insert("release".to_string(), 0.995);
        }
        "NeuralSuperResolutionNode" => {
            m.insert("brilliance".to_string(), 0.2);
            m.insert("mix".to_string(), 1.0);
        }
        "AutomatedDynamicEqNode" => {
            m.insert("notch_frequency_hz".to_string(), 1000.0);
            m.insert("max_cut_db".to_string(), -6.0);
            m.insert("sidechain_threshold".to_string(), 0.25);
        }
        "NeuralTransientShaperNode" => {
            m.insert("attack_gain".to_string(), 1.3);
            m.insert("sustain_gain".to_string(), 0.9);
        }
        "WsolaTimeStretcher" => {
            m.insert("pitch_semitones".to_string(), 0.0);
            m.insert("stretch_ratio".to_string(), 1.0);
            m.insert("grain_ms".to_string(), 45.0);
            m.insert("flux".to_string(), 0.1);
            m.insert("mix".to_string(), 1.0);
            m.insert("mode".to_string(), 0.0);
        }
        "NavierStokesFluidNode" => {
            m.insert("viscosity".to_string(), 0.04);
            m.insert("pressure_damping".to_string(), 0.98);
            m.insert("sound_speed".to_string(), 343.0);
        }
        "HyperbolicReverbNode" => {
            m.insert("room_radius".to_string(), 2.5);
        }
        "PluginNode" | "VstPluginNode" | "ClapPluginNode" => {
            m.insert("gain".to_string(), 1.0);
            m.insert("cutoff".to_string(), 1000.0);
            m.insert("mix".to_string(), 1.0);
            m.insert("bypass".to_string(), 0.0);
        }
        _ => {}
    }
    m
}

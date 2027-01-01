use super::*;

#[test]
fn test_resolve_param_id_for_kind_fx_and_aliases() {
    assert_eq!(
        resolve_param_id_for_kind(Some("EffectReverb"), "room_size"),
        0
    );
    assert_eq!(resolve_param_id_for_kind(Some("ReverbNode"), "damping"), 1);
    assert_eq!(resolve_param_id_for_kind(Some("EffectReverb"), "mix"), 2);

    assert_eq!(
        resolve_param_id_for_kind(Some("DelayNode"), "delay_time"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("EffectDelay"), "feedback"),
        1
    );
    assert_eq!(resolve_param_id_for_kind(Some("EffectDelay"), "damp"), 2);
    assert_eq!(resolve_param_id_for_kind(Some("EffectDelay"), "mix"), 3);

    assert_eq!(resolve_param_id_for_kind(Some("EffectChorus"), "mix"), 2);
    assert_eq!(
        resolve_param_id_for_kind(Some("EffectFlanger"), "feedback"),
        2
    );
    assert_eq!(resolve_param_id_for_kind(Some("EffectFlanger"), "mix"), 3);
    assert_eq!(resolve_param_id_for_kind(Some("EffectPhaser"), "stages"), 3);
    assert_eq!(resolve_param_id_for_kind(Some("EffectPhaser"), "mix"), 4);
    assert_eq!(
        resolve_param_id_for_kind(Some("ConvolutionReverb"), "mix"),
        0
    );

    assert_eq!(
        resolve_param_id_for_kind(Some("MultibandCompressor"), "high_threshold"),
        4
    );
    assert_eq!(resolve_param_id_for_kind(Some("Deesser"), "release"), 4);
    assert_eq!(
        resolve_param_id_for_kind(Some("HarmonicExciter"), "blend"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("ParametricEqNode"), "band_3_freq"),
        13
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("ParametricEqNode"), "band_2_gain"),
        2
    );
    // Numeric IDs pass straight through and unknown kinds fall back globally
    assert_eq!(resolve_param_id_for_kind(Some("EffectReverb"), "2"), 2);
    assert_eq!(resolve_param_id_for_kind(None, "cutoff"), 0);

    // V30.2: neural_dsp and ai_mixing canonicals
    assert_eq!(resolve_param_id_for_kind(Some("NamAmpNode"), "drive"), 0);
    assert_eq!(resolve_param_id_for_kind(Some("NamAmp"), "output_gain"), 1);
    assert_eq!(
        resolve_param_id_for_kind(Some("NamAmpNode"), "gate_threshold"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("RnnoiseNode"), "suppression_db"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("AiAutoGainNode"), "target_lufs"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("DdspTimbreTransferNode"), "noise_level"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("SpectralNeuralResynthesizerNode"), "morph_amount"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("VocalPitchFormantCorrectorNode"), "formant_shift"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("NeuralAudioRepairNode"), "click_threshold"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("NeuralHarmonicExciterNode"), "mix"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("AutomatedDynamicEqNode"), "sidechain_threshold"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("NeuralTransientShaperNode"), "sustain_gain"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("NeuralBassGeneratorNode"), "sub_octave_mix"),
        0
    );

    assert_eq!(resolve_param_id_for_kind(Some("FilterSVF"), "resonance"), 1);
    assert_eq!(
        resolve_param_id_for_kind(Some("FilterLadder"), "resonance"),
        1
    );
    assert_eq!(resolve_param_id_for_kind(Some("BitcrusherNode"), "bits"), 0);
    assert_eq!(
        resolve_param_id_for_kind(Some("BitcrusherNode"), "downsample"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("CompressorNode"), "threshold"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("CompressorNode"), "ratio"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("CompressorNode"), "attack"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("CompressorNode"), "release"),
        3
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("LimiterNode"), "threshold"),
        0
    );
    assert_eq!(resolve_param_id_for_kind(Some("LimiterNode"), "ceiling"), 0);
    assert_eq!(resolve_param_id_for_kind(Some("LimiterNode"), "release"), 1);

    assert_eq!(
        resolve_param_id_for_kind(Some("TapeSaturationNode"), "drive"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TapeSaturationNode"), "mix"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TapeSaturationNode"), "dry_wet"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TapeSaturationNode"), "tone"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TapeSaturationNode"), "saturation"),
        3
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TapeSaturationNode"), "warmth"),
        3
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TapeSaturationNode"), "output_gain"),
        8
    );

    assert_eq!(
        resolve_param_id_for_kind(Some("TubeSaturationNode"), "drive"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TubeSaturationNode"), "mix"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TubeSaturationNode"), "dry_wet"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TubeSaturationNode"), "warmth"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TubeSaturationNode"), "sag_compression"),
        3
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TubeSaturationNode"), "asymmetry"),
        4
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TubeSaturationNode"), "output_gain"),
        5
    );

    assert_eq!(
        resolve_param_id_for_kind(Some("FormantMorphFilterNode"), "vowel_morph"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("FormantMorphFilterNode"), "formant_shift"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("FormantMorphFilter"), "resonance"),
        2
    );
    assert_eq!(resolve_param_id_for_kind(Some("FormantMorph"), "mix"), 3);

    assert_eq!(
        resolve_param_id_for_kind(Some("SpectralFreezeNode"), "freeze"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("SpectralFreeze"), "shimmer_semitones"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("SpectralFreezeNode"), "blur"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("SpectralFreezeNode"), "mix"),
        3
    );

    assert_eq!(
        resolve_param_id_for_kind(Some("RotarySpeakerNode"), "speed"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("RotarySpeaker"), "wet_mix"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("RotarySpeakerModel"), "horn_drum_balance"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("RotarySpeakerNode"), "drive"),
        3
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("RotarySpeakerNode"), "mic_spread_deg"),
        4
    );

    assert_eq!(
        resolve_param_id_for_kind(Some("TonewheelOrganNode"), "gain"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TonewheelOrgan"), "key_click"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TonewheelOrganModel"), "crosstalk"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TonewheelOrganNode"), "percussion_enabled"),
        3
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TonewheelOrganNode"), "vibrato_mode"),
        4
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TonewheelOrganNode"), "drawbar_1"),
        10
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("TonewheelOrganNode"), "drawbar_9"),
        18
    );

    assert_eq!(resolve_param_id_for_kind(Some("SitarNode"), "meend"), 0);
    assert_eq!(resolve_param_id_for_kind(Some("Sitar"), "gain"), 1);

    // Sprint 5A kind-specific param mappings
    assert_eq!(
        resolve_param_id_for_kind(Some("MultibandCompressor8Node"), "drive_db"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("Multiband8"), "ceiling_db"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("MultibandCompressor8Node"), "limiter_release_ms"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("MultibandCompressor8Node"), "maximizer_enabled"),
        3
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("MultibandCompressor8Node"), "mix"),
        4
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("MultibandCompressor8Node"), "output_gain_db"),
        5
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("MultibandCompressor8Node"), "band_2_ratio"),
        23
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("MultibandCompressor8Node"), "crossover_3_hz"),
        103
    );

    assert_eq!(
        resolve_param_id_for_kind(Some("ConsoleEmulationNode"), "drive"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("ConsoleEmulation"), "dry_wet"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("ConsoleEmulationNode"), "warmth"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("ConsoleEmulationNode"), "transformer_iron"),
        3
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("ConsoleEmulationNode"), "crosstalk"),
        4
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("ConsoleEmulationNode"), "output_gain"),
        5
    );

    assert_eq!(
        resolve_param_id_for_kind(Some("ElectricPianoNode"), "gain"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("ElectricPiano"), "hardness"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("ElectricPianoNode"), "air_gap"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("ElectricPianoNode"), "bark"),
        3
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("ElectricPianoNode"), "tonebar"),
        4
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("ElectricPianoNode"), "damper_clunk"),
        5
    );

    assert_eq!(
        resolve_param_id_for_kind(Some("GlitchAetherMachine"), "cutoff"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("GlitchAetherMachine"), "resonance"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("GlitchAetherMachine"), "rate"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("GlitchAetherMachine"), "chopper_rate"),
        2
    );

    assert_eq!(
        resolve_param_id_for_kind(Some("PlateTank"), "decay_t60_sec"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("PlateTankNode"), "high_damping"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("PlateTank"), "dispersion_factor"),
        3
    );
    assert_eq!(resolve_param_id_for_kind(Some("PlateTank"), "wet_mix"), 4);
    assert_eq!(
        resolve_param_id_for_kind(Some("PlateTank"), "stereo_width"),
        5
    );

    assert_eq!(resolve_param_id_for_kind(Some("SpringLattice"), "freq"), 0);
    assert_eq!(
        resolve_param_id_for_kind(Some("SpringLatticeNode"), "ground_damping"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("SpringLattice"), "duffing_nonlinearity"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("SpringLattice"), "boundary_tension"),
        3
    );

    assert_eq!(
        resolve_param_id_for_kind(Some("DrumMachineDevice"), "gain"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("DrumMachine"), "master_gain"),
        0
    );

    assert_eq!(
        resolve_param_id_for_kind(Some("GlitchPercussionSynth"), "freq"),
        0
    );
}

#[test]
fn test_quick_instruments_param_id_resolution() {
    assert_eq!(resolve_param_id_for_kind(Some("AetherSynth"), "osc_mix"), 0);
    assert_eq!(resolve_param_id_for_kind(Some("AetherSynth"), "cutoff"), 1);
    assert_eq!(
        resolve_param_id_for_kind(Some("AetherSynth"), "resonance"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("AetherSynth"), "lfo_freq"),
        3
    );

    assert_eq!(resolve_param_id_for_kind(Some("PluckSynth"), "freq"), 0);
    assert_eq!(resolve_param_id_for_kind(Some("PluckSynth"), "feedback"), 1);
    assert_eq!(resolve_param_id_for_kind(Some("PluckSynth"), "cutoff"), 2);
    assert_eq!(
        resolve_param_id_for_kind(Some("PluckSynth"), "resonance"),
        3
    );
    assert_eq!(resolve_param_id_for_kind(Some("PluckSynth"), "res"), 3);
    assert_eq!(resolve_param_id_for_kind(Some("PluckSynth"), "q"), 3);

    assert_eq!(
        resolve_param_id_for_kind(Some("CyberpunkSubSynth"), "cutoff"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("CyberpunkSubSynth"), "lfo_freq"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("CyberpunkSubSynth"), "resonance"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("CyberpunkSubSynth"), "res"),
        2
    );
    assert_eq!(resolve_param_id_for_kind(Some("CyberpunkSubSynth"), "q"), 2);
    assert_eq!(
        resolve_param_id_for_kind(Some("CyberpunkSubSynth"), "freq"),
        3
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("CyberpunkSubSynth"), "frequency"),
        3
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("CyberpunkSubSynth"), "pitch"),
        3
    );

    assert_eq!(
        resolve_param_id_for_kind(Some("AtmosphericPadSynth"), "cutoff"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("AtmosphericPadSynth"), "rate"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("AtmosphericPadSynth"), "resonance"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("AtmosphericPadSynth"), "res"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("AtmosphericPadSynth"), "q"),
        2
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("AtmosphericPadSynth"), "freq"),
        3
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("AtmosphericPadSynth"), "frequency"),
        3
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("AtmosphericPadSynth"), "pitch"),
        3
    );

    assert_eq!(resolve_param_id_for_kind(Some("FmOperatorPair"), "freq"), 0);
    assert_eq!(
        resolve_param_id_for_kind(Some("FmOperatorPair"), "ratio"),
        1
    );

    assert_eq!(
        resolve_param_id_for_kind(Some("GranularSynthNode"), "grain_size_ms"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("GranularSynthNode"), "density"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("GranularSynthNode"), "spray"),
        2
    );

    assert_eq!(
        resolve_param_id_for_kind(Some("BowedString"), "bow_force"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("BowedStringNode"), "bow_position"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("BowedString"), "vibrato_depth"),
        2
    );

    assert_eq!(resolve_param_id_for_kind(Some("Koto"), "oshi_ite"), 0);
    assert_eq!(resolve_param_id_for_kind(Some("KotoNode"), "hiki_iro"), 1);
    assert_eq!(resolve_param_id_for_kind(Some("Koto"), "bridge_offset"), 2);

    assert_eq!(
        resolve_param_id_for_kind(Some("ConcertGrandPiano"), "sustain_pedal"),
        0
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("ConcertGrandPianoNode"), "una_corda_pedal"),
        1
    );
    assert_eq!(
        resolve_param_id_for_kind(Some("GrandPiano"), "sostenuto_pedal"),
        2
    );
}

#[test]
fn test_fx_glide_and_arp_route_pitch_param_id_by_node_kind() {
    use summoner_project::schema::{
        NodeConfig, SequenceConfig, TrackConfig, TrackerStepConfig, TransportConfig,
    };

    let transport = TransportConfig {
        sample_rate: 48_000,
        bpm: 120.0,
        ..Default::default()
    };

    let build_track = |node_kinds: &[&str]| {
        let mut step0 = TrackerStepConfig {
            note: 69.0,
            velocity: 0.9,
            gate: 0.5,
            active: true,
            ..Default::default()
        };
        step0.param_locks.insert("fx.arp".into(), 0x37 as f32);

        let mut step1 = TrackerStepConfig {
            note: 81.0,
            velocity: 0.9,
            gate: 0.5,
            active: true,
            ..Default::default()
        };
        step1.param_locks.insert("fx.glide".into(), 100.0);

        TrackConfig {
            id: 1,
            name: "RoutingTest".into(),
            channels: 2,
            gain: 1.0,
            send_to_master: true,
            nodes: node_kinds
                .iter()
                .map(|kind| NodeConfig {
                    kind: (*kind).into(),
                    params: Default::default(),
                    plugin_state: None,
                })
                .collect(),
            sequence: Some(SequenceConfig {
                start_beat: 0.0,
                step_division: 1.0,
                steps: vec![step0, step1],
                ..Default::default()
            }),
            ..Default::default()
        }
    };

    let collect_pitch_params = |tc: &TrackConfig, offset: usize| -> Vec<(Option<usize>, u32)> {
        build_schedule_with_transport_and_offset(tc, &[], &transport, offset)
            .into_iter()
            .filter_map(|e| match e.event {
                NodeEvent::SetParam { id, .. } => Some((e.target_node, id)),
                _ => None,
            })
            .collect()
    };

    // CyberpunkSubSynth + trailing EffectDelay: pitch must target node 0, param id 3 (not cutoff id 0 or delay mix id 3).
    let sub_params = collect_pitch_params(&build_track(&["CyberpunkSubSynth", "EffectDelay"]), 0);
    assert!(!sub_params.is_empty());
    assert!(sub_params.iter().all(|&p| p == (Some(0), 3)));

    // AtmosphericPadSynth: pitch must target node 0, param id 3.
    let pad_params = collect_pitch_params(&build_track(&["AtmosphericPadSynth"]), 0);
    assert!(!pad_params.is_empty());
    assert!(pad_params.iter().all(|&p| p == (Some(0), 3)));

    // AetherSynth has no pitch SetParam arm (id 0 is osc_mix): must emit no SetParam events.
    let aether_params = collect_pitch_params(&build_track(&["AetherSynth"]), 0);
    assert!(
        aether_params.is_empty(),
        "AetherSynth must not receive fx.arp/fx.glide SetParam on osc_mix, got {aether_params:?}"
    );

    // PluckSynth and OscSaw keep pitch on id 0, targeted to node 0.
    let pluck_params = collect_pitch_params(&build_track(&["PluckSynth"]), 0);
    assert!(!pluck_params.is_empty());
    assert!(pluck_params.iter().all(|&p| p == (Some(0), 0)));

    let saw_params = collect_pitch_params(&build_track(&["OscSaw"]), 0);
    assert!(!saw_params.is_empty());
    assert!(saw_params.iter().all(|&p| p == (Some(0), 0)));

    // When node_offset > 0 (e.g. instrument_preset at runtime slot 0), schema node 0 is an insert effect.
    let preset_params = collect_pitch_params(&build_track(&["EffectDelay"]), 1);
    assert!(preset_params.is_empty());
}

#[test]
fn test_biquad_filter_canonical_and_alias_param_resolution() {
    assert_eq!(
        resolve_param_id_for_kind(Some("BiquadFilter"), "gain_db"),
        2
    );
    assert_eq!(resolve_param_id_for_kind(Some("FilterBiquad"), "gain"), 2);
    assert_eq!(
        resolve_param_id_for_kind(Some("BiquadFilter"), "filter_type"),
        3
    );
}

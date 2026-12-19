// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::*;

#[test]
fn test_tier133_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1403, "Inventory must contain at least 1403 DSP modules");
    assert!(registry.list_all().len() >= 1403, "Registry list_all must be >= 1403");

    let tier133_nodes = [
        ("SessionSnapshotDiffViewer", DspNodeCategory::Utility),
        ("ProjectTreeDependencyGraph", DspNodeCategory::Utility),
        ("SampleRateResamplingEngine", DspNodeCategory::Utility),
        ("BitDepthDitherQuantizer", DspNodeCategory::DynamicsMaster),
        ("LoudnessEbuR128Normalizer", DspNodeCategory::DynamicsMaster),
        ("TruePeakIntersampleLimiter", DspNodeCategory::DynamicsMaster),
        ("MultichannelStemAligner", DspNodeCategory::Utility),
        ("DcOffsetRemoverFilter", DspNodeCategory::FilterEq),
        ("AcousticImpulseResponseTruncator", DspNodeCategory::TimeSpace),
        ("BinauralHeadphoneEqualizer", DspNodeCategory::SpatialSurround),
        ("MidiSysExMessageRouter", DspNodeCategory::Utility),
        ("MidiMpeVoiceDistributor", DspNodeCategory::Modulation),
        ("GenerativeEuclideanArpeggiator", DspNodeCategory::Modulation),
        ("MicrotonalScaleQuantizer", DspNodeCategory::Modulation),
        ("HarmonicCadenceAnalyzer", DspNodeCategory::Modulation),
        ("SpectralPhaseVocoderPitchShifter", DspNodeCategory::SpectralResynthesis),
        ("ZeroLatencyConvolutionEngine", DspNodeCategory::TimeSpace),
        ("DynamicConvolutionMorpher", DspNodeCategory::TimeSpace),
        ("SubHarmonicBassSynthesizer", DspNodeCategory::Oscillator),
        ("AnalogTapeFluttersWowGenerator", DspNodeCategory::Modulation),
        ("TransientSplayStereoWidener", DspNodeCategory::SpatialSurround),
    ];

    for (name, expected_cat) in tier133_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("sessionsnapshotdiffviewer"), Some("SessionSnapshotDiffViewer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sessiondiffviewer"), Some("SessionSnapshotDiffViewer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projecttreedependencygraph"), Some("ProjectTreeDependencyGraph"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projectdependencygraph"), Some("ProjectTreeDependencyGraph"));
    assert_eq!(DspNodeRegistry::normalize_type_name("samplerateresamplingengine"), Some("SampleRateResamplingEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("resamplingengine"), Some("SampleRateResamplingEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bitdepthditherquantizer"), Some("BitDepthDitherQuantizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ditherquantizer"), Some("BitDepthDitherQuantizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("loudnessebur128normalizer"), Some("LoudnessEbuR128Normalizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ebur128normalizer"), Some("LoudnessEbuR128Normalizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("truepeakintersamplelimiter"), Some("TruePeakIntersampleLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("intersamplelimiter"), Some("TruePeakIntersampleLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multichannelstemaligner"), Some("MultichannelStemAligner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stemaligner"), Some("MultichannelStemAligner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dcoffsetremoverfilter"), Some("DcOffsetRemoverFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dcoffsetremover"), Some("DcOffsetRemoverFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticimpulseresponsetruncator"), Some("AcousticImpulseResponseTruncator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("irtruncator"), Some("AcousticImpulseResponseTruncator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralheadphoneequalizer"), Some("BinauralHeadphoneEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("headphoneequalizer"), Some("BinauralHeadphoneEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midisysexmessagerouter"), Some("MidiSysExMessageRouter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sysexmessagerouter"), Some("MidiSysExMessageRouter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midimpevoicedistributor"), Some("MidiMpeVoiceDistributor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("mpevoicedistributor"), Some("MidiMpeVoiceDistributor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("generativeeuclideanarpeggiator"), Some("GenerativeEuclideanArpeggiator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("euclideanarpeggiator"), Some("GenerativeEuclideanArpeggiator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("microtonalscalequantizer"), Some("MicrotonalScaleQuantizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("microtonalquantizer"), Some("MicrotonalScaleQuantizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harmoniccadenceanalyzer"), Some("HarmonicCadenceAnalyzer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cadenceanalyzer"), Some("HarmonicCadenceAnalyzer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralphasevocoderpitchshifter"), Some("SpectralPhaseVocoderPitchShifter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phasevocoderpitchshifter"), Some("SpectralPhaseVocoderPitchShifter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("zerolatencyconvolutionengine"), Some("ZeroLatencyConvolutionEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("zerolatencyconvolution"), Some("ZeroLatencyConvolutionEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicconvolutionmorpher"), Some("DynamicConvolutionMorpher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("convolutionmorpher"), Some("DynamicConvolutionMorpher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicbasssynthesizer"), Some("SubHarmonicBassSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicbass"), Some("SubHarmonicBassSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogtapeflutterswowgenerator"), Some("AnalogTapeFluttersWowGenerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapeflutterswow"), Some("AnalogTapeFluttersWowGenerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transientsplaystereowidener"), Some("TransientSplayStereoWidener"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transientstereowidener"), Some("TransientSplayStereoWidener"));
}

#[test]
fn test_tier134_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1424, "Inventory must contain at least 1424 DSP modules");
    assert!(registry.list_all().len() >= 1424, "Registry list_all must be >= 1424");

    let tier134_nodes = [
        ("MasterLinearPhaseEq", DspNodeCategory::FilterEq),
        ("DynamicResonanceSuppressor", DspNodeCategory::FilterEq),
        ("SpectralDeHumFilter", DspNodeCategory::FilterEq),
        ("TransientPhaseAligner", DspNodeCategory::Utility),
        ("MidSideSpectralHarmonizer", DspNodeCategory::SpatialSurround),
        ("BinauralAmbisonicDecoder", DspNodeCategory::SpatialSurround),
        ("DolbyAtmosBedDownmixer", DspNodeCategory::SpatialSurround),
        ("AnalogTapeHysteresisModel", DspNodeCategory::DistortionSaturation),
        ("TubeTransformerSaturator", DspNodeCategory::DistortionSaturation),
        ("DynamicMultibandGate", DspNodeCategory::DynamicsMaster),
        ("StereoPhaseCorrelationMeter", DspNodeCategory::Utility),
        ("AcousticRoomRaytracer", DspNodeCategory::SpatialSurround),
        ("GranularFreezeReverb", DspNodeCategory::TimeSpace),
        ("SpectralMorphHarmonizer", DspNodeCategory::SpectralResynthesis),
        ("AnalogSpringReverbTank", DspNodeCategory::TimeSpace),
        ("WavetablePhaseDistortionOsc", DspNodeCategory::Oscillator),
        ("GenerativeMarkovRhythmSequencer", DspNodeCategory::Modulation),
        ("MicrotonalMtsEspBroadcast", DspNodeCategory::Utility),
        ("OfflineLufsBatchNormalizer", DspNodeCategory::Utility),
        ("SessionCrashRecoveryVault", DspNodeCategory::Utility),
        ("AudioThreadJitterGuard", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier134_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("masterlinearphaseeq"), Some("MasterLinearPhaseEq"));
    assert_eq!(DspNodeRegistry::normalize_type_name("linearphaseeq"), Some("MasterLinearPhaseEq"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicresonancesuppressor"), Some("DynamicResonanceSuppressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("resonancesuppressor"), Some("DynamicResonanceSuppressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectraldehumfilter"), Some("SpectralDeHumFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dehumfilter"), Some("SpectralDeHumFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transientphasealigner"), Some("TransientPhaseAligner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transientphase"), Some("TransientPhaseAligner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midsidespectralharmonizer"), Some("MidSideSpectralHarmonizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midsideharmonizer"), Some("MidSideSpectralHarmonizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralambisonicdecoder"), Some("BinauralAmbisonicDecoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicdecoder"), Some("BinauralAmbisonicDecoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dolbyatmosbeddownmixer"), Some("DolbyAtmosBedDownmixer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("atmosbeddownmixer"), Some("DolbyAtmosBedDownmixer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogtapehysteresismodel"), Some("AnalogTapeHysteresisModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapehysteresis"), Some("AnalogTapeHysteresisModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tubetransformersaturator"), Some("TubeTransformerSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tubetransformer"), Some("TubeTransformerSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicmultibandgate"), Some("DynamicMultibandGate"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandgate"), Some("DynamicMultibandGate"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereophasecorrelationmeter"), Some("StereoPhaseCorrelationMeter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phasecorrelationmeter"), Some("StereoPhaseCorrelationMeter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticroomraytracer"), Some("AcousticRoomRaytracer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("roomraytracer"), Some("AcousticRoomRaytracer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granularfreezereverb"), Some("GranularFreezeReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("freezereverb"), Some("GranularFreezeReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralmorphharmonizer"), Some("SpectralMorphHarmonizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("morphharmonizer"), Some("SpectralMorphHarmonizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogspringreverbtank"), Some("AnalogSpringReverbTank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("springreverbtank"), Some("AnalogSpringReverbTank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wavetablephasedistortionosc"), Some("WavetablePhaseDistortionOsc"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phasedistortionosc"), Some("WavetablePhaseDistortionOsc"));
    assert_eq!(DspNodeRegistry::normalize_type_name("generativemarkovrhythmsequencer"), Some("GenerativeMarkovRhythmSequencer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("markovrhythmsequencer"), Some("GenerativeMarkovRhythmSequencer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("microtonalmtespbroadcast"), Some("MicrotonalMtsEspBroadcast"));
    assert_eq!(DspNodeRegistry::normalize_type_name("mtespbroadcast"), Some("MicrotonalMtsEspBroadcast"));
    assert_eq!(DspNodeRegistry::normalize_type_name("offlinelufsbatchnormalizer"), Some("OfflineLufsBatchNormalizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lufsbatchnormalizer"), Some("OfflineLufsBatchNormalizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sessioncrashrecoveryvault"), Some("SessionCrashRecoveryVault"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crashrecoveryvault"), Some("SessionCrashRecoveryVault"));
    assert_eq!(DspNodeRegistry::normalize_type_name("audiothreadjitterguard"), Some("AudioThreadJitterGuard"));
    assert_eq!(DspNodeRegistry::normalize_type_name("threadjitterguard"), Some("AudioThreadJitterGuard"));
}

#[test]
fn test_tier135_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1445, "Inventory must contain at least 1445 DSP modules");
    assert!(registry.list_all().len() >= 1445, "Registry list_all must be >= 1445");

    let tier135_nodes = [
        ("FranklinGlassArmonica", DspNodeCategory::AcousticPhysicalModel),
        ("FrenchHurdyGurdy", DspNodeCategory::AcousticPhysicalModel),
        ("NonlinearJawariBridge", DspNodeCategory::FilterEq),
        ("TrompetteChienBridge", DspNodeCategory::DistortionSaturation),
        ("CassottoToneChamber", DspNodeCategory::FilterEq),
        ("WoodwindToneholeGrid", DspNodeCategory::FilterEq),
        ("BilinearAirReedJet", DspNodeCategory::AcousticPhysicalModel),
        ("StribeckFrictionDriver", DspNodeCategory::Modulation),
        ("NonlinearHammerStrike", DspNodeCategory::DynamicsMaster),
        ("AcousticHornReflection", DspNodeCategory::FilterEq),
        ("ModalIdiophoneResonator", DspNodeCategory::AcousticPhysicalModel),
        ("TineResonatorPickup", DspNodeCategory::AcousticPhysicalModel),
        ("SoundboardBridgeCoupler", DspNodeCategory::FilterEq),
        ("SpringLatticeReverberator", DspNodeCategory::TimeSpace),
        ("PercussionMembrane2D", DspNodeCategory::AcousticPhysicalModel),
        ("PipeOrganWindchest", DspNodeCategory::AcousticPhysicalModel),
        ("WaveguideBrassMouthpiece", DspNodeCategory::AcousticPhysicalModel),
        ("RectilinearWaveguideMesh", DspNodeCategory::AcousticPhysicalModel),
        ("ZeroGravityFluidResonator", DspNodeCategory::SpectralResynthesis),
        ("GlottalPulseGenerator", DspNodeCategory::AcousticPhysicalModel),
        ("JiJustIntonationBridge", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier135_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("franklinglassarmonica"), Some("FranklinGlassArmonica"));
    assert_eq!(DspNodeRegistry::normalize_type_name("franklinarmonica"), Some("FranklinGlassArmonica"));
    assert_eq!(DspNodeRegistry::normalize_type_name("frenchhurdygurdy"), Some("FrenchHurdyGurdy"));
    assert_eq!(DspNodeRegistry::normalize_type_name("viellearoue"), Some("FrenchHurdyGurdy"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearjawaribridge"), Some("NonlinearJawariBridge"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearjawari"), Some("NonlinearJawariBridge"));
    assert_eq!(DspNodeRegistry::normalize_type_name("trompettechienbridge"), Some("TrompetteChienBridge"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chiendogbridge"), Some("TrompetteChienBridge"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cassottotonechamber"), Some("CassottoToneChamber"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cassottoacoustic"), Some("CassottoToneChamber"));
    assert_eq!(DspNodeRegistry::normalize_type_name("woodwindtoneholegrid"), Some("WoodwindToneholeGrid"));
    assert_eq!(DspNodeRegistry::normalize_type_name("woodwindtoneholelattice"), Some("WoodwindToneholeGrid"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bilinearairreedjet"), Some("BilinearAirReedJet"));
    assert_eq!(DspNodeRegistry::normalize_type_name("airreedjet"), Some("BilinearAirReedJet"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stribeckfrictiondriver"), Some("StribeckFrictionDriver"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stribeckdriver"), Some("StribeckFrictionDriver"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pianohammerstrike"), Some("NonlinearHammerStrike"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pianohammerimpact"), Some("NonlinearHammerStrike"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acoustichornreflection"), Some("AcousticHornReflection"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hornreflection"), Some("AcousticHornReflection"));
    assert_eq!(DspNodeRegistry::normalize_type_name("modalidiophoneresonator"), Some("ModalIdiophoneResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("marimbabarresonator"), Some("ModalIdiophoneResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tineresonatorpickup"), Some("TineResonatorPickup"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rhodestinepickup"), Some("TineResonatorPickup"));
    assert_eq!(DspNodeRegistry::normalize_type_name("soundboardbridgecoupler"), Some("SoundboardBridgeCoupler"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bridgecoupler"), Some("SoundboardBridgeCoupler"));
    assert_eq!(DspNodeRegistry::normalize_type_name("springlatticereverberator"), Some("SpringLatticeReverberator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("springreverblatticefx"), Some("SpringLatticeReverberator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("percussionmembrane2d"), Some("PercussionMembrane2D"));
    assert_eq!(DspNodeRegistry::normalize_type_name("drummembrane2d"), Some("PercussionMembrane2D"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pipeorganwindchest"), Some("PipeOrganWindchest"));
    assert_eq!(DspNodeRegistry::normalize_type_name("windchestengine"), Some("PipeOrganWindchest"));
    assert_eq!(DspNodeRegistry::normalize_type_name("waveguidebrassmouthpiece"), Some("WaveguideBrassMouthpiece"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lipreedmouthpiece"), Some("WaveguideBrassMouthpiece"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rectilinearwaveguidemesh"), Some("RectilinearWaveguideMesh"));
    assert_eq!(DspNodeRegistry::normalize_type_name("meshplate2d"), Some("RectilinearWaveguideMesh"));
    assert_eq!(DspNodeRegistry::normalize_type_name("zerogravityfluidresonator"), Some("ZeroGravityFluidResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bubblecavitation"), Some("ZeroGravityFluidResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("glottalpulsegenerator"), Some("GlottalPulseGenerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("glottalpulsegene"), Some("GlottalPulseGenerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("jijustintonationbridge"), Some("JiJustIntonationBridge"));
    assert_eq!(DspNodeRegistry::normalize_type_name("justintonationbridge"), Some("JiJustIntonationBridge"));
}

#[test]
fn test_tier136_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1466, "Inventory must contain at least 1466 DSP modules");
    assert!(registry.list_all().len() >= 1466, "Registry list_all must be >= 1466");

    let tier136_nodes = [
        ("ElectroAcousticResonator", DspNodeCategory::Oscillator),
        ("CryogenicLatticeReverb", DspNodeCategory::TimeSpace),
        ("HarmonicExcitanceSynthesizer", DspNodeCategory::SpectralResynthesis),
        ("SpectralTransientIsolator", DspNodeCategory::FilterEq),
        ("MorphologicalWaveTerrainOsc", DspNodeCategory::Oscillator),
        ("AdaptiveNeuralDeEsser", DspNodeCategory::DynamicsMaster),
        ("SpatialBinauralPanner3D", DspNodeCategory::SpatialSurround),
        ("DynamicConvolutionCabinet", DspNodeCategory::DistortionSaturation),
        ("StochasticGranularCloud", DspNodeCategory::TimeSpace),
        ("BesselLinearPhaseCrossover", DspNodeCategory::FilterEq),
        ("AnalogTapeDeckTransport", DspNodeCategory::Modulation),
        ("SpectralFormantMorpher", DspNodeCategory::SpectralResynthesis),
        ("MultibandUpwardCompressor", DspNodeCategory::DynamicsMaster),
        ("ChaoticAttractorModulator", DspNodeCategory::Modulation),
        ("AcousticSoundboardResonator", DspNodeCategory::AcousticPhysicalModel),
        ("DynamicPhaseRotator", DspNodeCategory::FilterEq),
        ("VectorWaveSynthesisEngine", DspNodeCategory::Oscillator),
        ("SubharmonicTransientExciter", DspNodeCategory::DynamicsMaster),
        ("AmbisonicRotatorBinaural", DspNodeCategory::SpatialSurround),
        ("LofiVinylArtifactGenerator", DspNodeCategory::DistortionSaturation),
        ("AudioTelemetryStreamer", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier136_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("electroacousticresonator"), Some("ElectroAcousticResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("electroacoustic"), Some("ElectroAcousticResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cryogeniclatticereverb"), Some("CryogenicLatticeReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cryogenicreverb"), Some("CryogenicLatticeReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harmonicexcitancesynthesizer"), Some("HarmonicExcitanceSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harmonicexcitance"), Some("HarmonicExcitanceSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectraltransientisolator"), Some("SpectralTransientIsolator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transientisolator"), Some("SpectralTransientIsolator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("morphologicalwaveterrainosc"), Some("MorphologicalWaveTerrainOsc"));
    assert_eq!(DspNodeRegistry::normalize_type_name("waveterrainosc"), Some("MorphologicalWaveTerrainOsc"));
    assert_eq!(DspNodeRegistry::normalize_type_name("adaptiveneuraldeesser"), Some("AdaptiveNeuralDeEsser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraldeesser"), Some("AdaptiveNeuralDeEsser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spatialbinauralpanner3d"), Some("SpatialBinauralPanner3D"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralpanner3d"), Some("SpatialBinauralPanner3D"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicconvolutioncabinet"), Some("DynamicConvolutionCabinet"));
    assert_eq!(DspNodeRegistry::normalize_type_name("convolutioncabinet"), Some("DynamicConvolutionCabinet"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stochasticgranularcloud"), Some("StochasticGranularCloud"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stochasticcloud"), Some("StochasticGranularCloud"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bessellinearphasecrossover"), Some("BesselLinearPhaseCrossover"));
    assert_eq!(DspNodeRegistry::normalize_type_name("besselcrossover"), Some("BesselLinearPhaseCrossover"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogtapedecktransport"), Some("AnalogTapeDeckTransport"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapedecktransport"), Some("AnalogTapeDeckTransport"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralformantmorpher"), Some("SpectralFormantMorpher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("formantmorpher"), Some("SpectralFormantMorpher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandupwardcompressor"), Some("MultibandUpwardCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("upwardcompressor"), Some("MultibandUpwardCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chaoticattractormodulator"), Some("ChaoticAttractorModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chaoticattractor"), Some("ChaoticAttractorModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticsoundboardresonator"), Some("AcousticSoundboardResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("soundboardresonator"), Some("AcousticSoundboardResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicphaserotator"), Some("DynamicPhaseRotator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phaserotator"), Some("DynamicPhaseRotator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vectorwavesynthesisengine"), Some("VectorWaveSynthesisEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vectorwaveosc"), Some("VectorWaveSynthesisEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonictransientexciter"), Some("SubharmonicTransientExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subtransientexciter"), Some("SubharmonicTransientExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicrotatorbinaural"), Some("AmbisonicRotatorBinaural"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicrotator"), Some("AmbisonicRotatorBinaural"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lofivinylartifactgenerator"), Some("LofiVinylArtifactGenerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vinylartifactgenerator"), Some("LofiVinylArtifactGenerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("audiotelemetrystreamer"), Some("AudioTelemetryStreamer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("telemetrystreamer"), Some("AudioTelemetryStreamer"));
}

#[test]
fn test_tier137_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1487, "Inventory must contain at least 1487 DSP modules");
    assert!(registry.list_all().len() >= 1487, "Registry list_all must be >= 1487");

    let tier137_nodes = [
        ("SpectralInharmonicResonator", DspNodeCategory::SpectralResynthesis),
        ("TruePeakOversampledLimiter", DspNodeCategory::DynamicsMaster),
        ("MultibandTransientSaturator", DspNodeCategory::DistortionSaturation),
        ("BinauralNearfieldSimulator", DspNodeCategory::SpatialSurround),
        ("VariableTapeHeadAzimuth", DspNodeCategory::DistortionSaturation),
        ("FormantVowelMorphMatrix", DspNodeCategory::SpectralResynthesis),
        ("ResonantCombLatticeFilter", DspNodeCategory::FilterEq),
        ("AeroacousticWhistleExciter", DspNodeCategory::AcousticPhysicalModel),
        ("HarmonicStereoSpreadWidener", DspNodeCategory::SpatialSurround),
        ("DynamicTransientDeEsser", DspNodeCategory::DynamicsMaster),
        ("AnalogBucketBrigadeChorus", DspNodeCategory::TimeSpace),
        ("StochasticMarkovArpeggiator", DspNodeCategory::Modulation),
        ("MultichannelSurroundBedUpmixer", DspNodeCategory::SpatialSurround),
        ("SubharmonicBassReinforcer", DspNodeCategory::DynamicsMaster),
        ("PolyphonicAudioPitchTracker", DspNodeCategory::Utility),
        ("ConvolutionImpulseReverbMorpher", DspNodeCategory::TimeSpace),
        ("NonlinearTubeBiasTremolo", DspNodeCategory::Modulation),
        ("AcousticStringSympatheticResonator", DspNodeCategory::AcousticPhysicalModel),
        ("LinearPhaseMultibandSplitter", DspNodeCategory::FilterEq),
        ("AnalogCassetteTapeWarmth", DspNodeCategory::DistortionSaturation),
        ("RealtimeLatencyCompensationEngine", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier137_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralinharmonicresonator"), Some("SpectralInharmonicResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("inharmonicresonator"), Some("SpectralInharmonicResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("truepeakoversampledlimiter"), Some("TruePeakOversampledLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringlimiter"), Some("TruePeakOversampledLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandtransientsaturator"), Some("MultibandTransientSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transientsaturator"), Some("MultibandTransientSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralnearfieldsimulator"), Some("BinauralNearfieldSimulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nearfieldbinaural"), Some("BinauralNearfieldSimulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("variabletapeheadazimuth"), Some("VariableTapeHeadAzimuth"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapeazimuth"), Some("VariableTapeHeadAzimuth"));
    assert_eq!(DspNodeRegistry::normalize_type_name("formantvowelmorphmatrix"), Some("FormantVowelMorphMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vowelmorphmatrix"), Some("FormantVowelMorphMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("resonantcomblatticefilter"), Some("ResonantCombLatticeFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("comblatticefilter"), Some("ResonantCombLatticeFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("aeroacousticwhistleexciter"), Some("AeroacousticWhistleExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("whistleexciter"), Some("AeroacousticWhistleExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harmonicstereospreadwidener"), Some("HarmonicStereoSpreadWidener"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereospreadwidener"), Some("HarmonicStereoSpreadWidener"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamictransientdeesser"), Some("DynamicTransientDeEsser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transientdeesser"), Some("DynamicTransientDeEsser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogbucketbrigadechorus"), Some("AnalogBucketBrigadeChorus"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bbdchorus"), Some("AnalogBucketBrigadeChorus"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stochasticmarkovarpeggiator"), Some("StochasticMarkovArpeggiator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("markovarpeggiator"), Some("StochasticMarkovArpeggiator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multichannelsurroundbedupmixer"), Some("MultichannelSurroundBedUpmixer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("surroundbedupmixer"), Some("MultichannelSurroundBedUpmixer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicbassreinforcer"), Some("SubharmonicBassReinforcer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicreinforcer"), Some("SubharmonicBassReinforcer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("polyphonicaudiopitchtracker"), Some("PolyphonicAudioPitchTracker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("polyphonicpitchtracker"), Some("PolyphonicAudioPitchTracker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("convolutionimpulsereverbmorpher"), Some("ConvolutionImpulseReverbMorpher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("reverbmorpher"), Some("ConvolutionImpulseReverbMorpher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlineartubebiastremolo"), Some("NonlinearTubeBiasTremolo"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tubebiastremolo"), Some("NonlinearTubeBiasTremolo"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticstringsympatheticresonator"), Some("AcousticStringSympatheticResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sympatheticresonator"), Some("AcousticStringSympatheticResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("linearphasemultibandsplitter"), Some("LinearPhaseMultibandSplitter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("linearphasesplitter"), Some("LinearPhaseMultibandSplitter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogcassettetapewarmth"), Some("AnalogCassetteTapeWarmth"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cassettetapewarmth"), Some("AnalogCassetteTapeWarmth"));
    assert_eq!(DspNodeRegistry::normalize_type_name("realtimelatencycompensationengine"), Some("RealtimeLatencyCompensationEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("realtimelatencycompensation"), Some("RealtimeLatencyCompensationEngine"));
}

#[test]
fn test_tier138_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1508, "Inventory must contain at least 1508 DSP modules");
    assert!(registry.list_all().len() >= 1508, "Registry list_all must be >= 1508");

    let tier138_nodes = [
        ("BilinearDiodeLadderFilter", DspNodeCategory::FilterEq),
        ("HarmonicRotaryDopplerHorn", DspNodeCategory::Modulation),
        ("AdaptiveSpectralDenoiser", DspNodeCategory::DynamicsMaster),
        ("GranularFreezeBuffer", DspNodeCategory::TimeSpace),
        ("DynamicAirAbsorptionAcoustics", DspNodeCategory::SpatialSurround),
        ("MidSideSpectralStereoImager", DspNodeCategory::SpatialSurround),
        ("AnalogTapeSaturatorBiasCore", DspNodeCategory::DistortionSaturation),
        ("SpectralResonanceSuppressor", DspNodeCategory::SpectralResynthesis),
        ("BowedPhysicalCelloModel", DspNodeCategory::AcousticPhysicalModel),
        ("TruePeakMasteringClipper", DspNodeCategory::DynamicsMaster),
        ("AsynchronousSampleRateConverter", DspNodeCategory::Utility),
        ("MultistagePhaserMatrix", DspNodeCategory::Modulation),
        ("HarmonicSubBassExciter", DspNodeCategory::DynamicsMaster),
        ("DiffusivePlateReverberator", DspNodeCategory::TimeSpace),
        ("AmbisonicBFormatDecoder", DspNodeCategory::SpatialSurround),
        ("OpticalVactrolCompressor", DspNodeCategory::DynamicsMaster),
        ("ModalIdiophoneChimeBank", DspNodeCategory::AcousticPhysicalModel),
        ("SpectralVocoderModulatorBank", DspNodeCategory::SpectralResynthesis),
        ("BBDAnalogFlangerChorus", DspNodeCategory::TimeSpace),
        ("MasterMultibandSaturatorExciter", DspNodeCategory::DistortionSaturation),
        ("MultichannelStemAudioRouter", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier138_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("bilineardiodeladderfilter"), Some("BilinearDiodeLadderFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("diodeladder"), Some("BilinearDiodeLadderFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harmonicrotarydopplerhorn"), Some("HarmonicRotaryDopplerHorn"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lesliehorn"), Some("HarmonicRotaryDopplerHorn"));
    assert_eq!(DspNodeRegistry::normalize_type_name("adaptivespectraldenoiser"), Some("AdaptiveSpectralDenoiser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("denoiser"), Some("AdaptiveSpectralDenoiser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granularfreezebuffer"), Some("GranularFreezeBuffer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("grainfreeze"), Some("GranularFreezeBuffer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicairabsorptionacoustics"), Some("DynamicAirAbsorptionAcoustics"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicairabsorption"), Some("DynamicAirAbsorptionAcoustics"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midsidespectralstereoimager"), Some("MidSideSpectralStereoImager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midsideimager"), Some("MidSideSpectralStereoImager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogtapesaturatorbiascore"), Some("AnalogTapeSaturatorBiasCore"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapebiascore"), Some("AnalogTapeSaturatorBiasCore"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralresonancesuppressor"), Some("SpectralResonanceSuppressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harshnesstamer"), Some("SpectralResonanceSuppressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bowedphysicalcellomodel"), Some("BowedPhysicalCelloModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cellomodel"), Some("BowedPhysicalCelloModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("truepeakmasteringclipper"), Some("TruePeakMasteringClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringclipper"), Some("TruePeakMasteringClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("asynchronoussamplerateconverter"), Some("AsynchronousSampleRateConverter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("asrcresampler"), Some("AsynchronousSampleRateConverter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multistagephasermatrix"), Some("MultistagePhaserMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogphaser"), Some("MultistagePhaserMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harmonicsubbassexciter"), Some("HarmonicSubBassExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harmonicsubexciter"), Some("HarmonicSubBassExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("diffusiveplatereverberator"), Some("DiffusivePlateReverberator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("diffusiveplatereverb"), Some("DiffusivePlateReverberator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicbformatdecoder"), Some("AmbisonicBFormatDecoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bformatdecoder"), Some("AmbisonicBFormatDecoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("opticalvactrolcompressor"), Some("OpticalVactrolCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("optoleveler"), Some("OpticalVactrolCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("modalidiophonechimebank"), Some("ModalIdiophoneChimeBank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chimebank"), Some("ModalIdiophoneChimeBank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralvocodermodulatorbank"), Some("SpectralVocoderModulatorBank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vocoderbank"), Some("SpectralVocoderModulatorBank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bbdanalogflangerchorus"), Some("BBDAnalogFlangerChorus"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bbdflanger"), Some("BBDAnalogFlangerChorus"));
    assert_eq!(DspNodeRegistry::normalize_type_name("mastermultibandsaturatorexciter"), Some("MasterMultibandSaturatorExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masterexciter"), Some("MasterMultibandSaturatorExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multichannelstemaudiorouter"), Some("MultichannelStemAudioRouter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stemrouter"), Some("MultichannelStemAudioRouter"));
}

#[test]
fn test_tier139_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1529, "Inventory must contain at least 1529 DSP modules");
    assert!(registry.list_all().len() >= 1529, "Registry list_all must be >= 1529");

    let tier139_nodes = [
        ("ZeroGravityFluidAcousticModel", DspNodeCategory::AcousticPhysicalModel),
        ("QuantumSuperpositionOscillator", DspNodeCategory::Oscillator),
        ("AiIntelligentSpectralUnmasker", DspNodeCategory::SpectralResynthesis),
        ("NeuralAmpInferenceEngine", DspNodeCategory::DistortionSaturation),
        ("NeuromorphicSpikingOscillator", DspNodeCategory::Oscillator),
        ("PiezoelectricCrystalFilter", DspNodeCategory::FilterEq),
        ("InverseFftSpectrogramSonifier", DspNodeCategory::SpectralResynthesis),
        ("MultiHelicalSpringLatticeReverb", DspNodeCategory::TimeSpace),
        ("CassottoToneChamberResonator", DspNodeCategory::AcousticPhysicalModel),
        ("SplitJetFluePipeExciter", DspNodeCategory::AcousticPhysicalModel),
        ("HurdyGurdyTrompetteBridge", DspNodeCategory::AcousticPhysicalModel),
        ("CurvedJawariSitarBridge", DspNodeCategory::AcousticPhysicalModel),
        ("JustIntonationCommaCompensator", DspNodeCategory::Modulation),
        ("LuGreBowedFrictionExciter", DspNodeCategory::AcousticPhysicalModel),
        ("EurorackCvHardwareBridge", DspNodeCategory::Utility),
        ("SandboxedPluginHostContainer", DspNodeCategory::Utility),
        ("DynamicLoudnessTargetLeveler", DspNodeCategory::DynamicsMaster),
        ("MultibandTransientHarmonizer", DspNodeCategory::DynamicsMaster),
        ("BinauralSphericalHeadModel", DspNodeCategory::SpatialSurround),
        ("PhaseAlignedStereoCrossover", DspNodeCategory::FilterEq),
        ("MasteringTruePeakDeClipper", DspNodeCategory::DynamicsMaster),
    ];

    for (name, expected_cat) in tier139_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("zerogravityfluidacousticmodel"), Some("ZeroGravityFluidAcousticModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("zerogravityfluid"), Some("ZeroGravityFluidAcousticModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("quantumsuperpositionoscillator"), Some("QuantumSuperpositionOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("qubitoscillator"), Some("QuantumSuperpositionOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("aiintelligentspectralunmasker"), Some("AiIntelligentSpectralUnmasker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("aiunmasker"), Some("AiIntelligentSpectralUnmasker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralampinferenceengine"), Some("NeuralAmpInferenceEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralamp"), Some("NeuralAmpInferenceEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuromorphicspikingoscillator"), Some("NeuromorphicSpikingOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lifoscillator"), Some("NeuromorphicSpikingOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("piezoelectriccrystalfilter"), Some("PiezoelectricCrystalFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("piezoelectricfilter"), Some("PiezoelectricCrystalFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("inversefftspectrogramsonifier"), Some("InverseFftSpectrogramSonifier"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rastersonifier"), Some("InverseFftSpectrogramSonifier"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multihelicalspringlatticereverb"), Some("MultiHelicalSpringLatticeReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("helicalspringreverb"), Some("MultiHelicalSpringLatticeReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cassottotonechamberresonator"), Some("CassottoToneChamberResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cassottoresonator"), Some("CassottoToneChamberResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("splitjetfluepipeexciter"), Some("SplitJetFluePipeExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("splitjetexciter"), Some("SplitJetFluePipeExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hurdygurdytrompettebridge"), Some("HurdyGurdyTrompetteBridge"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hurdychienbridge"), Some("HurdyGurdyTrompetteBridge"));
    assert_eq!(DspNodeRegistry::normalize_type_name("curvedjawarisitarbridge"), Some("CurvedJawariSitarBridge"));
    assert_eq!(DspNodeRegistry::normalize_type_name("curvedjawaribridge"), Some("CurvedJawariSitarBridge"));
    assert_eq!(DspNodeRegistry::normalize_type_name("justintonationcommacompensator"), Some("JustIntonationCommaCompensator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("justintonationcompensator"), Some("JustIntonationCommaCompensator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lugrebowedfrictionexciter"), Some("LuGreBowedFrictionExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lugrefriction"), Some("LuGreBowedFrictionExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("eurorackcvhardwarebridge"), Some("EurorackCvHardwareBridge"));
    assert_eq!(DspNodeRegistry::normalize_type_name("eurorackbridge"), Some("EurorackCvHardwareBridge"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sandboxedpluginhostcontainer"), Some("SandboxedPluginHostContainer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sandboxedpluginhost"), Some("SandboxedPluginHostContainer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicloudnesstargetleveler"), Some("DynamicLoudnessTargetLeveler"));
    assert_eq!(DspNodeRegistry::normalize_type_name("loudnessleveler"), Some("DynamicLoudnessTargetLeveler"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandtransientharmonizer"), Some("MultibandTransientHarmonizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transientharmonizer"), Some("MultibandTransientHarmonizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralsphericalheadmodel"), Some("BinauralSphericalHeadModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralheadmodel"), Some("BinauralSphericalHeadModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phasealignedstereocrossover"), Some("PhaseAlignedStereoCrossover"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereocrossover"), Some("PhaseAlignedStereoCrossover"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringtruepeakdeclipper"), Some("MasteringTruePeakDeClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("declipper"), Some("MasteringTruePeakDeClipper"));
}

#[test]
fn test_tier140_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1550, "Inventory must contain at least 1550 DSP modules");
    assert!(registry.list_all().len() >= 1550, "Registry list_all must be >= 1550");

    let tier140_nodes = [
        ("BinauralDopplerMotionPanner", DspNodeCategory::SpatialSurround),
        ("GranularScatterFreezeCloud", DspNodeCategory::TimeSpace),
        ("SpectralTransientDeClicker", DspNodeCategory::DynamicsMaster),
        ("NonlinearTapeFlutterDrive", DspNodeCategory::DistortionSaturation),
        ("AcousticMembraneResonanceMatrix", DspNodeCategory::AcousticPhysicalModel),
        ("PhaseCompensatedAllpassPhaser", DspNodeCategory::Modulation),
        ("NeuralTimbreMorphSynthesizer", DspNodeCategory::SpectralResynthesis),
        ("MultichannelLoudnessRadarMeter", DspNodeCategory::DynamicsMaster),
        ("MicrotonalScaleQuantizerBridge", DspNodeCategory::Utility),
        ("TubeOptoMasterCompressor", DspNodeCategory::DynamicsMaster),
        ("BilinearStateVariableMorphFilter", DspNodeCategory::FilterEq),
        ("AeroacousticFluteJetExciter", DspNodeCategory::AcousticPhysicalModel),
        ("HarmonicResonanceCombBank", DspNodeCategory::FilterEq),
        ("SubharmonicBassSynthesizerEngine", DspNodeCategory::Oscillator),
        ("AmbisonicDiffractionEncoder", DspNodeCategory::SpatialSurround),
        ("ConvolutionCabinetMorphMatrix", DspNodeCategory::DistortionSaturation),
        ("AsynchronousJitterBufferClock", DspNodeCategory::Utility),
        ("StochasticStrummedStringMatrix", DspNodeCategory::AcousticPhysicalModel),
        ("MasteringStereoWidthMaximizer", DspNodeCategory::SpatialSurround),
        ("DynamicSidechainSpectralDucker", DspNodeCategory::DynamicsMaster),
        ("AnalogSpringMassTankReverb", DspNodeCategory::TimeSpace),
    ];

    for (name, expected_cat) in tier140_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("binauraldopplermotionpanner"), Some("BinauralDopplerMotionPanner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dopplermotionpanner"), Some("BinauralDopplerMotionPanner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granularscatterfreezecloud"), Some("GranularScatterFreezeCloud"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scatterfreezecloud"), Some("GranularScatterFreezeCloud"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectraltransientdeclicker"), Some("SpectralTransientDeClicker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("declicker"), Some("SpectralTransientDeClicker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlineartapeflutterdrive"), Some("NonlinearTapeFlutterDrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapeflutterdrive"), Some("NonlinearTapeFlutterDrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticmembraneresonancematrix"), Some("AcousticMembraneResonanceMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("membraneresonator"), Some("AcousticMembraneResonanceMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phasecompensatedallpassphaser"), Some("PhaseCompensatedAllpassPhaser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("allpassphaser"), Some("PhaseCompensatedAllpassPhaser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraltimbremorphsynthesizer"), Some("NeuralTimbreMorphSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("timbremorphsynthesizer"), Some("NeuralTimbreMorphSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multichannelloudnessradarmeter"), Some("MultichannelLoudnessRadarMeter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("loudnessradar"), Some("MultichannelLoudnessRadarMeter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("microtonalscalequantizerbridge"), Some("MicrotonalScaleQuantizerBridge"));
    assert_eq!(DspNodeRegistry::normalize_type_name("mtespscalaquantizer"), Some("MicrotonalScaleQuantizerBridge"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tubeoptomastercompressor"), Some("TubeOptoMasterCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("optomastercompressor"), Some("TubeOptoMasterCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bilinearstatevariablemorphfilter"), Some("BilinearStateVariableMorphFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("morphfilter"), Some("BilinearStateVariableMorphFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("aeroacousticflutejetexciter"), Some("AeroacousticFluteJetExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("flutejet"), Some("AeroacousticFluteJetExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harmonicresonancecombbank"), Some("HarmonicResonanceCombBank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("resonancecombbank"), Some("HarmonicResonanceCombBank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicbasssynthesizerengine"), Some("SubharmonicBassSynthesizerEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicbasssynth"), Some("SubharmonicBassSynthesizerEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicdiffractionencoder"), Some("AmbisonicDiffractionEncoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("diffractionencoder"), Some("AmbisonicDiffractionEncoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("convolutioncabinetmorphmatrix"), Some("ConvolutionCabinetMorphMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("convolutioncabmorph"), Some("ConvolutionCabinetMorphMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("asynchronousjitterbufferclock"), Some("AsynchronousJitterBufferClock"));
    assert_eq!(DspNodeRegistry::normalize_type_name("jitterbufferclock"), Some("AsynchronousJitterBufferClock"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stochasticstrummedstringmatrix"), Some("StochasticStrummedStringMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("strummedstring"), Some("StochasticStrummedStringMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringstereowidthmaximizer"), Some("MasteringStereoWidthMaximizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereowidthmaximizer"), Some("MasteringStereoWidthMaximizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicsidechainspectralducker"), Some("DynamicSidechainSpectralDucker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sidechaincarver"), Some("DynamicSidechainSpectralDucker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogspringmasstankreverb"), Some("AnalogSpringMassTankReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("springmasstank"), Some("AnalogSpringMassTankReverb"));
}

#[test]
fn test_tier141_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1571, "Inventory must contain at least 1571 DSP modules");
    assert!(registry.list_all().len() >= 1571, "Registry list_all must be >= 1571");

    let tier141_nodes = [
        ("CepstralEnvelopeMorphSynthesizer", DspNodeCategory::SpectralResynthesis),
        ("TriodePentodeMasterSaturator", DspNodeCategory::DistortionSaturation),
        ("LinearPhaseMultibandIsolator", DspNodeCategory::FilterEq),
        ("BinauralRoomImpulseSpatializer", DspNodeCategory::SpatialSurround),
        ("PolyphonicGranularCloudSynthesizer", DspNodeCategory::Oscillator),
        ("VariMuMasterLimiter", DspNodeCategory::DynamicsMaster),
        ("DiffusionNetworkReverb", DspNodeCategory::TimeSpace),
        ("StereoRotaryDopplerFlanger", DspNodeCategory::Modulation),
        ("PsychoacousticSpectralEnhancer", DspNodeCategory::DistortionSaturation),
        ("MicrotonalSpectralResonatorBank", DspNodeCategory::FilterEq),
        ("TransientSustainDecomposer", DspNodeCategory::DynamicsMaster),
        ("AcousticUprightBassBodyModel", DspNodeCategory::AcousticPhysicalModel),
        ("BesselFilterArrayEqualizer", DspNodeCategory::FilterEq),
        ("MidSidePsychoacousticImager", DspNodeCategory::SpatialSurround),
        ("NonlinearTapeEchoDeck", DspNodeCategory::TimeSpace),
        ("NeuralAmpInferenceBridge", DspNodeCategory::DistortionSaturation),
        ("AdaptiveMainsHumCanceller", DspNodeCategory::Utility),
        ("SallenKeyResonantFilter", DspNodeCategory::FilterEq),
        ("AcousticSnareDrumPhysicalModel", DspNodeCategory::AcousticPhysicalModel),
        ("ParallelUpwardExpansionMaximizer", DspNodeCategory::DynamicsMaster),
        ("MasteringPsychoacousticDither", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier141_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("cepstralenvelopemorphsynthesizer"), Some("CepstralEnvelopeMorphSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cepstralmorph"), Some("CepstralEnvelopeMorphSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("triodepentodemastersaturator"), Some("TriodePentodeMasterSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("triodepentodesat"), Some("TriodePentodeMasterSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("linearphasemultibandisolator"), Some("LinearPhaseMultibandIsolator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("linearphasefirisolator"), Some("LinearPhaseMultibandIsolator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralroomimpulsespatializer"), Some("BinauralRoomImpulseSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralroomimpmatch"), Some("BinauralRoomImpulseSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("polyphonicgranularcloudsynthesizer"), Some("PolyphonicGranularCloudSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("polygranularcloud"), Some("PolyphonicGranularCloudSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("varimumasterlimiter"), Some("VariMuMasterLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("valvelimiterbus"), Some("VariMuMasterLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("diffusionnetworkreverb"), Some("DiffusionNetworkReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hadamardfdnreverb"), Some("DiffusionNetworkReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereorotarydopplerflanger"), Some("StereoRotaryDopplerFlanger"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dopplerrotaryflange"), Some("StereoRotaryDopplerFlanger"));
    assert_eq!(DspNodeRegistry::normalize_type_name("psychoacousticspectralenhancer"), Some("PsychoacousticSpectralEnhancer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralenhancerexciter"), Some("PsychoacousticSpectralEnhancer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("microtonalspectralresonatorbank"), Some("MicrotonalSpectralResonatorBank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("microtonalfilterbank"), Some("MicrotonalSpectralResonatorBank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transientsustaindecomposer"), Some("TransientSustainDecomposer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transientharmonicdecomposer"), Some("TransientSustainDecomposer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticuprightbassbodymodel"), Some("AcousticUprightBassBodyModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("uprightbassphysmodel"), Some("AcousticUprightBassBodyModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("besselfilterarrayequalizer"), Some("BesselFilterArrayEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("besselpolyequalizer"), Some("BesselFilterArrayEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midsidepsychoacousticimager"), Some("MidSidePsychoacousticImager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midsidespatialimager"), Some("MidSidePsychoacousticImager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlineartapeechodeck"), Some("NonlinearTapeEchoDeck"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multitapeechodeck"), Some("NonlinearTapeEchoDeck"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralampinferencebridge"), Some("NeuralAmpInferenceBridge"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wavenetampinference"), Some("NeuralAmpInferenceBridge"));
    assert_eq!(DspNodeRegistry::normalize_type_name("adaptivemainshumcanceller"), Some("AdaptiveMainsHumCanceller"));
    assert_eq!(DspNodeRegistry::normalize_type_name("adaptivehumcanceller"), Some("AdaptiveMainsHumCanceller"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sallenkeyresonantfilter"), Some("SallenKeyResonantFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sallenkeyactivefilter"), Some("SallenKeyResonantFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticsnaredrumphysicalmodel"), Some("AcousticSnareDrumPhysicalModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("snaredrumphysmodel"), Some("AcousticSnareDrumPhysicalModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("parallelupwardexpansionmaximizer"), Some("ParallelUpwardExpansionMaximizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("upwarddynamicecom"), Some("ParallelUpwardExpansionMaximizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringpsychoacousticdither"), Some("MasteringPsychoacousticDither"));
    assert_eq!(DspNodeRegistry::normalize_type_name("noiseshapeddither"), Some("MasteringPsychoacousticDither"));
}

#[test]
fn test_tier142_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1592, "Inventory must contain at least 1592 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1592, "Registry list_all must be >= 1592, found {}", registry.list_all().len());

    let tier142_nodes = [
        ("HarmonicAdditiveResynthesisEngine", DspNodeCategory::SpectralResynthesis),
        ("OpticalTubeCompressorLimiter", DspNodeCategory::DynamicsMaster),
        ("StateVariableMorphLadderFilter", DspNodeCategory::FilterEq),
        ("AmbisonicBinauralDecoderSpatializer", DspNodeCategory::SpatialSurround),
        ("ChaoticStrangeAttractorLfo", DspNodeCategory::Modulation),
        ("AcousticConcertGrandBodyModel", DspNodeCategory::AcousticPhysicalModel),
        ("AnalogTapeHysteresisSimulator", DspNodeCategory::DistortionSaturation),
        ("SpectralPeakTrackingFilter", DspNodeCategory::FilterEq),
        ("ConvolutionReverbTrueStereo", DspNodeCategory::TimeSpace),
        ("TransientShaperDualBand", DspNodeCategory::DynamicsMaster),
        ("AeroacousticFluteTurbulenceModel", DspNodeCategory::AcousticPhysicalModel),
        ("DynamicStereoMicroDelayPanner", DspNodeCategory::SpatialSurround),
        ("GranularFreezeReverbBuffer", DspNodeCategory::TimeSpace),
        ("SubharmonicBassExciter", DspNodeCategory::DynamicsMaster),
        ("ResonantDiodeLadderFilter", DspNodeCategory::FilterEq),
        ("PolyphonicVoiceUnisonDetuner", DspNodeCategory::Modulation),
        ("SpectralContrastCompressor", DspNodeCategory::SpectralResynthesis),
        ("AcousticCelloBodyResonator", DspNodeCategory::AcousticPhysicalModel),
        ("MultibandMidSideEqualizer", DspNodeCategory::FilterEq),
        ("AnalogBucketBrigadeFlanger", DspNodeCategory::Modulation),
        ("MasteringTruePeakDitherLimiter", DspNodeCategory::DynamicsMaster),
    ];

    for (name, expected_cat) in tier142_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("harmonicadditiveresynthesisengine"), Some("HarmonicAdditiveResynthesisEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("additiveresynthesisengine"), Some("HarmonicAdditiveResynthesisEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("opticaltubecompressorlimiter"), Some("OpticalTubeCompressorLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("opticaltubecompressor"), Some("OpticalTubeCompressorLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("statevariablemorphladderfilter"), Some("StateVariableMorphLadderFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("morphladderfilter"), Some("StateVariableMorphLadderFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicbinauraldecoderspatializer"), Some("AmbisonicBinauralDecoderSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hoadecoderspatializer"), Some("AmbisonicBinauralDecoderSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chaoticstrangeattractorlfo"), Some("ChaoticStrangeAttractorLfo"));
    assert_eq!(DspNodeRegistry::normalize_type_name("strangeattractorlfo"), Some("ChaoticStrangeAttractorLfo"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticconcertgrandbodymodel"), Some("AcousticConcertGrandBodyModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("grandpianobodymodel"), Some("AcousticConcertGrandBodyModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogtapehysteresissimulator"), Some("AnalogTapeHysteresisSimulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapehysteresissimulator"), Some("AnalogTapeHysteresisSimulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralpeaktrackingfilter"), Some("SpectralPeakTrackingFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("peaktrackingfilter"), Some("SpectralPeakTrackingFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("convolutionreverbtruestereo"), Some("ConvolutionReverbTrueStereo"));
    assert_eq!(DspNodeRegistry::normalize_type_name("truestereoconvolutionreverb"), Some("ConvolutionReverbTrueStereo"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transientshaperdualband"), Some("TransientShaperDualBand"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dualbandtransientshaper"), Some("TransientShaperDualBand"));
    assert_eq!(DspNodeRegistry::normalize_type_name("aeroacousticfluteturbulencemodel"), Some("AeroacousticFluteTurbulenceModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("fluteturbulencemodel"), Some("AeroacousticFluteTurbulenceModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicstereomicrodelaypanner"), Some("DynamicStereoMicroDelayPanner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("microdelaypanner"), Some("DynamicStereoMicroDelayPanner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granularfreezereverbbuffer"), Some("GranularFreezeReverbBuffer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("freezereverbbuffer"), Some("GranularFreezeReverbBuffer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicbassexciter"), Some("SubharmonicBassExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmexciter"), Some("SubharmonicBassExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("resonantdiodeladderfilter"), Some("ResonantDiodeLadderFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("resonantdiodeladder"), Some("ResonantDiodeLadderFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("polyphonicvoiceunisondetuner"), Some("PolyphonicVoiceUnisonDetuner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("polyvoiceunisondetuner"), Some("PolyphonicVoiceUnisonDetuner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralcontrastcompressor"), Some("SpectralContrastCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("contrastcompressor"), Some("SpectralContrastCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticcellobodyresonator"), Some("AcousticCelloBodyResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cellobodyresonator"), Some("AcousticCelloBodyResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandmidsideequalizer"), Some("MultibandMidSideEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandmidsideeq"), Some("MultibandMidSideEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogbucketbrigadeflanger"), Some("AnalogBucketBrigadeFlanger"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bbdanalogflanger"), Some("AnalogBucketBrigadeFlanger"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringtruepeakditherlimiter"), Some("MasteringTruePeakDitherLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("truepeakditherlimiter"), Some("MasteringTruePeakDitherLimiter"));
}

#[test]
fn test_tier143_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1613, "Inventory must contain at least 1613 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1613, "Registry list_all must be >= 1613, found {}", registry.list_all().len());

    let tier143_nodes = [
        ("WaveletPacketResynthesisEngine", DspNodeCategory::SpectralResynthesis),
        ("SpectralFreezeGranularSmear", DspNodeCategory::SpectralResynthesis),
        ("MultibandUpwardDownwardCompressor", DspNodeCategory::DynamicsMaster),
        ("MasterTapeSaturatorMaximizer", DspNodeCategory::DynamicsMaster),
        ("StereoDynamicDeClipper", DspNodeCategory::DynamicsMaster),
        ("BiquadFormantMorphFilter", DspNodeCategory::FilterEq),
        ("LinearPhaseTiltEqualizer", DspNodeCategory::FilterEq),
        ("ResonantMoogLadderDualCutoff", DspNodeCategory::FilterEq),
        ("BinauralDistanceRoomRenderer", DspNodeCategory::SpatialSurround),
        ("DolbyAtmos714BedEncoder", DspNodeCategory::SpatialSurround),
        ("ThroughZeroAnalogTapeChorus", DspNodeCategory::Modulation),
        ("PolyphonicMicrotonalModulator", DspNodeCategory::Modulation),
        ("RingModulatorFrequencyShifter", DspNodeCategory::Modulation),
        ("AcousticMarimbaRosewoodModel", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticHarpSoundboardModel", DspNodeCategory::AcousticPhysicalModel),
        ("BrassLipReedInstrumentModel", DspNodeCategory::AcousticPhysicalModel),
        ("GermaniumDiodeFuzzOverdrive", DspNodeCategory::DistortionSaturation),
        ("VacuumTubePentodeOverdrive", DspNodeCategory::DistortionSaturation),
        ("MultiTapModulatedDiffuser", DspNodeCategory::TimeSpace),
        ("BucketBrigadeAnalogDelayUnit", DspNodeCategory::TimeSpace),
        ("StereoPhaseCorrelationAnalyzer", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier143_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("waveletpacketresynthesisengine"), Some("WaveletPacketResynthesisEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("waveletpacketresynthesis"), Some("WaveletPacketResynthesisEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralfreezegranularsmear"), Some("SpectralFreezeGranularSmear"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralfreezesmear"), Some("SpectralFreezeGranularSmear"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandupwarddownwardcompressor"), Some("MultibandUpwardDownwardCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandottcompressor"), Some("MultibandUpwardDownwardCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("mastertapesaturatormaximizer"), Some("MasterTapeSaturatorMaximizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("mastertapesaturator"), Some("MasterTapeSaturatorMaximizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereodynamicdeclippers"), Some("StereoDynamicDeClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereodynamicdeclipper"), Some("StereoDynamicDeClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("biquadformantmorphfilter"), Some("BiquadFormantMorphFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("formantmorphfilter"), Some("BiquadFormantMorphFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("linearphasetiltequalizer"), Some("LinearPhaseTiltEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("linearphasetilteq"), Some("LinearPhaseTiltEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("resonantmoogladderdualcutoff"), Some("ResonantMoogLadderDualCutoff"));
    assert_eq!(DspNodeRegistry::normalize_type_name("moogladderdualcutoff"), Some("ResonantMoogLadderDualCutoff"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauraldistanceroomrenderer"), Some("BinauralDistanceRoomRenderer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauraldistancerenderer"), Some("BinauralDistanceRoomRenderer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dolbyatmos714bedencoder"), Some("DolbyAtmos714BedEncoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("atmos714bedencoder"), Some("DolbyAtmos714BedEncoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("throughzeroanalogtapechorus"), Some("ThroughZeroAnalogTapeChorus"));
    assert_eq!(DspNodeRegistry::normalize_type_name("throughzerotapechorus"), Some("ThroughZeroAnalogTapeChorus"));
    assert_eq!(DspNodeRegistry::normalize_type_name("polyphonicmicrotonalmodulator"), Some("PolyphonicMicrotonalModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("microtonalmodulator"), Some("PolyphonicMicrotonalModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ringmodulatorfrequencyshifter"), Some("RingModulatorFrequencyShifter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ringmodfrequencyshifter"), Some("RingModulatorFrequencyShifter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticmarimbarosewoodmodel"), Some("AcousticMarimbaRosewoodModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("marimbarosewoodmodel"), Some("AcousticMarimbaRosewoodModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticharpsoundboardmodel"), Some("AcousticHarpSoundboardModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harpsoundboardmodel"), Some("AcousticHarpSoundboardModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("brasslipreedinstrumentmodel"), Some("BrassLipReedInstrumentModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("brasslipreedmodel"), Some("BrassLipReedInstrumentModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("germaniumdiodefuzzoverdrive"), Some("GermaniumDiodeFuzzOverdrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("germaniumfuzzoverdrive"), Some("GermaniumDiodeFuzzOverdrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vacuumtubepentodeoverdrive"), Some("VacuumTubePentodeOverdrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pentodeoverdrivedsp"), Some("VacuumTubePentodeOverdrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multitapmodulateddiffuser"), Some("MultiTapModulatedDiffuser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multitapdiffuser"), Some("MultiTapModulatedDiffuser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bucketbrigadeanalogdelayunit"), Some("BucketBrigadeAnalogDelayUnit"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bbdanalogdelayunit"), Some("BucketBrigadeAnalogDelayUnit"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereophasecorrelationanalyzer"), Some("StereoPhaseCorrelationAnalyzer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phasecorrelationanalyzer"), Some("StereoPhaseCorrelationAnalyzer"));
}

#[test]
fn test_tier144_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1634, "Inventory must contain at least 1634 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1634, "Registry list_all must be >= 1634, found {}", registry.list_all().len());

    let tier144_nodes = [
        ("NavierStokesFluidSolver", DspNodeCategory::AcousticPhysicalModel),
        ("QuantumMolecularBondResonator", DspNodeCategory::SpectralResynthesis),
        ("PlasmaArcSonificationSynthesizer", DspNodeCategory::Oscillator),
        ("AtmosphericDensityAbsorption", DspNodeCategory::SpatialSurround),
        ("QuantumDotPhotonTransducer", DspNodeCategory::DistortionSaturation),
        ("AcousticLevitationStandingWaveTrap", DspNodeCategory::Modulation),
        ("SupercriticalFluidPhaseNoise", DspNodeCategory::Oscillator),
        ("MagnetohydrodynamicPlasmaModulator", DspNodeCategory::Modulation),
        ("SonoluminescenceCavitationSonifier", DspNodeCategory::DynamicsMaster),
        ("MetamaterialNegativeIndexFilter", DspNodeCategory::FilterEq),
        ("InterstellarMediumShockwaveReverb", DspNodeCategory::TimeSpace),
        ("GravitationalWaveBinaryChirp", DspNodeCategory::Oscillator),
        ("CasimirQuantumVacuumNoise", DspNodeCategory::Oscillator),
        ("AcousticCloakingTransformationPanner", DspNodeCategory::SpatialSurround),
        ("ThermonuclearFusionResonator", DspNodeCategory::Oscillator),
        ("AiDemucsStemSeparationEngine", DspNodeCategory::Utility),
        ("AiAutonomousMasteringChain", DspNodeCategory::DynamicsMaster),
        ("VocalPitchFormantRetuner", DspNodeCategory::SpectralResynthesis),
        ("NeuralAudioRestorationRepair", DspNodeCategory::Utility),
        ("AutomatedDynamicPsychoacousticEq", DspNodeCategory::FilterEq),
        ("NeuralRoomImpulseMatcher", DspNodeCategory::TimeSpace),
    ];

    for (name, expected_cat) in tier144_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("navierstokesfluidsolver"), Some("NavierStokesFluidSolver"));
    assert_eq!(DspNodeRegistry::normalize_type_name("navierstokesfluid"), Some("NavierStokesFluidSolver"));
    assert_eq!(DspNodeRegistry::normalize_type_name("quantummolecularbondresonator"), Some("QuantumMolecularBondResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("quantummolecularbond"), Some("QuantumMolecularBondResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("plasmaarcsonificationsynthesizer"), Some("PlasmaArcSonificationSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("plasmaarcsynth"), Some("PlasmaArcSonificationSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("atmosphericdensityabsorption"), Some("AtmosphericDensityAbsorption"));
    assert_eq!(DspNodeRegistry::normalize_type_name("atmosphericabsorption"), Some("AtmosphericDensityAbsorption"));
    assert_eq!(DspNodeRegistry::normalize_type_name("quantumdotphotontransducer"), Some("QuantumDotPhotonTransducer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("quantumdottransducer"), Some("QuantumDotPhotonTransducer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticlevitationstandingwavetrap"), Some("AcousticLevitationStandingWaveTrap"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticstandingwavetrap"), Some("AcousticLevitationStandingWaveTrap"));
    assert_eq!(DspNodeRegistry::normalize_type_name("supercriticalfluidphasenoise"), Some("SupercriticalFluidPhaseNoise"));
    assert_eq!(DspNodeRegistry::normalize_type_name("supercriticalfluidnoise"), Some("SupercriticalFluidPhaseNoise"));
    assert_eq!(DspNodeRegistry::normalize_type_name("magnetohydrodynamicplasmamodulator"), Some("MagnetohydrodynamicPlasmaModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("mhdplasmamodulator"), Some("MagnetohydrodynamicPlasmaModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sonoluminescencecavitationsonifier"), Some("SonoluminescenceCavitationSonifier"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sonoluminescencesonifier"), Some("SonoluminescenceCavitationSonifier"));
    assert_eq!(DspNodeRegistry::normalize_type_name("metamaterialnegativeindexfilter"), Some("MetamaterialNegativeIndexFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("metamaterialfilter"), Some("MetamaterialNegativeIndexFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("interstellarmediumshockwavereverb"), Some("InterstellarMediumShockwaveReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("interstellarshockreverb"), Some("InterstellarMediumShockwaveReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("gravitationalwavebinarychirp"), Some("GravitationalWaveBinaryChirp"));
    assert_eq!(DspNodeRegistry::normalize_type_name("gravitationalwavechirp"), Some("GravitationalWaveBinaryChirp"));
    assert_eq!(DspNodeRegistry::normalize_type_name("casimirquantumvacuumnoise"), Some("CasimirQuantumVacuumNoise"));
    assert_eq!(DspNodeRegistry::normalize_type_name("casimirvacuumnoise"), Some("CasimirQuantumVacuumNoise"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticcloakingtransformationpanner"), Some("AcousticCloakingTransformationPanner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticcloakingpanner"), Some("AcousticCloakingTransformationPanner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("thermonuclearfusionresonator"), Some("ThermonuclearFusionResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("thermonuclearsynth"), Some("ThermonuclearFusionResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("aidemucsstemseparationengine"), Some("AiDemucsStemSeparationEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("demucsseparator"), Some("AiDemucsStemSeparationEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("aiautonomousmasteringchain"), Some("AiAutonomousMasteringChain"));
    assert_eq!(DspNodeRegistry::normalize_type_name("autonomousmasteringengine"), Some("AiAutonomousMasteringChain"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vocalpitchformantretuner"), Some("VocalPitchFormantRetuner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vocalpitchcorrector"), Some("VocalPitchFormantRetuner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralaudiorestorationrepair"), Some("NeuralAudioRestorationRepair"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralaudiorepair"), Some("NeuralAudioRestorationRepair"));
    assert_eq!(DspNodeRegistry::normalize_type_name("automateddynamicpsychoacousticeq"), Some("AutomatedDynamicPsychoacousticEq"));
    assert_eq!(DspNodeRegistry::normalize_type_name("automateddynamiceq"), Some("AutomatedDynamicPsychoacousticEq"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralroomimpulsematcher"), Some("NeuralRoomImpulseMatcher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraliracousticmatcher"), Some("NeuralRoomImpulseMatcher"));
}

#[test]
fn test_tier145_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1655, "Inventory must contain at least 1655 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1655, "Registry list_all must be >= 1655, found {}", registry.list_all().len());

    let tier145_nodes = [
        ("QuantumAnnealingOptimizerSynth", DspNodeCategory::Oscillator),
        ("SupersonicVortexWhistleModel", DspNodeCategory::AcousticPhysicalModel),
        ("DynamicLobeBeamformerSpatializer", DspNodeCategory::SpatialSurround),
        ("SpectralEntropyTransientGate", DspNodeCategory::DynamicsMaster),
        ("OptoelectronicVactrolOptocoupler", DspNodeCategory::DynamicsMaster),
        ("NonlinearMagneticCoreInductor", DspNodeCategory::DistortionSaturation),
        ("RiemannSurfaceComplexOscillator", DspNodeCategory::Oscillator),
        ("BicubicInterpolatedWavetableMorph", DspNodeCategory::Oscillator),
        ("ChaoticChuaCircuitOscillator", DspNodeCategory::Oscillator),
        ("MicrotonalPolychromaticMatrix", DspNodeCategory::Modulation),
        ("AcousticWindInstrumentBoreProfile", DspNodeCategory::AcousticPhysicalModel),
        ("PhasedArrayUltrasoundTransducer", DspNodeCategory::SpatialSurround),
        ("MultibandSpectralContrastExpander", DspNodeCategory::SpectralResynthesis),
        ("SubharmonicResonanceTransformer", DspNodeCategory::DistortionSaturation),
        ("DiffusiveSchroederAllpassDiffuser", DspNodeCategory::TimeSpace),
        ("NeuralTimbreTransferStyleEngine", DspNodeCategory::NeuralAi),
        ("AsymmetricClippingDiodeLadder", DspNodeCategory::FilterEq),
        ("AeroacousticVocalChordGlottis", DspNodeCategory::AcousticPhysicalModel),
        ("BinauralNearFieldCrosstalkCanceller", DspNodeCategory::SpatialSurround),
        ("EbuLoudnessAutoTargetLeveler", DspNodeCategory::DynamicsMaster),
        ("StemPhaseAlignmentOptimizer", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier145_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("quantumannealingoptimizersynth"), Some("QuantumAnnealingOptimizerSynth"));
    assert_eq!(DspNodeRegistry::normalize_type_name("quantumannealingsynth"), Some("QuantumAnnealingOptimizerSynth"));
    assert_eq!(DspNodeRegistry::normalize_type_name("supersonicvortexwhistlemodel"), Some("SupersonicVortexWhistleModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vortexwhistlemodel"), Some("SupersonicVortexWhistleModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamiclobebeamformerspatializer"), Some("DynamicLobeBeamformerSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("beamformerspatializer"), Some("DynamicLobeBeamformerSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralentropytransientgate"), Some("SpectralEntropyTransientGate"));
    assert_eq!(DspNodeRegistry::normalize_type_name("entropytransientgate"), Some("SpectralEntropyTransientGate"));
    assert_eq!(DspNodeRegistry::normalize_type_name("optoelectronicvactroloptocoupler"), Some("OptoelectronicVactrolOptocoupler"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vactroloptocoupler"), Some("OptoelectronicVactrolOptocoupler"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearmagneticcoreinductor"), Some("NonlinearMagneticCoreInductor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("magneticcoreinductor"), Some("NonlinearMagneticCoreInductor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("riemannsurfacecomplexoscillator"), Some("RiemannSurfaceComplexOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("riemannsurfaceoscillator"), Some("RiemannSurfaceComplexOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bicubicinterpolatedwavetablemorph"), Some("BicubicInterpolatedWavetableMorph"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bicubicwavetablemorph"), Some("BicubicInterpolatedWavetableMorph"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chaoticchuacircuitoscillator"), Some("ChaoticChuaCircuitOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chuacircuitoscillator"), Some("ChaoticChuaCircuitOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("microtonalpolychromaticmatrix"), Some("MicrotonalPolychromaticMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("polychromaticmatrix"), Some("MicrotonalPolychromaticMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticwindinstrumentboreprofile"), Some("AcousticWindInstrumentBoreProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("windinstrumentboreprofile"), Some("AcousticWindInstrumentBoreProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phasedarrayultrasoundtransducer"), Some("PhasedArrayUltrasoundTransducer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ultrasoundtransducer"), Some("PhasedArrayUltrasoundTransducer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandspectralcontrastexpander"), Some("MultibandSpectralContrastExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralcontrastexpander"), Some("MultibandSpectralContrastExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicresonancetransformer"), Some("SubharmonicResonanceTransformer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonictransformer"), Some("SubharmonicResonanceTransformer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("diffusiveschroederallpassdiffuser"), Some("DiffusiveSchroederAllpassDiffuser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("schroederallpassdiffuser"), Some("DiffusiveSchroederAllpassDiffuser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraltimbretransferstyleengine"), Some("NeuralTimbreTransferStyleEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraltimbretransfer"), Some("NeuralTimbreTransferStyleEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("asymmetricclippingdiodeladder"), Some("AsymmetricClippingDiodeLadder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("asymmetricclippingdiode"), Some("AsymmetricClippingDiodeLadder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("aeroacousticvocalchordglottis"), Some("AeroacousticVocalChordGlottis"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vocalchordglottis"), Some("AeroacousticVocalChordGlottis"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralnearfieldcrosstalkcanceller"), Some("BinauralNearFieldCrosstalkCanceller"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crosstalkcanceller"), Some("BinauralNearFieldCrosstalkCanceller"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ebuloudnessautotargetleveler"), Some("EbuLoudnessAutoTargetLeveler"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ebuloudnessleveler"), Some("EbuLoudnessAutoTargetLeveler"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stemphasealignmentoptimizer"), Some("StemPhaseAlignmentOptimizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phasealignmentoptimizer"), Some("StemPhaseAlignmentOptimizer"));
}


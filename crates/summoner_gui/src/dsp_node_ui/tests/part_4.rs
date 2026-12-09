// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::*;

#[test]
fn test_tier146_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1676, "Inventory must contain at least 1676 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1676, "Registry list_all must be >= 1676, found {}", registry.list_all().len());

    let tier146_nodes = [
        ("StochasticResonanceEnhancer", DspNodeCategory::DistortionSaturation),
        ("WaveletTransientSplayDeconstruct", DspNodeCategory::SpectralResynthesis),
        ("CavityResonanceFormantFilter", DspNodeCategory::FilterEq),
        ("GranularCloudTextureMorpher", DspNodeCategory::SamplerSlicer),
        ("TapeHissModulatedReverb", DspNodeCategory::TimeSpace),
        ("DynamicSpectralDeEsser", DspNodeCategory::DynamicsMaster),
        ("HalvorsenChaoticAttractorLfo", DspNodeCategory::Modulation),
        ("SphericalHarmonicSoundfieldRotator", DspNodeCategory::SpatialSurround),
        ("VacuumTubeTriodeClassAB", DspNodeCategory::DistortionSaturation),
        ("AdaptiveJustIntonationMapper", DspNodeCategory::Modulation),
        ("NonlinearSpringReverbTank", DspNodeCategory::TimeSpace),
        ("ResonantPhasedCombArray", DspNodeCategory::FilterEq),
        ("NeuralSpeechProsodyCloner", DspNodeCategory::NeuralAi),
        ("SubwooferHarmonicSynthesizer", DspNodeCategory::Oscillator),
        ("FrequencyShifterRingModulator", DspNodeCategory::Modulation),
        ("OpticalTremoloPanner", DspNodeCategory::Modulation),
        ("ParametricAirDampingAtmosphere", DspNodeCategory::TimeSpace),
        ("BilateralSpectralDenoise", DspNodeCategory::SpectralResynthesis),
        ("AnalogMatrixTapeDelay", DspNodeCategory::TimeSpace),
        ("VocalChantChoirSynthesizer", DspNodeCategory::CompositeSynth),
        ("MultitrackPhaseAlignMatrix", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier146_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("stochasticresonanceenhancer"), Some("StochasticResonanceEnhancer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stochasticresonance"), Some("StochasticResonanceEnhancer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wavelettransientsplaydeconstruct"), Some("WaveletTransientSplayDeconstruct"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wavelettransientsplay"), Some("WaveletTransientSplayDeconstruct"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cavityresonanceformantfilter"), Some("CavityResonanceFormantFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cavityformantfilter"), Some("CavityResonanceFormantFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granularcloudtexturemorpher"), Some("GranularCloudTextureMorpher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granularcloudmorpher"), Some("GranularCloudTextureMorpher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapehissmodulatedreverb"), Some("TapeHissModulatedReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapehissreverb"), Some("TapeHissModulatedReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicspectraldeesser"), Some("DynamicSpectralDeEsser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectraldeesser"), Some("DynamicSpectralDeEsser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("halvorsenchaoticattractorlfo"), Some("HalvorsenChaoticAttractorLfo"));
    assert_eq!(DspNodeRegistry::normalize_type_name("halvorsenchaoslfo"), Some("HalvorsenChaoticAttractorLfo"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sphericalharmonicsoundfieldrotator"), Some("SphericalHarmonicSoundfieldRotator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("soundfieldrotator"), Some("SphericalHarmonicSoundfieldRotator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vacuumtubetriodeclassab"), Some("VacuumTubeTriodeClassAB"));
    assert_eq!(DspNodeRegistry::normalize_type_name("triodeclassab"), Some("VacuumTubeTriodeClassAB"));
    assert_eq!(DspNodeRegistry::normalize_type_name("adaptivejustintonationmapper"), Some("AdaptiveJustIntonationMapper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("justintonationmapper"), Some("AdaptiveJustIntonationMapper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearspringreverbtank"), Some("NonlinearSpringReverbTank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearspringtank"), Some("NonlinearSpringReverbTank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("resonantphasedcombarray"), Some("ResonantPhasedCombArray"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phasedcombarray"), Some("ResonantPhasedCombArray"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralspeechprosodycloner"), Some("NeuralSpeechProsodyCloner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("speechprosodycloner"), Some("NeuralSpeechProsodyCloner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subwooferharmonicsynthesizer"), Some("SubwooferHarmonicSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicsynth"), Some("SubwooferHarmonicSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("frequencyshifterringmodulator"), Some("FrequencyShifterRingModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("freqshifterringmod"), Some("FrequencyShifterRingModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("opticaltremolopanner"), Some("OpticalTremoloPanner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("opticalautopanner"), Some("OpticalTremoloPanner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("parametricairdampingatmosphere"), Some("ParametricAirDampingAtmosphere"));
    assert_eq!(DspNodeRegistry::normalize_type_name("airdampingatmosphere"), Some("ParametricAirDampingAtmosphere"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bilateralspectraldenoise"), Some("BilateralSpectralDenoise"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectraldenoise"), Some("BilateralSpectralDenoise"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogmatrixtapedelay"), Some("AnalogMatrixTapeDelay"));
    assert_eq!(DspNodeRegistry::normalize_type_name("matrixtapedelay"), Some("AnalogMatrixTapeDelay"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vocalchantchoirsynthesizer"), Some("VocalChantChoirSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chantchoirsynth"), Some("VocalChantChoirSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multitrackphasealignmatrix"), Some("MultitrackPhaseAlignMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phasealignmatrix"), Some("MultitrackPhaseAlignMatrix"));
}

#[test]
fn test_tier147_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1697, "Inventory must contain at least 1697 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1697, "Registry list_all must be >= 1697, found {}", registry.list_all().len());

    let tier147_nodes = [
        ("NonlinearWaveguideFeedbackComb", DspNodeCategory::FilterEq),
        ("HilbertTransformStereoPanner", DspNodeCategory::SpatialSurround),
        ("MultiResonanceFormantBank", DspNodeCategory::FilterEq),
        ("PolynomialHarmonicExciter", DspNodeCategory::DistortionSaturation),
        ("GranularFreezeBufferDrone", DspNodeCategory::SamplerSlicer),
        ("DynamicSpectralTransientSplitter", DspNodeCategory::SpectralResynthesis),
        ("BinauralPinnaReflectionEngine", DspNodeCategory::SpatialSurround),
        ("AnalogTapeHeadAzimuthAligner", DspNodeCategory::Utility),
        ("AdaptiveNoiseGateTransientExpander", DspNodeCategory::DynamicsMaster),
        ("ChuaChaoticModulationOscillator", DspNodeCategory::Modulation),
        ("InfrasonicSubBassExciter", DspNodeCategory::Oscillator),
        ("OpticalRotarySpeakerHorn", DspNodeCategory::Modulation),
        ("DiffusivePlateReverbTank", DspNodeCategory::TimeSpace),
        ("PsychoacousticStereoImager", DspNodeCategory::SpatialSurround),
        ("HarmonicResonanceVocoder", DspNodeCategory::CompositeSynth),
        ("GermaniumFuzzTransistorMatrix", DspNodeCategory::DistortionSaturation),
        ("AsynchronousMultiTapDelayArray", DspNodeCategory::TimeSpace),
        ("NeuralStemInterferenceRemover", DspNodeCategory::NeuralAi),
        ("AeroacousticReedJetExciter", DspNodeCategory::AcousticPhysicalModel),
        ("MasteringTruePeakLimiterOversampled", DspNodeCategory::DynamicsMaster),
        ("MicrotonalScaleHarmonizer", DspNodeCategory::Modulation),
    ];

    for (name, expected_cat) in tier147_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearwaveguidefeedbackcomb"), Some("NonlinearWaveguideFeedbackComb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("waveguidefeedbackcomb"), Some("NonlinearWaveguideFeedbackComb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hilberttransformstereopanner"), Some("HilbertTransformStereoPanner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hilbertspatialpanner"), Some("HilbertTransformStereoPanner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multiresonanceformantbank"), Some("MultiResonanceFormantBank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("formantfilterbank"), Some("MultiResonanceFormantBank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("polynomialharmonicexciter"), Some("PolynomialHarmonicExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("polynomialexciter"), Some("PolynomialHarmonicExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granularfreezebufferdrone"), Some("GranularFreezeBufferDrone"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granularfreezedrone"), Some("GranularFreezeBufferDrone"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicspectraltransientsplitter"), Some("DynamicSpectralTransientSplitter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicspectraltransientsplit"), Some("DynamicSpectralTransientSplitter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralpinnareflectionengine"), Some("BinauralPinnaReflectionEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pinnareflectionengine"), Some("BinauralPinnaReflectionEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogtapeheadazimuthaligner"), Some("AnalogTapeHeadAzimuthAligner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapeheadazimuthaligner"), Some("AnalogTapeHeadAzimuthAligner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("adaptivenoisegatetransientexpander"), Some("AdaptiveNoiseGateTransientExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transientdownwardexpander"), Some("AdaptiveNoiseGateTransientExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chuachaoticmodulationoscillator"), Some("ChuaChaoticModulationOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chuamodulationoscillator"), Some("ChuaChaoticModulationOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("infrasonicsubbassexciter"), Some("InfrasonicSubBassExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("infrasonicsubexciter"), Some("InfrasonicSubBassExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("opticalrotaryspeakerhorn"), Some("OpticalRotarySpeakerHorn"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rotaryspeakerhorn"), Some("OpticalRotarySpeakerHorn"));
    assert_eq!(DspNodeRegistry::normalize_type_name("diffusiveplatereverbtank"), Some("DiffusivePlateReverbTank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("diffusivesteelplatetank"), Some("DiffusivePlateReverbTank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("psychoacousticstereoimager"), Some("PsychoacousticStereoImager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("psychoacousticstereomapper"), Some("PsychoacousticStereoImager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harmonicresonancevocoder"), Some("HarmonicResonanceVocoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("resonancevocodermodeler"), Some("HarmonicResonanceVocoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("germaniumfuzztransistormatrix"), Some("GermaniumFuzzTransistorMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("germaniumfuzzmatrix"), Some("GermaniumFuzzTransistorMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("asynchronousmultitapdelayarray"), Some("AsynchronousMultiTapDelayArray"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multitapdelayarray"), Some("AsynchronousMultiTapDelayArray"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralsteminterferenceremover"), Some("NeuralStemInterferenceRemover"));
    assert_eq!(DspNodeRegistry::normalize_type_name("steminterferenceremover"), Some("NeuralStemInterferenceRemover"));
    assert_eq!(DspNodeRegistry::normalize_type_name("aeroacousticreedjetexciter"), Some("AeroacousticReedJetExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("reedjetexciter"), Some("AeroacousticReedJetExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringtruepeaklimiteroversampled"), Some("MasteringTruePeakLimiterOversampled"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringtruepeaklimiter"), Some("MasteringTruePeakLimiterOversampled"));
    assert_eq!(DspNodeRegistry::normalize_type_name("microtonalscaleharmonizer"), Some("MicrotonalScaleHarmonizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scaleharmonizer"), Some("MicrotonalScaleHarmonizer"));
}

#[test]
fn test_tier148_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1718, "Inventory must contain at least 1718 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1718, "Registry list_all must be >= 1718, found {}", registry.list_all().len());

    let tier148_nodes = [
        ("LorenzRosslerBifurcationAttractor", DspNodeCategory::Modulation),
        ("ConcertGrandHarpPhysicalModel", DspNodeCategory::AcousticPhysicalModel),
        ("MorphologicalSpectrogramFilter", DspNodeCategory::SpectralResynthesis),
        ("SplitBandSaturatorDynamics", DspNodeCategory::DistortionSaturation),
        ("HigherOrderAmbisonicMicrophoneEncoder", DspNodeCategory::SpatialSurround),
        ("NonlinearSpeakerCabinetEmulator", DspNodeCategory::AcousticPhysicalModel),
        ("PsychoacousticFundamentalSynthesizer", DspNodeCategory::Oscillator),
        ("VariableCapstanMagneticFlanger", DspNodeCategory::TimeSpace),
        ("ZeroPhaseLinearMasteringEqualizer", DspNodeCategory::FilterEq),
        ("LookaheadDynamicDeEsserSibilance", DspNodeCategory::DynamicsMaster),
        ("GermaniumSiliconDiodeClipper", DspNodeCategory::DistortionSaturation),
        ("PhaseAlignedGranularTimeStretcher", DspNodeCategory::SamplerSlicer),
        ("NeuralHarmonicMainsHumRemover", DspNodeCategory::NeuralAi),
        ("ArticulatoryVocalTractSynthesizer", DspNodeCategory::CompositeSynth),
        ("BucketBrigadeAnalogDelayChorus", DspNodeCategory::TimeSpace),
        ("DualRotorAcousticLeslieCabinet", DspNodeCategory::Modulation),
        ("EllipticalStereoPhaseCorrelator", DspNodeCategory::SpatialSurround),
        ("AcousticSpruceViolinBodyResonator", DspNodeCategory::AcousticPhysicalModel),
        ("MultibandDownwardSpillExpander", DspNodeCategory::DynamicsMaster),
        ("VolumetricRaytracedRoomAcoustics", DspNodeCategory::SpatialSurround),
        ("GaussianStochasticGrainSynthesizer", DspNodeCategory::Oscillator),
    ];

    for (name, expected_cat) in tier148_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("lorenzrosslerbifurcationattractor"), Some("LorenzRosslerBifurcationAttractor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bifurcationattractor"), Some("LorenzRosslerBifurcationAttractor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("concertgrandharpphysicalmodel"), Some("ConcertGrandHarpPhysicalModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("grandharpphysicalmodel"), Some("ConcertGrandHarpPhysicalModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("morphologicalspectrogramfilter"), Some("MorphologicalSpectrogramFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectrogrammorphology"), Some("MorphologicalSpectrogramFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("splitbandsaturatordynamics"), Some("SplitBandSaturatorDynamics"));
    assert_eq!(DspNodeRegistry::normalize_type_name("splitbandsaturator"), Some("SplitBandSaturatorDynamics"));
    assert_eq!(DspNodeRegistry::normalize_type_name("higherorderambisonicmicrophoneencoder"), Some("HigherOrderAmbisonicMicrophoneEncoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicmicrophoneencoder"), Some("HigherOrderAmbisonicMicrophoneEncoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearspeakercabinetemulator"), Some("NonlinearSpeakerCabinetEmulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("speakercabinetemulator"), Some("NonlinearSpeakerCabinetEmulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("psychoacousticfundamentalsynthesizer"), Some("PsychoacousticFundamentalSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("fundamentalsynthesizer"), Some("PsychoacousticFundamentalSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("variablecapstanmagneticflanger"), Some("VariableCapstanMagneticFlanger"));
    assert_eq!(DspNodeRegistry::normalize_type_name("capstantapeflanger"), Some("VariableCapstanMagneticFlanger"));
    assert_eq!(DspNodeRegistry::normalize_type_name("zerophaselinearmasteringequalizer"), Some("ZeroPhaseLinearMasteringEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("zerophasemasteringeq"), Some("ZeroPhaseLinearMasteringEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lookaheaddynamicdeessersibilance"), Some("LookaheadDynamicDeEsserSibilance"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lookaheaddeesser"), Some("LookaheadDynamicDeEsserSibilance"));
    assert_eq!(DspNodeRegistry::normalize_type_name("germaniumsilicondiodeclipper"), Some("GermaniumSiliconDiodeClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("diodeclipper"), Some("GermaniumSiliconDiodeClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phasealignedgranulartimestretcher"), Some("PhaseAlignedGranularTimeStretcher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granulartimestretcher"), Some("PhaseAlignedGranularTimeStretcher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralharmonicmainshumremover"), Some("NeuralHarmonicMainsHumRemover"));
    assert_eq!(DspNodeRegistry::normalize_type_name("mainshumremover"), Some("NeuralHarmonicMainsHumRemover"));
    assert_eq!(DspNodeRegistry::normalize_type_name("articulatoryvocaltractsynthesizer"), Some("ArticulatoryVocalTractSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vocaltractsynthesizer"), Some("ArticulatoryVocalTractSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bucketbrigadeanalogdelaychorus"), Some("BucketBrigadeAnalogDelayChorus"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bbddelaychorus"), Some("BucketBrigadeAnalogDelayChorus"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dualrotoracousticlesliecabinet"), Some("DualRotorAcousticLeslieCabinet"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lesliecabinet"), Some("DualRotorAcousticLeslieCabinet"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ellipticalstereophasecorrelator"), Some("EllipticalStereoPhaseCorrelator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereophasecorrelator"), Some("EllipticalStereoPhaseCorrelator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticspruceviolinbodyresonator"), Some("AcousticSpruceViolinBodyResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("violinbodyresonator"), Some("AcousticSpruceViolinBodyResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibanddownwardspillexpander"), Some("MultibandDownwardSpillExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("downwardspillexpander"), Some("MultibandDownwardSpillExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("volumetricraytracedroomacoustics"), Some("VolumetricRaytracedRoomAcoustics"));
    assert_eq!(DspNodeRegistry::normalize_type_name("raytracedroomacoustics"), Some("VolumetricRaytracedRoomAcoustics"));
    assert_eq!(DspNodeRegistry::normalize_type_name("gaussianstochasticgrainsynthesizer"), Some("GaussianStochasticGrainSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stochasticgrainsynthesizer"), Some("GaussianStochasticGrainSynthesizer"));
}

#[test]
fn test_tier149_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1739, "Inventory must contain at least 1739 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1739, "Registry list_all must be >= 1739, found {}", registry.list_all().len());

    let tier149_nodes = [
        ("HyperdimensionalQuaternionOscillator", DspNodeCategory::Oscillator),
        ("ResonantHelmholtzVocalTractCavity", DspNodeCategory::AcousticPhysicalModel),
        ("AdaptiveSpectralSubtractDeNoiser", DspNodeCategory::SpectralResynthesis),
        ("NonlinearTapeSaturationHead", DspNodeCategory::DistortionSaturation),
        ("AmbisonicDistanceCuesBinauralizer", DspNodeCategory::SpatialSurround),
        ("MorphingStateVariableLadderFilter", DspNodeCategory::FilterEq),
        ("DynamicSpectralCompressorDeEsser", DspNodeCategory::DynamicsMaster),
        ("GermaniumOctaveFuzzDoubler", DspNodeCategory::DistortionSaturation),
        ("PhaseAlignedStereoGranularDelay", DspNodeCategory::SamplerSlicer),
        ("NeuralHumAndHarmonicsDeclicker", DspNodeCategory::NeuralAi),
        ("AcousticSpruceClassicalGuitarBody", DspNodeCategory::AcousticPhysicalModel),
        ("RotaryDualHornDopplerModulator", DspNodeCategory::Modulation),
        ("MultibandTruePeakMasterLimiter", DspNodeCategory::DynamicsMaster),
        ("SubharmonicBassReinforcementExciter", DspNodeCategory::Oscillator),
        ("PolyphonicPulsarCloudSynthesizer", DspNodeCategory::Oscillator),
        ("DynamicSpectralTransientExciter", DspNodeCategory::SpectralResynthesis),
        ("AsymmetricTriodeVacuumTubePreamp", DspNodeCategory::DistortionSaturation),
        ("MultichannelSpeakerCalibrationMatrix", DspNodeCategory::Utility),
        ("BinauralConchaReflectionSpatializer", DspNodeCategory::SpatialSurround),
        ("AnalogBucketBrigadeChorusVibrato", DspNodeCategory::TimeSpace),
        ("StochasticChaoticJitterSynthesizer", DspNodeCategory::Oscillator),
    ];

    for (name, expected_cat) in tier149_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("hyperdimensionalquaternionoscillator"), Some("HyperdimensionalQuaternionOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("quaternionoscillator"), Some("HyperdimensionalQuaternionOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("resonanthelmholtzvocaltractcavity"), Some("ResonantHelmholtzVocalTractCavity"));
    assert_eq!(DspNodeRegistry::normalize_type_name("helmholtzvocaltract"), Some("ResonantHelmholtzVocalTractCavity"));
    assert_eq!(DspNodeRegistry::normalize_type_name("adaptivespectralsubtractdenoiser"), Some("AdaptiveSpectralSubtractDeNoiser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralsubtractdenoiser"), Some("AdaptiveSpectralSubtractDeNoiser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlineartapesaturationhead"), Some("NonlinearTapeSaturationHead"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapesaturationhead"), Some("NonlinearTapeSaturationHead"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicdistancecuesbinauralizer"), Some("AmbisonicDistanceCuesBinauralizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicbinauralizer"), Some("AmbisonicDistanceCuesBinauralizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("morphingstatevariableladderfilter"), Some("MorphingStateVariableLadderFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("morphingladderfilter"), Some("MorphingStateVariableLadderFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicspectralcompressordeesser"), Some("DynamicSpectralCompressorDeEsser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralcompressordeesser"), Some("DynamicSpectralCompressorDeEsser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("germaniumoctavefuzzdoubler"), Some("GermaniumOctaveFuzzDoubler"));
    assert_eq!(DspNodeRegistry::normalize_type_name("germaniumoctavefuzz"), Some("GermaniumOctaveFuzzDoubler"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phasealignedstereogranulardelay"), Some("PhaseAlignedStereoGranularDelay"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereogranulardelay"), Some("PhaseAlignedStereoGranularDelay"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralhumandharmonicsdeclicker"), Some("NeuralHumAndHarmonicsDeclicker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralhumdeclicker"), Some("NeuralHumAndHarmonicsDeclicker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticspruceclassicalguitarbody"), Some("AcousticSpruceClassicalGuitarBody"));
    assert_eq!(DspNodeRegistry::normalize_type_name("classicalguitarbody"), Some("AcousticSpruceClassicalGuitarBody"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rotarydualhorndopplermodulator"), Some("RotaryDualHornDopplerModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dopplerrotaryspeaker"), Some("RotaryDualHornDopplerModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandtruepeakmasterlimiter"), Some("MultibandTruePeakMasterLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("truepeakmasterlimiter"), Some("MultibandTruePeakMasterLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicbassreinforcementexciter"), Some("SubharmonicBassReinforcementExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bassreinforcementexciter"), Some("SubharmonicBassReinforcementExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("polyphonicpulsarcloudsynthesizer"), Some("PolyphonicPulsarCloudSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pulsarcloudsynthesizer"), Some("PolyphonicPulsarCloudSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicspectraltransientexciter"), Some("DynamicSpectralTransientExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectraltransientexciter"), Some("DynamicSpectralTransientExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("asymmetrictriodevacuumtubepreamp"), Some("AsymmetricTriodeVacuumTubePreamp"));
    assert_eq!(DspNodeRegistry::normalize_type_name("triodepreamp12ax7"), Some("AsymmetricTriodeVacuumTubePreamp"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multichannelspeakercalibrationmatrix"), Some("MultichannelSpeakerCalibrationMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multichannelcalibrationmatrix"), Some("MultichannelSpeakerCalibrationMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralconchareflectionspatializer"), Some("BinauralConchaReflectionSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("conchaspatializer"), Some("BinauralConchaReflectionSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogbucketbrigadechorusvibrato"), Some("AnalogBucketBrigadeChorusVibrato"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bbdchorusvibrato"), Some("AnalogBucketBrigadeChorusVibrato"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stochasticchaoticjittersynthesizer"), Some("StochasticChaoticJitterSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chaoticjittersynthesizer"), Some("StochasticChaoticJitterSynthesizer"));
}

#[test]
fn test_tier150_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1760, "Inventory must contain at least 1760 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1760, "Registry list_all must be >= 1760, found {}", registry.list_all().len());

    let tier150_nodes = [
        ("RelativisticDopplerLorentzTransform", DspNodeCategory::SpatialSurround),
        ("QuantumEntanglementPhaseVocoder", DspNodeCategory::SpectralResynthesis),
        ("CavitationBubbleCollapseExciter", DspNodeCategory::Oscillator),
        ("NonlinearOptocouplerOpticalCompressor", DspNodeCategory::DynamicsMaster),
        ("OrthogonalFrequencyWaveguideLattice", DspNodeCategory::TimeSpace),
        ("AcousticSnareDrumWireSnares", DspNodeCategory::AcousticPhysicalModel),
        ("AdaptiveKalmanPitchTrackingFilter", DspNodeCategory::Modulation),
        ("FerrofluidMagneticViscosityAbsorber", DspNodeCategory::FilterEq),
        ("TapeHeadAzimuthSkewCorrelator", DspNodeCategory::DistortionSaturation),
        ("MicrotonalHarmonicLatticeOscillator", DspNodeCategory::Oscillator),
        ("BiometricPupillometricEmotionMapper", DspNodeCategory::NeuralAi),
        ("ConcertHarpPedalMechanismMatrix", DspNodeCategory::AcousticPhysicalModel),
        ("MultichannelSpeakerPhaseAlignmentUtility", DspNodeCategory::Utility),
        ("PsychoacousticBarkScaleSubBassSynthesizer", DspNodeCategory::Oscillator),
        ("NonlinearDiodeLadderStereoFilter", DspNodeCategory::FilterEq),
        ("AsynchronousGranularCloudSaturator", DspNodeCategory::SamplerSlicer),
        ("RotarySpeakerAcousticDeflector", DspNodeCategory::Modulation),
        ("MultibandMidSideMasteringCompressor", DspNodeCategory::DynamicsMaster),
        ("BinauralPinnaDiffractionSpatializer", DspNodeCategory::SpatialSurround),
        ("DualTriodeTubeSaturationClipper", DspNodeCategory::DistortionSaturation),
        ("ChaoticStrangeAttractorSynthesizer", DspNodeCategory::Oscillator),
    ];

    for (name, expected_cat) in tier150_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("relativisticdopplerlorentztransform"), Some("RelativisticDopplerLorentzTransform"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lorentztransformspatializer"), Some("RelativisticDopplerLorentzTransform"));
    assert_eq!(DspNodeRegistry::normalize_type_name("quantumentanglementphasevocoder"), Some("QuantumEntanglementPhaseVocoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("entangledphasevocoder"), Some("QuantumEntanglementPhaseVocoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cavitationbubblecollapseexciter"), Some("CavitationBubbleCollapseExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cavitationbubbleexciter"), Some("CavitationBubbleCollapseExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearoptocoupleropticalcompressor"), Some("NonlinearOptocouplerOpticalCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("optocouplercompressor"), Some("NonlinearOptocouplerOpticalCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("orthogonalfrequencywaveguidelattice"), Some("OrthogonalFrequencyWaveguideLattice"));
    assert_eq!(DspNodeRegistry::normalize_type_name("waveguidelatticereverb"), Some("OrthogonalFrequencyWaveguideLattice"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticsnaredrumwiresnares"), Some("AcousticSnareDrumWireSnares"));
    assert_eq!(DspNodeRegistry::normalize_type_name("snarewiresnares"), Some("AcousticSnareDrumWireSnares"));
    assert_eq!(DspNodeRegistry::normalize_type_name("adaptivekalmanpitchtrackingfilter"), Some("AdaptiveKalmanPitchTrackingFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("kalmanpitchtracker"), Some("AdaptiveKalmanPitchTrackingFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ferrofluidmagneticviscosityabsorber"), Some("FerrofluidMagneticViscosityAbsorber"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ferrofluidfilter"), Some("FerrofluidMagneticViscosityAbsorber"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapeheadazimuthskewcorrelator"), Some("TapeHeadAzimuthSkewCorrelator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapeazimuthskew"), Some("TapeHeadAzimuthSkewCorrelator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("microtonalharmoniclatticeoscillator"), Some("MicrotonalHarmonicLatticeOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("justintonationlattice"), Some("MicrotonalHarmonicLatticeOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("biometricpupillometricemotionmapper"), Some("BiometricPupillometricEmotionMapper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("biometricemotionmapper"), Some("BiometricPupillometricEmotionMapper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("concertharppedalmechanismmatrix"), Some("ConcertHarpPedalMechanismMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harppedalmechanism"), Some("ConcertHarpPedalMechanismMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multichannelspeakerphasealignmentutility"), Some("MultichannelSpeakerPhaseAlignmentUtility"));
    assert_eq!(DspNodeRegistry::normalize_type_name("speakerphasealignmentutility"), Some("MultichannelSpeakerPhaseAlignmentUtility"));
    assert_eq!(DspNodeRegistry::normalize_type_name("psychoacousticbarkscalesubbasssynthesizer"), Some("PsychoacousticBarkScaleSubBassSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("barkscalesubbass"), Some("PsychoacousticBarkScaleSubBassSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlineardiodeladderstereofilter"), Some("NonlinearDiodeLadderStereoFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("emsdiodeladderfilter"), Some("NonlinearDiodeLadderStereoFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("asynchronousgranularcloudsaturator"), Some("AsynchronousGranularCloudSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granularcloudsaturator"), Some("AsynchronousGranularCloudSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rotaryspeakeracousticdeflector"), Some("RotarySpeakerAcousticDeflector"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lesliedeflector"), Some("RotarySpeakerAcousticDeflector"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandmidsidemasteringcompressor"), Some("MultibandMidSideMasteringCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midsidemasteringcompressor"), Some("MultibandMidSideMasteringCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralpinnadiffractionspatializer"), Some("BinauralPinnaDiffractionSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pinnaspatializer"), Some("BinauralPinnaDiffractionSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dualtriodetubesaturationclipper"), Some("DualTriodeTubeSaturationClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dualtriodeclipper"), Some("DualTriodeTubeSaturationClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chaoticstrangeattractorsynthesizer"), Some("ChaoticStrangeAttractorSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("strangeattractorsynthesizer"), Some("ChaoticStrangeAttractorSynthesizer"));
}

#[test]
fn test_tier151_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1781, "Inventory must contain at least 1781 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1781, "Registry list_all must be >= 1781, found {}", registry.list_all().len());

    let tier151_nodes = [
        ("AeroacousticVortexSheddingOscillator", DspNodeCategory::AcousticPhysicalModel),
        ("QuantumAnnealingHarmonicOptimizer", DspNodeCategory::NeuralAi),
        ("AnalogTriodePentodePushPullOutput", DspNodeCategory::DistortionSaturation),
        ("BinauralNearFieldAcousticScattering", DspNodeCategory::SpatialSurround),
        ("DynamicSubharmonicResonanceExciter", DspNodeCategory::Oscillator),
        ("MultibandTransientKneeExpander", DspNodeCategory::DynamicsMaster),
        ("WaveguidePlateSpringDispersionReverb", DspNodeCategory::TimeSpace),
        ("AdaptiveFormantMorphingResonator", DspNodeCategory::FilterEq),
        ("GranularSpectralGlitchDeconstruct", DspNodeCategory::SamplerSlicer),
        ("HarmonicCombModulatedChorus", DspNodeCategory::Modulation),
        ("AcousticBassClarinetWoodwindModel", DspNodeCategory::AcousticPhysicalModel),
        ("NeuralPerceptualMaskingDenoise", DspNodeCategory::NeuralAi),
        ("AnalogStereoTapeWowFlutterSimulator", DspNodeCategory::TimeSpace),
        ("HyperbolicWaveshaperHarmonicSaturator", DspNodeCategory::DistortionSaturation),
        ("AmbisonicBFormatDopplerSpatialPanner", DspNodeCategory::SpatialSurround),
        ("SubharmonicSubwooferCrossoverAlignment", DspNodeCategory::Utility),
        ("AsynchronousGranularWavetableOscillator", DspNodeCategory::Oscillator),
        ("ResonantCapacitorSwitchedLadderFilter", DspNodeCategory::FilterEq),
        ("DualStageOpticalVactrolLimiter", DspNodeCategory::DynamicsMaster),
        ("RotaryDualDrumDopplerSpeaker", DspNodeCategory::Modulation),
        ("StochasticNoiseDrivenResonanceExciter", DspNodeCategory::DistortionSaturation),
    ];

    for (name, expected_cat) in tier151_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("aeroacousticvortexsheddingoscillator"), Some("AeroacousticVortexSheddingOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vortexsheddingoscillator"), Some("AeroacousticVortexSheddingOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("quantumannealingharmonicoptimizer"), Some("QuantumAnnealingHarmonicOptimizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("quantumannealingoptimizer"), Some("QuantumAnnealingHarmonicOptimizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogtriodepentodepushpulloutput"), Some("AnalogTriodePentodePushPullOutput"));
    assert_eq!(DspNodeRegistry::normalize_type_name("triodepentodepushpull"), Some("AnalogTriodePentodePushPullOutput"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralnearfieldacousticscattering"), Some("BinauralNearFieldAcousticScattering"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nearfieldacousticscattering"), Some("BinauralNearFieldAcousticScattering"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicsubharmonicresonanceexciter"), Some("DynamicSubharmonicResonanceExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicresonanceexciter"), Some("DynamicSubharmonicResonanceExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandtransientkneeexpander"), Some("MultibandTransientKneeExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transientkneeexpander"), Some("MultibandTransientKneeExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("waveguideplatespringdispersionreverb"), Some("WaveguidePlateSpringDispersionReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("platespringdispersionreverb"), Some("WaveguidePlateSpringDispersionReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("adaptiveformantmorphingresonator"), Some("AdaptiveFormantMorphingResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("formantmorphingresonator"), Some("AdaptiveFormantMorphingResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granularspectralglitchdeconstruct"), Some("GranularSpectralGlitchDeconstruct"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralglitchdeconstruct"), Some("GranularSpectralGlitchDeconstruct"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harmoniccombmodulatedchorus"), Some("HarmonicCombModulatedChorus"));
    assert_eq!(DspNodeRegistry::normalize_type_name("combmodulatedchorus"), Some("HarmonicCombModulatedChorus"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticbassclarinetwoodwindmodel"), Some("AcousticBassClarinetWoodwindModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bassclarinetwoodwindmodel"), Some("AcousticBassClarinetWoodwindModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralperceptualmaskingdenoise"), Some("NeuralPerceptualMaskingDenoise"));
    assert_eq!(DspNodeRegistry::normalize_type_name("perceptualmaskingdenoise"), Some("NeuralPerceptualMaskingDenoise"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogstereotapewowfluttersimulator"), Some("AnalogStereoTapeWowFlutterSimulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapewowfluttersimulator"), Some("AnalogStereoTapeWowFlutterSimulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hyperbolicwaveshaperharmonicsaturator"), Some("HyperbolicWaveshaperHarmonicSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hyperbolicwaveshapersaturator"), Some("HyperbolicWaveshaperHarmonicSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicbformatdopplerspatialpanner"), Some("AmbisonicBFormatDopplerSpatialPanner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicdopplerspatialpanner"), Some("AmbisonicBFormatDopplerSpatialPanner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicsubwoofercrossoveralignment"), Some("SubharmonicSubwooferCrossoverAlignment"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subwoofercrossoveralignment"), Some("SubharmonicSubwooferCrossoverAlignment"));
    assert_eq!(DspNodeRegistry::normalize_type_name("asynchronousgranularwavetableoscillator"), Some("AsynchronousGranularWavetableOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granularwavetableoscillator"), Some("AsynchronousGranularWavetableOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("resonantcapacitorswitchedladderfilter"), Some("ResonantCapacitorSwitchedLadderFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("capacitorswitchedladderfilter"), Some("ResonantCapacitorSwitchedLadderFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dualstageopticalvactrollimiter"), Some("DualStageOpticalVactrolLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("opticalvactrollimiter"), Some("DualStageOpticalVactrolLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rotarydualdrumdopplerspeaker"), Some("RotaryDualDrumDopplerSpeaker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dualdrumdopplerspeaker"), Some("RotaryDualDrumDopplerSpeaker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stochasticnoisedrivenresonanceexciter"), Some("StochasticNoiseDrivenResonanceExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("noisedrivenresonanceexciter"), Some("StochasticNoiseDrivenResonanceExciter"));
}

#[test]
fn test_tier152_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1802, "Inventory must contain at least 1802 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1802, "Registry list_all must be >= 1802, found {}", registry.list_all().len());

    let tier152_nodes = [
        ("AcousticConcertFluteAirJetModel", DspNodeCategory::AcousticPhysicalModel),
        ("NeuralLatentTimbreInterpolationAutoencoder", DspNodeCategory::NeuralAi),
        ("GermaniumDiodeAsymmetricClipper", DspNodeCategory::DistortionSaturation),
        ("SphericalHarmonicEigenmikeBeamformer", DspNodeCategory::SpatialSurround),
        ("AdditiveHyperbolicPartialSynthesizer", DspNodeCategory::Oscillator),
        ("MultibandUpwardDownwardDynamicExpander", DspNodeCategory::DynamicsMaster),
        ("NonlinearFeedbackDelayNetworkReverb", DspNodeCategory::TimeSpace),
        ("MorphingEllipticCauerLadderFilter", DspNodeCategory::FilterEq),
        ("AsynchronousSpectralStutterBuffer", DspNodeCategory::SamplerSlicer),
        ("QuadratureChaoticLfoModulator", DspNodeCategory::Modulation),
        ("AcousticClassicalNylonGuitarBody", DspNodeCategory::AcousticPhysicalModel),
        ("NeuralDifferentiableIirEqualizer", DspNodeCategory::NeuralAi),
        ("MultiTapMagneticDrumEchoSimulator", DspNodeCategory::TimeSpace),
        ("SaturatingInductorTransformerHysteresis", DspNodeCategory::DistortionSaturation),
        ("BinauralRaytracedEarlyReflectionSpatializer", DspNodeCategory::SpatialSurround),
        ("StereoCorrelationPhaseVectorScopeUtility", DspNodeCategory::Utility),
        ("PhaseDistortionResonantCasioOscillator", DspNodeCategory::Oscillator),
        ("DualPeakFormantVowelBiquadFilter", DspNodeCategory::FilterEq),
        ("MasterStereoVariMuLimiter", DspNodeCategory::DynamicsMaster),
        ("BucketBrigadeAnalogFlangerModulator", DspNodeCategory::Modulation),
        ("ParametricWavefolderSymmetricHarmonizer", DspNodeCategory::DistortionSaturation),
    ];

    for (name, expected_cat) in tier152_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticconcertfluteairjetmodel"), Some("AcousticConcertFluteAirJetModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("concertfluteairjetmodel"), Some("AcousticConcertFluteAirJetModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neurallatenttimbreinterpolationautoencoder"), Some("NeuralLatentTimbreInterpolationAutoencoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("latenttimbreautoencoder"), Some("NeuralLatentTimbreInterpolationAutoencoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("germaniumdiodeasymmetricclipper"), Some("GermaniumDiodeAsymmetricClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("asymmetricdiodeclipper"), Some("GermaniumDiodeAsymmetricClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sphericalharmoniceigenmikebeamformer"), Some("SphericalHarmonicEigenmikeBeamformer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("eigenmikebeamformer"), Some("SphericalHarmonicEigenmikeBeamformer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("additivehyperbolicpartialsynthesizer"), Some("AdditiveHyperbolicPartialSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hyperbolicpartialsynthesizer"), Some("AdditiveHyperbolicPartialSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandupwarddownwarddynamicexpander"), Some("MultibandUpwardDownwardDynamicExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("upwarddownwardexpander"), Some("MultibandUpwardDownwardDynamicExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearfeedbackdelaynetworkreverb"), Some("NonlinearFeedbackDelayNetworkReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("householderfdnreverb"), Some("NonlinearFeedbackDelayNetworkReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("morphingellipticcauerladderfilter"), Some("MorphingEllipticCauerLadderFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ellipticladderfilter"), Some("MorphingEllipticCauerLadderFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("asynchronousspectralstutterbuffer"), Some("AsynchronousSpectralStutterBuffer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralstutterbuffer"), Some("AsynchronousSpectralStutterBuffer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("quadraturechaoticlfomodulator"), Some("QuadratureChaoticLfoModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chaoticlfomodulator"), Some("QuadratureChaoticLfoModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticclassicalnylonguitarbody"), Some("AcousticClassicalNylonGuitarBody"));
    assert_eq!(DspNodeRegistry::normalize_type_name("classicalnylonguitarbody"), Some("AcousticClassicalNylonGuitarBody"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraldifferentiableiirequalizer"), Some("NeuralDifferentiableIirEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("differentiableiirequalizer"), Some("NeuralDifferentiableIirEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multitapmagneticdrumechosimulator"), Some("MultiTapMagneticDrumEchoSimulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("magneticdrumecho"), Some("MultiTapMagneticDrumEchoSimulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("saturatinginductortransformerhysteresis"), Some("SaturatingInductorTransformerHysteresis"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transformerhysteresis"), Some("SaturatingInductorTransformerHysteresis"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralraytracedearlyreflectionspatializer"), Some("BinauralRaytracedEarlyReflectionSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("raytracedreflectionspatializer"), Some("BinauralRaytracedEarlyReflectionSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereocorrelationphasevectorscopeutility"), Some("StereoCorrelationPhaseVectorScopeUtility"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vectorscopeutility"), Some("StereoCorrelationPhaseVectorScopeUtility"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phasedistortionresonantcasiooscillator"), Some("PhaseDistortionResonantCasioOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("casioresonantoscillator"), Some("PhaseDistortionResonantCasioOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dualpeakformantvowelbiquadfilter"), Some("DualPeakFormantVowelBiquadFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("formantvowelbiquadfilter"), Some("DualPeakFormantVowelBiquadFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masterstereovarimulimiter"), Some("MasterStereoVariMuLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereovarimulimiter"), Some("MasterStereoVariMuLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bucketbrigadeanalogflangermodulator"), Some("BucketBrigadeAnalogFlangerModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bbdflangermodulator"), Some("BucketBrigadeAnalogFlangerModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("parametricwavefoldersymmetricharmonizer"), Some("ParametricWavefolderSymmetricHarmonizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wavefoldersymmetricharmonizer"), Some("ParametricWavefolderSymmetricHarmonizer"));
}

#[test]
fn test_tier153_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1823, "Inventory must contain at least 1823 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1823, "Registry list_all must be >= 1823, found {}", registry.list_all().len());

    let tier153_nodes = [
        ("AeroacousticWhistleVortexResonator", DspNodeCategory::AcousticPhysicalModel),
        ("NeuralPerceptualSpectralEnhancer", DspNodeCategory::NeuralAi),
        ("SaturatingBjtTransistorDifferentialPair", DspNodeCategory::DistortionSaturation),
        ("AmbisonicRadialDistanceFilterBinaural", DspNodeCategory::SpatialSurround),
        ("FractalIteratedFunctionNoiseSynthesizer", DspNodeCategory::Oscillator),
        ("ParallelMultibandTransientMasterLimiter", DspNodeCategory::DynamicsMaster),
        ("AcousticCoupledPlateSpringChamber", DspNodeCategory::TimeSpace),
        ("SpectralFormantMorphingVowelMatrix", DspNodeCategory::FilterEq),
        ("GranularAsynchronousReverseSlicer", DspNodeCategory::SamplerSlicer),
        ("HarmonicResonanceEnvelopeFollower", DspNodeCategory::Modulation),
        ("AcousticDoubleBassSpruceBody", DspNodeCategory::AcousticPhysicalModel),
        ("NeuralHarmonicExciterAirRestorer", DspNodeCategory::NeuralAi),
        ("MultiStageBiquadPhaserModulator", DspNodeCategory::Modulation),
        ("MagneticTapeHeadAzimuthDemagnetizer", DspNodeCategory::TimeSpace),
        ("DualDiodeBridgeCompressorLimiter", DspNodeCategory::DynamicsMaster),
        ("AmbisonicSphericalMicrophonePanner", DspNodeCategory::SpatialSurround),
        ("ParametricGoniometerPhaseCorrelator", DspNodeCategory::Utility),
        ("PneumaticPipeOrganFluteRank", DspNodeCategory::AcousticPhysicalModel),
        ("MultibandSpectralDeEsserDynamic", DspNodeCategory::FilterEq),
        ("SubharmonicBassSynthesizerSubGenerator", DspNodeCategory::Oscillator),
        ("FeedbackTapeLoopEchoFlanger", DspNodeCategory::TimeSpace),
    ];

    for (name, expected_cat) in tier153_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("aeroacousticwhistlevortexresonator"), Some("AeroacousticWhistleVortexResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("whistlevortexresonator"), Some("AeroacousticWhistleVortexResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralperceptualspectralenhancer"), Some("NeuralPerceptualSpectralEnhancer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("perceptualspectralenhancer"), Some("NeuralPerceptualSpectralEnhancer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("saturatingbjttransistordifferentialpair"), Some("SaturatingBjtTransistorDifferentialPair"));
    assert_eq!(DspNodeRegistry::normalize_type_name("differentialpairsaturator"), Some("SaturatingBjtTransistorDifferentialPair"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicradialdistancefilterbinaural"), Some("AmbisonicRadialDistanceFilterBinaural"));
    assert_eq!(DspNodeRegistry::normalize_type_name("radialdistancefilter"), Some("AmbisonicRadialDistanceFilterBinaural"));
    assert_eq!(DspNodeRegistry::normalize_type_name("fractaliteratedfunctionnoisesynthesizer"), Some("FractalIteratedFunctionNoiseSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ifsfractalsynth"), Some("FractalIteratedFunctionNoiseSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("parallelmultibandtransientmasterlimiter"), Some("ParallelMultibandTransientMasterLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transientmasterlimiter"), Some("ParallelMultibandTransientMasterLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticcoupledplatespringchamber"), Some("AcousticCoupledPlateSpringChamber"));
    assert_eq!(DspNodeRegistry::normalize_type_name("platespringreverb"), Some("AcousticCoupledPlateSpringChamber"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralformantmorphingvowelmatrix"), Some("SpectralFormantMorphingVowelMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vowelmatrixfilter"), Some("SpectralFormantMorphingVowelMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granularasynchronousreverseslicer"), Some("GranularAsynchronousReverseSlicer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granularreverseslicer"), Some("GranularAsynchronousReverseSlicer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harmonicresonanceenvelopefollower"), Some("HarmonicResonanceEnvelopeFollower"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicenvelopefollower"), Some("HarmonicResonanceEnvelopeFollower"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticdoublebasssprucebody"), Some("AcousticDoubleBassSpruceBody"));
    assert_eq!(DspNodeRegistry::normalize_type_name("uprightbassbody"), Some("AcousticDoubleBassSpruceBody"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralharmonicexciterairrestorer"), Some("NeuralHarmonicExciterAirRestorer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraltubeexciter"), Some("NeuralHarmonicExciterAirRestorer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multistagebiquadphasermodulator"), Some("MultiStageBiquadPhaserModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("opticalbiquadphaser"), Some("MultiStageBiquadPhaserModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("magnetictapeheadazimuthdemagnetizer"), Some("MagneticTapeHeadAzimuthDemagnetizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapeazimuthsimulator"), Some("MagneticTapeHeadAzimuthDemagnetizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dualdiodebridgecompressorlimiter"), Some("DualDiodeBridgeCompressorLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("diodebridgecompressor"), Some("DualDiodeBridgeCompressorLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicsphericalmicrophonepanner"), Some("AmbisonicSphericalMicrophonePanner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spherical3dpanner"), Some("AmbisonicSphericalMicrophonePanner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("parametricgoniometerphasecorrelator"), Some("ParametricGoniometerPhaseCorrelator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vectorscopephasecorrelator"), Some("ParametricGoniometerPhaseCorrelator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pneumaticpipeorganfluterank"), Some("PneumaticPipeOrganFluteRank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("organfluterank"), Some("PneumaticPipeOrganFluteRank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandspectraldeesserdynamic"), Some("MultibandSpectralDeEsserDynamic"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandspectraldeesser"), Some("MultibandSpectralDeEsserDynamic"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicbasssynthesizersubgenerator"), Some("SubharmonicBassSynthesizerSubGenerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicgenerator"), Some("SubharmonicBassSynthesizerSubGenerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("feedbacktapeloopechoflanger"), Some("FeedbackTapeLoopEchoFlanger"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapeloopechoflanger"), Some("FeedbackTapeLoopEchoFlanger"));
}

#[test]
fn test_tier154_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1844, "Inventory must contain at least 1844 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1844, "Registry list_all must be >= 1844, found {}", registry.list_all().len());

    let tier154_nodes = [
        ("AcousticGrandMarimbaRosewoodBar", DspNodeCategory::AcousticPhysicalModel),
        ("NeuralSpectralEnvelopeMorpher", DspNodeCategory::NeuralAi),
        ("DiscreteJfetPreampHarmonicSaturator", DspNodeCategory::DistortionSaturation),
        ("TransauralAcousticDipoleSpatializer", DspNodeCategory::SpatialSurround),
        ("SuperformulaChaoticGeometryOscillator", DspNodeCategory::Oscillator),
        ("MultibandMasteringLinearPhaseLimiter", DspNodeCategory::DynamicsMaster),
        ("BesselWaveguideCylinderAcousticChamber", DspNodeCategory::TimeSpace),
        ("MorphingStateVariableLadderCombFilter", DspNodeCategory::FilterEq),
        ("AsynchronousGranularTimeStretchWarper", DspNodeCategory::SamplerSlicer),
        ("LogarithmicBesselFilterEnvelopeFollower", DspNodeCategory::Modulation),
        ("AcousticSteelStringAcousticGuitarTop", DspNodeCategory::AcousticPhysicalModel),
        ("NeuralPerceptualTransientEnhancer", DspNodeCategory::NeuralAi),
        ("StereoTapeHeadGapLossEqualizer", DspNodeCategory::TimeSpace),
        ("AsymmetricClippingDiodeShaper", DspNodeCategory::DistortionSaturation),
        ("AmbisonicDistanceAirAbsorptionFilter", DspNodeCategory::SpatialSurround),
        ("MasteringTruePeakDitherNoiseShaper", DspNodeCategory::Utility),
        ("AdditivePartialsResonatorBankOscillator", DspNodeCategory::Oscillator),
        ("DualSvfMorphingResonanceEqualizer", DspNodeCategory::FilterEq),
        ("OpticalVactrolPeakMasterCompressor", DspNodeCategory::DynamicsMaster),
        ("DualRotorLeslieDopplerSpeaker", DspNodeCategory::Modulation),
        ("ParametricChebyshevHarmonicFolder", DspNodeCategory::DistortionSaturation),
    ];

    for (name, expected_cat) in tier154_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticgrandmarimbarosewoodbar"), Some("AcousticGrandMarimbaRosewoodBar"));
    assert_eq!(DspNodeRegistry::normalize_type_name("grandmarimbarosewoodbar"), Some("AcousticGrandMarimbaRosewoodBar"));
    assert_eq!(DspNodeRegistry::normalize_type_name("marimbarosewoodbar"), Some("AcousticGrandMarimbaRosewoodBar"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralspectralenvelopemorpher"), Some("NeuralSpectralEnvelopeMorpher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralenvelopemorpher"), Some("NeuralSpectralEnvelopeMorpher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralformantmorpher"), Some("NeuralSpectralEnvelopeMorpher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("discretejfetpreampharmonicsaturator"), Some("DiscreteJfetPreampHarmonicSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("jfetpreampharmonicsaturator"), Some("DiscreteJfetPreampHarmonicSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("jfetpreampsaturator"), Some("DiscreteJfetPreampHarmonicSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transauralacousticdipolespatializer"), Some("TransauralAcousticDipoleSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticdipolespatializer"), Some("TransauralAcousticDipoleSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dipolespatializer"), Some("TransauralAcousticDipoleSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("superformulachaoticgeometryoscillator"), Some("SuperformulaChaoticGeometryOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chaoticgeometryoscillator"), Some("SuperformulaChaoticGeometryOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("superformulaoscillator"), Some("SuperformulaChaoticGeometryOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandmasteringlinearphaselimiter"), Some("MultibandMasteringLinearPhaseLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringlinearphaselimiter"), Some("MultibandMasteringLinearPhaseLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("linearphaselimiting"), Some("MultibandMasteringLinearPhaseLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("besselwaveguidecylinderacousticchamber"), Some("BesselWaveguideCylinderAcousticChamber"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cylinderacousticchamber"), Some("BesselWaveguideCylinderAcousticChamber"));
    assert_eq!(DspNodeRegistry::normalize_type_name("besselwaveguidereverb"), Some("BesselWaveguideCylinderAcousticChamber"));
    assert_eq!(DspNodeRegistry::normalize_type_name("morphingstatevariableladdercombfilter"), Some("MorphingStateVariableLadderCombFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("svfladdercombfilter"), Some("MorphingStateVariableLadderCombFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("svfcombfilter"), Some("MorphingStateVariableLadderCombFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("asynchronousgranulartimestretchwarper"), Some("AsynchronousGranularTimeStretchWarper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granulartimestretchwarper"), Some("AsynchronousGranularTimeStretchWarper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("asyncgranulartimestretch"), Some("AsynchronousGranularTimeStretchWarper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("logarithmicbesselfilterenvelopefollower"), Some("LogarithmicBesselFilterEnvelopeFollower"));
    assert_eq!(DspNodeRegistry::normalize_type_name("besselfilterenvelopefollower"), Some("LogarithmicBesselFilterEnvelopeFollower"));
    assert_eq!(DspNodeRegistry::normalize_type_name("besselenvelopefollower"), Some("LogarithmicBesselFilterEnvelopeFollower"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticsteelstringacousticguitartop"), Some("AcousticSteelStringAcousticGuitarTop"));
    assert_eq!(DspNodeRegistry::normalize_type_name("steelstringacousticguitartop"), Some("AcousticSteelStringAcousticGuitarTop"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dreadnoughtguitartop"), Some("AcousticSteelStringAcousticGuitarTop"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralperceptualtransientenhancer"), Some("NeuralPerceptualTransientEnhancer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("perceptualtransientenhancer"), Some("NeuralPerceptualTransientEnhancer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraltransientenhancer"), Some("NeuralPerceptualTransientEnhancer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereotapeheadgaplossequalizer"), Some("StereoTapeHeadGapLossEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapeheadgaplossequalizer"), Some("StereoTapeHeadGapLossEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapeheadgaploss"), Some("StereoTapeHeadGapLossEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("asymmetricclippingdiodeshaper"), Some("AsymmetricClippingDiodeShaper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clippingdiodeshaper"), Some("AsymmetricClippingDiodeShaper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("asymmetricdiodeshaper"), Some("AsymmetricClippingDiodeShaper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicdistanceairabsorptionfilter"), Some("AmbisonicDistanceAirAbsorptionFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("distanceairabsorptionfilter"), Some("AmbisonicDistanceAirAbsorptionFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("airabsorptionfilter"), Some("AmbisonicDistanceAirAbsorptionFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringtruepeakdithernoiseshaper"), Some("MasteringTruePeakDitherNoiseShaper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("truepeakdithernoiseshaper"), Some("MasteringTruePeakDitherNoiseShaper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("truepeaknoiseshaper"), Some("MasteringTruePeakDitherNoiseShaper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("additivepartialsresonatorbankoscillator"), Some("AdditivePartialsResonatorBankOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("partialsresonatorbankoscillator"), Some("AdditivePartialsResonatorBankOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("additivepartialbank"), Some("AdditivePartialsResonatorBankOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dualsvfmorphingresonanceequalizer"), Some("DualSvfMorphingResonanceEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("svfmorphingresonanceequalizer"), Some("DualSvfMorphingResonanceEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dualsvfequalizer"), Some("DualSvfMorphingResonanceEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("opticalvactrolpeakmastercompressor"), Some("OpticalVactrolPeakMasterCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vactrolpeakmastercompressor"), Some("OpticalVactrolPeakMasterCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vactrolmastercompressor"), Some("OpticalVactrolPeakMasterCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dualrotorlesliedopplerspeaker"), Some("DualRotorLeslieDopplerSpeaker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lesliedopplerspeaker"), Some("DualRotorLeslieDopplerSpeaker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rotarylesliespeaker"), Some("DualRotorLeslieDopplerSpeaker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("parametricchebyshevharmonicfolder"), Some("ParametricChebyshevHarmonicFolder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chebyshevharmonicfolder"), Some("ParametricChebyshevHarmonicFolder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chebyshevwavefolder"), Some("ParametricChebyshevHarmonicFolder"));
}

#[test]
fn test_tier155_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1865, "Inventory must contain at least 1865 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1865, "Registry list_all must be >= 1865, found {}", registry.list_all().len());

    let tier155_nodes = [
        ("AcousticConcertBassoonBocalDoubleReed", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticSteelStringDobroResonatorCone", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticNyckelharpaUnderstringDroneResonator", DspNodeCategory::AcousticPhysicalModel),
        ("NeuralSpectralHarmonicRestorer", DspNodeCategory::NeuralAi),
        ("NeuralZeroPhaseTransientRestorer", DspNodeCategory::NeuralAi),
        ("DiscreteTriodeCathodeFollowerSaturator", DspNodeCategory::DistortionSaturation),
        ("TransformerCoreMagneticHysteresisSaturator", DspNodeCategory::DistortionSaturation),
        ("SphericalBinauralPinnaDiffractionSpatializer", DspNodeCategory::SpatialSurround),
        ("AcousticParabolicReflectorSpatializer", DspNodeCategory::SpatialSurround),
        ("RelativisticDopplerChaoticWaveformOscillator", DspNodeCategory::Oscillator),
        ("FractionalPuckettGranularCloudOscillator", DspNodeCategory::Oscillator),
        ("VariableMuDualSidechainMasterCompressor", DspNodeCategory::DynamicsMaster),
        ("DynamicTransientMultiBandPeakClipper", DspNodeCategory::DynamicsMaster),
        ("EllipticalAcousticPlateReverbChamber", DspNodeCategory::TimeSpace),
        ("StereoAnalogBucketBrigadeChorusFlanger", DspNodeCategory::TimeSpace),
        ("PassivePultecInductorProgramEqualizer", DspNodeCategory::FilterEq),
        ("MorphingLadderSallenKeyHybridFilter", DspNodeCategory::FilterEq),
        ("QuadratureSineCosineBesselModulator", DspNodeCategory::Modulation),
        ("MultichannelLufsTruePeakMasterMonitor", DspNodeCategory::Utility),
        ("AcousticCavityAirColumnResonator", DspNodeCategory::AcousticPhysicalModel),
        ("DynamicStereoPhaseCorrelationExpander", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier155_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticconcertbassoonbocaldoublereed"), Some("AcousticConcertBassoonBocalDoubleReed"));
    assert_eq!(DspNodeRegistry::normalize_type_name("concertbassoonbocal"), Some("AcousticConcertBassoonBocalDoubleReed"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bassoonbocalreed"), Some("AcousticConcertBassoonBocalDoubleReed"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticsteelstringdobroresonatorcone"), Some("AcousticSteelStringDobroResonatorCone"));
    assert_eq!(DspNodeRegistry::normalize_type_name("steelstringdobrocone"), Some("AcousticSteelStringDobroResonatorCone"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dobroresonatorcone"), Some("AcousticSteelStringDobroResonatorCone"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticnyckelharpaunderstringdroneresonator"), Some("AcousticNyckelharpaUnderstringDroneResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nyckelharpaunderstrings"), Some("AcousticNyckelharpaUnderstringDroneResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nyckelharparesonator"), Some("AcousticNyckelharpaUnderstringDroneResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralspectralharmonicrestorer"), Some("NeuralSpectralHarmonicRestorer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralharmonicrestorer"), Some("NeuralSpectralHarmonicRestorer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralharmonicrestorer"), Some("NeuralSpectralHarmonicRestorer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralzerophasetransientrestorer"), Some("NeuralZeroPhaseTransientRestorer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("zerophasetransientrestorer"), Some("NeuralZeroPhaseTransientRestorer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraltransientrestorer"), Some("NeuralZeroPhaseTransientRestorer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("discretetriodecathodefollowersaturator"), Some("DiscreteTriodeCathodeFollowerSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("triodecathodefollowersaturator"), Some("DiscreteTriodeCathodeFollowerSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cathodefollowersaturator"), Some("DiscreteTriodeCathodeFollowerSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transformercoremagnetichysteresissaturator"), Some("TransformerCoreMagneticHysteresisSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transformermagnetichysteresis"), Some("TransformerCoreMagneticHysteresisSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hysteresissaturator"), Some("TransformerCoreMagneticHysteresisSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sphericalbinauralpinnadiffractionspatializer"), Some("SphericalBinauralPinnaDiffractionSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sphericalbinauralpinnaspatializer"), Some("SphericalBinauralPinnaDiffractionSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sphericalpinnaspatializer"), Some("SphericalBinauralPinnaDiffractionSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticparabolicreflectorspatializer"), Some("AcousticParabolicReflectorSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("parabolicreflectorspatializer"), Some("AcousticParabolicReflectorSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("parabolicdishspatializer"), Some("AcousticParabolicReflectorSpatializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("relativisticdopplerchaoticwaveformoscillator"), Some("RelativisticDopplerChaoticWaveformOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("relativisticdoppleroscillator"), Some("RelativisticDopplerChaoticWaveformOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lorentzchaoticoscillator"), Some("RelativisticDopplerChaoticWaveformOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("fractionalpuckettgranularcloudoscillator"), Some("FractionalPuckettGranularCloudOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("puckettgranularcloudoscillator"), Some("FractionalPuckettGranularCloudOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("fractionalgranularoscillator"), Some("FractionalPuckettGranularCloudOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("variablemudualsidechainmastercompressor"), Some("VariableMuDualSidechainMasterCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("variablemumastercompressor"), Some("VariableMuDualSidechainMasterCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("variablemucompressor"), Some("VariableMuDualSidechainMasterCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamictransientmultibandpeakclipper"), Some("DynamicTransientMultiBandPeakClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandpeakclipper"), Some("DynamicTransientMultiBandPeakClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicpeakclipper"), Some("DynamicTransientMultiBandPeakClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ellipticalacousticplatereverbchamber"), Some("EllipticalAcousticPlateReverbChamber"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ellipticalplatereverb"), Some("EllipticalAcousticPlateReverbChamber"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ellipticalplatereverbchamber"), Some("EllipticalAcousticPlateReverbChamber"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereoanalogbucketbrigadechorusflanger"), Some("StereoAnalogBucketBrigadeChorusFlanger"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogbucketbrigadechorusflanger"), Some("StereoAnalogBucketBrigadeChorusFlanger"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bbdchorusflanger"), Some("StereoAnalogBucketBrigadeChorusFlanger"));
    assert_eq!(DspNodeRegistry::normalize_type_name("passivepultecinductorprogramequalizer"), Some("PassivePultecInductorProgramEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pultecinductorprogramequalizer"), Some("PassivePultecInductorProgramEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pultecprogrameq"), Some("PassivePultecInductorProgramEqualizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("morphingladdersallenkeyhybridfilter"), Some("MorphingLadderSallenKeyHybridFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("laddersallenkeyhybridfilter"), Some("MorphingLadderSallenKeyHybridFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("laddersallenkeyfilter"), Some("MorphingLadderSallenKeyHybridFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("quadraturesinecosinebesselmodulator"), Some("QuadratureSineCosineBesselModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("quadraturesinecosinemodulator"), Some("QuadratureSineCosineBesselModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("quadraturebesselmodulator"), Some("QuadratureSineCosineBesselModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multichannellufstruepeakmastermonitor"), Some("MultichannelLufsTruePeakMasterMonitor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lufstruepeakmastermonitor"), Some("MultichannelLufsTruePeakMasterMonitor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lufsmonitormaster"), Some("MultichannelLufsTruePeakMasterMonitor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticcavityaircolumnresonator"), Some("AcousticCavityAirColumnResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cavityaircolumnresonator"), Some("AcousticCavityAirColumnResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("aircolumnresonator"), Some("AcousticCavityAirColumnResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicstereophasecorrelationexpander"), Some("DynamicStereoPhaseCorrelationExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereophasecorrelationexpander"), Some("DynamicStereoPhaseCorrelationExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phasecorrelationexpander"), Some("DynamicStereoPhaseCorrelationExpander"));
}

#[test]
fn test_tier156_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1886, "Inventory must contain at least 1886 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1886, "Registry list_all must be >= 1886, found {}", registry.list_all().len());

    let tier156_nodes = [
        ("AcousticBaroqueHarpsichordJackPlectrum", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticConcertGrandTubularChime", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticTurkishOudTearSoundboard", DspNodeCategory::AcousticPhysicalModel),
        ("NeuralSubHarmonicFundamentalSynthesizer", DspNodeCategory::NeuralAi),
        ("NeuralStereoFieldDeCorrelator", DspNodeCategory::NeuralAi),
        ("DiscreteGermaniumDiodeRingModulator", DspNodeCategory::DistortionSaturation),
        ("BipolarJunctionClassABPowerStage", DspNodeCategory::DistortionSaturation),
        ("WfsAcousticCircularArrayRenderer", DspNodeCategory::SpatialSurround),
        ("AmbisonicBinauralEarCanalOcclusion", DspNodeCategory::SpatialSurround),
        ("FractionalChaosDuffingOscillator", DspNodeCategory::Oscillator),
        ("SuperformulaStochasticMorphOscillator", DspNodeCategory::Oscillator),
        ("OpticalVactrolFeedbackMasterLimiter", DspNodeCategory::DynamicsMaster),
        ("MultibandUpwardExpansionTransientSnap", DspNodeCategory::DynamicsMaster),
        ("BesselWaveguideHelicalSpringReverb", DspNodeCategory::TimeSpace),
        ("StereoTapeHeadMagneticAzimuthEcho", DspNodeCategory::TimeSpace),
        ("DualResonantMorphingEllipticFilter", DspNodeCategory::FilterEq),
        ("ParametricStateVariableFormantPeakFilter", DspNodeCategory::FilterEq),
        ("ChaoticStrangeAttractorLfoModulator", DspNodeCategory::Modulation),
        ("MultichannelInterauralTimeDifferenceMonitor", DspNodeCategory::Utility),
        ("AcousticVocalFoldAsymmetricGlottisModel", DspNodeCategory::AcousticPhysicalModel),
        ("MasteringTruePeakNyquistDitherShaper", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier156_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticbaroqueharpsichordjackplectrum"), Some("AcousticBaroqueHarpsichordJackPlectrum"));
    assert_eq!(DspNodeRegistry::normalize_type_name("baroqueharpsichordjack"), Some("AcousticBaroqueHarpsichordJackPlectrum"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harpsichordjackplectrum"), Some("AcousticBaroqueHarpsichordJackPlectrum"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticconcertgrandtubularchime"), Some("AcousticConcertGrandTubularChime"));
    assert_eq!(DspNodeRegistry::normalize_type_name("concertgrandtubularchime"), Some("AcousticConcertGrandTubularChime"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tubularchimebell"), Some("AcousticConcertGrandTubularChime"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticturkishoudtearsoundboard"), Some("AcousticTurkishOudTearSoundboard"));
    assert_eq!(DspNodeRegistry::normalize_type_name("turkishoudsoundboard"), Some("AcousticTurkishOudTearSoundboard"));
    assert_eq!(DspNodeRegistry::normalize_type_name("oudtearsoundboard"), Some("AcousticTurkishOudTearSoundboard"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralsubharmonicfundamentalsynthesizer"), Some("NeuralSubHarmonicFundamentalSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicfundamentalsynthesizer"), Some("NeuralSubHarmonicFundamentalSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralsubharmonicgenerator"), Some("NeuralSubHarmonicFundamentalSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralstereofielddecorrelator"), Some("NeuralStereoFieldDeCorrelator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereofielddecorrelator"), Some("NeuralStereoFieldDeCorrelator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralstereodecorrelator"), Some("NeuralStereoFieldDeCorrelator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("discretegermaniumdioderingmodulator"), Some("DiscreteGermaniumDiodeRingModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("germaniumdioderingmodulator"), Some("DiscreteGermaniumDiodeRingModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("discretegermaniumringmodulator"), Some("DiscreteGermaniumDiodeRingModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bipolarjunctionclassabpowerstage"), Some("BipolarJunctionClassABPowerStage"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bjtclassabpowerstage"), Some("BipolarJunctionClassABPowerStage"));
    assert_eq!(DspNodeRegistry::normalize_type_name("classabpowerampstage"), Some("BipolarJunctionClassABPowerStage"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wfsacousticcirculararrayrenderer"), Some("WfsAcousticCircularArrayRenderer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticcirculararrayrenderer"), Some("WfsAcousticCircularArrayRenderer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wfscirculararrayrenderer"), Some("WfsAcousticCircularArrayRenderer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicbinauralearcanalocclusion"), Some("AmbisonicBinauralEarCanalOcclusion"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralearcanalocclusion"), Some("AmbisonicBinauralEarCanalOcclusion"));
    assert_eq!(DspNodeRegistry::normalize_type_name("earcanalocclusionmodel"), Some("AmbisonicBinauralEarCanalOcclusion"));
    assert_eq!(DspNodeRegistry::normalize_type_name("fractionalchaosduffingoscillator"), Some("FractionalChaosDuffingOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chaosduffingoscillator"), Some("FractionalChaosDuffingOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("fractionalduffingoscillator"), Some("FractionalChaosDuffingOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("superformulastochasticmorphoscillator"), Some("SuperformulaStochasticMorphOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("superformulastochasticmorph"), Some("SuperformulaStochasticMorphOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("gielissuperformulaoscillator"), Some("SuperformulaStochasticMorphOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("opticalvactrolfeedbackmasterlimiter"), Some("OpticalVactrolFeedbackMasterLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vactrolfeedbackmasterlimiter"), Some("OpticalVactrolFeedbackMasterLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("opticalvactrolmasterlimiter"), Some("OpticalVactrolFeedbackMasterLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandupwardexpansiontransientsnap"), Some("MultibandUpwardExpansionTransientSnap"));
    assert_eq!(DspNodeRegistry::normalize_type_name("upwardexpansiontransientsnap"), Some("MultibandUpwardExpansionTransientSnap"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandtransientsnapper"), Some("MultibandUpwardExpansionTransientSnap"));
    assert_eq!(DspNodeRegistry::normalize_type_name("besselwaveguidehelicalspringreverb"), Some("BesselWaveguideHelicalSpringReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("besselwaveguidehelicalspring"), Some("BesselWaveguideHelicalSpringReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("besselhelicalspringreverb"), Some("BesselWaveguideHelicalSpringReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereotapeheadmagneticazimuthecho"), Some("StereoTapeHeadMagneticAzimuthEcho"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapeheadmagneticazimuthecho"), Some("StereoTapeHeadMagneticAzimuthEcho"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereotapeazimuthecho"), Some("StereoTapeHeadMagneticAzimuthEcho"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dualresonantmorphingellipticfilter"), Some("DualResonantMorphingEllipticFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("morphingellipticfilter"), Some("DualResonantMorphingEllipticFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cauerellipticdualresonantfilter"), Some("DualResonantMorphingEllipticFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("parametricstatevariableformantpeakfilter"), Some("ParametricStateVariableFormantPeakFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("statevariableformantpeakfilter"), Some("ParametricStateVariableFormantPeakFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("svfformantpeakfilter"), Some("ParametricStateVariableFormantPeakFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chaoticstrangeattractorlfomodulator"), Some("ChaoticStrangeAttractorLfoModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("strangeattractorlfomodulator"), Some("ChaoticStrangeAttractorLfoModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rosslerlorenzchaoticlfo"), Some("ChaoticStrangeAttractorLfoModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multichannelinterauraltimedifferencemonitor"), Some("MultichannelInterauralTimeDifferenceMonitor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("interauraltimedifferencemonitor"), Some("MultichannelInterauralTimeDifferenceMonitor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("itdildmastermonitor"), Some("MultichannelInterauralTimeDifferenceMonitor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticvocalfoldasymmetricglottismodel"), Some("AcousticVocalFoldAsymmetricGlottisModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vocalfoldasymmetricglottismodel"), Some("AcousticVocalFoldAsymmetricGlottisModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("twomassvocalfoldmodel"), Some("AcousticVocalFoldAsymmetricGlottisModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringtruepeaknyquistdithershaper"), Some("MasteringTruePeakNyquistDitherShaper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("truepeaknyquistdithershaper"), Some("MasteringTruePeakNyquistDitherShaper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ninthordernoiseshaperdither"), Some("MasteringTruePeakNyquistDitherShaper"));
}

#[test]
fn test_tier157_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1907, "Inventory must contain at least 1907 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1907, "Registry list_all must be >= 1907, found {}", registry.list_all().len());

    let tier157_nodes = [
        ("AcousticConcertCelestaSteelBarResonator", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticConcertBassClarinetBoehmRegister", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticFlamencoCajonSnareTensionWire", DspNodeCategory::AcousticPhysicalModel),
        ("NeuralDiffusionLatentTransientSynthesizer", DspNodeCategory::NeuralAi),
        ("NeuralWaveletAcousticDenoisingDenoiser", DspNodeCategory::NeuralAi),
        ("DiscreteJfetCommonSourceOverdriveSaturator", DspNodeCategory::DistortionSaturation),
        ("SaturatingInductiveTransformerDiodeClipper", DspNodeCategory::DistortionSaturation),
        ("AmbisonicSphericalHeadShadowDiffraction", DspNodeCategory::SpatialSurround),
        ("WfsPlanarLinearArrayAcousticSynthesizer", DspNodeCategory::SpatialSurround),
        ("CoupledChaoticVanDerPolNonlinearOscillator", DspNodeCategory::Oscillator),
        ("GranularStochasticPoissonTextureSynthesizer", DspNodeCategory::Oscillator),
        ("ParallelFeedbackFeedforwardOptoCompressor", DspNodeCategory::DynamicsMaster),
        ("MultibandSubHarmonicPunchTransientExpander", DspNodeCategory::DynamicsMaster),
        ("HyperbolicNonEuclideanGeometricReverb", DspNodeCategory::TimeSpace),
        ("StereoAnalogBucketBrigadeMultiTapDelay", DspNodeCategory::TimeSpace),
        ("MorphingButterworthChebyshevHybridFilter", DspNodeCategory::FilterEq),
        ("FormantVocalTractNasalBranchResonator", DspNodeCategory::FilterEq),
        ("StochasticBrownianMotionRandomWalkModulator", DspNodeCategory::Modulation),
        ("MultichannelStereoVectorscopeGoniometerMonitor", DspNodeCategory::Utility),
        ("AcousticTromboneSlideWaveguideResonator", DspNodeCategory::AcousticPhysicalModel),
        ("MasteringZeroLatencyNyquistLinearPhaseFilter", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier157_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticconcertcelestasteelbarresonator"), Some("AcousticConcertCelestaSteelBarResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("concertcelestasteelbar"), Some("AcousticConcertCelestaSteelBarResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("celestasteelbarresonator"), Some("AcousticConcertCelestaSteelBarResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticconcertbassclarinetboehmregister"), Some("AcousticConcertBassClarinetBoehmRegister"));
    assert_eq!(DspNodeRegistry::normalize_type_name("concertbassclarinetregister"), Some("AcousticConcertBassClarinetBoehmRegister"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bassclarinetboehmregister"), Some("AcousticConcertBassClarinetBoehmRegister"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticflamencocajonsnaretensionwire"), Some("AcousticFlamencoCajonSnareTensionWire"));
    assert_eq!(DspNodeRegistry::normalize_type_name("flamencocajonsnare"), Some("AcousticFlamencoCajonSnareTensionWire"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cajonsnaretensionwire"), Some("AcousticFlamencoCajonSnareTensionWire"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraldiffusionlatenttransientsynthesizer"), Some("NeuralDiffusionLatentTransientSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("diffusionlatenttransientsynthesizer"), Some("NeuralDiffusionLatentTransientSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraltransientsynthesizer"), Some("NeuralDiffusionLatentTransientSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralwaveletacousticdenoisingdenoiser"), Some("NeuralWaveletAcousticDenoisingDenoiser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("waveletacousticdenoiser"), Some("NeuralWaveletAcousticDenoisingDenoiser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralwaveletdenoiser"), Some("NeuralWaveletAcousticDenoisingDenoiser"));
    assert_eq!(DspNodeRegistry::normalize_type_name("discretejfetcommonsourceoverdrivesaturator"), Some("DiscreteJfetCommonSourceOverdriveSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("jfetcommonsourceoverdrive"), Some("DiscreteJfetCommonSourceOverdriveSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("discretejfetsaturator"), Some("DiscreteJfetCommonSourceOverdriveSaturator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("saturatinginductivetransformerdiodeclipper"), Some("SaturatingInductiveTransformerDiodeClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("inductivetransformerdiodeclipper"), Some("SaturatingInductiveTransformerDiodeClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transformerdiodesaturator"), Some("SaturatingInductiveTransformerDiodeClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicsphericalheadshadowdiffraction"), Some("AmbisonicSphericalHeadShadowDiffraction"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sphericalheadshadowdiffraction"), Some("AmbisonicSphericalHeadShadowDiffraction"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicheadshadow"), Some("AmbisonicSphericalHeadShadowDiffraction"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wfsplanarlineararrayacousticsynthesizer"), Some("WfsPlanarLinearArrayAcousticSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("planarlineararrayacousticsynthesizer"), Some("WfsPlanarLinearArrayAcousticSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wfslineararraysynthesizer"), Some("WfsPlanarLinearArrayAcousticSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("coupledchaoticvanderpolnonlinearoscillator"), Some("CoupledChaoticVanDerPolNonlinearOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chaoticvanderpolnonlinearoscillator"), Some("CoupledChaoticVanDerPolNonlinearOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vanderpolchaoticoscillator"), Some("CoupledChaoticVanDerPolNonlinearOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granularstochasticpoissontexturesynthesizer"), Some("GranularStochasticPoissonTextureSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stochasticpoissontexturesynthesizer"), Some("GranularStochasticPoissonTextureSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("poissongranularsynthesizer"), Some("GranularStochasticPoissonTextureSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("parallelfeedbackfeedforwardoptocompressor"), Some("ParallelFeedbackFeedforwardOptoCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("feedbackfeedforwardoptocompressor"), Some("ParallelFeedbackFeedforwardOptoCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("paralleloptocompressor"), Some("ParallelFeedbackFeedforwardOptoCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandsubharmonicpunchtransientexpander"), Some("MultibandSubHarmonicPunchTransientExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicpunchtransientexpander"), Some("MultibandSubHarmonicPunchTransientExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicpunchexpander"), Some("MultibandSubHarmonicPunchTransientExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hyperbolicnoneuclideangeometricreverb"), Some("HyperbolicNonEuclideanGeometricReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("noneuclideangeometricreverb"), Some("HyperbolicNonEuclideanGeometricReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hyperbolicgeometricreverb"), Some("HyperbolicNonEuclideanGeometricReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereoanalogbucketbrigademultitapdelay"), Some("StereoAnalogBucketBrigadeMultiTapDelay"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogbucketbrigademultitapdelay"), Some("StereoAnalogBucketBrigadeMultiTapDelay"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereobbdmultitapdelay"), Some("StereoAnalogBucketBrigadeMultiTapDelay"));
    assert_eq!(DspNodeRegistry::normalize_type_name("morphingbutterworthchebyshevhybridfilter"), Some("MorphingButterworthChebyshevHybridFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("butterworthchebyshevhybridfilter"), Some("MorphingButterworthChebyshevHybridFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("butterworthchebyshevfilter"), Some("MorphingButterworthChebyshevHybridFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("formantvocaltractnasalbranchresonator"), Some("FormantVocalTractNasalBranchResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vocaltractnasalbranchresonator"), Some("FormantVocalTractNasalBranchResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nasalbranchformantresonator"), Some("FormantVocalTractNasalBranchResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stochasticbrownianmotionrandomwalkmodulator"), Some("StochasticBrownianMotionRandomWalkModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("brownianmotionrandomwalkmodulator"), Some("StochasticBrownianMotionRandomWalkModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("fbmrandomwalkmodulator"), Some("StochasticBrownianMotionRandomWalkModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multichannelstereovectorscopegoniometermonitor"), Some("MultichannelStereoVectorscopeGoniometerMonitor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereovectorscopegoniometermonitor"), Some("MultichannelStereoVectorscopeGoniometerMonitor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vectorscopegoniometermonitor"), Some("MultichannelStereoVectorscopeGoniometerMonitor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acoustictromboneslidewaveguideresonator"), Some("AcousticTromboneSlideWaveguideResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tromboneslidewaveguideresonator"), Some("AcousticTromboneSlideWaveguideResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tromboneslideresonator"), Some("AcousticTromboneSlideWaveguideResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringzerolatencynyquistlinearphasefilter"), Some("MasteringZeroLatencyNyquistLinearPhaseFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("zerolatencynyquistlinearphasefilter"), Some("MasteringZeroLatencyNyquistLinearPhaseFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nyquistlinearphasefilter"), Some("MasteringZeroLatencyNyquistLinearPhaseFilter"));
}


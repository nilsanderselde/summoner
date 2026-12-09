// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::*;

#[test]
fn test_tier158_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1928, "Inventory must contain at least 1928 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1928, "Registry list_all must be >= 1928, found {}", registry.list_all().len());

    let tier158_nodes = [
        ("AcousticConcertGrandTimpaniBowlResonator", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticVibraphoneMotorizedTremoloButterfly", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticSteelTongueDrumCavityResonator", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticRenaissanceLuteRosewoodRibBowl", DspNodeCategory::AcousticPhysicalModel),
        ("NeuralContinuousNormalizingFlowTimbreMorpher", DspNodeCategory::NeuralAi),
        ("NeuralDifferentiableWavetablePhaseVocoder", DspNodeCategory::NeuralAi),
        ("DiscreteGermaniumTransistorFuzzFaceDrive", DspNodeCategory::DistortionSaturation),
        ("ParametricDiodeClipperSoftSaturation", DspNodeCategory::DistortionSaturation),
        ("AmbisonicSphericalMicrophoneArrayBinauralizer", DspNodeCategory::SpatialSurround),
        ("TransauralStereoDipoleCrosstalkCanceller", DspNodeCategory::SpatialSurround),
        ("HyperchaoticLorentzAttractorSynthesizer", DspNodeCategory::Oscillator),
        ("AdditiveMorphingInharmonicBellGenerator", DspNodeCategory::Oscillator),
        ("MultibandMasteringFeedForwardVcaCompressor", DspNodeCategory::DynamicsMaster),
        ("MidSidePsychoacousticPunchLimiter", DspNodeCategory::DynamicsMaster),
        ("AnalogOpticalSpringTankReverbSimulator", DspNodeCategory::TimeSpace),
        ("DualTapeHeadPingPongEchoMatrix", DspNodeCategory::TimeSpace),
        ("NonlinearMoogTransistorLadder24dbFilter", DspNodeCategory::FilterEq),
        ("MorphingFormantVowelBandpassFilterBank", DspNodeCategory::FilterEq),
        ("ChaoticDuffingOscillatorDoubleWellModulator", DspNodeCategory::Modulation),
        ("MultichannelLoudspeakerRoomCorrectionUtility", DspNodeCategory::Utility),
        ("MasteringPhaseCorrelationGoniometerUtility", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier158_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticconcertgrandtimpanibowlresonator"), Some("AcousticConcertGrandTimpaniBowlResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("concertgrandtimpanibowl"), Some("AcousticConcertGrandTimpaniBowlResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("timpanibowlresonator"), Some("AcousticConcertGrandTimpaniBowlResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticvibraphonemotorizedtremolobutterfly"), Some("AcousticVibraphoneMotorizedTremoloButterfly"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vibraphonemotorizedbutterfly"), Some("AcousticVibraphoneMotorizedTremoloButterfly"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vibraphonetremolobutterfly"), Some("AcousticVibraphoneMotorizedTremoloButterfly"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticsteeltonguedrumcavityresonator"), Some("AcousticSteelTongueDrumCavityResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("steeltonguedrumresonator"), Some("AcousticSteelTongueDrumCavityResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("steeltonguedrum"), Some("AcousticSteelTongueDrumCavityResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticrenaissanceluterosewoodribbowl"), Some("AcousticRenaissanceLuteRosewoodRibBowl"));
    assert_eq!(DspNodeRegistry::normalize_type_name("renaissanceluteribbowl"), Some("AcousticRenaissanceLuteRosewoodRibBowl"));
    assert_eq!(DspNodeRegistry::normalize_type_name("renaissancelute"), Some("AcousticRenaissanceLuteRosewoodRibBowl"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralcontinuousnormalizingflowtimbremorpher"), Some("NeuralContinuousNormalizingFlowTimbreMorpher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("continuousnormalizingflowtimbremorpher"), Some("NeuralContinuousNormalizingFlowTimbreMorpher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraltimbremorpher"), Some("NeuralContinuousNormalizingFlowTimbreMorpher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraldifferentiablewavetablephasevocoder"), Some("NeuralDifferentiableWavetablePhaseVocoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("differentiablewavetablephasevocoder"), Some("NeuralDifferentiableWavetablePhaseVocoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralphasevocoder"), Some("NeuralDifferentiableWavetablePhaseVocoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("discretegermaniumtransistorfuzzfacedrive"), Some("DiscreteGermaniumTransistorFuzzFaceDrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("germaniumtransistorfuzzface"), Some("DiscreteGermaniumTransistorFuzzFaceDrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("germaniumfuzzface"), Some("DiscreteGermaniumTransistorFuzzFaceDrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("parametricdiodeclippersoftsaturation"), Some("ParametricDiodeClipperSoftSaturation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("parametricdiodeclipper"), Some("ParametricDiodeClipperSoftSaturation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("diodesoftsaturation"), Some("ParametricDiodeClipperSoftSaturation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicsphericalmicrophonearraybinauralizer"), Some("AmbisonicSphericalMicrophoneArrayBinauralizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sphericalmicrophonearraybinauralizer"), Some("AmbisonicSphericalMicrophoneArrayBinauralizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sphericalbinauralizer"), Some("AmbisonicSphericalMicrophoneArrayBinauralizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transauralstereodipolecrosstalkcanceller"), Some("TransauralStereoDipoleCrosstalkCanceller"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereodipolecrosstalkcanceller"), Some("TransauralStereoDipoleCrosstalkCanceller"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transauraldipole"), Some("TransauralStereoDipoleCrosstalkCanceller"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hyperchaoticlorentzattractorsynthesizer"), Some("HyperchaoticLorentzAttractorSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hyperchaoticlorentzattractor"), Some("HyperchaoticLorentzAttractorSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hyperchaoticsynthesizer"), Some("HyperchaoticLorentzAttractorSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("additivemorphinginharmonicbellgenerator"), Some("AdditiveMorphingInharmonicBellGenerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("additiveinharmonicbellgenerator"), Some("AdditiveMorphingInharmonicBellGenerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("inharmonicbellgenerator"), Some("AdditiveMorphingInharmonicBellGenerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandmasteringfeedforwardvcacompressor"), Some("MultibandMasteringFeedForwardVcaCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringfeedforwardvcacompressor"), Some("MultibandMasteringFeedForwardVcaCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandvcacompressor"), Some("MultibandMasteringFeedForwardVcaCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midsidepsychoacousticpunchlimiter"), Some("MidSidePsychoacousticPunchLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midsidepunchlimiter"), Some("MidSidePsychoacousticPunchLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("psychoacousticpunchlimiter"), Some("MidSidePsychoacousticPunchLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogopticalspringtankreverbsimulator"), Some("AnalogOpticalSpringTankReverbSimulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("opticalspringtankreverb"), Some("AnalogOpticalSpringTankReverbSimulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("springtankreverb"), Some("AnalogOpticalSpringTankReverbSimulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dualtapeheadpingpongechomatrix"), Some("DualTapeHeadPingPongEchoMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapeheadpingpongechomatrix"), Some("DualTapeHeadPingPongEchoMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pingpongtapeecho"), Some("DualTapeHeadPingPongEchoMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearmoogtransistorladder24dbfilter"), Some("NonlinearMoogTransistorLadder24dbFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("moogtransistorladder24dbfilter"), Some("NonlinearMoogTransistorLadder24dbFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("moogladder24dbfilter"), Some("NonlinearMoogTransistorLadder24dbFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("morphingformantvowelbandpassfilterbank"), Some("MorphingFormantVowelBandpassFilterBank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("formantvowelbandpassfilterbank"), Some("MorphingFormantVowelBandpassFilterBank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vowelfilterbank"), Some("MorphingFormantVowelBandpassFilterBank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chaoticduffingoscillatordoublewellmodulator"), Some("ChaoticDuffingOscillatorDoubleWellModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("duffingoscillatordoublewellmodulator"), Some("ChaoticDuffingOscillatorDoubleWellModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("duffingmodulator"), Some("ChaoticDuffingOscillatorDoubleWellModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multichannelloudspeakerroomcorrectionutility"), Some("MultichannelLoudspeakerRoomCorrectionUtility"));
    assert_eq!(DspNodeRegistry::normalize_type_name("loudspeakerroomcorrectionutility"), Some("MultichannelLoudspeakerRoomCorrectionUtility"));
    assert_eq!(DspNodeRegistry::normalize_type_name("roomcorrectionutility"), Some("MultichannelLoudspeakerRoomCorrectionUtility"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringphasecorrelationgoniometerutility"), Some("MasteringPhaseCorrelationGoniometerUtility"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phasecorrelationgoniometerutility"), Some("MasteringPhaseCorrelationGoniometerUtility"));
    assert_eq!(DspNodeRegistry::normalize_type_name("goniometerutility"), Some("MasteringPhaseCorrelationGoniometerUtility"));
}

#[test]
fn test_tier159_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1949, "Inventory must contain at least 1949 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1949, "Registry list_all must be >= 1949, found {}", registry.list_all().len());

    let tier159_nodes = [
        ("AcousticConcertPedalHarpSpruceSoundboard", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticConcertGlockenspielSteelBar", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticWestAfricanBalafonGourdResonator", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticNorthIndianSarodTeakResonator", DspNodeCategory::AcousticPhysicalModel),
        ("NeuralDifferentialWavetableLatentOscillator", DspNodeCategory::NeuralAi),
        ("NeuralAdaptiveSpectralDeReverberator", DspNodeCategory::NeuralAi),
        ("DiscretePentodeScreenGridTubeCompressor", DspNodeCategory::DistortionSaturation),
        ("AnalogBipolarCmosOperationalTransconductanceOverdrive", DspNodeCategory::DistortionSaturation),
        ("HigherOrderAmbisonicBinauralNearFieldCompensator", DspNodeCategory::SpatialSurround),
        ("TransauralAcousticCrossfeedHeadphoneOptimizer", DspNodeCategory::SpatialSurround),
        ("NonlinearCoupledVanDerPolChaosSynthesizer", DspNodeCategory::Oscillator),
        ("AdditiveSpectralInharmonicPartialsSynthesizer", DspNodeCategory::Oscillator),
        ("MultibandMasteringOpticalFeedbackLimiter", DspNodeCategory::DynamicsMaster),
        ("DynamicTransientSpectralSnapProcessor", DspNodeCategory::DynamicsMaster),
        ("AnalogMultiHeadMagneticTapeDelayMatrix", DspNodeCategory::TimeSpace),
        ("NonEuclideanSphericalChamberAcousticReverb", DspNodeCategory::TimeSpace),
        ("NonlinearDiodeLadderZdf24dbLowpassFilter", DspNodeCategory::FilterEq),
        ("MorphingSpectralVowelResonanceFilter", DspNodeCategory::FilterEq),
        ("ChaoticLorenzAttractorTripleAxisLfoModulator", DspNodeCategory::Modulation),
        ("MultichannelStereoCorrelationSpectrogramUtility", DspNodeCategory::Utility),
        ("MasteringZeroPhaseNyquistAntiAliasingFilter", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier159_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticconcertpedalharpsprucesoundboard"), Some("AcousticConcertPedalHarpSpruceSoundboard"));
    assert_eq!(DspNodeRegistry::normalize_type_name("concertpedalharpsoundboard"), Some("AcousticConcertPedalHarpSpruceSoundboard"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pedalharpsoundboard"), Some("AcousticConcertPedalHarpSpruceSoundboard"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticconcertglockenspielsteelbar"), Some("AcousticConcertGlockenspielSteelBar"));
    assert_eq!(DspNodeRegistry::normalize_type_name("concertglockenspielsteelbar"), Some("AcousticConcertGlockenspielSteelBar"));
    assert_eq!(DspNodeRegistry::normalize_type_name("glockenspielsteelbar"), Some("AcousticConcertGlockenspielSteelBar"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticwestafricanbalafongourdresonator"), Some("AcousticWestAfricanBalafonGourdResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("westafricanbalafongourdresonator"), Some("AcousticWestAfricanBalafonGourdResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("balafongourdresonator"), Some("AcousticWestAfricanBalafonGourdResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticnorthindiansarodteakresonator"), Some("AcousticNorthIndianSarodTeakResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("northindiansarodteakresonator"), Some("AcousticNorthIndianSarodTeakResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sarodteakresonator"), Some("AcousticNorthIndianSarodTeakResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraldifferentialwavetablelatentoscillator"), Some("NeuralDifferentialWavetableLatentOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("differentialwavetablelatentoscillator"), Some("NeuralDifferentialWavetableLatentOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralwavetablelatentoscillator"), Some("NeuralDifferentialWavetableLatentOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraladaptivespectraldereverberator"), Some("NeuralAdaptiveSpectralDeReverberator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("adaptivespectraldereverberator"), Some("NeuralAdaptiveSpectralDeReverberator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraldereverberator"), Some("NeuralAdaptiveSpectralDeReverberator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("discretepentodescreengridtubecompressor"), Some("DiscretePentodeScreenGridTubeCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pentodescreengridtubecompressor"), Some("DiscretePentodeScreenGridTubeCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pentodetubecompressor"), Some("DiscretePentodeScreenGridTubeCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogbipolarcmosoperationaltransconductanceoverdrive"), Some("AnalogBipolarCmosOperationalTransconductanceOverdrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bipolarcmosotaoverdrive"), Some("AnalogBipolarCmosOperationalTransconductanceOverdrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("otaoverdrive"), Some("AnalogBipolarCmosOperationalTransconductanceOverdrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("higherorderambisonicbinauralnearfieldcompensator"), Some("HigherOrderAmbisonicBinauralNearFieldCompensator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicbinauralnearfieldcompensator"), Some("HigherOrderAmbisonicBinauralNearFieldCompensator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nearfieldcompensator"), Some("HigherOrderAmbisonicBinauralNearFieldCompensator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transauralacousticcrossfeedheadphoneoptimizer"), Some("TransauralAcousticCrossfeedHeadphoneOptimizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticcrossfeedheadphoneoptimizer"), Some("TransauralAcousticCrossfeedHeadphoneOptimizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crossfeedoptimizer"), Some("TransauralAcousticCrossfeedHeadphoneOptimizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearcoupledvanderpolchaossynthesizer"), Some("NonlinearCoupledVanDerPolChaosSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("coupledvanderpolchaossynthesizer"), Some("NonlinearCoupledVanDerPolChaosSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vanderpolchaossynth"), Some("NonlinearCoupledVanDerPolChaosSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("additivespectralinharmonicpartialssynthesizer"), Some("AdditiveSpectralInharmonicPartialsSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralinharmonicpartialssynthesizer"), Some("AdditiveSpectralInharmonicPartialsSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("additiveinharmonicsynth"), Some("AdditiveSpectralInharmonicPartialsSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandmasteringopticalfeedbacklimiter"), Some("MultibandMasteringOpticalFeedbackLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringopticalfeedbacklimiter"), Some("MultibandMasteringOpticalFeedbackLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandoptolimiter"), Some("MultibandMasteringOpticalFeedbackLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamictransientspectralsnapprocessor"), Some("DynamicTransientSpectralSnapProcessor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transientspectralsnapprocessor"), Some("DynamicTransientSpectralSnapProcessor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transientsnapprocessor"), Some("DynamicTransientSpectralSnapProcessor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogmultiheadmagnetictapedelaymatrix"), Some("AnalogMultiHeadMagneticTapeDelayMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multiheadmagnetictapedelaymatrix"), Some("AnalogMultiHeadMagneticTapeDelayMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multiheadtapedelay"), Some("AnalogMultiHeadMagneticTapeDelayMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("noneuclideansphericalchamberacousticreverb"), Some("NonEuclideanSphericalChamberAcousticReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sphericalchamberacousticreverb"), Some("NonEuclideanSphericalChamberAcousticReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sphericalchamberreverb"), Some("NonEuclideanSphericalChamberAcousticReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlineardiodeladderzdf24dblowpassfilter"), Some("NonlinearDiodeLadderZdf24dbLowpassFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("diodeladderzdf24dblowpassfilter"), Some("NonlinearDiodeLadderZdf24dbLowpassFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("diodeladderzdf"), Some("NonlinearDiodeLadderZdf24dbLowpassFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("morphingspectralvowelresonancefilter"), Some("MorphingSpectralVowelResonanceFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralvowelresonancefilter"), Some("MorphingSpectralVowelResonanceFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vowelresonancefilter"), Some("MorphingSpectralVowelResonanceFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chaoticlorenzattractortripleaxislfomodulator"), Some("ChaoticLorenzAttractorTripleAxisLfoModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lorenzattractortripleaxislfomodulator"), Some("ChaoticLorenzAttractorTripleAxisLfoModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lorenzattractorlfo"), Some("ChaoticLorenzAttractorTripleAxisLfoModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multichannelstereocorrelationspectrogramutility"), Some("MultichannelStereoCorrelationSpectrogramUtility"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereocorrelationspectrogramutility"), Some("MultichannelStereoCorrelationSpectrogramUtility"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectrogramcorrelationutility"), Some("MultichannelStereoCorrelationSpectrogramUtility"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringzerophasenyquistantialiasingfilter"), Some("MasteringZeroPhaseNyquistAntiAliasingFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("zerophasenyquistantialiasingfilter"), Some("MasteringZeroPhaseNyquistAntiAliasingFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nyquistantialiasingfilter"), Some("MasteringZeroPhaseNyquistAntiAliasingFilter"));
}

#[test]
fn test_tier160_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1970, "Inventory must contain at least 1970 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1970, "Registry list_all must be >= 1970, found {}", registry.list_all().len());

    let tier160_nodes = [
        ("AcousticTubularBellChimeResonator", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticOrchestralGongTamTamResonator", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticHardangerFiddleSympatheticStrings", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticPersianTarMulberryResonator", DspNodeCategory::AcousticPhysicalModel),
        ("NeuralRecurrentReservoirComputingSynthesizer", DspNodeCategory::NeuralAi),
        ("NeuralSubharmonicBassRestorationSynthesizer", DspNodeCategory::NeuralAi),
        ("DiscreteGermaniumDiodeAsymmetricClipper", DspNodeCategory::DistortionSaturation),
        ("AnalogCascodeJfetOverdrivePreamplifier", DspNodeCategory::DistortionSaturation),
        ("InterauralPinnaSpectralNotchFilter", DspNodeCategory::SpatialSurround),
        ("AmbisonicSphericalCapMicrophonePanner", DspNodeCategory::SpatialSurround),
        ("NonlinearDoublePendulumChaosSynthesizer", DspNodeCategory::Oscillator),
        ("WavetableFormantGranularHybridOscillator", DspNodeCategory::Oscillator),
        ("MultibandMasteringVcaFeedbackBusCompressor", DspNodeCategory::DynamicsMaster),
        ("PsychoacousticSpectralCrestFactorLimiter", DspNodeCategory::DynamicsMaster),
        ("AnalogDualBucketBrigadeChorusFlangerMatrix", DspNodeCategory::TimeSpace),
        ("ToroidalAcousticDiffuserGeometricReverb", DspNodeCategory::TimeSpace),
        ("NonlinearSallenKeyActive12dbFilter", DspNodeCategory::FilterEq),
        ("SpectralCombFilterBankFormantMorpher", DspNodeCategory::FilterEq),
        ("FractionalOrderBrownianMotionLfoModulator", DspNodeCategory::Modulation),
        ("MultichannelMidSidePhaseCorrelationScope", DspNodeCategory::Utility),
        ("MasteringTruePeakInterSampleOversamplingMeter", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier160_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("acoustictubularbellchimeresonator"), Some("AcousticTubularBellChimeResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tubularbellchimeresonator"), Some("AcousticTubularBellChimeResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tubularbellresonator"), Some("AcousticTubularBellChimeResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticorchestralgongtamtamresonator"), Some("AcousticOrchestralGongTamTamResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("orchestralgongtamtamresonator"), Some("AcousticOrchestralGongTamTamResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("gongtamtamresonator"), Some("AcousticOrchestralGongTamTamResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acoustichardangerfiddlesympatheticstrings"), Some("AcousticHardangerFiddleSympatheticStrings"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hardangerfiddlesympatheticstrings"), Some("AcousticHardangerFiddleSympatheticStrings"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hardangerfiddlestrings"), Some("AcousticHardangerFiddleSympatheticStrings"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticpersiantarmulberryresonator"), Some("AcousticPersianTarMulberryResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("persiantarmulberryresonator"), Some("AcousticPersianTarMulberryResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tarmulberryresonator"), Some("AcousticPersianTarMulberryResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralrecurrentreservoircomputingsynthesizer"), Some("NeuralRecurrentReservoirComputingSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("recurrentreservoircomputingsynthesizer"), Some("NeuralRecurrentReservoirComputingSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("reservoircomputingsynth"), Some("NeuralRecurrentReservoirComputingSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralsubharmonicbassrestorationsynthesizer"), Some("NeuralSubharmonicBassRestorationSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicbassrestorationsynthesizer"), Some("NeuralSubharmonicBassRestorationSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("subharmonicbassrestoration"), Some("NeuralSubharmonicBassRestorationSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("discretegermaniumdiodeasymmetricclipper"), Some("DiscreteGermaniumDiodeAsymmetricClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("discretegermaniumclipper"), Some("DiscreteGermaniumDiodeAsymmetricClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("discretegermaniumasymmetricclipper"), Some("DiscreteGermaniumDiodeAsymmetricClipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogcascodejfetoverdrivepreamplifier"), Some("AnalogCascodeJfetOverdrivePreamplifier"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cascodejfetoverdrivepreamplifier"), Some("AnalogCascodeJfetOverdrivePreamplifier"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cascodejfetoverdrive"), Some("AnalogCascodeJfetOverdrivePreamplifier"));
    assert_eq!(DspNodeRegistry::normalize_type_name("interauralpinnaspectralnotchfilter"), Some("InterauralPinnaSpectralNotchFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pinnaspectralnotchfilter"), Some("InterauralPinnaSpectralNotchFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pinnanotchfilter"), Some("InterauralPinnaSpectralNotchFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicsphericalcapmicrophonepanner"), Some("AmbisonicSphericalCapMicrophonePanner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sphericalcapmicrophonepanner"), Some("AmbisonicSphericalCapMicrophonePanner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sphericalcappanner"), Some("AmbisonicSphericalCapMicrophonePanner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlineardoublependulumchaossynthesizer"), Some("NonlinearDoublePendulumChaosSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("doublependulumchaossynthesizer"), Some("NonlinearDoublePendulumChaosSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("doublependulumchaossynth"), Some("NonlinearDoublePendulumChaosSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wavetableformantgranularhybridoscillator"), Some("WavetableFormantGranularHybridOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("formantgranularhybridoscillator"), Some("WavetableFormantGranularHybridOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wavetablegranularhybridosc"), Some("WavetableFormantGranularHybridOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandmasteringvcafeedbackbuscompressor"), Some("MultibandMasteringVcaFeedbackBusCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringvcafeedbackbuscompressor"), Some("MultibandMasteringVcaFeedbackBusCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vcafeedbackbuscompressor"), Some("MultibandMasteringVcaFeedbackBusCompressor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("psychoacousticspectralcrestfactorlimiter"), Some("PsychoacousticSpectralCrestFactorLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralcrestfactorlimiter"), Some("PsychoacousticSpectralCrestFactorLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crestfactorlimiter"), Some("PsychoacousticSpectralCrestFactorLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogdualbucketbrigadechorusflangermatrix"), Some("AnalogDualBucketBrigadeChorusFlangerMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dualbbdchorusflangermatrix"), Some("AnalogDualBucketBrigadeChorusFlangerMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dualbbdchorusflanger"), Some("AnalogDualBucketBrigadeChorusFlangerMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("toroidalacousticdiffusergeometricreverb"), Some("ToroidalAcousticDiffuserGeometricReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("toroidalacousticdiffuserreverb"), Some("ToroidalAcousticDiffuserGeometricReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("toroidalreverb"), Some("ToroidalAcousticDiffuserGeometricReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearsallenkeyactive12dbfilter"), Some("NonlinearSallenKeyActive12dbFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sallenkeyactive12dbfilter"), Some("NonlinearSallenKeyActive12dbFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearsallenkeyfilter"), Some("NonlinearSallenKeyActive12dbFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralcombfilterbankformantmorpher"), Some("SpectralCombFilterBankFormantMorpher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("combfilterbankformantmorpher"), Some("SpectralCombFilterBankFormantMorpher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("combformantmorpher"), Some("SpectralCombFilterBankFormantMorpher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("fractionalorderbrownianmotionlfomodulator"), Some("FractionalOrderBrownianMotionLfoModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("brownianmotionlfomodulator"), Some("FractionalOrderBrownianMotionLfoModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("brownianmotionlfo"), Some("FractionalOrderBrownianMotionLfoModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multichannelmidsidephasecorrelationscope"), Some("MultichannelMidSidePhaseCorrelationScope"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midsidephasecorrelationscope"), Some("MultichannelMidSidePhaseCorrelationScope"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midsidecorrelationscope"), Some("MultichannelMidSidePhaseCorrelationScope"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringtruepeakintersampleoversamplingmeter"), Some("MasteringTruePeakInterSampleOversamplingMeter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("truepeakintersampleoversamplingmeter"), Some("MasteringTruePeakInterSampleOversamplingMeter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("truepeakoversamplingmeter"), Some("MasteringTruePeakInterSampleOversamplingMeter"));
}

#[test]
fn test_tier161_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1991, "Inventory must contain at least 1991 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 1991, "Registry list_all must be >= 1991, found {}", registry.list_all().len());

    let tier161_nodes = [
        ("AcousticCelestaResonantSteelPlate", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticOrchestralBassDrumCalfskinResonator", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticRenaissanceViolaDaGambaResonator", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticTurkishOudWalnutBowlResonator", DspNodeCategory::AcousticPhysicalModel),
        ("NeuralDiffusionLatentHarmonicExciter", DspNodeCategory::NeuralAi),
        ("NeuralPhaseUnwrappingStereoSynthesizer", DspNodeCategory::NeuralAi),
        ("DiscreteSiliconFuzzFaceSaturation", DspNodeCategory::DistortionSaturation),
        ("AnalogMuFollowerDualTriodeOverdrive", DspNodeCategory::DistortionSaturation),
        ("BinauralSpectralNotchElevationSynthesizer", DspNodeCategory::SpatialSurround),
        ("AmbisonicSphericalHarmonicRotatorMatrix", DspNodeCategory::SpatialSurround),
        ("NonlinearChuaCircuitAttractorSynthesizer", DspNodeCategory::Oscillator),
        ("AdditiveSpectralFormantHarmonicOscillator", DspNodeCategory::Oscillator),
        ("MasteringMidSideMultibandExpander", DspNodeCategory::DynamicsMaster),
        ("PsychoacousticMultiStageClippingLimiter", DspNodeCategory::DynamicsMaster),
        ("VintageGermaniumTapeDelayEcho", DspNodeCategory::TimeSpace),
        ("EllipsoidalWhisperingGalleryGeometricReverb", DspNodeCategory::TimeSpace),
        ("NonlinearKorg35StateVariable24dbFilter", DspNodeCategory::FilterEq),
        ("SpectralMultiNotchPhaseCombFilter", DspNodeCategory::FilterEq),
        ("ChaoticRosslerAttractorLfoModulator", DspNodeCategory::Modulation),
        ("MultichannelPhaseAlignmentDelayUtility", DspNodeCategory::Utility),
        ("MasteringLufsLoudnessTargetNormalizer", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier161_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticcelestaresonantsteelplate"), Some("AcousticCelestaResonantSteelPlate"));
    assert_eq!(DspNodeRegistry::normalize_type_name("celestaresonantsteelplate"), Some("AcousticCelestaResonantSteelPlate"));
    assert_eq!(DspNodeRegistry::normalize_type_name("celestasteelplate"), Some("AcousticCelestaResonantSteelPlate"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticorchestralbassdrumcalfskinresonator"), Some("AcousticOrchestralBassDrumCalfskinResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("orchestralbassdrumcalfskinresonator"), Some("AcousticOrchestralBassDrumCalfskinResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("concertbassdrumresonator"), Some("AcousticOrchestralBassDrumCalfskinResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticrenaissancevioladagambaresonator"), Some("AcousticRenaissanceViolaDaGambaResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("renaissancevioladagambaresonator"), Some("AcousticRenaissanceViolaDaGambaResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("violadagambaresonator"), Some("AcousticRenaissanceViolaDaGambaResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticturkishoudwalnutbowlresonator"), Some("AcousticTurkishOudWalnutBowlResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("turkishoudwalnutbowlresonator"), Some("AcousticTurkishOudWalnutBowlResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("turkishoudresonator"), Some("AcousticTurkishOudWalnutBowlResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraldiffusionlatentharmonicexciter"), Some("NeuralDiffusionLatentHarmonicExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("diffusionlatentharmonicexciter"), Some("NeuralDiffusionLatentHarmonicExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("latentharmonicexciter"), Some("NeuralDiffusionLatentHarmonicExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralphaseunwrappingstereosynthesizer"), Some("NeuralPhaseUnwrappingStereoSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phaseunwrappingstereosynthesizer"), Some("NeuralPhaseUnwrappingStereoSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralphaseunwrappingsynth"), Some("NeuralPhaseUnwrappingStereoSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("discretesiliconfuzzfacesaturation"), Some("DiscreteSiliconFuzzFaceSaturation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("siliconfuzzfacesaturation"), Some("DiscreteSiliconFuzzFaceSaturation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("siliconfuzzface"), Some("DiscreteSiliconFuzzFaceSaturation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogmufollowerdualtriodeoverdrive"), Some("AnalogMuFollowerDualTriodeOverdrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("mufollowerdualtriodeoverdrive"), Some("AnalogMuFollowerDualTriodeOverdrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("mufolloweroverdrive"), Some("AnalogMuFollowerDualTriodeOverdrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralspectralnotchelevationsynthesizer"), Some("BinauralSpectralNotchElevationSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralnotchelevationsynthesizer"), Some("BinauralSpectralNotchElevationSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralelevationsynthesizer"), Some("BinauralSpectralNotchElevationSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicsphericalharmonicrotatormatrix"), Some("AmbisonicSphericalHarmonicRotatorMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sphericalharmonicrotatormatrix"), Some("AmbisonicSphericalHarmonicRotatorMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicharmonicrotator"), Some("AmbisonicSphericalHarmonicRotatorMatrix"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearchuacircuitattractorsynthesizer"), Some("NonlinearChuaCircuitAttractorSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chuacircuitattractorsynthesizer"), Some("NonlinearChuaCircuitAttractorSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chuacircuitsynth"), Some("NonlinearChuaCircuitAttractorSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("additivespectralformantharmonicoscillator"), Some("AdditiveSpectralFormantHarmonicOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralformantharmonicoscillator"), Some("AdditiveSpectralFormantHarmonicOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("additiveformantoscillator"), Some("AdditiveSpectralFormantHarmonicOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringmidsidemultibandexpander"), Some("MasteringMidSideMultibandExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midsidemultibandexpander"), Some("MasteringMidSideMultibandExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandmidsideexpander"), Some("MasteringMidSideMultibandExpander"));
    assert_eq!(DspNodeRegistry::normalize_type_name("psychoacousticmultistageclippinglimiter"), Some("PsychoacousticMultiStageClippingLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multistageclippinglimiter"), Some("PsychoacousticMultiStageClippingLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("psychoacousticclippinglimiter"), Some("PsychoacousticMultiStageClippingLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vintagegermaniumtapedelayecho"), Some("VintageGermaniumTapeDelayEcho"));
    assert_eq!(DspNodeRegistry::normalize_type_name("germaniumtapedelayecho"), Some("VintageGermaniumTapeDelayEcho"));
    assert_eq!(DspNodeRegistry::normalize_type_name("germaniumtapeecho"), Some("VintageGermaniumTapeDelayEcho"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ellipsoidalwhisperinggallerygeometricreverb"), Some("EllipsoidalWhisperingGalleryGeometricReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("whisperinggallerygeometricreverb"), Some("EllipsoidalWhisperingGalleryGeometricReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("whisperinggalleryreverb"), Some("EllipsoidalWhisperingGalleryGeometricReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearkorg35statevariable24dbfilter"), Some("NonlinearKorg35StateVariable24dbFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("korg35statevariable24dbfilter"), Some("NonlinearKorg35StateVariable24dbFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearkorg35filter"), Some("NonlinearKorg35StateVariable24dbFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralmultinotchphasecombfilter"), Some("SpectralMultiNotchPhaseCombFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multinotchphasecombfilter"), Some("SpectralMultiNotchPhaseCombFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multinotchphasecomb"), Some("SpectralMultiNotchPhaseCombFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chaoticrosslerattractorlfomodulator"), Some("ChaoticRosslerAttractorLfoModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rosslerattractorlfomodulator"), Some("ChaoticRosslerAttractorLfoModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rosslerattractorlfo"), Some("ChaoticRosslerAttractorLfoModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multichannelphasealignmentdelayutility"), Some("MultichannelPhaseAlignmentDelayUtility"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phasealignmentdelayutility"), Some("MultichannelPhaseAlignmentDelayUtility"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multichannelphasealigner"), Some("MultichannelPhaseAlignmentDelayUtility"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringlufsloudnesstargetnormalizer"), Some("MasteringLufsLoudnessTargetNormalizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lufsloudnesstargetnormalizer"), Some("MasteringLufsLoudnessTargetNormalizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lufstargetnormalizer"), Some("MasteringLufsLoudnessTargetNormalizer"));
}

#[test]
fn test_tier162_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 2012, "Inventory must contain at least 2012 DSP modules, found {}", inv.len());
    assert!(registry.list_all().len() >= 2012, "Registry list_all must be >= 2012, found {}", registry.list_all().len());

    let tier162_nodes = [
        ("AcousticRenaissanceCornettIvoryMouthpiece", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticJapaneseBiwaSilkStringPlectrum", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticBalineseGamelanJegoganBronzeBar", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticCelticBodhranGoatskinTipper", DspNodeCategory::AcousticPhysicalModel),
        ("NeuralAutoregressivePredictiveSampleSynthesizer", DspNodeCategory::NeuralAi),
        ("NeuralSpectralCrossSynthesisVocoder", DspNodeCategory::NeuralAi),
        ("DiscreteSchottkyDiodeWavefolderOverdrive", DspNodeCategory::DistortionSaturation),
        ("AnalogTriodePentodeHybridTubePreamplifier", DspNodeCategory::DistortionSaturation),
        ("BinauralConchaReflectionPinnaFilter", DspNodeCategory::SpatialSurround),
        ("AmbisonicThirdOrderPlanarSoundfieldDecoder", DspNodeCategory::SpatialSurround),
        ("NonlinearRabinovichFabrikantChaosSynthesizer", DspNodeCategory::Oscillator),
        ("AdditiveHarmonicSpectralMorphOscillator", DspNodeCategory::Oscillator),
        ("MultibandMasteringDiodeBridgeLimiter", DspNodeCategory::DynamicsMaster),
        ("DynamicPsychoacousticTransientExciter", DspNodeCategory::DynamicsMaster),
        ("VintageCapstanFlywheelTapeEchoMachine", DspNodeCategory::TimeSpace),
        ("HyperbolicTorusGeometricAcousticReverb", DspNodeCategory::TimeSpace),
        ("NonlinearSteinerParkerSynth12dbFilter", DspNodeCategory::FilterEq),
        ("MorphingSpectralFormantResonatorBank", DspNodeCategory::FilterEq),
        ("ChaoticDoubleWellDuffingLfoModulator", DspNodeCategory::Modulation),
        ("MultichannelGoniometerPhaseVectorscope", DspNodeCategory::Utility),
        ("MasteringDynamicStereoWidthImager", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier162_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticrenaissancecornettivorymouthpiece"), Some("AcousticRenaissanceCornettIvoryMouthpiece"));
    assert_eq!(DspNodeRegistry::normalize_type_name("renaissancecornettivorymouthpiece"), Some("AcousticRenaissanceCornettIvoryMouthpiece"));
    assert_eq!(DspNodeRegistry::normalize_type_name("renaissancecornett"), Some("AcousticRenaissanceCornettIvoryMouthpiece"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticjapanesebiwasilkstringplectrum"), Some("AcousticJapaneseBiwaSilkStringPlectrum"));
    assert_eq!(DspNodeRegistry::normalize_type_name("japanesebiwasilkstringplectrum"), Some("AcousticJapaneseBiwaSilkStringPlectrum"));
    assert_eq!(DspNodeRegistry::normalize_type_name("biwasilkstringplectrum"), Some("AcousticJapaneseBiwaSilkStringPlectrum"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticbalinesegamelanjegoganbronzebar"), Some("AcousticBalineseGamelanJegoganBronzeBar"));
    assert_eq!(DspNodeRegistry::normalize_type_name("balinesegamelanjegoganbronzebar"), Some("AcousticBalineseGamelanJegoganBronzeBar"));
    assert_eq!(DspNodeRegistry::normalize_type_name("gamelanjegoganbronzebar"), Some("AcousticBalineseGamelanJegoganBronzeBar"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticcelticbodhrangoatskintipper"), Some("AcousticCelticBodhranGoatskinTipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("celticbodhrangoatskintipper"), Some("AcousticCelticBodhranGoatskinTipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bodhrangoatskintipper"), Some("AcousticCelticBodhranGoatskinTipper"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralautoregressivepredictivesamplesynthesizer"), Some("NeuralAutoregressivePredictiveSampleSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("autoregressivepredictivesamplesynthesizer"), Some("NeuralAutoregressivePredictiveSampleSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralautoregressivesynth"), Some("NeuralAutoregressivePredictiveSampleSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralspectralcrosssynthesisvocoder"), Some("NeuralSpectralCrossSynthesisVocoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralcrosssynthesisvocoder"), Some("NeuralSpectralCrossSynthesisVocoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralcrosssynthesisvocoder"), Some("NeuralSpectralCrossSynthesisVocoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("discreteschottkydiodewavefolderoverdrive"), Some("DiscreteSchottkyDiodeWavefolderOverdrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("schottkydiodewavefolderoverdrive"), Some("DiscreteSchottkyDiodeWavefolderOverdrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("schottkydiodewavefolder"), Some("DiscreteSchottkyDiodeWavefolderOverdrive"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analogtriodepentodehybridtubepreamplifier"), Some("AnalogTriodePentodeHybridTubePreamplifier"));
    assert_eq!(DspNodeRegistry::normalize_type_name("triodepentodehybridtubepreamplifier"), Some("AnalogTriodePentodeHybridTubePreamplifier"));
    assert_eq!(DspNodeRegistry::normalize_type_name("triodepentodepreamp"), Some("AnalogTriodePentodeHybridTubePreamplifier"));
    assert_eq!(DspNodeRegistry::normalize_type_name("binauralconchareflectionpinnafilter"), Some("BinauralConchaReflectionPinnaFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("conchareflectionpinnafilter"), Some("BinauralConchaReflectionPinnaFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("conchapinnafilter"), Some("BinauralConchaReflectionPinnaFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ambisonicthirdorderplanarsoundfielddecoder"), Some("AmbisonicThirdOrderPlanarSoundfieldDecoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("thirdorderplanarsoundfielddecoder"), Some("AmbisonicThirdOrderPlanarSoundfieldDecoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("planarsoundfielddecoder"), Some("AmbisonicThirdOrderPlanarSoundfieldDecoder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearrabinovichfabrikantchaossynthesizer"), Some("NonlinearRabinovichFabrikantChaosSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rabinovichfabrikantchaossynthesizer"), Some("NonlinearRabinovichFabrikantChaosSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rabinovichfabrikantsynth"), Some("NonlinearRabinovichFabrikantChaosSynthesizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("additiveharmonicspectralmorphoscillator"), Some("AdditiveHarmonicSpectralMorphOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harmonicspectralmorphoscillator"), Some("AdditiveHarmonicSpectralMorphOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harmonicspectralmorphosc"), Some("AdditiveHarmonicSpectralMorphOscillator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandmasteringdiodebridgelimiter"), Some("MultibandMasteringDiodeBridgeLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringdiodebridgelimiter"), Some("MultibandMasteringDiodeBridgeLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("diodebridgelimiter"), Some("MultibandMasteringDiodeBridgeLimiter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicpsychoacoustictransientexciter"), Some("DynamicPsychoacousticTransientExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("psychoacoustictransientexciter"), Some("DynamicPsychoacousticTransientExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamictransientexciter"), Some("DynamicPsychoacousticTransientExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vintagecapstanflywheeltapeechomachine"), Some("VintageCapstanFlywheelTapeEchoMachine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("capstanflywheeltapeechomachine"), Some("VintageCapstanFlywheelTapeEchoMachine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("capstantapeecho"), Some("VintageCapstanFlywheelTapeEchoMachine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hyperbolictorusgeometricacousticreverb"), Some("HyperbolicTorusGeometricAcousticReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("torusgeometricacousticreverb"), Some("HyperbolicTorusGeometricAcousticReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hyperbolictorusreverb"), Some("HyperbolicTorusGeometricAcousticReverb"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nonlinearsteinerparkersynth12dbfilter"), Some("NonlinearSteinerParkerSynth12dbFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("steinerparkersynth12dbfilter"), Some("NonlinearSteinerParkerSynth12dbFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("steinerparkerfilter"), Some("NonlinearSteinerParkerSynth12dbFilter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("morphingspectralformantresonatorbank"), Some("MorphingSpectralFormantResonatorBank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralformantresonatorbank"), Some("MorphingSpectralFormantResonatorBank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("morphingformantresonator"), Some("MorphingSpectralFormantResonatorBank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chaoticdoublewellduffinglfomodulator"), Some("ChaoticDoubleWellDuffingLfoModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("doublewellduffinglfomodulator"), Some("ChaoticDoubleWellDuffingLfoModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("duffinglfomodulator"), Some("ChaoticDoubleWellDuffingLfoModulator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multichannelgoniometerphasevectorscope"), Some("MultichannelGoniometerPhaseVectorscope"));
    assert_eq!(DspNodeRegistry::normalize_type_name("goniometerphasevectorscope"), Some("MultichannelGoniometerPhaseVectorscope"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phasevectorscopeutility"), Some("MultichannelGoniometerPhaseVectorscope"));
    assert_eq!(DspNodeRegistry::normalize_type_name("masteringdynamicstereowidthimager"), Some("MasteringDynamicStereoWidthImager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicstereowidthimager"), Some("MasteringDynamicStereoWidthImager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stereowidthimagerutility"), Some("MasteringDynamicStereoWidthImager"));
}

#[test]
#[cfg(feature = "gui")]
fn test_dsp_node_ui_rendering_headless_context() {
    let registry = DspNodeRegistry::new();
    let ctx = egui::Context::default();
    let param_bus = summoner_core::param_bus::ParamBus::new();

    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            for descriptor in registry.list_all() {
                let mut params = HashMap::new();
                let mut is_bypassed = false;
                let mut is_collapsed = false;

                descriptor.render_macro_strip(ui, &mut params, Some(&param_bus), 1, 0);
                descriptor.render_pro_inspector(ui, &mut params, Some(&param_bus), 1, 0);
                descriptor.render_rack_unit(
                    ui,
                    &mut params,
                    &mut is_bypassed,
                    &mut is_collapsed,
                    Some(&param_bus),
                    1,
                    0,
                );
            }
        });
    });
}

#[test]
fn test_every_inventory_entry_resolves_to_non_passthrough_engine_node() {
    for (name, _cat, _desc) in DspNodeRegistry::inventory() {
        let cfg = summoner_project::schema::NodeConfig {
            kind: name.to_string(),
            params: HashMap::new(),
            plugin_state: None,
        };
        let node = summoner_engine::graph::NodeFactory::create_node_with_rate(&cfg, 44100)
            .unwrap_or_else(|| panic!("Inventory entry '{name}' returned None from NodeFactory"));
        if !matches!(name, "PassthroughNode" | "Oscilloscope") {
            assert_ne!(
                node.name(),
                "PassthroughNode",
                "Inventory entry '{name}' resolved to PassthroughNode"
            );
        }
    }
}

#[test]
fn test_chiptune_tracker_node_ui_and_param_events() {
    use summoner_core::node::{AudioNode, NodeEvent, ProcessContext};

    let registry = DspNodeRegistry::new();
    let desc = registry
        .get("ChiptuneTrackerNode")
        .expect("ChiptuneTrackerNode must be registered in DspNodeRegistry");
    assert_eq!(desc.params.len(), 5);
    assert!(matches!(
        &desc.params[0].widget,
        DspWidgetKind::EnumChoice { choices, .. } if choices.len() == 7
    ));
    let ui_node = DspNodeRegistry::create_node_ui("ChiptuneTrackerNode")
        .expect("create_node_ui must build ChiptuneTrackerNode");
    assert_eq!(ui_node.parameters().len(), 5);
    assert_eq!(ui_node.parameters()[0].id, "waveform");
    assert_eq!(
        DspNodeRegistry::normalize_type_name("chiptune"),
        Some("ChiptuneTrackerNode")
    );

    let mut param_map = HashMap::new();
    param_map.insert("waveform".to_string(), 4.0); // Triangle4Bit
    param_map.insert("arp_offset_1".to_string(), 3.0);
    param_map.insert("arp_offset_2".to_string(), 7.0);
    param_map.insert("portamento_rate".to_string(), 0.25);
    param_map.insert("vibrato_depth".to_string(), 0.4);

    let events = chiptune_tracker_param_events(&param_map);
    let mut node = summoner_dsp::ChiptuneTrackerNode::new(44100);
    let ctx = ProcessContext::new(44100, 120.0, 0);
    for ev in &events {
        node.handle_event(ev, &ctx);
    }
    node.handle_event(
        &NodeEvent::NoteOn {
            note: 60,
            velocity: 0.9,
        },
        &ctx,
    );
    let mut out_l = [0.0f32; 256];
    let mut out_r = [0.0f32; 256];
    node.process(&[], &mut [&mut out_l, &mut out_r], &ctx);
    assert!(out_l.iter().any(|&s| s.abs() > 0.05));
}

#[test]
fn test_v10_2_spectral_freeze_node_catalog_and_ui() {
    let registry = DspNodeRegistry::new();
    let desc = registry
        .get("SpectralFreezeNode")
        .expect("SpectralFreezeNode must be registered in DspNodeRegistry");
    assert_eq!(desc.category, DspNodeCategory::SpectralResynthesis);
    assert_eq!(desc.params.len(), 4);

    let ui_node = DspNodeRegistry::create_node_ui("SpectralFreezeNode")
        .expect("create_node_ui must build SpectralFreezeNode");
    let param_ids: Vec<&str> = ui_node.parameters().iter().map(|p| p.id.as_str()).collect();
    assert_eq!(param_ids, vec!["freeze", "shimmer_semitones", "blur", "mix"]);
    assert_eq!(
        DspNodeRegistry::normalize_type_name("spectralfreeze"),
        Some("SpectralFreezeNode")
    );
}

#[test]
fn test_v10_3_formant_morph_filter_catalog_and_ui() {
    let registry = DspNodeRegistry::new();
    let desc = registry
        .get("FormantMorphFilterNode")
        .expect("FormantMorphFilterNode must be registered in DspNodeRegistry");
    assert_eq!(desc.category, DspNodeCategory::FilterEq);
    assert_eq!(desc.params.len(), 4);

    let ui_node = DspNodeRegistry::create_node_ui("FormantMorphFilterNode")
        .expect("create_node_ui must build FormantMorphFilterNode");
    let param_ids: Vec<&str> = ui_node.parameters().iter().map(|p| p.id.as_str()).collect();
    assert_eq!(
        param_ids,
        vec!["vowel_morph", "formant_shift", "resonance", "mix"]
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("formantmorph"),
        Some("FormantMorphFilterNode")
    );
}

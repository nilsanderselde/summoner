// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::*;

#[test]
fn test_tier120_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1135, "Inventory must contain at least 1135 DSP modules");
    assert!(registry.list_all().len() >= 1135, "Registry list_all must be >= 1135");

    let tier120_nodes = [
        ("AudioStylePreset", DspNodeCategory::NeuralAi),
        ("AutoWahDirection", DspNodeCategory::FilterEq),
        ("BellowsArticulation", DspNodeCategory::AcousticPhysicalModel),
        ("BowingTechnique", DspNodeCategory::AcousticPhysicalModel),
        ("BrassInstrumentType", DspNodeCategory::AcousticPhysicalModel),
        ("CadenceResolutionType", DspNodeCategory::Modulation),
        ("ChordQuality", DspNodeCategory::Modulation),
        ("ClavinetArticulation", DspNodeCategory::AcousticPhysicalModel),
        ("ClavinetPickupMode", DspNodeCategory::AcousticPhysicalModel),
        ("ConsoleMode", DspNodeCategory::DistortionSaturation),
        ("DynamicsBandIndex", DspNodeCategory::DynamicsMaster),
        ("EpArticulation", DspNodeCategory::AcousticPhysicalModel),
        ("GlassArticulation", DspNodeCategory::AcousticPhysicalModel),
        ("HurdyGurdyArticulation", DspNodeCategory::AcousticPhysicalModel),
        ("HurdyGurdyProfile", DspNodeCategory::AcousticPhysicalModel),
        ("KotoArticulation", DspNodeCategory::AcousticPhysicalModel),
        ("PercussionHarmonic", DspNodeCategory::AcousticPhysicalModel),
        ("RecordingFormat", DspNodeCategory::Utility),
        ("TapeSpeed", DspNodeCategory::DistortionSaturation),
        ("VibratoChorusMode", DspNodeCategory::Modulation),
        ("VowelPreset", DspNodeCategory::AcousticPhysicalModel),
    ];

    for (name, expected_cat) in tier120_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("audiostylepreset"), Some("AudioStylePreset"));
    assert_eq!(DspNodeRegistry::normalize_type_name("audiostyle"), Some("AudioStylePreset"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuralaudiostyle"), Some("AudioStylePreset"));
    assert_eq!(DspNodeRegistry::normalize_type_name("styletypetarget"), Some("AudioStylePreset"));
    assert_eq!(DspNodeRegistry::normalize_type_name("autowahdirection"), Some("AutoWahDirection"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wahdirection"), Some("AutoWahDirection"));
    assert_eq!(DspNodeRegistry::normalize_type_name("envelopesweepdirection"), Some("AutoWahDirection"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wahsweepdir"), Some("AutoWahDirection"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bellowsarticulation"), Some("BellowsArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bellowsairflow"), Some("BellowsArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bellowspushpull"), Some("BellowsArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bellowsstroke"), Some("BellowsArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bowingtechnique"), Some("BowingTechnique"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bowingmode"), Some("BowingTechnique"));
    assert_eq!(DspNodeRegistry::normalize_type_name("violintechnique"), Some("BowingTechnique"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bowarticulation"), Some("BowingTechnique"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticbrasstype"), Some("BrassInstrumentType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("brasstype"), Some("BrassInstrumentType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("waveguidebrasstype"), Some("BrassInstrumentType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("brassmodeltype"), Some("BrassInstrumentType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cadenceresolutiontype"), Some("CadenceResolutionType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cadencetype"), Some("CadenceResolutionType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cadencemode"), Some("CadenceResolutionType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cadenceresolution"), Some("CadenceResolutionType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chordquality"), Some("ChordQuality"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chordvoicing"), Some("ChordQuality"));
    assert_eq!(DspNodeRegistry::normalize_type_name("modalchordquality"), Some("ChordQuality"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chordharmonicquality"), Some("ChordQuality"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clavinetarticulation"), Some("ClavinetArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clavinettangent"), Some("ClavinetArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clavinetmechanics"), Some("ClavinetArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clavinettouch"), Some("ClavinetArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clavinetpickupmode"), Some("ClavinetPickupMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clavinetpickupsetting"), Some("ClavinetPickupMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clavpickupmode"), Some("ClavinetPickupMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("d6pickupmode"), Some("ClavinetPickupMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("consolemode"), Some("ConsoleMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("consoletopology"), Some("ConsoleMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("mixingconsoletype"), Some("ConsoleMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("deskmodel"), Some("ConsoleMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicsbandindex"), Some("DynamicsBandIndex"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multibandindex"), Some("DynamicsBandIndex"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crossoverbandindex"), Some("DynamicsBandIndex"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dynamicscrossover"), Some("DynamicsBandIndex"));
    assert_eq!(DspNodeRegistry::normalize_type_name("eparticulation"), Some("EpArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("electricpianoarticulation"), Some("EpArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tinearticulation"), Some("EpArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("eptouch"), Some("EpArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("glassarticulation"), Some("GlassArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crystalrubbing"), Some("GlassArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("glassrubbing"), Some("GlassArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("glassbowltouch"), Some("GlassArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hurdygurdyarticulation"), Some("HurdyGurdyArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("viellegesture"), Some("HurdyGurdyArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crankarticulation"), Some("HurdyGurdyArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chienarticulation"), Some("HurdyGurdyArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hurdygurdyprofile"), Some("HurdyGurdyProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vielleprofile"), Some("HurdyGurdyProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hurdygurdyarchetype"), Some("HurdyGurdyProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("organistrumprofile"), Some("HurdyGurdyProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("kotoarticulation"), Some("KotoArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("kotopluck"), Some("KotoArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("kototsume"), Some("KotoArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("oshidepitchbend"), Some("KotoArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("percussionharmonic"), Some("PercussionHarmonic"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tonewheelpercussion"), Some("PercussionHarmonic"));
    assert_eq!(DspNodeRegistry::normalize_type_name("organpercussion"), Some("PercussionHarmonic"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harmonicpercussion"), Some("PercussionHarmonic"));
    assert_eq!(DspNodeRegistry::normalize_type_name("recordingformat"), Some("RecordingFormat"));
    assert_eq!(DspNodeRegistry::normalize_type_name("audioexportformat"), Some("RecordingFormat"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sessionrecordingformat"), Some("RecordingFormat"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wavflacformat"), Some("RecordingFormat"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapespeed"), Some("TapeSpeed"));
    assert_eq!(DspNodeRegistry::normalize_type_name("reeltoreelspeed"), Some("TapeSpeed"));
    assert_eq!(DspNodeRegistry::normalize_type_name("analoguetapespeed"), Some("TapeSpeed"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tapetransportspeed"), Some("TapeSpeed"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vibratochorusmode"), Some("VibratoChorusMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scannervibrato"), Some("VibratoChorusMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hammondvibrato"), Some("VibratoChorusMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scannerchorus"), Some("VibratoChorusMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vowelpreset"), Some("VowelPreset"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ipavowelpreset"), Some("VowelPreset"));
    assert_eq!(DspNodeRegistry::normalize_type_name("formantvowel"), Some("VowelPreset"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vocaltractvowel"), Some("VowelPreset"));
}

#[test]
fn test_tier121_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1151, "Inventory must contain at least 1151 DSP modules");
    assert!(registry.list_all().len() >= 1151, "Registry list_all must be >= 1151");

    let tier121_nodes = [
        ("ChannelLayout", DspNodeCategory::Utility),
        ("ClavinetPickupSelection", DspNodeCategory::AcousticPhysicalModel),
        ("DistortionType", DspNodeCategory::DistortionSaturation),
        ("DitherType", DspNodeCategory::DynamicsMaster),
        ("EnvState", DspNodeCategory::Modulation),
        ("ExpressionCurveType", DspNodeCategory::Modulation),
        ("FilterType", DspNodeCategory::FilterEq),
        ("GpioEvent", DspNodeCategory::Utility),
        ("IdiophoneInstrumentProfile", DspNodeCategory::AcousticPhysicalModel),
        ("IpaVowel", DspNodeCategory::AcousticPhysicalModel),
        ("KSystemScale", DspNodeCategory::DynamicsMaster),
        ("KotoProfile", DspNodeCategory::AcousticPhysicalModel),
        ("LaunchpadMode", DspNodeCategory::Utility),
        ("LfoShape", DspNodeCategory::Modulation),
        ("LoopMode", DspNodeCategory::SamplerSlicer),
        ("MalletMaterial", DspNodeCategory::AcousticPhysicalModel),
    ];

    for (name, expected_cat) in tier121_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("channellayout"), Some("ChannelLayout"));
    assert_eq!(DspNodeRegistry::normalize_type_name("surroundchannellayout"), Some("ChannelLayout"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clavinetpickupselection"), Some("ClavinetPickupSelection"));
    assert_eq!(DspNodeRegistry::normalize_type_name("distortiontype"), Some("DistortionType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dithertype"), Some("DitherType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("envstate"), Some("EnvState"));
    assert_eq!(DspNodeRegistry::normalize_type_name("expressioncurvetype"), Some("ExpressionCurveType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("filtertype"), Some("FilterType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("gpioevent"), Some("GpioEvent"));
    assert_eq!(DspNodeRegistry::normalize_type_name("idiophoneinstrumentprofile"), Some("IdiophoneInstrumentProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ipavowel"), Some("IpaVowel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ksystemscale"), Some("KSystemScale"));
    assert_eq!(DspNodeRegistry::normalize_type_name("kotoprofile"), Some("KotoProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("launchpadmode"), Some("LaunchpadMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lfoshape"), Some("LfoShape"));
    assert_eq!(DspNodeRegistry::normalize_type_name("loopmode"), Some("LoopMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("malletmaterial"), Some("MalletMaterial"));

    // Test alias mappings
    assert_eq!(DspNodeRegistry::normalize_type_name("drumclass"), Some("DrumClassClassification"));
    assert_eq!(DspNodeRegistry::normalize_type_name("mpeevent"), Some("ClapMpeEvent"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nativeaudiodriver"), Some("NativeAudioDriverTuner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("velocitycurve"), Some("MidiVelocityCurveShaper"));
}

#[test]
fn test_tier122_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1172, "Inventory must contain at least 1172 DSP modules");
    assert!(registry.list_all().len() >= 1172, "Registry list_all must be >= 1172");

    let tier122_nodes = [
        ("ModalMaterialPreset", DspNodeCategory::AcousticPhysicalModel),
        ("ModulationCurve", DspNodeCategory::Modulation),
        ("ModulationSourceId", DspNodeCategory::Modulation),
        ("NoiseType", DspNodeCategory::Oscillator),
        ("PluginFormat", DspNodeCategory::Utility),
        ("RingModWaveform", DspNodeCategory::Modulation),
        ("RotarySpeed", DspNodeCategory::Modulation),
        ("ShakuhachiFluteLength", DspNodeCategory::AcousticPhysicalModel),
        ("SidechainTapPoint", DspNodeCategory::Utility),
        ("SliceAlgorithm", DspNodeCategory::SamplerSlicer),
        ("SongSectionType", DspNodeCategory::Utility),
        ("TargetCurve", DspNodeCategory::NeuralAi),
        ("TargetTimbre", DspNodeCategory::NeuralAi),
        ("TuningRemapMode", DspNodeCategory::Utility),
        ("MidiEvent", DspNodeCategory::Utility),
        ("HarmonicFunction", DspNodeCategory::Utility),
        ("IsomorphicLayoutType", DspNodeCategory::Utility),
        ("LaunchQuantize", DspNodeCategory::Utility),
        ("LaunchMode", DspNodeCategory::Utility),
        ("FollowActionType", DspNodeCategory::Utility),
        ("LooperState", DspNodeCategory::SamplerSlicer),
    ];

    for (name, expected_cat) in tier122_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("modalmaterialpreset"), Some("ModalMaterialPreset"));
    assert_eq!(DspNodeRegistry::normalize_type_name("modalsynthesisprofile"), Some("ModalMaterialPreset"));
    assert_eq!(DspNodeRegistry::normalize_type_name("modulationcurve"), Some("ModulationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("modcurve"), Some("ModulationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("modulationsourceid"), Some("ModulationSourceId"));
    assert_eq!(DspNodeRegistry::normalize_type_name("modulationsource"), Some("ModulationSourceId"));
    assert_eq!(DspNodeRegistry::normalize_type_name("noisetype"), Some("NoiseType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("noisecolor"), Some("NoiseType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pluginformat"), Some("PluginFormat"));
    assert_eq!(DspNodeRegistry::normalize_type_name("audiopluginformat"), Some("PluginFormat"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ringmodwaveform"), Some("RingModWaveform"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ringmodcarrier"), Some("RingModWaveform"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rotaryspeed"), Some("RotarySpeed"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lesliespeed"), Some("RotarySpeed"));
    assert_eq!(DspNodeRegistry::normalize_type_name("shakuhachiflutelength"), Some("ShakuhachiFluteLength"));
    assert_eq!(DspNodeRegistry::normalize_type_name("shakuhachilength"), Some("ShakuhachiFluteLength"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sidechaintappoint"), Some("SidechainTapPoint"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sidechaintap"), Some("SidechainTapPoint"));
    assert_eq!(DspNodeRegistry::normalize_type_name("slicealgorithm"), Some("SliceAlgorithm"));
    assert_eq!(DspNodeRegistry::normalize_type_name("autosliceralgorithm"), Some("SliceAlgorithm"));
    assert_eq!(DspNodeRegistry::normalize_type_name("songsectiontype"), Some("SongSectionType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("aisongsection"), Some("SongSectionType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("targetcurve"), Some("TargetCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("aimasteringcurve"), Some("TargetCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("targettimbre"), Some("TargetTimbre"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralneuraltimbre"), Some("TargetTimbre"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tuningremapmode"), Some("TuningRemapMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tuningmatrixmode"), Some("TuningRemapMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midievent"), Some("MidiEvent"));
    assert_eq!(DspNodeRegistry::normalize_type_name("realtimemidievent"), Some("MidiEvent"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harmonicfunction"), Some("HarmonicFunction"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cadenceharmonicfunction"), Some("HarmonicFunction"));
    assert_eq!(DspNodeRegistry::normalize_type_name("isomorphiclayouttype"), Some("IsomorphicLayoutType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wickihaydenlayout"), Some("IsomorphicLayoutType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("launchquantize"), Some("LaunchQuantize"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clipquantize"), Some("LaunchQuantize"));
    assert_eq!(DspNodeRegistry::normalize_type_name("launchmode"), Some("LaunchMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliplaunchmode"), Some("LaunchMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("followactiontype"), Some("FollowActionType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("generativefollowaction"), Some("FollowActionType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("looperstate"), Some("LooperState"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sessionlooperstate"), Some("LooperState"));
}

#[test]
fn test_tier123_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1193, "Inventory must contain at least 1193 DSP modules");
    assert!(registry.list_all().len() >= 1193, "Registry list_all must be >= 1193");

    let tier123_nodes = [
        ("ArpDirection", DspNodeCategory::Modulation),
        ("AutomationMode", DspNodeCategory::Utility),
        ("BitDepth", DspNodeCategory::DynamicsMaster),
        ("ChapterType", DspNodeCategory::Utility),
        ("ChatMessage", DspNodeCategory::Utility),
        ("ClipContent", DspNodeCategory::Utility),
        ("CloudBranch", DspNodeCategory::Utility),
        ("CloudProjectTemplate", DspNodeCategory::Utility),
        ("CrashSeverity", DspNodeCategory::Utility),
        ("GrooveTemplate", DspNodeCategory::Modulation),
        ("LooperCommand", DspNodeCategory::SamplerSlicer),
        ("LooperQuantize", DspNodeCategory::SamplerSlicer),
        ("LooperSyncMode", DspNodeCategory::SamplerSlicer),
        ("MarkovOrder", DspNodeCategory::Modulation),
        ("MatrixEvent", DspNodeCategory::Utility),
        ("MidiMappingType", DspNodeCategory::Utility),
        ("MutationStrategy", DspNodeCategory::Modulation),
        ("PolyrhythmicDivision", DspNodeCategory::Modulation),
        ("SlotState", DspNodeCategory::Utility),
        ("StemExportFormat", DspNodeCategory::DynamicsMaster),
        ("StrumDirection", DspNodeCategory::Modulation),
    ];

    for (name, expected_cat) in tier123_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("arpdirection"), Some("ArpDirection"));
    assert_eq!(DspNodeRegistry::normalize_type_name("arpeggiatordirection"), Some("ArpDirection"));
    assert_eq!(DspNodeRegistry::normalize_type_name("automationmode"), Some("AutomationMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("touchlatchwrite"), Some("AutomationMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bitdepth"), Some("BitDepth"));
    assert_eq!(DspNodeRegistry::normalize_type_name("quantizationbitdepth"), Some("BitDepth"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chaptertype"), Some("ChapterType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("timelinechapter"), Some("ChapterType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chatmessage"), Some("ChatMessage"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sessionchatmessage"), Some("ChatMessage"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clipcontent"), Some("ClipContent"));
    assert_eq!(DspNodeRegistry::normalize_type_name("timelineclipcontent"), Some("ClipContent"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cloudbranch"), Some("CloudBranch"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crdtprojectbranch"), Some("CloudBranch"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cloudprojecttemplate"), Some("CloudProjectTemplate"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projectstartertemplate"), Some("CloudProjectTemplate"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crashseverity"), Some("CrashSeverity"));
    assert_eq!(DspNodeRegistry::normalize_type_name("exceptionseverity"), Some("CrashSeverity"));
    assert_eq!(DspNodeRegistry::normalize_type_name("groovetemplate"), Some("GrooveTemplate"));
    assert_eq!(DspNodeRegistry::normalize_type_name("microtimingshufflegroove"), Some("GrooveTemplate"));
    assert_eq!(DspNodeRegistry::normalize_type_name("loopercommand"), Some("LooperCommand"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sessionloopercommand"), Some("LooperCommand"));
    assert_eq!(DspNodeRegistry::normalize_type_name("looperquantize"), Some("LooperQuantize"));
    assert_eq!(DspNodeRegistry::normalize_type_name("loopersyncquantize"), Some("LooperQuantize"));
    assert_eq!(DspNodeRegistry::normalize_type_name("loopersyncmode"), Some("LooperSyncMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multitrackloopersync"), Some("LooperSyncMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("markovorder"), Some("MarkovOrder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("markovharmonyorder"), Some("MarkovOrder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("matrixevent"), Some("MatrixEvent"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clipmatrixevent"), Some("MatrixEvent"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midimappingtype"), Some("MidiMappingType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("miditargetmapping"), Some("MidiMappingType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("mutationstrategy"), Some("MutationStrategy"));
    assert_eq!(DspNodeRegistry::normalize_type_name("generativemutationstrategy"), Some("MutationStrategy"));
    assert_eq!(DspNodeRegistry::normalize_type_name("polyrhythmicdivision"), Some("PolyrhythmicDivision"));
    assert_eq!(DspNodeRegistry::normalize_type_name("polyrhythmicstepdivision"), Some("PolyrhythmicDivision"));
    assert_eq!(DspNodeRegistry::normalize_type_name("slotstate"), Some("SlotState"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clipslotstate"), Some("SlotState"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stemexportformat"), Some("StemExportFormat"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multitrackstemformat"), Some("StemExportFormat"));
    assert_eq!(DspNodeRegistry::normalize_type_name("strumdirection"), Some("StrumDirection"));
    assert_eq!(DspNodeRegistry::normalize_type_name("chordstrumdirection"), Some("StrumDirection"));
}

#[test]
fn test_tier124_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1214, "Inventory must contain at least 1214 DSP modules");
    assert!(registry.list_all().len() >= 1214, "Registry list_all must be >= 1214");

    let tier124_nodes = [
        ("NavigationCommand", DspNodeCategory::Utility),
        ("LicenseCompliance", DspNodeCategory::Utility),
        ("LuaScriptSandboxMode", DspNodeCategory::Utility),
        ("LuaDrawCommand", DspNodeCategory::Utility),
        ("WorkspaceRole", DspNodeCategory::Utility),
        ("CrdtOperationType", DspNodeCategory::Utility),
        ("SfzLoopMode", DspNodeCategory::SamplerSlicer),
        ("AudioOnsetDetector", DspNodeCategory::Modulation),
        ("FreeReedExciter", DspNodeCategory::AcousticPhysicalModel),
        ("GitMicroCommitDag", DspNodeCategory::Utility),
        ("GlottalFlowModel", DspNodeCategory::AcousticPhysicalModel),
        ("ClapPluginExportConfig", DspNodeCategory::Utility),
        ("AssetBlake3Verifier", DspNodeCategory::Utility),
        ("HammerStrikeExciter", DspNodeCategory::AcousticPhysicalModel),
        ("JiBridgeCoupling", DspNodeCategory::AcousticPhysicalModel),
        ("KotoSoundboard", DspNodeCategory::AcousticPhysicalModel),
        ("PlateReverbTank", DspNodeCategory::TimeSpace),
        ("PluckedStringWaveguide", DspNodeCategory::AcousticPhysicalModel),
        ("SitarSoundboard", DspNodeCategory::AcousticPhysicalModel),
        ("WindchestTracker", DspNodeCategory::AcousticPhysicalModel),
        ("CassottoChamberShutter", DspNodeCategory::AcousticPhysicalModel),
    ];

    for (name, expected_cat) in tier124_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("navigationcommand"), Some("NavigationCommand"));
    assert_eq!(DspNodeRegistry::normalize_type_name("timelinenavigation"), Some("NavigationCommand"));
    assert_eq!(DspNodeRegistry::normalize_type_name("licensecompliance"), Some("LicenseCompliance"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dependencylicenseaudit"), Some("LicenseCompliance"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luascriptsandboxmode"), Some("LuaScriptSandboxMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luasandboxmode"), Some("LuaScriptSandboxMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luadrawcommand"), Some("LuaDrawCommand"));
    assert_eq!(DspNodeRegistry::normalize_type_name("gpudrawcommand"), Some("LuaDrawCommand"));
    assert_eq!(DspNodeRegistry::normalize_type_name("workspacerole"), Some("WorkspaceRole"));
    assert_eq!(DspNodeRegistry::normalize_type_name("collaborativerole"), Some("WorkspaceRole"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crdtoperationtype"), Some("CrdtOperationType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crdtsyncoperation"), Some("CrdtOperationType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sfzloopmode"), Some("SfzLoopMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sampleloopmode"), Some("SfzLoopMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("audioonsetdetector"), Some("AudioOnsetDetector"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralfluxonset"), Some("AudioOnsetDetector"));
    assert_eq!(DspNodeRegistry::normalize_type_name("freereedexciter"), Some("FreeReedExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("aeroelasticreed"), Some("FreeReedExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("gitmicrocommitdag"), Some("GitMicroCommitDag"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sessioncommitdag"), Some("GitMicroCommitDag"));
    assert_eq!(DspNodeRegistry::normalize_type_name("glottalflowmodel"), Some("GlottalFlowModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rosenbergglottalflow"), Some("GlottalFlowModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clappluginexportconfig"), Some("ClapPluginExportConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("patchexportclap"), Some("ClapPluginExportConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("assetblake3verifier"), Some("AssetBlake3Verifier"));
    assert_eq!(DspNodeRegistry::normalize_type_name("audiointegrityverifier"), Some("AssetBlake3Verifier"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hammerstrikeexciter"), Some("HammerStrikeExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("feltcontactdynamics"), Some("HammerStrikeExciter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("jibridgecoupling"), Some("JiBridgeCoupling"));
    assert_eq!(DspNodeRegistry::normalize_type_name("jibridgemodel"), Some("JiBridgeCoupling"));
    assert_eq!(DspNodeRegistry::normalize_type_name("kotosoundboard"), Some("KotoSoundboard"));
    assert_eq!(DspNodeRegistry::normalize_type_name("kotoacousticbody"), Some("KotoSoundboard"));
    assert_eq!(DspNodeRegistry::normalize_type_name("platereverbtank"), Some("PlateReverbTank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("emt140platetank"), Some("PlateReverbTank"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pluckedstringwaveguide"), Some("PluckedStringWaveguide"));
    assert_eq!(DspNodeRegistry::normalize_type_name("commutedwaveguidestring"), Some("PluckedStringWaveguide"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sitarsoundboard"), Some("SitarSoundboard"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tablisoundboard"), Some("SitarSoundboard"));
    assert_eq!(DspNodeRegistry::normalize_type_name("windchesttracker"), Some("WindchestTracker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("organwindpressure"), Some("WindchestTracker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cassottochambershutter"), Some("CassottoChamberShutter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tonechambershutter"), Some("CassottoChamberShutter"));
}

#[test]
fn test_tier125_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1235, "Inventory must contain at least 1235 DSP modules");
    assert!(registry.list_all().len() >= 1235, "Registry list_all must be >= 1235");

    let tier125_nodes = [
        ("TrajectoryPathType", DspNodeCategory::SpatialSurround),
        ("SpatialInterpolationCurve", DspNodeCategory::SpatialSurround),
        ("GestureInterpolationCurve", DspNodeCategory::Modulation),
        ("PipeOrganInterpolationCurve", DspNodeCategory::Modulation),
        ("PluckInterpolationCurve", DspNodeCategory::Modulation),
        ("RotaryInterpolationCurve", DspNodeCategory::Modulation),
        ("ShakuhachiInterpolationCurve", DspNodeCategory::Modulation),
        ("SitarInterpolationCurve", DspNodeCategory::Modulation),
        ("SpringInterpolationCurve", DspNodeCategory::Modulation),
        ("WoodwindInterpolationCurve", DspNodeCategory::Modulation),
        ("AutomationInterpolation", DspNodeCategory::Modulation),
        ("MarkerConfig", DspNodeCategory::Utility),
        ("AutomationLaneConfig", DspNodeCategory::Utility),
        ("AutomationEventConfig", DspNodeCategory::Modulation),
        ("MidiMappingConfig", DspNodeCategory::Utility),
        ("AssetConfig", DspNodeCategory::Utility),
        ("TrackerStepConfig", DspNodeCategory::Modulation),
        ("ConnectionConfig", DspNodeCategory::Utility),
        ("TrackConfig", DspNodeCategory::Utility),
        ("TransportConfig", DspNodeCategory::Utility),
        ("ProjectMetadata", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier125_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("trajectorypathtype"), Some("TrajectoryPathType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("trajectorypath"), Some("TrajectoryPathType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spatialinterpolationcurve"), Some("SpatialInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spatialkeyframecurve"), Some("SpatialInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("gestureinterpolationcurve"), Some("GestureInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bowinggesturecurve"), Some("GestureInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pipeorganinterpolationcurve"), Some("PipeOrganInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("trackerkeyframecurve"), Some("PipeOrganInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pluckinterpolationcurve"), Some("PluckInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pluckgesturecurve"), Some("PluckInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rotaryinterpolationcurve"), Some("RotaryInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("leslieaccelerationcurve"), Some("RotaryInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("shakuhachiinterpolationcurve"), Some("ShakuhachiInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("merikaricurve"), Some("ShakuhachiInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sitarinterpolationcurve"), Some("SitarInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("meendpullcurve"), Some("SitarInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("springinterpolationcurve"), Some("SpringInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("springdispersioncurve"), Some("SpringInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("woodwindinterpolationcurve"), Some("WoodwindInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("toneholetransitioncurve"), Some("WoodwindInterpolationCurve"));
    assert_eq!(DspNodeRegistry::normalize_type_name("automationinterpolation"), Some("AutomationInterpolation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("timelineinterpolation"), Some("AutomationInterpolation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("markerconfig"), Some("MarkerConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("timelinesessionmarker"), Some("MarkerConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("automationlaneconfig"), Some("AutomationLaneConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("parameterautomationlane"), Some("AutomationLaneConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("automationeventconfig"), Some("AutomationEventConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("automationkeyframe"), Some("AutomationEventConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midimappingconfig"), Some("MidiMappingConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hardwaremidimapping"), Some("MidiMappingConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("assetconfig"), Some("AssetConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("audioassetdescriptor"), Some("AssetConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("trackerstepconfig"), Some("TrackerStepConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("fasttrackerstep"), Some("TrackerStepConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("connectionconfig"), Some("ConnectionConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("patchcordconfig"), Some("ConnectionConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("trackconfig"), Some("TrackConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("mixerchannelconfig"), Some("TrackConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("transportconfig"), Some("TransportConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("mastertransportconfig"), Some("TransportConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projectmetadata"), Some("ProjectMetadata"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projectmanifest"), Some("ProjectMetadata"));
}

#[test]
fn test_tier126_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1256, "Inventory must contain at least 1256 DSP modules");
    assert!(registry.list_all().len() >= 1256, "Registry list_all must be >= 1256");

    let tier126_nodes = [
        ("ProjectConfig", DspNodeCategory::Utility),
        ("SequenceConfig", DspNodeCategory::Utility),
        ("NodeConfig", DspNodeCategory::Utility),
        ("SystemSettings", DspNodeCategory::Utility),
        ("CrashDump", DspNodeCategory::Utility),
        ("CrashDumpSummaryReport", DspNodeCategory::Utility),
        ("RecoveryPoint", DspNodeCategory::Utility),
        ("RenderJobSpec", DspNodeCategory::Utility),
        ("CrdtOp", DspNodeCategory::Utility),
        ("VectorClock", DspNodeCategory::Utility),
        ("RemoteUserCursor", DspNodeCategory::Utility),
        ("NetworkStatus", DspNodeCategory::Utility),
        ("LuaScriptConfig", DspNodeCategory::Utility),
        ("LuaScriptErrorRecovery", DspNodeCategory::Utility),
        ("LuaScriptInfo", DspNodeCategory::Utility),
        ("LuaTestRunner", DspNodeCategory::Utility),
        ("LuaTestResult", DspNodeCategory::Utility),
        ("LuaUsageAnalytics", DspNodeCategory::Utility),
        ("MarketplacePlugin", DspNodeCategory::Utility),
        ("DependencyAuditReport", DspNodeCategory::Utility),
        ("WorkspaceCrateAudit", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier126_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("projectconfig"), Some("ProjectConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projectfile"), Some("ProjectConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sequenceconfig"), Some("SequenceConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("arrangementclip"), Some("SequenceConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nodeconfig"), Some("NodeConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dspnodeconfig"), Some("NodeConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("systemsettings"), Some("SystemSettings"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dawsettings"), Some("SystemSettings"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crashdump"), Some("CrashDump"));
    assert_eq!(DspNodeRegistry::normalize_type_name("telemetrycrashdump"), Some("CrashDump"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crashdumpsummaryreport"), Some("CrashDumpSummaryReport"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stabilitysummary"), Some("CrashDumpSummaryReport"));
    assert_eq!(DspNodeRegistry::normalize_type_name("recoverypoint"), Some("RecoveryPoint"));
    assert_eq!(DspNodeRegistry::normalize_type_name("backupsnapshotpoint"), Some("RecoveryPoint"));
    assert_eq!(DspNodeRegistry::normalize_type_name("renderjobspec"), Some("RenderJobSpec"),);
    assert_eq!(DspNodeRegistry::normalize_type_name("offlinerenderspec"), Some("RenderJobSpec"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crdtop"), Some("CrdtOp"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crdtmutationop"), Some("CrdtOp"));
    assert_eq!(DspNodeRegistry::normalize_type_name("collaborativeop"), Some("CrdtOp"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vectorclock"), Some("VectorClock"));
    assert_eq!(DspNodeRegistry::normalize_type_name("causalvectorclock"), Some("VectorClock"));
    assert_eq!(DspNodeRegistry::normalize_type_name("remoteusercursor"), Some("RemoteUserCursor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("peercursor"), Some("RemoteUserCursor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("networkstatus"), Some("NetworkStatus"));
    assert_eq!(DspNodeRegistry::normalize_type_name("peernetworkstatus"), Some("NetworkStatus"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luascriptconfig"), Some("LuaScriptConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("proceduralluaconfig"), Some("LuaScriptConfig"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luascripterrorrecovery"), Some("LuaScriptErrorRecovery"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luafaulttolerance"), Some("LuaScriptErrorRecovery"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luascriptinfo"), Some("LuaScriptInfo"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luascriptmanifest"), Some("LuaScriptInfo"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luatestrunner"), Some("LuaTestRunner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luadspunitrunner"), Some("LuaTestRunner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luatestresult"), Some("LuaTestResult"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luatestverdict"), Some("LuaTestResult"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luausageanalytics"), Some("LuaUsageAnalytics"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luascriptprofiler"), Some("LuaUsageAnalytics"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luacycleprofiler"), Some("LuaUsageAnalytics"));
    assert_eq!(DspNodeRegistry::normalize_type_name("marketplaceplugin"), Some("MarketplacePlugin"));
    assert_eq!(DspNodeRegistry::normalize_type_name("communityplugin"), Some("MarketplacePlugin"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dependencyauditreport"), Some("DependencyAuditReport"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cargoauditreport"), Some("DependencyAuditReport"));
    assert_eq!(DspNodeRegistry::normalize_type_name("workspacecrateaudit"), Some("WorkspaceCrateAudit"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crateintegrityvalidator"), Some("WorkspaceCrateAudit"));
}

#[test]
fn test_tier127_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1277, "Inventory must contain at least 1277 DSP modules");
    assert!(registry.list_all().len() >= 1277, "Registry list_all must be >= 1277");

    let tier127_nodes = [
        ("GrandPianoProfile", DspNodeCategory::AcousticPhysicalModel),
        ("JawariProfile", DspNodeCategory::AcousticPhysicalModel),
        ("ModalExcitationType", DspNodeCategory::AcousticPhysicalModel),
        ("AuditedCrateDependency", DspNodeCategory::Utility),
        ("LuaAutomationOnlyGuard", DspNodeCategory::Utility),
        ("LuaClipboard", DspNodeCategory::Utility),
        ("LuaFileWatcher", DspNodeCategory::Utility),
        ("LuaGitScriptTracker", DspNodeCategory::Utility),
        ("LuaProjectBuilder", DspNodeCategory::Utility),
        ("LuaScriptAnalytics", DspNodeCategory::Utility),
        ("LuaScriptInspectorState", DspNodeCategory::Utility),
        ("MarketplaceScriptEntry", DspNodeCategory::Utility),
        ("ScriptMergeConflict", DspNodeCategory::Utility),
        ("ProjectError", DspNodeCategory::Utility),
        ("CloudPullRequest", DspNodeCategory::Utility),
        ("PresetComment", DspNodeCategory::Utility),
        ("UserSessionMetric", DspNodeCategory::Utility),
        ("TelemetryEvent", DspNodeCategory::Utility),
        ("GitBlameEntry", DspNodeCategory::Utility),
        ("ScriptBlameInfo", DspNodeCategory::Utility),
        ("ScriptExecutionLog", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier127_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("grandpianovoicing"), Some("GrandPianoProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("grandpianoacoustic"), Some("GrandPianoProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sitarjawariprofile"), Some("JawariProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("jivadamping"), Some("JawariProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("modalexcitationmode"), Some("ModalExcitationType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("modalstrikepluckbow"), Some("ModalExcitationType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("auditedcratedependency"), Some("AuditedCrateDependency"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cratedependencyaudit"), Some("AuditedCrateDependency"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luaautomationonlyguard"), Some("LuaAutomationOnlyGuard"));
    assert_eq!(DspNodeRegistry::normalize_type_name("automationonlyguard"), Some("LuaAutomationOnlyGuard"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luaclipboard"), Some("LuaClipboard"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clipboardbuffer"), Some("LuaClipboard"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luafilewatcher"), Some("LuaFileWatcher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scriptfilewatcher"), Some("LuaFileWatcher"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luagitscripttracker"), Some("LuaGitScriptTracker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scriptgittracker"), Some("LuaGitScriptTracker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luaprojectbuilder"), Some("LuaProjectBuilder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("proceduralprojectbuilder"), Some("LuaProjectBuilder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luascriptanalytics"), Some("LuaScriptAnalytics"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luaperfanalytics"), Some("LuaScriptAnalytics"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luascriptinspectorstate"), Some("LuaScriptInspectorState"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scriptinspector"), Some("LuaScriptInspectorState"));
    assert_eq!(DspNodeRegistry::normalize_type_name("marketplacescriptentry"), Some("MarketplaceScriptEntry"));
    assert_eq!(DspNodeRegistry::normalize_type_name("communityscriptentry"), Some("MarketplaceScriptEntry"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scriptmergeconflict"), Some("ScriptMergeConflict"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scriptconflictresolver"), Some("ScriptMergeConflict"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projecterror"), Some("ProjectError"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projecttomlerror"), Some("ProjectError"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cloudpullrequest"), Some("CloudPullRequest"));
    assert_eq!(DspNodeRegistry::normalize_type_name("collaborativepr"), Some("CloudPullRequest"));
    assert_eq!(DspNodeRegistry::normalize_type_name("presetcomment"), Some("PresetComment"));
    assert_eq!(DspNodeRegistry::normalize_type_name("communitypresetreview"), Some("PresetComment"));
    assert_eq!(DspNodeRegistry::normalize_type_name("usersessionmetric"), Some("UserSessionMetric"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dsploadtelemetry"), Some("UserSessionMetric"));
    assert_eq!(DspNodeRegistry::normalize_type_name("telemetryevent"), Some("TelemetryEvent"));
    assert_eq!(DspNodeRegistry::normalize_type_name("diagnosticevent"), Some("TelemetryEvent"));
    assert_eq!(DspNodeRegistry::normalize_type_name("gitblameentry"), Some("GitBlameEntry"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clipblameinfo"), Some("GitBlameEntry"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scriptblameinfo"), Some("ScriptBlameInfo"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luascriptblame"), Some("ScriptBlameInfo"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scriptexecutionlog"), Some("ScriptExecutionLog"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luacycleprofilerlog"), Some("ScriptExecutionLog"));
}

#[test]
fn test_tier128_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1298, "Inventory must contain at least 1298 DSP modules");
    assert!(registry.list_all().len() >= 1298, "Registry list_all must be >= 1298");

    let tier128_nodes = [
        ("BowedInstrument", DspNodeCategory::AcousticPhysicalModel),
        ("ExcitationType", DspNodeCategory::AcousticPhysicalModel),
        ("HornFlarePreset", DspNodeCategory::AcousticPhysicalModel),
        ("HornMuteType", DspNodeCategory::AcousticPhysicalModel),
        ("MeshBoundaryType", DspNodeCategory::AcousticPhysicalModel),
        ("RagaScale", DspNodeCategory::AcousticPhysicalModel),
        ("RosinType", DspNodeCategory::AcousticPhysicalModel),
        ("GrainWindowType", DspNodeCategory::SamplerSlicer),
        ("TubeTopology", DspNodeCategory::DistortionSaturation),
        ("WallMaterial", DspNodeCategory::SpatialSurround),
        ("ColorMappingMode", DspNodeCategory::SpectralResynthesis),
        ("FrequencyMapping", DspNodeCategory::SpectralResynthesis),
        ("CadenceType", DspNodeCategory::Modulation),
        ("Interpolation", DspNodeCategory::Modulation),
        ("CloudPresetEntry", DspNodeCategory::Utility),
        ("CloudRenderJob", DspNodeCategory::Utility),
        ("CrashReport", DspNodeCategory::Utility),
        ("TelemetryManager", DspNodeCategory::Utility),
        ("UserAccount", DspNodeCategory::Utility),
        ("UpdateChecker", DspNodeCategory::Utility),
        ("GdprNotice", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier128_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("bowedstringinstrument"), Some("BowedInstrument"));
    assert_eq!(DspNodeRegistry::normalize_type_name("physicalbowedinstrument"), Some("BowedInstrument"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stringexcitationtype"), Some("ExcitationType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hammerexcitationdynamics"), Some("ExcitationType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("brasshornflare"), Some("HornFlarePreset"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bellflarepreset"), Some("HornFlarePreset"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticbrassmute"), Some("HornMuteType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bellmuteprofile"), Some("HornMuteType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("meshboundaryphysics"), Some("MeshBoundaryType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("resonatingmeshboundary"), Some("MeshBoundaryType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("indianragascale"), Some("RagaScale"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ragashrutituning"), Some("RagaScale"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bowrosintype"), Some("RosinType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("frictionrosinformula"), Some("RosinType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granularwindowtype"), Some("GrainWindowType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("grainenvelopewindow"), Some("GrainWindowType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tubecircuittopology"), Some("TubeTopology"));
    assert_eq!(DspNodeRegistry::normalize_type_name("valvecircuittopology"), Some("TubeTopology"));
    assert_eq!(DspNodeRegistry::normalize_type_name("roomwallmaterial"), Some("WallMaterial"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spacewallmaterial"), Some("WallMaterial"));
    assert_eq!(DspNodeRegistry::normalize_type_name("colorharmonicmapping"), Some("ColorMappingMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectrogramcolortoharmonic"), Some("ColorMappingMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralfrequencymapping"), Some("FrequencyMapping"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectrogramfrequencyaxis"), Some("FrequencyMapping"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harmoniccadencetype"), Some("CadenceType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cadenceresolutiontarget"), Some("CadenceType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("automationinterpolationmode"), Some("Interpolation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("curvetransferinterpolation"), Some("Interpolation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cloudcrdtpreset"), Some("CloudPresetEntry"));
    assert_eq!(DspNodeRegistry::normalize_type_name("collaborativepresetentry"), Some("CloudPresetEntry"));
    assert_eq!(DspNodeRegistry::normalize_type_name("distributedrenderjob"), Some("CloudRenderJob"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cloudrenderfarmjob"), Some("CloudRenderJob"));
    assert_eq!(DspNodeRegistry::normalize_type_name("enginecrashreport"), Some("CrashReport"));
    assert_eq!(DspNodeRegistry::normalize_type_name("paniccrashreport"), Some("CrashReport"));
    assert_eq!(DspNodeRegistry::normalize_type_name("enginetelemetrymanager"), Some("TelemetryManager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dsploadtelemetrymanager"), Some("TelemetryManager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clouduseraccount"), Some("UserAccount"));
    assert_eq!(DspNodeRegistry::normalize_type_name("summoneruseraccount"), Some("UserAccount"));
    assert_eq!(DspNodeRegistry::normalize_type_name("softwareupdatechecker"), Some("UpdateChecker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("releaseupdatechecker"), Some("UpdateChecker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("gdprprivacycompliance"), Some("GdprNotice"));
    assert_eq!(DspNodeRegistry::normalize_type_name("gdprdataprivacy"), Some("GdprNotice"));
}

#[test]
fn test_tier129_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1319, "Inventory must contain at least 1319 DSP modules");
    assert!(registry.list_all().len() >= 1319, "Registry list_all must be >= 1319");

    let tier129_nodes = [
        ("ParamUpdate", DspNodeCategory::Utility),
        ("GraphRunner", DspNodeCategory::Utility),
        ("NodeFactory", DspNodeCategory::Utility),
        ("OscCommand", DspNodeCategory::Utility),
        ("OscServer", DspNodeCategory::Utility),
        ("CliBatchRenderEngine", DspNodeCategory::Utility),
        ("CliStemSeparatorEngine", DspNodeCategory::Utility),
        ("CliSfzPatchConverter", DspNodeCategory::Utility),
        ("CliMelodyGenerator", DspNodeCategory::Modulation),
        ("CliPatternGenerator", DspNodeCategory::Modulation),
        ("CliProjectMigrator", DspNodeCategory::Utility),
        ("CliProjectDiffEngine", DspNodeCategory::Utility),
        ("CliWasmPackager", DspNodeCategory::Utility),
        ("CliAdmSpatialExporter", DspNodeCategory::SpatialSurround),
        ("CliHarmonySuggester", DspNodeCategory::Modulation),
        ("CliMicrotoneTuner", DspNodeCategory::Utility),
        ("CliPiPlatformBuilder", DspNodeCategory::Utility),
        ("CliAssetVerifier", DspNodeCategory::Utility),
        ("CliAutoSlicer", DspNodeCategory::SamplerSlicer),
        ("CliSessionWatchDaemon", DspNodeCategory::Utility),
        ("CliProjectNormalizer", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier129_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("paramupdate"), Some("ParamUpdate"));
    assert_eq!(DspNodeRegistry::normalize_type_name("audioparamupdate"), Some("ParamUpdate"));
    assert_eq!(DspNodeRegistry::normalize_type_name("graphrunner"), Some("GraphRunner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("audiographrunner"), Some("GraphRunner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nodefactory"), Some("NodeFactory"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dspnodefactory"), Some("NodeFactory"));
    assert_eq!(DspNodeRegistry::normalize_type_name("osccommand"), Some("OscCommand"));
    assert_eq!(DspNodeRegistry::normalize_type_name("oscmessagerouter"), Some("OscCommand"));
    assert_eq!(DspNodeRegistry::normalize_type_name("oscserver"), Some("OscServer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("osclistener"), Some("OscServer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clibatchrenderengine"), Some("CliBatchRenderEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("batchrenderengine"), Some("CliBatchRenderEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clistemseparatorengine"), Some("CliStemSeparatorEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stemseparatorengine"), Some("CliStemSeparatorEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clisfzpatchconverter"), Some("CliSfzPatchConverter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sfzpatchconverter"), Some("CliSfzPatchConverter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("climelodygenerator"), Some("CliMelodyGenerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("melodygenerator"), Some("CliMelodyGenerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clipatterngenerator"), Some("CliPatternGenerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clicellularautomata"), Some("CliPatternGenerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliprojectmigrator"), Some("CliProjectMigrator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projectmigrator"), Some("CliProjectMigrator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliprojectdiffengine"), Some("CliProjectDiffEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projectdiffengine"), Some("CliProjectDiffEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliwasmpackager"), Some("CliWasmPackager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("webassemblypluginpackager"), Some("CliWasmPackager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliadmspatialexporter"), Some("CliAdmSpatialExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clispatialadm"), Some("CliAdmSpatialExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliharmonysuggester"), Some("CliHarmonySuggester"));
    assert_eq!(DspNodeRegistry::normalize_type_name("climodalharmony"), Some("CliHarmonySuggester"));
    assert_eq!(DspNodeRegistry::normalize_type_name("climicrotonetuner"), Some("CliMicrotoneTuner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("microtonetuner"), Some("CliMicrotoneTuner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clipiplatformbuilder"), Some("CliPiPlatformBuilder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("piplatformbuilder"), Some("CliPiPlatformBuilder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliassetverifier"), Some("CliAssetVerifier"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clisampleverifier"), Some("CliAssetVerifier"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliautoslicer"), Some("CliAutoSlicer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clitransientslicer"), Some("CliAutoSlicer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clisessionwatchdaemon"), Some("CliSessionWatchDaemon"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sessionwatchdaemon"), Some("CliSessionWatchDaemon"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliprojectnormalizer"), Some("CliProjectNormalizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliprojectformatter"), Some("CliProjectNormalizer"));
}

#[test]
fn test_tier130_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1340, "Inventory must contain at least 1340 DSP modules");
    assert!(registry.list_all().len() >= 1340, "Registry list_all must be >= 1340");

    let tier130_nodes = [
        ("CliProjectInitializer", DspNodeCategory::Utility),
        ("CliStubRenderer", DspNodeCategory::Utility),
        ("CliWavRenderer", DspNodeCategory::Utility),
        ("CliBatchManifestRenderer", DspNodeCategory::Utility),
        ("CliPatchExporter", DspNodeCategory::Utility),
        ("CliClapPluginExporter", DspNodeCategory::Utility),
        ("CliCommitHistoryViewer", DspNodeCategory::Utility),
        ("CliUndoManager", DspNodeCategory::Utility),
        ("CliRedoManager", DspNodeCategory::Utility),
        ("CliGitHubPrCreator", DspNodeCategory::Utility),
        ("CliLivePlayerEngine", DspNodeCategory::Utility),
        ("CliAssetManager", DspNodeCategory::Utility),
        ("CliProjectValidator", DspNodeCategory::Utility),
        ("CliDspProfiler", DspNodeCategory::Utility),
        ("CliPresetBaker", DspNodeCategory::Utility),
        ("CliMultiStemExporter", DspNodeCategory::Utility),
        ("CliGrooveHumanizer", DspNodeCategory::Modulation),
        ("CliAutomationThinner", DspNodeCategory::Modulation),
        ("CliAudioDeviceEnumerator", DspNodeCategory::Utility),
        ("CliTempoMapExtractor", DspNodeCategory::Modulation),
        ("CliScriptEvaluator", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier130_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("cliprojectinitializer"), Some("CliProjectInitializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projectinitializer"), Some("CliProjectInitializer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clistubrenderer"), Some("CliStubRenderer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("stubrenderer"), Some("CliStubRenderer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliwavrenderer"), Some("CliWavRenderer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wavrenderer"), Some("CliWavRenderer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clibatchmanifestrenderer"), Some("CliBatchManifestRenderer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("batchmanifestrenderer"), Some("CliBatchManifestRenderer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clipatchexporter"), Some("CliPatchExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("patchexporter"), Some("CliPatchExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliclappluginexporter"), Some("CliClapPluginExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clappluginexporter"), Some("CliClapPluginExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clicommithistoryviewer"), Some("CliCommitHistoryViewer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("commithistoryviewer"), Some("CliCommitHistoryViewer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliundomanager"), Some("CliUndoManager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("undomanager"), Some("CliUndoManager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliredomanager"), Some("CliRedoManager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("redomanager"), Some("CliRedoManager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cligithubprcreator"), Some("CliGitHubPrCreator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("githubprcreator"), Some("CliGitHubPrCreator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliliveplayerengine"), Some("CliLivePlayerEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("liveplayerengine"), Some("CliLivePlayerEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliassetmanager"), Some("CliAssetManager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("assetmanager"), Some("CliAssetManager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliprojectvalidator"), Some("CliProjectValidator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projectschemavalidator"), Some("CliProjectValidator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clidspprofiler"), Some("CliDspProfiler"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliaudiothreadprofiler"), Some("CliDspProfiler"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clipresetbaker"), Some("CliPresetBaker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliofflinepresetbaker"), Some("CliPresetBaker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("climultistemexporter"), Some("CliMultiStemExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multistemexporter"), Some("CliMultiStemExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cligroovehumanizer"), Some("CliGrooveHumanizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clitickinghumanizer"), Some("CliGrooveHumanizer"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliautomationthinner"), Some("CliAutomationThinner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rdpatomationthinner"), Some("CliAutomationThinner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliaudiodeviceenumerator"), Some("CliAudioDeviceEnumerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("audiodeviceenumerator"), Some("CliAudioDeviceEnumerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clitempomapextractor"), Some("CliTempoMapExtractor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tempomapgridextractor"), Some("CliTempoMapExtractor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliscriptevaluator"), Some("CliScriptEvaluator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scriptevaluator"), Some("CliScriptEvaluator"));
}

#[test]
fn test_tier131_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1361, "Inventory must contain at least 1361 DSP modules");
    assert!(registry.list_all().len() >= 1361, "Registry list_all must be >= 1361");

    let tier131_nodes = [
        ("CliBatchAudioConverter", DspNodeCategory::Utility),
        ("CliProjectZipBackup", DspNodeCategory::Utility),
        ("CliAbletonExporter", DspNodeCategory::Utility),
        ("CliAbletonClipImporter", DspNodeCategory::Utility),
        ("CliReaperExporter", DspNodeCategory::Utility),
        ("CliDawprojectExporter", DspNodeCategory::Utility),
        ("CliDawprojectImporter", DspNodeCategory::Utility),
        ("CliMidiFileExporter", DspNodeCategory::Utility),
        ("CliMidiFileImporter", DspNodeCategory::Utility),
        ("CliGraphSvgExporter", DspNodeCategory::Utility),
        ("CliAutomationCsvExporter", DspNodeCategory::Modulation),
        ("CliAutomationCsvImporter", DspNodeCategory::Modulation),
        ("CliAudioBenchmarkRunner", DspNodeCategory::Utility),
        ("CliScriptTestRunner", DspNodeCategory::Utility),
        ("CliScriptReplHarness", DspNodeCategory::Utility),
        ("CliScriptAutomationRunner", DspNodeCategory::Modulation),
        ("CliScriptSecurityAuditor", DspNodeCategory::Utility),
        ("CliScriptFormatter", DspNodeCategory::Utility),
        ("CliScriptLinter", DspNodeCategory::Utility),
        ("CliScriptMinifier", DspNodeCategory::Utility),
        ("CliScriptDocGenerator", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier131_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("clibatchaudioconverter"), Some("CliBatchAudioConverter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("batchaudioconverter"), Some("CliBatchAudioConverter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliprojectzipbackup"), Some("CliProjectZipBackup"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projectzipbackup"), Some("CliProjectZipBackup"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliabletonexporter"), Some("CliAbletonExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("abletonexporter"), Some("CliAbletonExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliabletonclipimporter"), Some("CliAbletonClipImporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("abletonclipimporter"), Some("CliAbletonClipImporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clireaperexporter"), Some("CliReaperExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("reaperexporter"), Some("CliReaperExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clidawprojectexporter"), Some("CliDawprojectExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dawprojectexporter"), Some("CliDawprojectExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clidawprojectimporter"), Some("CliDawprojectImporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("dawprojectimporter"), Some("CliDawprojectImporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("climidifileexporter"), Some("CliMidiFileExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midifileexporter"), Some("CliMidiFileExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("climidifileimporter"), Some("CliMidiFileImporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("midifileimporter"), Some("CliMidiFileImporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cligraphsvgexporter"), Some("CliGraphSvgExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("graphsvgexporter"), Some("CliGraphSvgExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliautomationcsvexporter"), Some("CliAutomationCsvExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("automationcsvexporter"), Some("CliAutomationCsvExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliautomationcsvimporter"), Some("CliAutomationCsvImporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("automationcsvimporter"), Some("CliAutomationCsvImporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliaudiobenchmarkrunner"), Some("CliAudioBenchmarkRunner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("audiobenchmarkrunner"), Some("CliAudioBenchmarkRunner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliscripttestrunner"), Some("CliScriptTestRunner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scripttestrunner"), Some("CliScriptTestRunner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliscriptreplharness"), Some("CliScriptReplHarness"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scriptreplharness"), Some("CliScriptReplHarness"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliscriptautomationrunner"), Some("CliScriptAutomationRunner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scriptautomationrunner"), Some("CliScriptAutomationRunner"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliscriptsecurityauditor"), Some("CliScriptSecurityAuditor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scriptsecurityauditor"), Some("CliScriptSecurityAuditor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliscriptformatter"), Some("CliScriptFormatter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scriptformatter"), Some("CliScriptFormatter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliscriptlinter"), Some("CliScriptLinter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scriptlinter"), Some("CliScriptLinter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliscriptminifier"), Some("CliScriptMinifier"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scriptminifier"), Some("CliScriptMinifier"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cliscriptdocgenerator"), Some("CliScriptDocGenerator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("scriptdocgenerator"), Some("CliScriptDocGenerator"));
}

#[test]
fn test_tier132_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1382, "Inventory must contain at least 1382 DSP modules");
    assert!(registry.list_all().len() >= 1382, "Registry list_all must be >= 1382");

    let tier132_nodes = [
        ("AudioWatermarkEmbedder", DspNodeCategory::Utility),
        ("AudioWatermarkExtractor", DspNodeCategory::Utility),
        ("WaveformPngExporter", DspNodeCategory::Utility),
        ("SpectrogramPngExporter", DspNodeCategory::Utility),
        ("PianoRollPngExporter", DspNodeCategory::Utility),
        ("ProjectLayoutPdfExporter", DspNodeCategory::Utility),
        ("SessionNotesPdfExporter", DspNodeCategory::Utility),
        ("ProjectAes256Encryptor", DspNodeCategory::Utility),
        ("ProjectAes256Decryptor", DspNodeCategory::Utility),
        ("GitChangeAttributor", DspNodeCategory::Utility),
        ("TomlConflictResolver", DspNodeCategory::Utility),
        ("VideoMetadataExporter", DspNodeCategory::Utility),
        ("LuaBytecodeCompiler", DspNodeCategory::Utility),
        ("LuaAstLinter", DspNodeCategory::Utility),
        ("LuaForeignFunctionBridge", DspNodeCategory::Utility),
        ("LuaMemoryWatchdog", DspNodeCategory::Utility),
        ("LuaCustomDspSandbox", DspNodeCategory::Modulation),
        ("LuaBytecodeDisassembler", DspNodeCategory::Utility),
        ("LuaScriptMergeDetector", DspNodeCategory::Utility),
        ("LuaSpectralBufferHook", DspNodeCategory::Modulation),
        ("LuaTimerScheduler", DspNodeCategory::Modulation),
    ];

    for (name, expected_cat) in tier132_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing from registry", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("audiowatermarkembedder"), Some("AudioWatermarkEmbedder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("watermarkembedder"), Some("AudioWatermarkEmbedder"));
    assert_eq!(DspNodeRegistry::normalize_type_name("audiowatermarkextractor"), Some("AudioWatermarkExtractor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("watermarkextractor"), Some("AudioWatermarkExtractor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("waveformpngexporter"), Some("WaveformPngExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("waveformpng"), Some("WaveformPngExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectrogrampngexporter"), Some("SpectrogramPngExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectrogrampng"), Some("SpectrogramPngExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pianorollpngexporter"), Some("PianoRollPngExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pianorollpng"), Some("PianoRollPngExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projectlayoutpdfexporter"), Some("ProjectLayoutPdfExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projectlayoutpdf"), Some("ProjectLayoutPdfExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sessionnotespdfexporter"), Some("SessionNotesPdfExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sessionnotespdf"), Some("SessionNotesPdfExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projectaes256encryptor"), Some("ProjectAes256Encryptor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projectaes256"), Some("ProjectAes256Encryptor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projectaes256decryptor"), Some("ProjectAes256Decryptor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("projectaes256decrypt"), Some("ProjectAes256Decryptor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("gitchangeattributor"), Some("GitChangeAttributor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("changeattributor"), Some("GitChangeAttributor"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tomlconflictresolver"), Some("TomlConflictResolver"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tomlconflict"), Some("TomlConflictResolver"));
    assert_eq!(DspNodeRegistry::normalize_type_name("videometadataexporter"), Some("VideoMetadataExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("videometadata"), Some("VideoMetadataExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luabytecodecompiler"), Some("LuaBytecodeCompiler"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luacompiler"), Some("LuaBytecodeCompiler"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luaastlinter"), Some("LuaAstLinter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lualinter"), Some("LuaAstLinter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luaforeignfunctionbridge"), Some("LuaForeignFunctionBridge"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luaffibridge"), Some("LuaForeignFunctionBridge"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luamemorywatchdog"), Some("LuaMemoryWatchdog"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luagcwatchdog"), Some("LuaMemoryWatchdog"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luacustomdspsandbox"), Some("LuaCustomDspSandbox"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luadspsandbox"), Some("LuaCustomDspSandbox"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luabytecodedisassembler"), Some("LuaBytecodeDisassembler"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luadisassembler"), Some("LuaBytecodeDisassembler"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luascriptmergedetector"), Some("LuaScriptMergeDetector"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luamergedetector"), Some("LuaScriptMergeDetector"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luaspectralbufferhook"), Some("LuaSpectralBufferHook"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luaspectralhook"), Some("LuaSpectralBufferHook"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luatimerscheduler"), Some("LuaTimerScheduler"));
    assert_eq!(DspNodeRegistry::normalize_type_name("musicalbeattimer"), Some("LuaTimerScheduler"));
}


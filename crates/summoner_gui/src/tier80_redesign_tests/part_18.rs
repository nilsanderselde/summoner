#[allow(unused_imports)]
use super::*;

#[test]
fn test_tier122_modern_gui_dsp_module_coverage_and_presets() {
    let registry = crate::dsp_node_ui::DspNodeRegistry::new();
    let inv = crate::dsp_node_ui::DspNodeRegistry::inventory();
    assert!(
        inv.len() >= 1172,
        "Inventory must contain at least 1172 DSP modules"
    );
    assert!(
        registry.list_all().len() >= 1172,
        "Registry list_all must be >= 1172"
    );

    // 1. Verify Tier 122 modules have valid categories and >= 5 parameters
    let tier122_modules = [
        (
            "ModalMaterialPreset",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "ModulationCurve",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "ModulationSourceId",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        ("NoiseType", crate::dsp_node_ui::DspNodeCategory::Oscillator),
        ("PluginFormat", crate::dsp_node_ui::DspNodeCategory::Utility),
        (
            "RingModWaveform",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "RotarySpeed",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "ShakuhachiFluteLength",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "SidechainTapPoint",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "SliceAlgorithm",
            crate::dsp_node_ui::DspNodeCategory::SamplerSlicer,
        ),
        (
            "SongSectionType",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        ("TargetCurve", crate::dsp_node_ui::DspNodeCategory::NeuralAi),
        (
            "TargetTimbre",
            crate::dsp_node_ui::DspNodeCategory::NeuralAi,
        ),
        (
            "TuningRemapMode",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        ("MidiEvent", crate::dsp_node_ui::DspNodeCategory::Utility),
        (
            "HarmonicFunction",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "IsomorphicLayoutType",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "LaunchQuantize",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        ("LaunchMode", crate::dsp_node_ui::DspNodeCategory::Utility),
        (
            "FollowActionType",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "LooperState",
            crate::dsp_node_ui::DspNodeCategory::SamplerSlicer,
        ),
    ];

    for (name, expected_cat) in tier122_modules {
        let desc = registry
            .get(name)
            .unwrap_or_else(|| panic!("Tier 122 module {} missing", name));
        assert_eq!(
            desc.category, expected_cat,
            "Category mismatch for {}",
            name
        );
        assert!(
            desc.params.len() >= 5,
            "Module {} must have >= 5 params, found {}",
            name,
            desc.params.len()
        );
        assert!(
            crate::dsp_node_ui::DspNodeRegistry::create_node_ui(name).is_some(),
            "create_node_ui failed for {}",
            name
        );
    }

    // 2. Normalization verification
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("modalmaterialpreset"),
        Some("ModalMaterialPreset")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("modalsynthesisprofile"),
        Some("ModalMaterialPreset")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("modulationcurve"),
        Some("ModulationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("modcurve"),
        Some("ModulationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("modulationsourceid"),
        Some("ModulationSourceId")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("modulationsource"),
        Some("ModulationSourceId")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("noisetype"),
        Some("NoiseType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("noisecolor"),
        Some("NoiseType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pluginformat"),
        Some("PluginFormat")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audiopluginformat"),
        Some("PluginFormat")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("ringmodwaveform"),
        Some("RingModWaveform")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("ringmodcarrier"),
        Some("RingModWaveform")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("rotaryspeed"),
        Some("RotarySpeed")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("lesliespeed"),
        Some("RotarySpeed")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("shakuhachiflutelength"),
        Some("ShakuhachiFluteLength")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("shakuhachilength"),
        Some("ShakuhachiFluteLength")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sidechaintappoint"),
        Some("SidechainTapPoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sidechaintap"),
        Some("SidechainTapPoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("slicealgorithm"),
        Some("SliceAlgorithm")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("autosliceralgorithm"),
        Some("SliceAlgorithm")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("songsectiontype"),
        Some("SongSectionType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("aisongsection"),
        Some("SongSectionType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("targetcurve"),
        Some("TargetCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("aimasteringcurve"),
        Some("TargetCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("targettimbre"),
        Some("TargetTimbre")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("spectralneuraltimbre"),
        Some("TargetTimbre")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("tuningremapmode"),
        Some("TuningRemapMode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("tuningmatrixmode"),
        Some("TuningRemapMode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midievent"),
        Some("MidiEvent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("realtimemidievent"),
        Some("MidiEvent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("harmonicfunction"),
        Some("HarmonicFunction")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cadenceharmonicfunction"),
        Some("HarmonicFunction")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("isomorphiclayouttype"),
        Some("IsomorphicLayoutType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("wickihaydenlayout"),
        Some("IsomorphicLayoutType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("launchquantize"),
        Some("LaunchQuantize")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clipquantize"),
        Some("LaunchQuantize")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("launchmode"),
        Some("LaunchMode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliplaunchmode"),
        Some("LaunchMode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("followactiontype"),
        Some("FollowActionType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("generativefollowaction"),
        Some("FollowActionType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("looperstate"),
        Some("LooperState")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sessionlooperstate"),
        Some("LooperState")
    );

    // 3. Verify interactive AwardWinningGuiView selects Tier 122 preset nodes
    let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
    let ctx = eframe::egui::Context::default();

    let presets = [
        (
            "Modal Vibraphone & Marimba Wood Acoustic Resonator",
            "ModalMaterialPreset",
        ),
        (
            "Non-Linear SmoothStep Modulation Curve & Matrix Router",
            "ModulationCurve",
        ),
        (
            "AI Autonomous Mastering Target Pop & Club Spectral Curve",
            "TargetCurve",
        ),
        (
            "Deep Neural Audio Voice Morphing & Resynthesis Engine",
            "TargetTimbre",
        ),
    ];

    for (preset_name, target_node) in presets {
        view.top_bar_state.selected_preset = preset_name.to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some(target_node.to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some(target_node.to_string())
        );
    }
}
#[test]
fn test_tier123_modern_gui_dsp_module_coverage_and_presets() {
    let registry = crate::dsp_node_ui::DspNodeRegistry::new();
    let inv = crate::dsp_node_ui::DspNodeRegistry::inventory();
    assert!(
        inv.len() >= 1193,
        "Inventory must contain at least 1193 DSP modules"
    );
    assert!(
        registry.list_all().len() >= 1193,
        "Registry list_all must be >= 1193"
    );

    // 1. Verify Tier 123 modules have valid categories and >= 5 parameters
    let tier123_modules = [
        (
            "ArpDirection",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "AutomationMode",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "BitDepth",
            crate::dsp_node_ui::DspNodeCategory::DynamicsMaster,
        ),
        ("ChapterType", crate::dsp_node_ui::DspNodeCategory::Utility),
        ("ChatMessage", crate::dsp_node_ui::DspNodeCategory::Utility),
        ("ClipContent", crate::dsp_node_ui::DspNodeCategory::Utility),
        ("CloudBranch", crate::dsp_node_ui::DspNodeCategory::Utility),
        (
            "CloudProjectTemplate",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CrashSeverity",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "GrooveTemplate",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "LooperCommand",
            crate::dsp_node_ui::DspNodeCategory::SamplerSlicer,
        ),
        (
            "LooperQuantize",
            crate::dsp_node_ui::DspNodeCategory::SamplerSlicer,
        ),
        (
            "LooperSyncMode",
            crate::dsp_node_ui::DspNodeCategory::SamplerSlicer,
        ),
        (
            "MarkovOrder",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        ("MatrixEvent", crate::dsp_node_ui::DspNodeCategory::Utility),
        (
            "MidiMappingType",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "MutationStrategy",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "PolyrhythmicDivision",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        ("SlotState", crate::dsp_node_ui::DspNodeCategory::Utility),
        (
            "StemExportFormat",
            crate::dsp_node_ui::DspNodeCategory::DynamicsMaster,
        ),
        (
            "StrumDirection",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
    ];

    for (name, expected_cat) in tier123_modules {
        let desc = registry
            .get(name)
            .unwrap_or_else(|| panic!("Tier 123 module {} missing", name));
        assert_eq!(
            desc.category, expected_cat,
            "Category mismatch for {}",
            name
        );
        assert!(
            desc.params.len() >= 5,
            "Module {} must have >= 5 params, found {}",
            name,
            desc.params.len()
        );
        assert!(
            crate::dsp_node_ui::DspNodeRegistry::create_node_ui(name).is_some(),
            "create_node_ui failed for {}",
            name
        );
    }

    // 2. Normalization verification
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("arpdirection"),
        Some("ArpDirection")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("arpeggiatordirection"),
        Some("ArpDirection")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("automationmode"),
        Some("AutomationMode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("touchlatchwrite"),
        Some("AutomationMode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("bitdepth"),
        Some("BitDepth")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("quantizationbitdepth"),
        Some("BitDepth")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("chaptertype"),
        Some("ChapterType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("timelinechapter"),
        Some("ChapterType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("chatmessage"),
        Some("ChatMessage")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sessionchatmessage"),
        Some("ChatMessage")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clipcontent"),
        Some("ClipContent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("timelineclipcontent"),
        Some("ClipContent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cloudbranch"),
        Some("CloudBranch")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("crdtprojectbranch"),
        Some("CloudBranch")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cloudprojecttemplate"),
        Some("CloudProjectTemplate")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projectstartertemplate"),
        Some("CloudProjectTemplate")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("crashseverity"),
        Some("CrashSeverity")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("exceptionseverity"),
        Some("CrashSeverity")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("groovetemplate"),
        Some("GrooveTemplate")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("microtimingshufflegroove"),
        Some("GrooveTemplate")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("loopercommand"),
        Some("LooperCommand")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sessionloopercommand"),
        Some("LooperCommand")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("looperquantize"),
        Some("LooperQuantize")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("loopersyncquantize"),
        Some("LooperQuantize")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("loopersyncmode"),
        Some("LooperSyncMode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("multitrackloopersync"),
        Some("LooperSyncMode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("markovorder"),
        Some("MarkovOrder")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("markovharmonyorder"),
        Some("MarkovOrder")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("matrixevent"),
        Some("MatrixEvent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clipmatrixevent"),
        Some("MatrixEvent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midimappingtype"),
        Some("MidiMappingType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("miditargetmapping"),
        Some("MidiMappingType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("mutationstrategy"),
        Some("MutationStrategy")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("generativemutationstrategy"),
        Some("MutationStrategy")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("polyrhythmicdivision"),
        Some("PolyrhythmicDivision")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("polyrhythmicstepdivision"),
        Some("PolyrhythmicDivision")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("slotstate"),
        Some("SlotState")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clipslotstate"),
        Some("SlotState")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("stemexportformat"),
        Some("StemExportFormat")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("multitrackstemformat"),
        Some("StemExportFormat")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("strumdirection"),
        Some("StrumDirection")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("chordstrumdirection"),
        Some("StrumDirection")
    );

    // 3. Verify interactive AwardWinningGuiView selects Tier 123 preset nodes
    let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
    let ctx = eframe::egui::Context::default();

    let presets = [
        (
            "Dynamic Euclidean Ratchet Generative Pattern Engine",
            "MutationStrategy",
        ),
        (
            "Live Multitrack Performance Looper & Quantized Overdub",
            "LooperCommand",
        ),
        (
            "Polyphonic Chord Strumming Humanizer & Arpeggiator",
            "StrumDirection",
        ),
        (
            "Studio Mastering 32-Bit Float Multi-Stem Batch Exporter",
            "StemExportFormat",
        ),
    ];

    for (preset_name, target_node) in presets {
        view.top_bar_state.selected_preset = preset_name.to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some(target_node.to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some(target_node.to_string())
        );
    }
}

#[test]
fn test_tier124_modern_gui_dsp_module_coverage_and_presets() {
    let registry = crate::dsp_node_ui::DspNodeRegistry::new();
    let inv = crate::dsp_node_ui::DspNodeRegistry::inventory();
    assert!(
        inv.len() >= 1214,
        "Inventory must contain at least 1214 DSP modules"
    );
    assert!(
        registry.list_all().len() >= 1214,
        "Registry list_all must be >= 1214"
    );

    // 1. Verify Tier 124 modules have valid categories and >= 5 parameters
    let tier124_modules = [
        (
            "NavigationCommand",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "LicenseCompliance",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "LuaScriptSandboxMode",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "LuaDrawCommand",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "WorkspaceRole",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CrdtOperationType",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "SfzLoopMode",
            crate::dsp_node_ui::DspNodeCategory::SamplerSlicer,
        ),
        (
            "AudioOnsetDetector",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "FreeReedExciter",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "GitMicroCommitDag",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "GlottalFlowModel",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "ClapPluginExportConfig",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "AssetBlake3Verifier",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "HammerStrikeExciter",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "JiBridgeCoupling",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "KotoSoundboard",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "PlateReverbTank",
            crate::dsp_node_ui::DspNodeCategory::TimeSpace,
        ),
        (
            "PluckedStringWaveguide",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "SitarSoundboard",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "WindchestTracker",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "CassottoChamberShutter",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
    ];

    for (name, expected_cat) in tier124_modules {
        let desc = registry
            .get(name)
            .unwrap_or_else(|| panic!("Tier 124 module {} missing", name));
        assert_eq!(
            desc.category, expected_cat,
            "Category mismatch for {}",
            name
        );
        assert!(
            desc.params.len() >= 5,
            "Module {} must have >= 5 params, found {}",
            name,
            desc.params.len()
        );
        assert!(
            crate::dsp_node_ui::DspNodeRegistry::create_node_ui(name).is_some(),
            "create_node_ui failed for {}",
            name
        );
    }

    // 2. Normalization verification
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("navigationcommand"),
        Some("NavigationCommand")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("timelinenavigation"),
        Some("NavigationCommand")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("licensecompliance"),
        Some("LicenseCompliance")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dependencylicenseaudit"),
        Some("LicenseCompliance")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luascriptsandboxmode"),
        Some("LuaScriptSandboxMode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luasandboxmode"),
        Some("LuaScriptSandboxMode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luadrawcommand"),
        Some("LuaDrawCommand")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("gpudrawcommand"),
        Some("LuaDrawCommand")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("workspacerole"),
        Some("WorkspaceRole")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("collaborativerole"),
        Some("WorkspaceRole")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("crdtoperationtype"),
        Some("CrdtOperationType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("crdtsyncoperation"),
        Some("CrdtOperationType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sfzloopmode"),
        Some("SfzLoopMode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sampleloopmode"),
        Some("SfzLoopMode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audioonsetdetector"),
        Some("AudioOnsetDetector")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("spectralfluxonset"),
        Some("AudioOnsetDetector")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("freereedexciter"),
        Some("FreeReedExciter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("aeroelasticreed"),
        Some("FreeReedExciter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("gitmicrocommitdag"),
        Some("GitMicroCommitDag")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sessioncommitdag"),
        Some("GitMicroCommitDag")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("glottalflowmodel"),
        Some("GlottalFlowModel")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("rosenbergglottalflow"),
        Some("GlottalFlowModel")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clappluginexportconfig"),
        Some("ClapPluginExportConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("patchexportclap"),
        Some("ClapPluginExportConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("assetblake3verifier"),
        Some("AssetBlake3Verifier")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audiointegrityverifier"),
        Some("AssetBlake3Verifier")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("hammerstrikeexciter"),
        Some("HammerStrikeExciter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("feltcontactdynamics"),
        Some("HammerStrikeExciter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("jibridgecoupling"),
        Some("JiBridgeCoupling")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("jibridgemodel"),
        Some("JiBridgeCoupling")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("kotosoundboard"),
        Some("KotoSoundboard")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("kotoacousticbody"),
        Some("KotoSoundboard")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("platereverbtank"),
        Some("PlateReverbTank")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("emt140platetank"),
        Some("PlateReverbTank")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pluckedstringwaveguide"),
        Some("PluckedStringWaveguide")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("commutedwaveguidestring"),
        Some("PluckedStringWaveguide")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sitarsoundboard"),
        Some("SitarSoundboard")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("tablisoundboard"),
        Some("SitarSoundboard")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("windchesttracker"),
        Some("WindchestTracker")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("organwindpressure"),
        Some("WindchestTracker")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cassottochambershutter"),
        Some("CassottoChamberShutter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("tonechambershutter"),
        Some("CassottoChamberShutter")
    );

    // 3. Verify Asset Browser categorization
    use crate::views::modern_asset_browser::BrowserCategory;
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let phys_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Physical Models")
        .unwrap()
        .1;
    assert!(phys_items.contains(&"FreeReedExciter"));
    assert!(phys_items.contains(&"GlottalFlowModel"));
    assert!(phys_items.contains(&"HammerStrikeExciter"));
    assert!(phys_items.contains(&"JiBridgeCoupling"));
    assert!(phys_items.contains(&"KotoSoundboard"));
    assert!(phys_items.contains(&"PluckedStringWaveguide"));
    assert!(phys_items.contains(&"SitarSoundboard"));
    assert!(phys_items.contains(&"WindchestTracker"));
    assert!(phys_items.contains(&"CassottoChamberShutter"));

    let sampler_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Samplers & Slicers")
        .unwrap()
        .1;
    assert!(sampler_items.contains(&"SfzLoopMode"));

    let audio_fx_folders = BrowserCategory::AudioFx.default_folders();
    let reverb_items = audio_fx_folders
        .iter()
        .find(|(name, _)| *name == "Time & Reverb")
        .unwrap()
        .1;
    assert!(reverb_items.contains(&"PlateReverbTank"));

    let mod_items = audio_fx_folders
        .iter()
        .find(|(name, _)| *name == "Modulation & Pitch")
        .unwrap()
        .1;
    assert!(mod_items.contains(&"AudioOnsetDetector"));

    let midi_fx_folders = BrowserCategory::MidiFx.default_folders();
    let routing_items = midi_fx_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"NavigationCommand"));
    assert!(routing_items.contains(&"LicenseCompliance"));
    assert!(routing_items.contains(&"LuaScriptSandboxMode"));
    assert!(routing_items.contains(&"LuaDrawCommand"));
    assert!(routing_items.contains(&"WorkspaceRole"));
    assert!(routing_items.contains(&"CrdtOperationType"));
    assert!(routing_items.contains(&"GitMicroCommitDag"));
    assert!(routing_items.contains(&"ClapPluginExportConfig"));
    assert!(routing_items.contains(&"AssetBlake3Verifier"));

    // 4. Verify interactive AwardWinningGuiView selects Tier 124 preset nodes
    let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
    let ctx = eframe::egui::Context::default();

    let presets = [
        (
            "Aeroelastic Free-Reed Cassotto Chamber & Bellows Flow",
            "FreeReedExciter",
        ),
        (
            "Rosenberg Glottal Pulse Vocal Flow & Aspiration",
            "GlottalFlowModel",
        ),
        (
            "Asian Zither Paulownia Soundboard & Movable Ji Bridge",
            "JiBridgeCoupling",
        ),
        (
            "EMT 140 Cold-Rolled Steel Continuous Dispersion Plate",
            "PlateReverbTank",
        ),
    ];

    for (preset_name, target_node) in presets {
        view.top_bar_state.selected_preset = preset_name.to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some(target_node.to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some(target_node.to_string())
        );
    }
}

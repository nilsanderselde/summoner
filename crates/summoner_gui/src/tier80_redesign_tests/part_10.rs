#[allow(unused_imports)]
use super::*;

#[test]
fn test_tier102_modern_gui_dsp_module_coverage_and_presets() {
    use crate::dsp_node_ui::{DspNodeCategory, DspNodeRegistry};
    use crate::views::modern_asset_browser::BrowserCategory;

    // 1. Verify global registry inventory completeness >= 757
    let registry = DspNodeRegistry::new();
    assert!(
        registry.list_all().len() >= 757,
        "Registry must contain >= 757 descriptors, found {}",
        registry.list_all().len()
    );

    let inv = DspNodeRegistry::inventory();
    assert!(
        inv.len() >= 757,
        "Inventory must contain >= 757 entries, found {}",
        inv.len()
    );

    // 2. Verify all 21 newly registered Tier 102 DSP modules exist and have valid tactile UIs
    let new_modules = [
        (
            "CellularAutomataRhythmGenerator",
            DspNodeCategory::Modulation,
        ),
        ("NeuralOnnxMelodyGenerator", DspNodeCategory::Modulation),
        ("AssetIntegrityAuditor", DspNodeCategory::Utility),
        ("ProjectHealthValidator", DspNodeCategory::Utility),
        ("RealtimeCpuProfiler", DspNodeCategory::Utility),
        ("CpalAudioDeviceInspector", DspNodeCategory::Utility),
        ("MultiSamplePresetLoader", DspNodeCategory::SamplerSlicer),
        ("DemucsNeuralStemSplitter", DspNodeCategory::Utility),
        ("ClapStandaloneExporter", DspNodeCategory::Utility),
        ("LuaSecuritySandboxAuditor", DspNodeCategory::Utility),
        ("LuaAstLinterFormatter", DspNodeCategory::Utility),
        ("LuaBundleOptimizer", DspNodeCategory::Utility),
        ("LuaDocumentationGenerator", DspNodeCategory::Utility),
        ("MidiVelocityCurveShaper", DspNodeCategory::Modulation),
        ("MidiControllerMappingMatrix", DspNodeCategory::Modulation),
        (
            "DeterministicPatternRandomizer",
            DspNodeCategory::Modulation,
        ),
        ("VelocityLevelQuantizer", DspNodeCategory::Modulation),
        ("PatternDensityFilter", DspNodeCategory::Modulation),
        ("SmfMidiStreamExporter", DspNodeCategory::Utility),
        ("LiveAudioMonitorEngine", DspNodeCategory::Utility),
        ("ProjectScaffoldWizard", DspNodeCategory::Utility),
    ];

    for (name, cat) in &new_modules {
        let desc = registry
            .get(name)
            .unwrap_or_else(|| panic!("Node {} must be registered in DspNodeRegistry", name));
        assert_eq!(
            desc.category, *cat,
            "Node {} must match expected category",
            name
        );
        assert!(
            desc.params.len() >= 5,
            "Node {} must have >= 5 tactile parameters, got {}",
            name,
            desc.params.len()
        );

        let ui = crate::dsp_node_ui::DspNodeRegistry::create_node_ui(name)
            .unwrap_or_else(|| panic!("create_node_ui({}) must succeed", name));
        assert_eq!(ui.node_type_name(), *name);
        assert_eq!(ui.category(), *cat);
        assert!(ui.parameters().len() >= 5);
    }

    // 3. Verify canonical normalization mappings
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cellularautomatarhythmgenerator"),
        Some("CellularAutomataRhythmGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cellularautomatarhythm"),
        Some("CellularAutomataRhythmGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cellularautomata"),
        Some("CellularAutomataRhythmGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("neuralonnxmelodygenerator"),
        Some("NeuralOnnxMelodyGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("onnxmelodygenerator"),
        Some("NeuralOnnxMelodyGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("neuralmelodygenerator"),
        Some("NeuralOnnxMelodyGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("assetintegrityauditor"),
        Some("AssetIntegrityAuditor")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("assetintegrity"),
        Some("AssetIntegrityAuditor")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("blake3assetauditor"),
        Some("AssetIntegrityAuditor")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projecthealthvalidator"),
        Some("ProjectHealthValidator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projectvalidator"),
        Some("ProjectHealthValidator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("schemavalidator"),
        Some("ProjectHealthValidator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("realtimecpuprofiler"),
        Some("RealtimeCpuProfiler")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cpuprofiler"),
        Some("RealtimeCpuProfiler")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("realtimeprofiler"),
        Some("RealtimeCpuProfiler")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cpalaudiodeviceinspector"),
        Some("CpalAudioDeviceInspector")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audiodeviceinspector"),
        Some("CpalAudioDeviceInspector")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cpaldeviceinspector"),
        Some("CpalAudioDeviceInspector")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("multisamplepresetloader"),
        Some("MultiSamplePresetLoader")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("multisampleloader"),
        Some("MultiSamplePresetLoader")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("presetloader"),
        Some("MultiSamplePresetLoader")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("demucsneuralstemsplitter"),
        Some("DemucsNeuralStemSplitter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("demucsstemsplitter"),
        Some("DemucsNeuralStemSplitter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("stemsplitter"),
        Some("DemucsNeuralStemSplitter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clapstandaloneexporter"),
        Some("ClapStandaloneExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clapexporter"),
        Some("ClapStandaloneExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clappluginpackager"),
        Some("ClapStandaloneExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luasecuritysandboxauditor"),
        Some("LuaSecuritySandboxAuditor")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luasandboxauditor"),
        Some("LuaSecuritySandboxAuditor")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luasecurityauditor"),
        Some("LuaSecuritySandboxAuditor")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luaastlinterformatter"),
        Some("LuaAstLinterFormatter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("lualinterformatter"),
        Some("LuaAstLinterFormatter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luaformatter"),
        Some("LuaAstLinterFormatter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luabundleoptimizer"),
        Some("LuaBundleOptimizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luabundler"),
        Some("LuaBundleOptimizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luatreeshaker"),
        Some("LuaBundleOptimizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luadocumentationgenerator"),
        Some("LuaDocumentationGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luadocgenerator"),
        Some("LuaDocumentationGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luadocs"),
        Some("LuaDocumentationGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midivelocitycurveshaper"),
        Some("MidiVelocityCurveShaper")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("velocitycurveshaper"),
        Some("MidiVelocityCurveShaper")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("velocityshaper"),
        Some("MidiVelocityCurveShaper")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midicontrollermappingmatrix"),
        Some("MidiControllerMappingMatrix")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("controllermappingmatrix"),
        Some("MidiControllerMappingMatrix")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midimappingmatrix"),
        Some("MidiControllerMappingMatrix")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("deterministicpatternrandomizer"),
        Some("DeterministicPatternRandomizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("patternrandomizer"),
        Some("DeterministicPatternRandomizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("lcgrandomizer"),
        Some("DeterministicPatternRandomizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("velocitylevelquantizer"),
        Some("VelocityLevelQuantizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("velocityquantizer"),
        Some("VelocityLevelQuantizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dynamicslevelquantizer"),
        Some("VelocityLevelQuantizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("patterndensityfilter"),
        Some("PatternDensityFilter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("densityfilter"),
        Some("PatternDensityFilter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("patternpruner"),
        Some("PatternDensityFilter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("smfmidistreamexporter"),
        Some("SmfMidiStreamExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("smfmidiexporter"),
        Some("SmfMidiStreamExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midistreamexporter"),
        Some("SmfMidiStreamExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("liveaudiomonitorengine"),
        Some("LiveAudioMonitorEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audiomonitorengine"),
        Some("LiveAudioMonitorEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cpalmonitor"),
        Some("LiveAudioMonitorEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projectscaffoldwizard"),
        Some("ProjectScaffoldWizard")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("scaffoldwizard"),
        Some("ProjectScaffoldWizard")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projectwizard"),
        Some("ProjectScaffoldWizard")
    );

    // 4. Verify Asset Browser categorization
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let samplers_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Samplers & Slicers")
        .unwrap()
        .1;
    assert!(samplers_items.contains(&"MultiSamplePresetLoader"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let gen_sync_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Generative & Sync")
        .unwrap()
        .1;
    assert!(gen_sync_items.contains(&"CellularAutomataRhythmGenerator"));
    assert!(gen_sync_items.contains(&"NeuralOnnxMelodyGenerator"));
    assert!(gen_sync_items.contains(&"DeterministicPatternRandomizer"));
    assert!(gen_sync_items.contains(&"PatternDensityFilter"));

    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"MidiVelocityCurveShaper"));
    assert!(routing_items.contains(&"MidiControllerMappingMatrix"));
    assert!(routing_items.contains(&"VelocityLevelQuantizer"));
    assert!(routing_items.contains(&"AssetIntegrityAuditor"));
    assert!(routing_items.contains(&"ProjectHealthValidator"));
    assert!(routing_items.contains(&"RealtimeCpuProfiler"));
    assert!(routing_items.contains(&"CpalAudioDeviceInspector"));
    assert!(routing_items.contains(&"DemucsNeuralStemSplitter"));
    assert!(routing_items.contains(&"ClapStandaloneExporter"));
    assert!(routing_items.contains(&"LuaSecuritySandboxAuditor"));
    assert!(routing_items.contains(&"LuaAstLinterFormatter"));
    assert!(routing_items.contains(&"LuaBundleOptimizer"));
    assert!(routing_items.contains(&"LuaDocumentationGenerator"));
    assert!(routing_items.contains(&"SmfMidiStreamExporter"));
    assert!(routing_items.contains(&"LiveAudioMonitorEngine"));
    assert!(routing_items.contains(&"ProjectScaffoldWizard"));

    // 5. Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset: Wolfram Rule 30 Cellular Rhythm Matrix -> CellularAutomataRhythmGenerator
        view.top_bar_state.selected_preset = "Wolfram Rule 30 Cellular Rhythm Matrix".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("CellularAutomataRhythmGenerator".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("CellularAutomataRhythmGenerator".to_string())
        );

        // Preset: ONNX Neural Diatonic Melody Composer -> NeuralOnnxMelodyGenerator
        view.top_bar_state.selected_preset = "ONNX Neural Diatonic Melody Composer".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("NeuralOnnxMelodyGenerator".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("NeuralOnnxMelodyGenerator".to_string())
        );

        // Preset: Demucs 4-Stem Deep Learning Splitter -> DemucsNeuralStemSplitter
        view.top_bar_state.selected_preset = "Demucs 4-Stem Deep Learning Splitter".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("DemucsNeuralStemSplitter".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("DemucsNeuralStemSplitter".to_string())
        );

        // Preset: Standalone CLAP Audio Plugin Bundler -> ClapStandaloneExporter
        view.top_bar_state.selected_preset = "Standalone CLAP Audio Plugin Bundler".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("ClapStandaloneExporter".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("ClapStandaloneExporter".to_string())
        );
    }
}

#[test]
fn test_tier103_modern_gui_dsp_module_coverage_and_presets() {
    use crate::dsp_node_ui::{DspNodeCategory, DspNodeRegistry};
    use crate::views::modern_asset_browser::BrowserCategory;

    let registry = DspNodeRegistry::new();

    // 1. Verify 778 total DSP modules registered
    let total_modules = DspNodeRegistry::inventory();
    assert!(
        total_modules.len() >= 778,
        "Must have >= 778 registered DSP modules"
    );

    // 2. Verify all 21 Tier 103 modules have proper schemas and >= 5 parameters
    let new_modules = [
        ("FederatedMixLearner", DspNodeCategory::NeuralAi),
        ("PresenceSyncServer", DspNodeCategory::Utility),
        ("IpfsAssetStore", DspNodeCategory::Utility),
        ("TomlMergeDriver", DspNodeCategory::Utility),
        ("SessionChatCrypto", DspNodeCategory::Utility),
        ("WasmPluginRunner", DspNodeCategory::Utility),
        ("DidAuthenticator", DspNodeCategory::Utility),
        ("PtpSyncClock", DspNodeCategory::Utility),
        ("AdaptiveBandwidthManager", DspNodeCategory::Utility),
        ("MultiTakeCompManager", DspNodeCategory::SamplerSlicer),
        ("GrooveQuantizeEngine", DspNodeCategory::Modulation),
        ("CadencePathResolver", DspNodeCategory::Modulation),
        ("PolyphonicVoicePool", DspNodeCategory::Utility),
        ("MidiMonitorLog", DspNodeCategory::Utility),
        ("LooperTrackManager", DspNodeCategory::SamplerSlicer),
        ("DynamicParameterSmoother", DspNodeCategory::Modulation),
        ("NodeGraphScheduler", DspNodeCategory::Utility),
        (
            "VowelCylinderAreaSynthesizer",
            DspNodeCategory::SpectralResynthesis,
        ),
        ("Rank2TemperamentGenerator", DspNodeCategory::Modulation),
        ("PhaseFlipPolarityInverter", DspNodeCategory::Utility),
        ("InputOutputGainTrim", DspNodeCategory::DynamicsMaster),
    ];

    for (name, cat) in &new_modules {
        let desc = registry
            .get(name)
            .unwrap_or_else(|| panic!("Node {} must be registered in DspNodeRegistry", name));
        assert_eq!(
            desc.category, *cat,
            "Node {} must match expected category",
            name
        );
        assert!(
            desc.params.len() >= 5,
            "Node {} must have >= 5 tactile parameters, got {}",
            name,
            desc.params.len()
        );

        let ui = crate::dsp_node_ui::DspNodeRegistry::create_node_ui(name)
            .unwrap_or_else(|| panic!("create_node_ui({}) must succeed", name));
        assert_eq!(ui.node_type_name(), *name);
        assert_eq!(ui.category(), *cat);
        assert!(ui.parameters().len() >= 5);
    }

    // 3. Verify canonical normalization mappings
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("federatedmixlearner"),
        Some("FederatedMixLearner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("federatedmix"),
        Some("FederatedMixLearner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("mixlearner"),
        Some("FederatedMixLearner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("presencesyncserver"),
        Some("PresenceSyncServer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("presencesync"),
        Some("PresenceSyncServer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("presenceserver"),
        Some("PresenceSyncServer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("ipfsassetstore"),
        Some("IpfsAssetStore")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("ipfsstore"),
        Some("IpfsAssetStore")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("ipfssamples"),
        Some("IpfsAssetStore")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("tomlmergedriver"),
        Some("TomlMergeDriver")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("tomlmerge"),
        Some("TomlMergeDriver")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("schemamergedriver"),
        Some("TomlMergeDriver")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sessionchatcrypto"),
        Some("SessionChatCrypto")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("chatcrypto"),
        Some("SessionChatCrypto")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sessionchat"),
        Some("SessionChatCrypto")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("wasmpluginrunner"),
        Some("WasmPluginRunner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("wasmrunner"),
        Some("WasmPluginRunner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("wasmpluginexecutor"),
        Some("WasmPluginRunner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("didauthenticator"),
        Some("DidAuthenticator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("didauth"),
        Some("DidAuthenticator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("w3cdidauth"),
        Some("DidAuthenticator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("ptpsyncclock"),
        Some("PtpSyncClock")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("ptpclock"),
        Some("PtpSyncClock")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("ptpsync"),
        Some("PtpSyncClock")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("adaptivebandwidthmanager"),
        Some("AdaptiveBandwidthManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("bandwidthmanager"),
        Some("AdaptiveBandwidthManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("adaptivebandwidth"),
        Some("AdaptiveBandwidthManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("multitakecompmanager"),
        Some("MultiTakeCompManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("multitakecomp"),
        Some("MultiTakeCompManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("compmanager"),
        Some("MultiTakeCompManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("groovequantizeengine"),
        Some("GrooveQuantizeEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("groovequantize"),
        Some("GrooveQuantizeEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("grooveengine"),
        Some("GrooveQuantizeEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cadencepathresolver"),
        Some("CadencePathResolver")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cadencepath"),
        Some("CadencePathResolver")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pathresolver"),
        Some("CadencePathResolver")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("polyphonicvoicepool"),
        Some("PolyphonicVoicePool")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("voicepool"),
        Some("PolyphonicVoicePool")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("polyvoicepool"),
        Some("PolyphonicVoicePool")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midimonitorlog"),
        Some("MidiMonitorLog")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midilogger"),
        Some("MidiMonitorLog")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midieventlog"),
        Some("MidiMonitorLog")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("loopertrackmanager"),
        Some("LooperTrackManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("loopertrack"),
        Some("LooperTrackManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("tracklooper"),
        Some("LooperTrackManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dynamicparametersmoother"),
        Some("DynamicParameterSmoother")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("parametersmoother"),
        Some("DynamicParameterSmoother")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("paramsmoother"),
        Some("DynamicParameterSmoother")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("nodegraphscheduler"),
        Some("NodeGraphScheduler")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("graphscheduler"),
        Some("NodeGraphScheduler")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dagscheduler"),
        Some("NodeGraphScheduler")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("vowelcylinderareasynthesizer"),
        Some("VowelCylinderAreaSynthesizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("vowelcylindersynthesizer"),
        Some("VowelCylinderAreaSynthesizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("vowelcylinder"),
        Some("VowelCylinderAreaSynthesizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("rank2temperamentgenerator"),
        Some("Rank2TemperamentGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("rank2temperament"),
        Some("Rank2TemperamentGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("rank2generator"),
        Some("Rank2TemperamentGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("phaseflippolarityinverter"),
        Some("PhaseFlipPolarityInverter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("phaseflip"),
        Some("PhaseFlipPolarityInverter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("polarityinverter"),
        Some("PhaseFlipPolarityInverter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("inputoutputgaintrim"),
        Some("InputOutputGainTrim")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("gaintrim"),
        Some("InputOutputGainTrim")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("inputoutputtrim"),
        Some("InputOutputGainTrim")
    );

    // 4. Verify Asset Browser categorization
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let samplers_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Samplers & Slicers")
        .unwrap()
        .1;
    assert!(samplers_items.contains(&"MultiTakeCompManager"));
    assert!(samplers_items.contains(&"LooperTrackManager"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let gen_sync_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Generative & Sync")
        .unwrap()
        .1;
    assert!(gen_sync_items.contains(&"GrooveQuantizeEngine"));
    assert!(gen_sync_items.contains(&"CadencePathResolver"));
    assert!(gen_sync_items.contains(&"Rank2TemperamentGenerator"));
    assert!(gen_sync_items.contains(&"PtpSyncClock"));

    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"FederatedMixLearner"));
    assert!(routing_items.contains(&"PresenceSyncServer"));
    assert!(routing_items.contains(&"IpfsAssetStore"));
    assert!(routing_items.contains(&"TomlMergeDriver"));
    assert!(routing_items.contains(&"SessionChatCrypto"));
    assert!(routing_items.contains(&"WasmPluginRunner"));
    assert!(routing_items.contains(&"DidAuthenticator"));
    assert!(routing_items.contains(&"AdaptiveBandwidthManager"));
    assert!(routing_items.contains(&"PolyphonicVoicePool"));
    assert!(routing_items.contains(&"MidiMonitorLog"));
    assert!(routing_items.contains(&"DynamicParameterSmoother"));
    assert!(routing_items.contains(&"NodeGraphScheduler"));
    assert!(routing_items.contains(&"VowelCylinderAreaSynthesizer"));
    assert!(routing_items.contains(&"PhaseFlipPolarityInverter"));
    assert!(routing_items.contains(&"InputOutputGainTrim"));

    // 5. Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset: Privacy-Preserving Federated Mix Engine -> FederatedMixLearner
        view.top_bar_state.selected_preset = "Privacy-Preserving Federated Mix Engine".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("FederatedMixLearner".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("FederatedMixLearner".to_string())
        );

        // Preset: Sample-Accurate Multi-Take Studio Vocal Comp -> MultiTakeCompManager
        view.top_bar_state.selected_preset =
            "Sample-Accurate Multi-Take Studio Vocal Comp".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("MultiTakeCompManager".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("MultiTakeCompManager".to_string())
        );

        // Preset: Dynamic L1/L2 Cadence Tree Path Resolver -> CadencePathResolver
        view.top_bar_state.selected_preset = "Dynamic L1/L2 Cadence Tree Path Resolver".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("CadencePathResolver".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("CadencePathResolver".to_string())
        );

        // Preset: 44-Cylinder Acoustic Vocal Tract Synthesizer -> VowelCylinderAreaSynthesizer
        view.top_bar_state.selected_preset =
            "44-Cylinder Acoustic Vocal Tract Synthesizer".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("VowelCylinderAreaSynthesizer".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("VowelCylinderAreaSynthesizer".to_string())
        );
    }
}

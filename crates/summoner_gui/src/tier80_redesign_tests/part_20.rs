#[allow(unused_imports)]
use super::*;

#[test]
fn test_tier128_full_workflow() {
    let registry = crate::dsp_node_ui::DspNodeRegistry::new();
    let inv = crate::dsp_node_ui::DspNodeRegistry::inventory();
    assert!(
        inv.len() >= 1298,
        "Inventory must contain at least 1298 DSP modules"
    );
    assert!(
        registry.list_all().len() >= 1298,
        "Registry list_all must be >= 1298"
    );

    // 1. Tier 128 registration and completeness
    let tier128_modules = [
        (
            "BowedInstrument",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "ExcitationType",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "HornFlarePreset",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "HornMuteType",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "MeshBoundaryType",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "RagaScale",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "RosinType",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "GrainWindowType",
            crate::dsp_node_ui::DspNodeCategory::SamplerSlicer,
        ),
        (
            "TubeTopology",
            crate::dsp_node_ui::DspNodeCategory::DistortionSaturation,
        ),
        (
            "WallMaterial",
            crate::dsp_node_ui::DspNodeCategory::SpatialSurround,
        ),
        (
            "ColorMappingMode",
            crate::dsp_node_ui::DspNodeCategory::SpectralResynthesis,
        ),
        (
            "FrequencyMapping",
            crate::dsp_node_ui::DspNodeCategory::SpectralResynthesis,
        ),
        (
            "CadenceType",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "Interpolation",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "CloudPresetEntry",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CloudRenderJob",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        ("CrashReport", crate::dsp_node_ui::DspNodeCategory::Utility),
        (
            "TelemetryManager",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        ("UserAccount", crate::dsp_node_ui::DspNodeCategory::Utility),
        (
            "UpdateChecker",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        ("GdprNotice", crate::dsp_node_ui::DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier128_modules {
        let desc = registry
            .get(name)
            .unwrap_or_else(|| panic!("Tier 128 module {} missing", name));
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
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("bowedstringinstrument"),
        Some("BowedInstrument")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("physicalbowedinstrument"),
        Some("BowedInstrument")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("stringexcitationtype"),
        Some("ExcitationType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("hammerexcitationdynamics"),
        Some("ExcitationType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("brasshornflare"),
        Some("HornFlarePreset")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("bellflarepreset"),
        Some("HornFlarePreset")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("acousticbrassmute"),
        Some("HornMuteType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("bellmuteprofile"),
        Some("HornMuteType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("meshboundaryphysics"),
        Some("MeshBoundaryType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("resonatingmeshboundary"),
        Some("MeshBoundaryType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("indianragascale"),
        Some("RagaScale")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("ragashrutituning"),
        Some("RagaScale")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("bowrosintype"),
        Some("RosinType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("frictionrosinformula"),
        Some("RosinType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("granularwindowtype"),
        Some("GrainWindowType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("grainenvelopewindow"),
        Some("GrainWindowType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("tubecircuittopology"),
        Some("TubeTopology")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("valvecircuittopology"),
        Some("TubeTopology")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("roomwallmaterial"),
        Some("WallMaterial")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("spacewallmaterial"),
        Some("WallMaterial")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("colorharmonicmapping"),
        Some("ColorMappingMode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("spectrogramcolortoharmonic"),
        Some("ColorMappingMode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("spectralfrequencymapping"),
        Some("FrequencyMapping")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("spectrogramfrequencyaxis"),
        Some("FrequencyMapping")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("harmoniccadencetype"),
        Some("CadenceType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cadenceresolutiontarget"),
        Some("CadenceType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("automationinterpolationmode"),
        Some("Interpolation")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("curvetransferinterpolation"),
        Some("Interpolation")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cloudcrdtpreset"),
        Some("CloudPresetEntry")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("collaborativepresetentry"),
        Some("CloudPresetEntry")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("distributedrenderjob"),
        Some("CloudRenderJob")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cloudrenderfarmjob"),
        Some("CloudRenderJob")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("enginecrashreport"),
        Some("CrashReport")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("paniccrashreport"),
        Some("CrashReport")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("enginetelemetrymanager"),
        Some("TelemetryManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dsploadtelemetrymanager"),
        Some("TelemetryManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clouduseraccount"),
        Some("UserAccount")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("summoneruseraccount"),
        Some("UserAccount")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("softwareupdatechecker"),
        Some("UpdateChecker")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("releaseupdatechecker"),
        Some("UpdateChecker")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("gdprprivacycompliance"),
        Some("GdprNotice")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("gdprdataprivacy"),
        Some("GdprNotice")
    );

    // 3. Verify Asset Browser categorization
    use crate::views::modern_asset_browser::BrowserCategory;

    let instrument_folders = BrowserCategory::Instruments.default_folders();
    let physical_items = instrument_folders
        .iter()
        .find(|(name, _)| *name == "Physical Models")
        .unwrap()
        .1;
    assert!(physical_items.contains(&"BowedInstrument"));
    assert!(physical_items.contains(&"ExcitationType"));
    assert!(physical_items.contains(&"HornFlarePreset"));
    assert!(physical_items.contains(&"HornMuteType"));
    assert!(physical_items.contains(&"MeshBoundaryType"));
    assert!(physical_items.contains(&"RagaScale"));
    assert!(physical_items.contains(&"RosinType"));

    let midi_fx_folders = BrowserCategory::MidiFx.default_folders();
    let routing_items = midi_fx_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"GrainWindowType"));
    assert!(routing_items.contains(&"TubeTopology"));
    assert!(routing_items.contains(&"WallMaterial"));
    assert!(routing_items.contains(&"ColorMappingMode"));
    assert!(routing_items.contains(&"FrequencyMapping"));
    assert!(routing_items.contains(&"CadenceType"));
    assert!(routing_items.contains(&"Interpolation"));
    assert!(routing_items.contains(&"CloudPresetEntry"));
    assert!(routing_items.contains(&"CloudRenderJob"));
    assert!(routing_items.contains(&"CrashReport"));
    assert!(routing_items.contains(&"TelemetryManager"));
    assert!(routing_items.contains(&"UserAccount"));
    assert!(routing_items.contains(&"UpdateChecker"));
    assert!(routing_items.contains(&"GdprNotice"));

    // 4. Verify interactive AwardWinningGuiView selects Tier 128 preset nodes
    let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
    let ctx = eframe::egui::Context::default();

    let presets = [
        (
            "Physical Bowed Cello & Resonant Rosin Friction Slew",
            "BowedInstrument",
        ),
        (
            "North Indian Classical Raga Shruti Microtonal Drone",
            "RagaScale",
        ),
        (
            "Vintage 12AX7 Valve Triode Saturation & Sag Bloom",
            "TubeTopology",
        ),
        (
            "Opt-In Real-Time Audio Engine Health Telemetry & Diagnostics",
            "TelemetryManager",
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
fn test_tier129_full_workflow() {
    let registry = crate::dsp_node_ui::DspNodeRegistry::new();
    let inv = crate::dsp_node_ui::DspNodeRegistry::inventory();
    assert!(
        inv.len() >= 1319,
        "Inventory must contain at least 1319 DSP modules"
    );
    assert!(
        registry.list_all().len() >= 1319,
        "Registry list_all must be >= 1319"
    );

    // 1. Tier 129 registration and completeness
    let tier129_modules = [
        ("ParamUpdate", crate::dsp_node_ui::DspNodeCategory::Utility),
        ("GraphRunner", crate::dsp_node_ui::DspNodeCategory::Utility),
        ("NodeFactory", crate::dsp_node_ui::DspNodeCategory::Utility),
        ("OscCommand", crate::dsp_node_ui::DspNodeCategory::Utility),
        ("OscServer", crate::dsp_node_ui::DspNodeCategory::Utility),
        (
            "CliBatchRenderEngine",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliStemSeparatorEngine",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliSfzPatchConverter",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliMelodyGenerator",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "CliPatternGenerator",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "CliProjectMigrator",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliProjectDiffEngine",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliWasmPackager",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliAdmSpatialExporter",
            crate::dsp_node_ui::DspNodeCategory::SpatialSurround,
        ),
        (
            "CliHarmonySuggester",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "CliMicrotoneTuner",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliPiPlatformBuilder",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliAssetVerifier",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliAutoSlicer",
            crate::dsp_node_ui::DspNodeCategory::SamplerSlicer,
        ),
        (
            "CliSessionWatchDaemon",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliProjectNormalizer",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
    ];

    for (name, expected_cat) in tier129_modules {
        let desc = registry
            .get(name)
            .unwrap_or_else(|| panic!("Module {} missing in Tier 129", name));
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

    // 2. Verify normalizations
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("paramupdate"),
        Some("ParamUpdate")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audioparamupdate"),
        Some("ParamUpdate")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("graphrunner"),
        Some("GraphRunner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audiographrunner"),
        Some("GraphRunner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("nodefactory"),
        Some("NodeFactory")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dspnodefactory"),
        Some("NodeFactory")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("osccommand"),
        Some("OscCommand")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("oscmessagerouter"),
        Some("OscCommand")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("oscserver"),
        Some("OscServer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("osclistener"),
        Some("OscServer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clibatchrenderengine"),
        Some("CliBatchRenderEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("batchrenderengine"),
        Some("CliBatchRenderEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clistemseparatorengine"),
        Some("CliStemSeparatorEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("stemseparatorengine"),
        Some("CliStemSeparatorEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clisfzpatchconverter"),
        Some("CliSfzPatchConverter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sfzpatchconverter"),
        Some("CliSfzPatchConverter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("climelodygenerator"),
        Some("CliMelodyGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("melodygenerator"),
        Some("CliMelodyGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clipatterngenerator"),
        Some("CliPatternGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clicellularautomata"),
        Some("CliPatternGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliprojectmigrator"),
        Some("CliProjectMigrator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projectmigrator"),
        Some("CliProjectMigrator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliprojectdiffengine"),
        Some("CliProjectDiffEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projectdiffengine"),
        Some("CliProjectDiffEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliwasmpackager"),
        Some("CliWasmPackager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("webassemblypluginpackager"),
        Some("CliWasmPackager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliadmspatialexporter"),
        Some("CliAdmSpatialExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clispatialadm"),
        Some("CliAdmSpatialExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliharmonysuggester"),
        Some("CliHarmonySuggester")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("climodalharmony"),
        Some("CliHarmonySuggester")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("climicrotonetuner"),
        Some("CliMicrotoneTuner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("microtonetuner"),
        Some("CliMicrotoneTuner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clipiplatformbuilder"),
        Some("CliPiPlatformBuilder")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("piplatformbuilder"),
        Some("CliPiPlatformBuilder")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliassetverifier"),
        Some("CliAssetVerifier")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clisampleverifier"),
        Some("CliAssetVerifier")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliautoslicer"),
        Some("CliAutoSlicer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clitransientslicer"),
        Some("CliAutoSlicer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clisessionwatchdaemon"),
        Some("CliSessionWatchDaemon")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sessionwatchdaemon"),
        Some("CliSessionWatchDaemon")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliprojectnormalizer"),
        Some("CliProjectNormalizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliprojectformatter"),
        Some("CliProjectNormalizer")
    );

    // 3. Verify Asset Browser categorization
    use crate::views::modern_asset_browser::BrowserCategory;

    let midi_fx_folders = BrowserCategory::MidiFx.default_folders();
    let routing_items = midi_fx_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"ParamUpdate"));
    assert!(routing_items.contains(&"GraphRunner"));
    assert!(routing_items.contains(&"NodeFactory"));
    assert!(routing_items.contains(&"OscCommand"));
    assert!(routing_items.contains(&"OscServer"));
    assert!(routing_items.contains(&"CliBatchRenderEngine"));
    assert!(routing_items.contains(&"CliStemSeparatorEngine"));
    assert!(routing_items.contains(&"CliSfzPatchConverter"));
    assert!(routing_items.contains(&"CliMelodyGenerator"));
    assert!(routing_items.contains(&"CliPatternGenerator"));
    assert!(routing_items.contains(&"CliProjectMigrator"));
    assert!(routing_items.contains(&"CliProjectDiffEngine"));
    assert!(routing_items.contains(&"CliWasmPackager"));
    assert!(routing_items.contains(&"CliAdmSpatialExporter"));
    assert!(routing_items.contains(&"CliHarmonySuggester"));
    assert!(routing_items.contains(&"CliMicrotoneTuner"));
    assert!(routing_items.contains(&"CliPiPlatformBuilder"));
    assert!(routing_items.contains(&"CliAssetVerifier"));
    assert!(routing_items.contains(&"CliAutoSlicer"));
    assert!(routing_items.contains(&"CliSessionWatchDaemon"));
    assert!(routing_items.contains(&"CliProjectNormalizer"));

    // 4. Verify interactive AwardWinningGuiView selects Tier 129 preset nodes
    let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
    let ctx = eframe::egui::Context::default();

    let presets = [
        (
            "Headless Batch Project Render Farm & Offline Export Pipeline",
            "CliBatchRenderEngine",
        ),
        (
            "Demucs v4 Neural Stem Separation & Vocal Isolation Matrix",
            "CliStemSeparatorEngine",
        ),
        (
            "Real-Time OSC UDP Command Dispatcher & Control Protocol Bridge",
            "OscServer",
        ),
        (
            "ITU-R BS.2076 ADM 3D Spatial Audio & Dolby Atmos Broadcast Master",
            "CliAdmSpatialExporter",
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
fn test_tier130_full_workflow() {
    let registry = crate::dsp_node_ui::DspNodeRegistry::new();
    let inv = crate::dsp_node_ui::DspNodeRegistry::inventory();
    assert!(
        inv.len() >= 1340,
        "Inventory must contain at least 1340 DSP modules"
    );
    assert!(
        registry.list_all().len() >= 1340,
        "Registry list_all must be >= 1340"
    );

    // 1. Tier 130 registration and completeness
    let tier130_modules = [
        (
            "CliProjectInitializer",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliStubRenderer",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliWavRenderer",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliBatchManifestRenderer",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliPatchExporter",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliClapPluginExporter",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliCommitHistoryViewer",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliUndoManager",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliRedoManager",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliGitHubPrCreator",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliLivePlayerEngine",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliAssetManager",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliProjectValidator",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliDspProfiler",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliPresetBaker",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliMultiStemExporter",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliGrooveHumanizer",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "CliAutomationThinner",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "CliAudioDeviceEnumerator",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "CliTempoMapExtractor",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "CliScriptEvaluator",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
    ];

    for (name, expected_cat) in tier130_modules {
        let desc = registry
            .get(name)
            .unwrap_or_else(|| panic!("Module {} missing in Tier 130", name));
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

    // 2. Verify normalizations
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliprojectinitializer"),
        Some("CliProjectInitializer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projectinitializer"),
        Some("CliProjectInitializer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clistubrenderer"),
        Some("CliStubRenderer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("stubrenderer"),
        Some("CliStubRenderer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliwavrenderer"),
        Some("CliWavRenderer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("wavrenderer"),
        Some("CliWavRenderer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clibatchmanifestrenderer"),
        Some("CliBatchManifestRenderer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("batchmanifestrenderer"),
        Some("CliBatchManifestRenderer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clipatchexporter"),
        Some("CliPatchExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("patchexporter"),
        Some("CliPatchExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliclappluginexporter"),
        Some("CliClapPluginExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clappluginexporter"),
        Some("CliClapPluginExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clicommithistoryviewer"),
        Some("CliCommitHistoryViewer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("commithistoryviewer"),
        Some("CliCommitHistoryViewer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliundomanager"),
        Some("CliUndoManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("undomanager"),
        Some("CliUndoManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliredomanager"),
        Some("CliRedoManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("redomanager"),
        Some("CliRedoManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cligithubprcreator"),
        Some("CliGitHubPrCreator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("githubprcreator"),
        Some("CliGitHubPrCreator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliliveplayerengine"),
        Some("CliLivePlayerEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("liveplayerengine"),
        Some("CliLivePlayerEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliassetmanager"),
        Some("CliAssetManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("assetmanager"),
        Some("CliAssetManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliprojectvalidator"),
        Some("CliProjectValidator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projectschemavalidator"),
        Some("CliProjectValidator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clidspprofiler"),
        Some("CliDspProfiler")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliaudiothreadprofiler"),
        Some("CliDspProfiler")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clipresetbaker"),
        Some("CliPresetBaker")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliofflinepresetbaker"),
        Some("CliPresetBaker")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("climultistemexporter"),
        Some("CliMultiStemExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("multistemexporter"),
        Some("CliMultiStemExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cligroovehumanizer"),
        Some("CliGrooveHumanizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clitickinghumanizer"),
        Some("CliGrooveHumanizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliautomationthinner"),
        Some("CliAutomationThinner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("rdpatomationthinner"),
        Some("CliAutomationThinner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliaudiodeviceenumerator"),
        Some("CliAudioDeviceEnumerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audiodeviceenumerator"),
        Some("CliAudioDeviceEnumerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clitempomapextractor"),
        Some("CliTempoMapExtractor")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("tempomapgridextractor"),
        Some("CliTempoMapExtractor")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cliscriptevaluator"),
        Some("CliScriptEvaluator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("scriptevaluator"),
        Some("CliScriptEvaluator")
    );

    // 3. Verify Asset Browser categorization
    use crate::views::modern_asset_browser::BrowserCategory;

    let midi_fx_folders = BrowserCategory::MidiFx.default_folders();
    let routing_items = midi_fx_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"CliProjectInitializer"));
    assert!(routing_items.contains(&"CliStubRenderer"));
    assert!(routing_items.contains(&"CliWavRenderer"));
    assert!(routing_items.contains(&"CliBatchManifestRenderer"));
    assert!(routing_items.contains(&"CliPatchExporter"));
    assert!(routing_items.contains(&"CliClapPluginExporter"));
    assert!(routing_items.contains(&"CliCommitHistoryViewer"));
    assert!(routing_items.contains(&"CliUndoManager"));
    assert!(routing_items.contains(&"CliRedoManager"));
    assert!(routing_items.contains(&"CliGitHubPrCreator"));
    assert!(routing_items.contains(&"CliLivePlayerEngine"));
    assert!(routing_items.contains(&"CliAssetManager"));
    assert!(routing_items.contains(&"CliProjectValidator"));
    assert!(routing_items.contains(&"CliDspProfiler"));
    assert!(routing_items.contains(&"CliPresetBaker"));
    assert!(routing_items.contains(&"CliMultiStemExporter"));
    assert!(routing_items.contains(&"CliGrooveHumanizer"));
    assert!(routing_items.contains(&"CliAutomationThinner"));
    assert!(routing_items.contains(&"CliAudioDeviceEnumerator"));
    assert!(routing_items.contains(&"CliTempoMapExtractor"));
    assert!(routing_items.contains(&"CliScriptEvaluator"));

    // 4. Verify interactive AwardWinningGuiView selects Tier 130 preset nodes
    let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
    let ctx = eframe::egui::Context::default();

    let presets = [
        (
            "Deterministic Session Git DAG Commit & Visual Tree Diff",
            "CliCommitHistoryViewer",
        ),
        (
            "Automated C-ABI CLAP Standalone Audio Plugin Packager",
            "CliClapPluginExporter",
        ),
        (
            "Real-Time DSP Hardware Load Profiler & Thread Latency Monitor",
            "CliDspProfiler",
        ),
        (
            "Microtiming Groove Jitter Humanizer & Velocity Dynamism",
            "CliGrooveHumanizer",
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

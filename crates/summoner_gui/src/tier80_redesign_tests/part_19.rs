#[allow(unused_imports)]
use super::*;

#[test]
#[cfg(feature = "gui")]
fn test_tier125_modern_gui_dsp_module_coverage_and_presets() {
    let registry = crate::dsp_node_ui::DspNodeRegistry::new();
    let inv = crate::dsp_node_ui::DspNodeRegistry::inventory();

    // 1. Verify exact 1235 DSP module count
    assert!(
        inv.len() >= 1235,
        "Inventory must contain at least 1235 DSP modules"
    );
    assert!(
        registry.list_all().len() >= 1235,
        "Registry list_all must be >= 1235"
    );

    let tier125_modules = [
        (
            "TrajectoryPathType",
            crate::dsp_node_ui::DspNodeCategory::SpatialSurround,
        ),
        (
            "SpatialInterpolationCurve",
            crate::dsp_node_ui::DspNodeCategory::SpatialSurround,
        ),
        (
            "GestureInterpolationCurve",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "PipeOrganInterpolationCurve",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "PluckInterpolationCurve",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "RotaryInterpolationCurve",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "ShakuhachiInterpolationCurve",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "SitarInterpolationCurve",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "SpringInterpolationCurve",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "WoodwindInterpolationCurve",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "AutomationInterpolation",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        ("MarkerConfig", crate::dsp_node_ui::DspNodeCategory::Utility),
        (
            "AutomationLaneConfig",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "AutomationEventConfig",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "MidiMappingConfig",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        ("AssetConfig", crate::dsp_node_ui::DspNodeCategory::Utility),
        (
            "TrackerStepConfig",
            crate::dsp_node_ui::DspNodeCategory::Modulation,
        ),
        (
            "ConnectionConfig",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        ("TrackConfig", crate::dsp_node_ui::DspNodeCategory::Utility),
        (
            "TransportConfig",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "ProjectMetadata",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
    ];

    for (name, expected_cat) in tier125_modules {
        let desc = registry
            .get(name)
            .unwrap_or_else(|| panic!("Tier 125 module {} missing", name));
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
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("trajectorypathtype"),
        Some("TrajectoryPathType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("trajectorypath"),
        Some("TrajectoryPathType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("spatialinterpolationcurve"),
        Some("SpatialInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("spatialkeyframecurve"),
        Some("SpatialInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("gestureinterpolationcurve"),
        Some("GestureInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("bowinggesturecurve"),
        Some("GestureInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pipeorganinterpolationcurve"),
        Some("PipeOrganInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("trackerkeyframecurve"),
        Some("PipeOrganInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pluckinterpolationcurve"),
        Some("PluckInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pluckgesturecurve"),
        Some("PluckInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("rotaryinterpolationcurve"),
        Some("RotaryInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("leslieaccelerationcurve"),
        Some("RotaryInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("shakuhachiinterpolationcurve"),
        Some("ShakuhachiInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("merikaricurve"),
        Some("ShakuhachiInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sitarinterpolationcurve"),
        Some("SitarInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("meendpullcurve"),
        Some("SitarInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("springinterpolationcurve"),
        Some("SpringInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("springdispersioncurve"),
        Some("SpringInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("woodwindinterpolationcurve"),
        Some("WoodwindInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("toneholetransitioncurve"),
        Some("WoodwindInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("automationinterpolation"),
        Some("AutomationInterpolation")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("timelineinterpolation"),
        Some("AutomationInterpolation")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("markerconfig"),
        Some("MarkerConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("timelinesessionmarker"),
        Some("MarkerConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("automationlaneconfig"),
        Some("AutomationLaneConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("parameterautomationlane"),
        Some("AutomationLaneConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("automationeventconfig"),
        Some("AutomationEventConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("automationkeyframe"),
        Some("AutomationEventConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midimappingconfig"),
        Some("MidiMappingConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("hardwaremidimapping"),
        Some("MidiMappingConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("assetconfig"),
        Some("AssetConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audioassetdescriptor"),
        Some("AssetConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("trackerstepconfig"),
        Some("TrackerStepConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("fasttrackerstep"),
        Some("TrackerStepConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("connectionconfig"),
        Some("ConnectionConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("patchcordconfig"),
        Some("ConnectionConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("trackconfig"),
        Some("TrackConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("mixerchannelconfig"),
        Some("TrackConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("transportconfig"),
        Some("TransportConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("mastertransportconfig"),
        Some("TransportConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projectmetadata"),
        Some("ProjectMetadata")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projectmanifest"),
        Some("ProjectMetadata")
    );

    // 3. Verify Asset Browser categorization
    use crate::views::modern_asset_browser::BrowserCategory;

    let audio_fx_folders = BrowserCategory::AudioFx.default_folders();
    let reverb_items = audio_fx_folders
        .iter()
        .find(|(name, _)| *name == "Time & Reverb")
        .unwrap()
        .1;
    assert!(reverb_items.contains(&"TrajectoryPathType"));
    assert!(reverb_items.contains(&"SpatialInterpolationCurve"));

    let mod_items = audio_fx_folders
        .iter()
        .find(|(name, _)| *name == "Modulation & Pitch")
        .unwrap()
        .1;
    assert!(mod_items.contains(&"GestureInterpolationCurve"));
    assert!(mod_items.contains(&"PipeOrganInterpolationCurve"));
    assert!(mod_items.contains(&"PluckInterpolationCurve"));
    assert!(mod_items.contains(&"RotaryInterpolationCurve"));
    assert!(mod_items.contains(&"ShakuhachiInterpolationCurve"));
    assert!(mod_items.contains(&"SitarInterpolationCurve"));
    assert!(mod_items.contains(&"SpringInterpolationCurve"));
    assert!(mod_items.contains(&"WoodwindInterpolationCurve"));
    assert!(mod_items.contains(&"AutomationInterpolation"));
    assert!(mod_items.contains(&"AutomationEventConfig"));
    assert!(mod_items.contains(&"TrackerStepConfig"));

    let midi_fx_folders = BrowserCategory::MidiFx.default_folders();
    let routing_items = midi_fx_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"MarkerConfig"));
    assert!(routing_items.contains(&"AutomationLaneConfig"));
    assert!(routing_items.contains(&"MidiMappingConfig"));
    assert!(routing_items.contains(&"AssetConfig"));
    assert!(routing_items.contains(&"ConnectionConfig"));
    assert!(routing_items.contains(&"TrackConfig"));
    assert!(routing_items.contains(&"TransportConfig"));
    assert!(routing_items.contains(&"ProjectMetadata"));

    // 4. Verify interactive AwardWinningGuiView selects Tier 125 preset nodes
    let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
    let ctx = eframe::egui::Context::default();

    let presets = [
        (
            "Parametric 3D Spatial Trajectory & Catmull-Rom Orbit",
            "TrajectoryPathType",
        ),
        (
            "Orchestral String Bowing Phrase Gesture & Friction Slew",
            "GestureInterpolationCurve",
        ),
        (
            "FastTracker Chromatic Note Pattern & Microtonal Detune",
            "TrackerStepConfig",
        ),
        (
            "Deterministic Master Audio Transport & Cycle Looper Clock",
            "TransportConfig",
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
#[cfg(feature = "gui")]
fn test_tier126_modern_gui_dsp_module_coverage_and_presets() {
    let registry = crate::dsp_node_ui::DspNodeRegistry::new();
    let inv = crate::dsp_node_ui::DspNodeRegistry::inventory();

    // 1. Verify exact 1256 DSP module count
    assert!(
        inv.len() >= 1256,
        "Inventory must contain at least 1256 DSP modules"
    );
    assert!(
        registry.list_all().len() >= 1256,
        "Registry list_all must be >= 1256"
    );

    let tier126_modules = [
        (
            "ProjectConfig",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "SequenceConfig",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        ("NodeConfig", crate::dsp_node_ui::DspNodeCategory::Utility),
        (
            "SystemSettings",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        ("CrashDump", crate::dsp_node_ui::DspNodeCategory::Utility),
        (
            "CrashDumpSummaryReport",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "RecoveryPoint",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "RenderJobSpec",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        ("CrdtOp", crate::dsp_node_ui::DspNodeCategory::Utility),
        ("VectorClock", crate::dsp_node_ui::DspNodeCategory::Utility),
        (
            "RemoteUserCursor",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "NetworkStatus",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "LuaScriptConfig",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "LuaScriptErrorRecovery",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "LuaScriptInfo",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "LuaTestRunner",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "LuaTestResult",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "LuaUsageAnalytics",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "MarketplacePlugin",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "DependencyAuditReport",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "WorkspaceCrateAudit",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
    ];

    for (name, expected_cat) in tier126_modules {
        let desc = registry
            .get(name)
            .unwrap_or_else(|| panic!("Tier 126 module {} missing", name));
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
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projectconfig"),
        Some("ProjectConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projectfile"),
        Some("ProjectConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sequenceconfig"),
        Some("SequenceConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("arrangementclip"),
        Some("SequenceConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("nodeconfig"),
        Some("NodeConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dspnodeconfig"),
        Some("NodeConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("systemsettings"),
        Some("SystemSettings")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dawsettings"),
        Some("SystemSettings")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("crashdump"),
        Some("CrashDump")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("telemetrycrashdump"),
        Some("CrashDump")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("crashdumpsummaryreport"),
        Some("CrashDumpSummaryReport")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("stabilitysummary"),
        Some("CrashDumpSummaryReport")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("recoverypoint"),
        Some("RecoveryPoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("backupsnapshotpoint"),
        Some("RecoveryPoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("renderjobspec"),
        Some("RenderJobSpec")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("offlinerenderspec"),
        Some("RenderJobSpec")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("crdtop"),
        Some("CrdtOp")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("collaborativeop"),
        Some("CrdtOp")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("vectorclock"),
        Some("VectorClock")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("causalvectorclock"),
        Some("VectorClock")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("remoteusercursor"),
        Some("RemoteUserCursor")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("peercursor"),
        Some("RemoteUserCursor")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("networkstatus"),
        Some("NetworkStatus")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("peernetworkstatus"),
        Some("NetworkStatus")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luascriptconfig"),
        Some("LuaScriptConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("proceduralluaconfig"),
        Some("LuaScriptConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luascripterrorrecovery"),
        Some("LuaScriptErrorRecovery")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luafaulttolerance"),
        Some("LuaScriptErrorRecovery")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luascriptinfo"),
        Some("LuaScriptInfo")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luascriptmanifest"),
        Some("LuaScriptInfo")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luatestrunner"),
        Some("LuaTestRunner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luadspunitrunner"),
        Some("LuaTestRunner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luatestresult"),
        Some("LuaTestResult")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luatestverdict"),
        Some("LuaTestResult")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luausageanalytics"),
        Some("LuaUsageAnalytics")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luacycleprofiler"),
        Some("LuaUsageAnalytics")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("marketplaceplugin"),
        Some("MarketplacePlugin")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("communityplugin"),
        Some("MarketplacePlugin")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dependencyauditreport"),
        Some("DependencyAuditReport")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cargoauditreport"),
        Some("DependencyAuditReport")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("workspacecrateaudit"),
        Some("WorkspaceCrateAudit")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("crateintegrityvalidator"),
        Some("WorkspaceCrateAudit")
    );

    // 3. Verify Asset Browser categorization
    use crate::views::modern_asset_browser::BrowserCategory;

    let midi_fx_folders = BrowserCategory::MidiFx.default_folders();
    let routing_items = midi_fx_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"ProjectConfig"));
    assert!(routing_items.contains(&"SequenceConfig"));
    assert!(routing_items.contains(&"NodeConfig"));
    assert!(routing_items.contains(&"SystemSettings"));
    assert!(routing_items.contains(&"CrashDump"));
    assert!(routing_items.contains(&"CrashDumpSummaryReport"));
    assert!(routing_items.contains(&"RecoveryPoint"));
    assert!(routing_items.contains(&"RenderJobSpec"));
    assert!(routing_items.contains(&"CrdtOp"));
    assert!(routing_items.contains(&"VectorClock"));
    assert!(routing_items.contains(&"RemoteUserCursor"));
    assert!(routing_items.contains(&"NetworkStatus"));
    assert!(routing_items.contains(&"LuaScriptConfig"));
    assert!(routing_items.contains(&"LuaScriptErrorRecovery"));
    assert!(routing_items.contains(&"LuaScriptInfo"));
    assert!(routing_items.contains(&"LuaTestRunner"));
    assert!(routing_items.contains(&"LuaTestResult"));
    assert!(routing_items.contains(&"LuaUsageAnalytics"));
    assert!(routing_items.contains(&"MarketplacePlugin"));
    assert!(routing_items.contains(&"DependencyAuditReport"));
    assert!(routing_items.contains(&"WorkspaceCrateAudit"));

    // 4. Verify interactive AwardWinningGuiView selects Tier 126 preset nodes
    let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
    let ctx = eframe::egui::Context::default();

    let presets = [
        (
            "Master DAW Session Manifest & Audio Routing Topology",
            "ProjectConfig",
        ),
        (
            "Polymetric Clip Sequence Pattern & Tracker Step Array",
            "SequenceConfig",
        ),
        (
            "Enterprise Diagnostic Crash Dump & Subsystem Telemetry",
            "CrashDump",
        ),
        (
            "Distributed CRDT Collaborative Session & Multi-User Cursor",
            "RemoteUserCursor",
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
#[cfg(feature = "gui")]
fn test_tier127_modern_gui_dsp_module_coverage_and_presets() {
    let registry = crate::dsp_node_ui::DspNodeRegistry::new();
    let inv = crate::dsp_node_ui::DspNodeRegistry::inventory();

    // 1. Verify exact 1277+ DSP module count
    assert!(
        inv.len() >= 1277,
        "Inventory must contain at least 1277 DSP modules"
    );
    assert!(
        registry.list_all().len() >= 1277,
        "Registry list_all must be >= 1277"
    );

    let tier127_modules = [
        (
            "GrandPianoProfile",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "JawariProfile",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "ModalExcitationType",
            crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "AuditedCrateDependency",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "LuaAutomationOnlyGuard",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        ("LuaClipboard", crate::dsp_node_ui::DspNodeCategory::Utility),
        (
            "LuaFileWatcher",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "LuaGitScriptTracker",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "LuaProjectBuilder",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "LuaScriptAnalytics",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "LuaScriptInspectorState",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "MarketplaceScriptEntry",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "ScriptMergeConflict",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        ("ProjectError", crate::dsp_node_ui::DspNodeCategory::Utility),
        (
            "CloudPullRequest",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "PresetComment",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "UserSessionMetric",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "TelemetryEvent",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "GitBlameEntry",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "ScriptBlameInfo",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
        (
            "ScriptExecutionLog",
            crate::dsp_node_ui::DspNodeCategory::Utility,
        ),
    ];

    for (name, expected_cat) in tier127_modules {
        let desc = registry
            .get(name)
            .unwrap_or_else(|| panic!("Tier 127 module {} missing", name));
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
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("grandpianovoicing"),
        Some("GrandPianoProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("grandpianoacoustic"),
        Some("GrandPianoProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sitarjawariprofile"),
        Some("JawariProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("jivadamping"),
        Some("JawariProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("modalexcitationmode"),
        Some("ModalExcitationType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("modalstrikepluckbow"),
        Some("ModalExcitationType")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("auditedcratedependency"),
        Some("AuditedCrateDependency")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cratedependencyaudit"),
        Some("AuditedCrateDependency")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luaautomationonlyguard"),
        Some("LuaAutomationOnlyGuard")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("automationonlyguard"),
        Some("LuaAutomationOnlyGuard")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luaclipboard"),
        Some("LuaClipboard")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clipboardbuffer"),
        Some("LuaClipboard")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luafilewatcher"),
        Some("LuaFileWatcher")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("scriptfilewatcher"),
        Some("LuaFileWatcher")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luagitscripttracker"),
        Some("LuaGitScriptTracker")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("scriptgittracker"),
        Some("LuaGitScriptTracker")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luaprojectbuilder"),
        Some("LuaProjectBuilder")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("proceduralprojectbuilder"),
        Some("LuaProjectBuilder")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luascriptanalytics"),
        Some("LuaScriptAnalytics")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luaperfanalytics"),
        Some("LuaScriptAnalytics")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luascriptinspectorstate"),
        Some("LuaScriptInspectorState")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("scriptinspector"),
        Some("LuaScriptInspectorState")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("marketplacescriptentry"),
        Some("MarketplaceScriptEntry")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("communityscriptentry"),
        Some("MarketplaceScriptEntry")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("scriptmergeconflict"),
        Some("ScriptMergeConflict")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("scriptconflictresolver"),
        Some("ScriptMergeConflict")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projecterror"),
        Some("ProjectError")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projecttomlerror"),
        Some("ProjectError")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cloudpullrequest"),
        Some("CloudPullRequest")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("collaborativepr"),
        Some("CloudPullRequest")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("presetcomment"),
        Some("PresetComment")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("communitypresetreview"),
        Some("PresetComment")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("usersessionmetric"),
        Some("UserSessionMetric")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dsploadtelemetry"),
        Some("UserSessionMetric")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("telemetryevent"),
        Some("TelemetryEvent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("diagnosticevent"),
        Some("TelemetryEvent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("gitblameentry"),
        Some("GitBlameEntry")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clipblameinfo"),
        Some("GitBlameEntry")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("scriptblameinfo"),
        Some("ScriptBlameInfo")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luascriptblame"),
        Some("ScriptBlameInfo")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("scriptexecutionlog"),
        Some("ScriptExecutionLog")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luacycleprofilerlog"),
        Some("ScriptExecutionLog")
    );

    // 3. Verify Asset Browser categorization
    use crate::views::modern_asset_browser::BrowserCategory;

    let instrument_folders = BrowserCategory::Instruments.default_folders();
    let physical_items = instrument_folders
        .iter()
        .find(|(name, _)| *name == "Physical Models")
        .unwrap()
        .1;
    assert!(physical_items.contains(&"GrandPianoProfile"));
    assert!(physical_items.contains(&"JawariProfile"));
    assert!(physical_items.contains(&"ModalExcitationType"));

    let midi_fx_folders = BrowserCategory::MidiFx.default_folders();
    let routing_items = midi_fx_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"AuditedCrateDependency"));
    assert!(routing_items.contains(&"LuaAutomationOnlyGuard"));
    assert!(routing_items.contains(&"LuaClipboard"));
    assert!(routing_items.contains(&"LuaFileWatcher"));
    assert!(routing_items.contains(&"LuaGitScriptTracker"));
    assert!(routing_items.contains(&"LuaProjectBuilder"));
    assert!(routing_items.contains(&"LuaScriptAnalytics"));
    assert!(routing_items.contains(&"LuaScriptInspectorState"));
    assert!(routing_items.contains(&"MarketplaceScriptEntry"));
    assert!(routing_items.contains(&"ScriptMergeConflict"));
    assert!(routing_items.contains(&"ProjectError"));
    assert!(routing_items.contains(&"CloudPullRequest"));
    assert!(routing_items.contains(&"PresetComment"));
    assert!(routing_items.contains(&"UserSessionMetric"));
    assert!(routing_items.contains(&"TelemetryEvent"));
    assert!(routing_items.contains(&"GitBlameEntry"));
    assert!(routing_items.contains(&"ScriptBlameInfo"));
    assert!(routing_items.contains(&"ScriptExecutionLog"));

    // 4. Verify interactive AwardWinningGuiView selects Tier 127 preset nodes
    let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
    let ctx = eframe::egui::Context::default();

    let presets = [
        (
            "Concert Grand Piano Steinway D-274 Voicing & Duplex Bleed",
            "GrandPianoProfile",
        ),
        (
            "Indian Classical Sitar Jawari Obstacle & Jiva Silk Sizzle",
            "JawariProfile",
        ),
        (
            "Procedural Lua Project Builder & Multi-Track Graph",
            "LuaProjectBuilder",
        ),
        (
            "Enterprise Audio Engine Health Telemetry & Latency Diagnostics",
            "UserSessionMetric",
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

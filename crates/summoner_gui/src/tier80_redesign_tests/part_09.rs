#[allow(unused_imports)]
use super::*;

#[test]
fn test_tier99_modern_gui_dsp_module_coverage_and_presets() {
    use crate::dsp_node_ui::{DspNodeCategory, DspNodeRegistry};
    use crate::views::modern_asset_browser::BrowserCategory;

    // 1. Verify global registry inventory completeness >= 694
    let registry = DspNodeRegistry::new();
    assert!(
        registry.list_all().len() >= 694,
        "Registry must contain >= 694 descriptors, found {}",
        registry.list_all().len()
    );

    let inv = DspNodeRegistry::inventory();
    assert!(
        inv.len() >= 694,
        "Inventory must contain >= 694 entries, found {}",
        inv.len()
    );

    // 2. Verify all 21 newly registered DSP modules exist and have valid tactile UIs
    let new_modules = [
        ("WebSocketSyncTransport", DspNodeCategory::Utility),
        ("CursorTracker", DspNodeCategory::Utility),
        ("OpusAudioRelay", DspNodeCategory::TimeSpace),
        ("CloudBranchingManager", DspNodeCategory::Utility),
        ("CloudAssetSync", DspNodeCategory::Utility),
        ("SharedAnnotationPanel", DspNodeCategory::Modulation),
        ("AutomatedCloudBackup", DspNodeCategory::Utility),
        ("AccessControlPolicy", DspNodeCategory::Utility),
        ("RenderFarmDispatchApi", DspNodeCategory::Utility),
        ("E2eeProjectEncryptor", DspNodeCategory::Utility),
        ("OfflineChangeQueue", DspNodeCategory::Utility),
        ("GitHubActionsBotIntegration", DspNodeCategory::Utility),
        ("SessionAnalyticsDashboard", DspNodeCategory::DynamicsMaster),
        ("WebRtcMidiStreamer", DspNodeCategory::Modulation),
        ("TemplateMarketplace", DspNodeCategory::Utility),
        ("GitSessionDag", DspNodeCategory::Utility),
        ("GoldenRenderSuite", DspNodeCategory::DynamicsMaster),
        ("ApiChangelogGenerator", DspNodeCategory::Utility),
        ("VideoExportConfig", DspNodeCategory::DynamicsMaster),
        ("LuaDebugger", DspNodeCategory::Modulation),
        ("LuaProfiler", DspNodeCategory::Utility),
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
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("websocketsynctransport"),
        Some("WebSocketSyncTransport")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("websocketsync"),
        Some("WebSocketSyncTransport")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cursortracker"),
        Some("CursorTracker")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("remotecursortracker"),
        Some("CursorTracker")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("opusaudiorelay"),
        Some("OpusAudioRelay")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("opusrelay"),
        Some("OpusAudioRelay")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cloudbranchingmanager"),
        Some("CloudBranchingManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cloudbranching"),
        Some("CloudBranchingManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cloudassetsync"),
        Some("CloudAssetSync")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("assetsync"),
        Some("CloudAssetSync")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sharedannotationpanel"),
        Some("SharedAnnotationPanel")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("timelineannotation"),
        Some("SharedAnnotationPanel")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("automatedcloudbackup"),
        Some("AutomatedCloudBackup")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cloudbackup"),
        Some("AutomatedCloudBackup")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("accesscontrolpolicy"),
        Some("AccessControlPolicy")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("workspaceaccesscontrol"),
        Some("AccessControlPolicy")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("renderfarmdispatchapi"),
        Some("RenderFarmDispatchApi")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("renderfarmdispatcher"),
        Some("RenderFarmDispatchApi")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("e2eeprojectencryptor"),
        Some("E2eeProjectEncryptor")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projectencryptor"),
        Some("E2eeProjectEncryptor")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("offlinechangequeue"),
        Some("OfflineChangeQueue")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("offlinequeue"),
        Some("OfflineChangeQueue")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("githubactionsbotintegration"),
        Some("GitHubActionsBotIntegration")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("githubactionsbot"),
        Some("GitHubActionsBotIntegration")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sessionanalyticsdashboard"),
        Some("SessionAnalyticsDashboard")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sessionanalytics"),
        Some("SessionAnalyticsDashboard")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("webrtcmidistreamer"),
        Some("WebRtcMidiStreamer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midistreamer"),
        Some("WebRtcMidiStreamer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("templatemarketplace"),
        Some("TemplateMarketplace")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projecttemplatemarketplace"),
        Some("TemplateMarketplace")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("gitsessiondag"),
        Some("GitSessionDag")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("gitdag"),
        Some("GitSessionDag")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("goldenrendersuite"),
        Some("GoldenRenderSuite")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("goldensuite"),
        Some("GoldenRenderSuite")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("apichangeloggenerator"),
        Some("ApiChangelogGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("changeloggenerator"),
        Some("ApiChangelogGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("videoexportconfig"),
        Some("VideoExportConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("videoexporter"),
        Some("VideoExportConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luadebugger"),
        Some("LuaDebugger")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luadspdebugger"),
        Some("LuaDebugger")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luaprofiler"),
        Some("LuaProfiler")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luadspprofiler"),
        Some("LuaProfiler")
    );

    // 4. Verify Asset Browser categorization
    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let dyn_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Dynamics & Level")
        .unwrap()
        .1;
    assert!(dyn_items.contains(&"SessionAnalyticsDashboard"));
    assert!(dyn_items.contains(&"GoldenRenderSuite"));
    assert!(dyn_items.contains(&"VideoExportConfig"));

    let time_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Time & Reverb")
        .unwrap()
        .1;
    assert!(time_items.contains(&"OpusAudioRelay"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let gen_sync_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Generative & Sync")
        .unwrap()
        .1;
    assert!(gen_sync_items.contains(&"WebRtcMidiStreamer"));
    assert!(gen_sync_items.contains(&"SharedAnnotationPanel"));
    assert!(gen_sync_items.contains(&"LuaDebugger"));

    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"WebSocketSyncTransport"));
    assert!(routing_items.contains(&"CursorTracker"));
    assert!(routing_items.contains(&"CloudBranchingManager"));
    assert!(routing_items.contains(&"CloudAssetSync"));
    assert!(routing_items.contains(&"AutomatedCloudBackup"));
    assert!(routing_items.contains(&"AccessControlPolicy"));
    assert!(routing_items.contains(&"RenderFarmDispatchApi"));
    assert!(routing_items.contains(&"E2eeProjectEncryptor"));
    assert!(routing_items.contains(&"OfflineChangeQueue"));
    assert!(routing_items.contains(&"GitHubActionsBotIntegration"));
    assert!(routing_items.contains(&"TemplateMarketplace"));
    assert!(routing_items.contains(&"GitSessionDag"));
    assert!(routing_items.contains(&"ApiChangelogGenerator"));
    assert!(routing_items.contains(&"LuaProfiler"));

    // 5. Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset: Ultra-Low Latency Opus Audio Relay -> OpusAudioRelay
        view.top_bar_state.selected_preset = "Ultra-Low Latency Opus Audio Relay".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("OpusAudioRelay".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("OpusAudioRelay".to_string())
        );

        // Preset: Real-Time Session Telemetry & Headroom HUD -> SessionAnalyticsDashboard
        view.top_bar_state.selected_preset =
            "Real-Time Session Telemetry & Headroom HUD".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("SessionAnalyticsDashboard".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("SessionAnalyticsDashboard".to_string())
        );

        // Preset: Interactive Lua DSP Profiler & Flamegraph -> LuaProfiler
        view.top_bar_state.selected_preset =
            "Interactive Lua DSP Profiler & Flamegraph".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("LuaProfiler".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("LuaProfiler".to_string())
        );

        // Preset: Git DAG Branching & Undo Timeline HUD -> GitSessionDag
        view.top_bar_state.selected_preset = "Git DAG Branching & Undo Timeline HUD".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("GitSessionDag".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("GitSessionDag".to_string())
        );
    }
}

#[test]
fn test_tier100_modern_gui_dsp_module_coverage_and_presets() {
    use crate::dsp_node_ui::{DspNodeCategory, DspNodeRegistry};
    use crate::views::modern_asset_browser::BrowserCategory;

    // 1. Verify global registry inventory completeness >= 715
    let registry = DspNodeRegistry::new();
    assert!(
        registry.list_all().len() >= 715,
        "Registry must contain >= 715 descriptors, found {}",
        registry.list_all().len()
    );

    let inv = DspNodeRegistry::inventory();
    assert!(
        inv.len() >= 715,
        "Inventory must contain >= 715 entries, found {}",
        inv.len()
    );

    // 2. Verify all 21 newly registered Tier 100 DSP modules exist and have valid tactile UIs
    let new_modules = [
        ("LiveClipMatrix", DspNodeCategory::Utility),
        ("CompingTakeManager", DspNodeCategory::Utility),
        ("MidiPerformanceHub", DspNodeCategory::Modulation),
        ("MidiStreamAnalyzer", DspNodeCategory::Utility),
        ("AutomationTimelineManager", DspNodeCategory::Modulation),
        ("GenerativeStochasticEngine", DspNodeCategory::Modulation),
        ("IsomorphicKeyboardRouter", DspNodeCategory::Modulation),
        ("HarmonicCadenceEngine", DspNodeCategory::Modulation),
        ("VoiceLeadingGraph", DspNodeCategory::Modulation),
        ("VowelTrajectoryGraph", DspNodeCategory::SpectralResynthesis),
        ("MidiClockSyncHub", DspNodeCategory::Utility),
        ("MidiMessageFilterMatrix", DspNodeCategory::Utility),
        ("PolymetricTrackerSequencer", DspNodeCategory::Modulation),
        ("DynamicMicrotonalRemapper", DspNodeCategory::Modulation),
        ("MultiTenantRenderManager", DspNodeCategory::Utility),
        ("HardwareEncoderController", DspNodeCategory::Utility),
        ("AiMixBalanceInspector", DspNodeCategory::DynamicsMaster),
        ("AudioPhaseAligner", DspNodeCategory::DynamicsMaster),
        ("ClapPluginHostBridge", DspNodeCategory::Utility),
        ("HardwareSurfaceController", DspNodeCategory::Utility),
        ("AnalogSyncTransceiver", DspNodeCategory::Utility),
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
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("liveclipmatrix"),
        Some("LiveClipMatrix")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sessionmatrix"),
        Some("LiveClipMatrix")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("compingtakemanager"),
        Some("CompingTakeManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audiocomping"),
        Some("CompingTakeManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midiperformancehub"),
        Some("MidiPerformanceHub")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midihub"),
        Some("MidiPerformanceHub")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("keysplit"),
        Some("MidiPerformanceHub")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midistreamanalyzer"),
        Some("MidiStreamAnalyzer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midianalyzer"),
        Some("MidiStreamAnalyzer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("automationtimelinemanager"),
        Some("AutomationTimelineManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("automationtimelinehud"),
        Some("AutomationTimelineManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("generativestochasticengine"),
        Some("GenerativeStochasticEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("stochasticengine"),
        Some("GenerativeStochasticEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("isomorphickeyboardrouter"),
        Some("IsomorphicKeyboardRouter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("isomorphickeyboardhud"),
        Some("IsomorphicKeyboardRouter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("harmoniccadenceengine"),
        Some("HarmonicCadenceEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("harmoniccadencehud"),
        Some("HarmonicCadenceEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("voiceleadinggraph"),
        Some("VoiceLeadingGraph")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("voiceleadinggraphhud"),
        Some("VoiceLeadingGraph")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("voweltrajectorygraph"),
        Some("VowelTrajectoryGraph")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("vowelformantspline"),
        Some("VowelTrajectoryGraph")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midiclocksynchub"),
        Some("MidiClockSyncHub")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clocksynchub"),
        Some("MidiClockSyncHub")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midimessagefiltermatrix"),
        Some("MidiMessageFilterMatrix")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midifiltermatrix"),
        Some("MidiMessageFilterMatrix")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("polymetrictrackersequencer"),
        Some("PolymetricTrackerSequencer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("polymetrictracker"),
        Some("PolymetricTrackerSequencer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dynamicmicrotonalremapper"),
        Some("DynamicMicrotonalRemapper")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("microtonalremapper"),
        Some("DynamicMicrotonalRemapper")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("multitenantrendermanager"),
        Some("MultiTenantRenderManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("rendermanager"),
        Some("MultiTenantRenderManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("hardwareencodercontroller"),
        Some("HardwareEncoderController")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("encodercontroller"),
        Some("HardwareEncoderController")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("aimixbalanceinspector"),
        Some("AiMixBalanceInspector")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("mixbalanceinspector"),
        Some("AiMixBalanceInspector")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audiophasealigner"),
        Some("AudioPhaseAligner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("phasealigner"),
        Some("AudioPhaseAligner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clappluginhostbridge"),
        Some("ClapPluginHostBridge")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("claphostbridge"),
        Some("ClapPluginHostBridge")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("hardwaresurfacecontroller"),
        Some("HardwareSurfaceController")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("surfacecontroller"),
        Some("HardwareSurfaceController")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("analogsynctransceiver"),
        Some("AnalogSyncTransceiver")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("analogtransceiver"),
        Some("AnalogSyncTransceiver")
    );

    // 4. Verify Asset Browser categorization
    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let dyn_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Dynamics & Level")
        .unwrap()
        .1;
    assert!(dyn_items.contains(&"AiMixBalanceInspector"));
    assert!(dyn_items.contains(&"AudioPhaseAligner"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let gen_sync_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Generative & Sync")
        .unwrap()
        .1;
    assert!(gen_sync_items.contains(&"LiveClipMatrix"));
    assert!(gen_sync_items.contains(&"PolymetricTrackerSequencer"));
    assert!(gen_sync_items.contains(&"GenerativeStochasticEngine"));
    assert!(gen_sync_items.contains(&"HarmonicCadenceEngine"));

    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"CompingTakeManager"));
    assert!(routing_items.contains(&"MidiPerformanceHub"));
    assert!(routing_items.contains(&"MidiStreamAnalyzer"));
    assert!(routing_items.contains(&"AutomationTimelineManager"));
    assert!(routing_items.contains(&"IsomorphicKeyboardRouter"));
    assert!(routing_items.contains(&"VoiceLeadingGraph"));
    assert!(routing_items.contains(&"VowelTrajectoryGraph"));
    assert!(routing_items.contains(&"MidiClockSyncHub"));
    assert!(routing_items.contains(&"MidiMessageFilterMatrix"));
    assert!(routing_items.contains(&"DynamicMicrotonalRemapper"));
    assert!(routing_items.contains(&"MultiTenantRenderManager"));
    assert!(routing_items.contains(&"HardwareEncoderController"));
    assert!(routing_items.contains(&"ClapPluginHostBridge"));
    assert!(routing_items.contains(&"HardwareSurfaceController"));
    assert!(routing_items.contains(&"AnalogSyncTransceiver"));

    // 5. Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset: Live Session Matrix Clip Launcher -> LiveClipMatrix
        view.top_bar_state.selected_preset = "Live Session Matrix Clip Launcher".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("LiveClipMatrix".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("LiveClipMatrix".to_string())
        );

        // Preset: AI Spectral Unmasking & Mix Balance HUD -> AiMixBalanceInspector
        view.top_bar_state.selected_preset = "AI Spectral Unmasking & Mix Balance HUD".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("AiMixBalanceInspector".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("AiMixBalanceInspector".to_string())
        );

        // Preset: Hexagonal Wicki-Hayden Isomorphic Keyboard -> IsomorphicKeyboardRouter
        view.top_bar_state.selected_preset =
            "Hexagonal Wicki-Hayden Isomorphic Keyboard".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("IsomorphicKeyboardRouter".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("IsomorphicKeyboardRouter".to_string())
        );

        // Preset: Polymetric Euclidean Tracker Groove Matrix -> PolymetricTrackerSequencer
        view.top_bar_state.selected_preset =
            "Polymetric Euclidean Tracker Groove Matrix".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("PolymetricTrackerSequencer".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("PolymetricTrackerSequencer".to_string())
        );
    }
}

#[test]
fn test_tier101_modern_gui_dsp_module_coverage_and_presets() {
    use crate::dsp_node_ui::{DspNodeCategory, DspNodeRegistry};
    use crate::views::modern_asset_browser::BrowserCategory;

    // 1. Verify global registry inventory completeness >= 736
    let registry = DspNodeRegistry::new();
    assert!(
        registry.list_all().len() >= 736,
        "Registry must contain >= 736 descriptors, found {}",
        registry.list_all().len()
    );

    let inv = DspNodeRegistry::inventory();
    assert!(
        inv.len() >= 736,
        "Inventory must contain >= 736 entries, found {}",
        inv.len()
    );

    // 2. Verify all 21 newly registered Tier 101 DSP modules exist and have valid tactile UIs
    let new_modules = [
        ("WasmPackageExporter", DspNodeCategory::Utility),
        ("AdmSpatialBwfExporter", DspNodeCategory::SpatialSurround),
        ("RaspberryPiApplianceBuilder", DspNodeCategory::Utility),
        ("ProjectSemanticDiffer", DspNodeCategory::Utility),
        ("SessionHotReloadWatcher", DspNodeCategory::Utility),
        ("DynamicTempoMapAnalyzer", DspNodeCategory::Modulation),
        ("CurveThinningOptimizer", DspNodeCategory::Modulation),
        ("GrooveHumanizeTransformer", DspNodeCategory::Modulation),
        ("ProjectSchemaMigrator", DspNodeCategory::Utility),
        ("AudioProjectNormalizer", DspNodeCategory::DynamicsMaster),
        ("PresetCachePrewarmer", DspNodeCategory::Utility),
        ("SfzMultisampleConverter", DspNodeCategory::SamplerSlicer),
        ("AiHarmonySuggester", DspNodeCategory::Modulation),
        ("MicrotonalScalaTuner", DspNodeCategory::Modulation),
        ("InteractiveAudioRepl", DspNodeCategory::Utility),
        ("BatchAutomationRunner", DspNodeCategory::Modulation),
        ("DspScriptTestHarness", DspNodeCategory::Utility),
        ("BroadcastFormatTranscoder", DspNodeCategory::Utility),
        ("PerceptualQualityVerifier", DspNodeCategory::DynamicsMaster),
        ("MidiClockPllSynchronizer", DspNodeCategory::Utility),
        ("PatchPrGenerator", DspNodeCategory::Utility),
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
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("wasmpackageexporter"),
        Some("WasmPackageExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("wasmpackager"),
        Some("WasmPackageExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("wasmexport"),
        Some("WasmPackageExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("admspatialbwfexporter"),
        Some("AdmSpatialBwfExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("admspatialexporter"),
        Some("AdmSpatialBwfExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dolbyatmosexporter"),
        Some("AdmSpatialBwfExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("raspberrypiappliancebuilder"),
        Some("RaspberryPiApplianceBuilder")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("piappliancebuilder"),
        Some("RaspberryPiApplianceBuilder")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projectsemanticdiffer"),
        Some("ProjectSemanticDiffer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("semanticdiff"),
        Some("ProjectSemanticDiffer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sessionhotreloadwatcher"),
        Some("SessionHotReloadWatcher")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sessionwatcher"),
        Some("SessionHotReloadWatcher")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dynamictempomapanalyzer"),
        Some("DynamicTempoMapAnalyzer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("tempomapanalyzer"),
        Some("DynamicTempoMapAnalyzer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("curvethinningoptimizer"),
        Some("CurveThinningOptimizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("curvethinning"),
        Some("CurveThinningOptimizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("groovehumanizetransformer"),
        Some("GrooveHumanizeTransformer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("groovehumanizer"),
        Some("GrooveHumanizeTransformer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projectschemamigrator"),
        Some("ProjectSchemaMigrator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("schemamigrator"),
        Some("ProjectSchemaMigrator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audioprojectnormalizer"),
        Some("AudioProjectNormalizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("projectnormalizer"),
        Some("AudioProjectNormalizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("presetcacheprewarmer"),
        Some("PresetCachePrewarmer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cacheprewarmer"),
        Some("PresetCachePrewarmer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sfzmultisampleconverter"),
        Some("SfzMultisampleConverter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sfzconverter"),
        Some("SfzMultisampleConverter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("aiharmonysuggester"),
        Some("AiHarmonySuggester")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("harmonysuggester"),
        Some("AiHarmonySuggester")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("microtonalscalatuner"),
        Some("MicrotonalScalaTuner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("scalatuner"),
        Some("MicrotonalScalaTuner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("interactiveaudiorepl"),
        Some("InteractiveAudioRepl")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audiorepl"),
        Some("InteractiveAudioRepl")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("batchautomationrunner"),
        Some("BatchAutomationRunner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("automationrunner"),
        Some("BatchAutomationRunner")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dspscripttestharness"),
        Some("DspScriptTestHarness")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("scripttestharness"),
        Some("DspScriptTestHarness")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("broadcastformattranscoder"),
        Some("BroadcastFormatTranscoder")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("formattranscoder"),
        Some("BroadcastFormatTranscoder")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("perceptualqualityverifier"),
        Some("PerceptualQualityVerifier")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("qualityverifier"),
        Some("PerceptualQualityVerifier")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midiclockpllsynchronizer"),
        Some("MidiClockPllSynchronizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clockpllsynchronizer"),
        Some("MidiClockPllSynchronizer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("patchprgenerator"),
        Some("PatchPrGenerator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("patchpr"),
        Some("PatchPrGenerator")
    );

    // 4. Verify Asset Browser categorization
    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let dyn_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Dynamics & Level")
        .unwrap()
        .1;
    assert!(dyn_items.contains(&"AudioProjectNormalizer"));
    assert!(dyn_items.contains(&"PerceptualQualityVerifier"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let gen_sync_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Generative & Sync")
        .unwrap()
        .1;
    assert!(gen_sync_items.contains(&"DynamicTempoMapAnalyzer"));
    assert!(gen_sync_items.contains(&"CurveThinningOptimizer"));
    assert!(gen_sync_items.contains(&"GrooveHumanizeTransformer"));
    assert!(gen_sync_items.contains(&"AiHarmonySuggester"));
    assert!(gen_sync_items.contains(&"BatchAutomationRunner"));
    assert!(gen_sync_items.contains(&"MidiClockPllSynchronizer"));

    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"WasmPackageExporter"));
    assert!(routing_items.contains(&"AdmSpatialBwfExporter"));
    assert!(routing_items.contains(&"RaspberryPiApplianceBuilder"));
    assert!(routing_items.contains(&"ProjectSemanticDiffer"));
    assert!(routing_items.contains(&"SessionHotReloadWatcher"));
    assert!(routing_items.contains(&"ProjectSchemaMigrator"));
    assert!(routing_items.contains(&"PresetCachePrewarmer"));
    assert!(routing_items.contains(&"SfzMultisampleConverter"));
    assert!(routing_items.contains(&"MicrotonalScalaTuner"));
    assert!(routing_items.contains(&"InteractiveAudioRepl"));
    assert!(routing_items.contains(&"DspScriptTestHarness"));
    assert!(routing_items.contains(&"BroadcastFormatTranscoder"));
    assert!(routing_items.contains(&"PatchPrGenerator"));

    // 5. Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset: WASM & AudioWorklet Standalone Packager -> WasmPackageExporter
        view.top_bar_state.selected_preset = "WASM & AudioWorklet Standalone Packager".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("WasmPackageExporter".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("WasmPackageExporter".to_string())
        );

        // Preset: ITU-R BS.2076 ADM Dolby Atmos Spatial Exporter -> AdmSpatialBwfExporter
        view.top_bar_state.selected_preset =
            "ITU-R BS.2076 ADM Dolby Atmos Spatial Exporter".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("AdmSpatialBwfExporter".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("AdmSpatialBwfExporter".to_string())
        );

        // Preset: AI Harmonic Cadence & Leading Tone Suggester -> AiHarmonySuggester
        view.top_bar_state.selected_preset =
            "AI Harmonic Cadence & Leading Tone Suggester".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("AiHarmonySuggester".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("AiHarmonySuggester".to_string())
        );

        // Preset: Adaptive Automation Bézier Spline Thinning HUD -> CurveThinningOptimizer
        view.top_bar_state.selected_preset =
            "Adaptive Automation Bézier Spline Thinning HUD".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("CurveThinningOptimizer".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("CurveThinningOptimizer".to_string())
        );
    }
}

#[allow(unused_imports)]
use super::*;

#[test]
fn test_tier88_dsp_registry_445_plus_quantum_and_neuro_expansion() {
    use crate::dsp_node_ui::DspNodeRegistry;
    use crate::views::modern_asset_browser::BrowserCategory;

    let inv = DspNodeRegistry::inventory();
    assert!(
        inv.len() >= 445,
        "Expected inventory count >= 445, got {}",
        inv.len()
    );

    let registry = DspNodeRegistry::new();
    let new_nodes = [
        "BrainstemPitchTracker",
        "NeuroFeedbackOscillator",
        "AcousticHologramFilter",
        "HapticTransducerNode",
        "SubHarmonicQuantumTunnelingFilter",
        "HyperbolicReverbNode",
        "QuantumEntanglementRouter",
        "NeuralQuantumAnnealer",
        "QuantumTeleportationBufferBus",
        "QuantumErrorCorrectionCodec",
        "HyperDimensionalHrtfLoader",
        "MhdPlasmaWaveModulatorNode",
        "AcousticCloakingSpatializerNode",
        "CrystalModalFilter",
        "HurdyGurdyDispersionFilter",
        "SpectrogramArtEngine",
        "SpectrogramArtMorpher",
        "AudioReverse",
        "GlitchGate",
    ];

    for node_id in &new_nodes {
        let desc = registry.get(node_id);
        assert!(
            desc.is_some(),
            "Node {} missing from DspNodeRegistry",
            node_id
        );
        let desc = desc.unwrap();
        assert!(
            !desc.params.is_empty(),
            "Node {} has empty parameter list",
            node_id
        );
        assert!(
            !desc.description.is_empty(),
            "Node {} has empty description",
            node_id
        );

        let ui = DspNodeRegistry::create_node_ui(node_id);
        assert!(ui.is_some(), "create_node_ui failed for {}", node_id);
        let ui = ui.unwrap();
        assert!(
            !ui.parameters().is_empty(),
            "UI for {} has no parameters",
            node_id
        );
    }

    // Test normalize_type_name
    assert_eq!(
        DspNodeRegistry::normalize_type_name("brainstempitchtracker"),
        Some("BrainstemPitchTracker")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("neurofeedback"),
        Some("NeuroFeedbackOscillator")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("haptictransducer"),
        Some("HapticTransducerNode")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("quantumtunneling"),
        Some("SubHarmonicQuantumTunnelingFilter")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("hyperbolicreverb"),
        Some("HyperbolicReverbNode")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("quantumentanglement"),
        Some("QuantumEntanglementRouter")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("shorcodec"),
        Some("QuantumErrorCorrectionCodec")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("hdhrtfloader"),
        Some("HyperDimensionalHrtfLoader")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("mhdplasmawave"),
        Some("MhdPlasmaWaveModulatorNode")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("acousticcloaking"),
        Some("AcousticCloakingSpatializerNode")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("piezocrystalfilter"),
        Some("CrystalModalFilter")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("hurdygurdydispersion"),
        Some("HurdyGurdyDispersionFilter")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("spectrogramartengine"),
        Some("SpectrogramArtEngine")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("spectrogrammorpher"),
        Some("SpectrogramArtMorpher")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("audioreverse"),
        Some("AudioReverse")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("glitchgate"),
        Some("GlitchGate")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("samplernode"),
        Some("SamplerNode")
    );

    // Test modern asset browser integration
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let synth_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Synthesizers")
        .unwrap()
        .1;
    assert!(synth_items.contains(&"NeuroFeedbackOscillator"));
    assert!(synth_items.contains(&"SpectrogramArtEngine"));

    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let time_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Time & Reverb")
        .unwrap()
        .1;
    assert!(time_items.contains(&"HyperbolicReverbNode"));
    assert!(time_items.contains(&"AcousticCloakingSpatializerNode"));

    let filter_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Filters & EQ")
        .unwrap()
        .1;
    assert!(filter_items.contains(&"SubHarmonicQuantumTunnelingFilter"));
    assert!(filter_items.contains(&"CrystalModalFilter"));

    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset: Quantum Hyperbolic Reverb
        view.top_bar_state.selected_preset = "Quantum Hyperbolic Reverb".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("NonEuclideanHyperbolicReverb".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("NonEuclideanHyperbolicReverb".to_string())
        );

        // Preset: Neuro Relaxation Feedback
        view.top_bar_state.selected_preset = "Neuro Relaxation Feedback".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("NeuroFeedbackOscillator".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("NeuroFeedbackOscillator".to_string())
        );

        // Preset: Acoustic Cloaking Soundfield
        view.top_bar_state.selected_preset = "Acoustic Cloaking Soundfield".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("AcousticCloakingSpatializer".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("AcousticCloakingSpatializer".to_string())
        );

        // Preset: Sub-Harmonic Quantum Tunnel
        view.top_bar_state.selected_preset = "Sub-Harmonic Quantum Tunnel".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("SubharmonicQuantumTunnelingFilter".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("SubharmonicQuantumTunnelingFilter".to_string())
        );
    }
}

#[test]
fn test_tier89_dsp_registry_465_plus_full_module_exposure() {
    use crate::dsp_node_ui::DspNodeRegistry;
    use crate::views::modern_asset_browser::BrowserCategory;

    let inv = DspNodeRegistry::inventory();
    assert!(
        inv.len() >= 465,
        "Expected inventory count >= 465, got {}",
        inv.len()
    );

    let registry = DspNodeRegistry::new();
    assert!(
        registry.list_all().len() >= 465,
        "Expected descriptor count >= 465, got {}",
        registry.list_all().len()
    );

    let new_tier89_nodes = [
        "PeakHeadroomAnalyzer",
        "EbuR128LoudnessMeter",
        "StemMetadataParser",
        "DrumReplacementTrigger",
        "SurroundStemSplitterBedObject",
        "HardwareControlEditorState",
        "HeadTrackerReceiver",
        "ProceduralSpatialIrGenerator",
        "IsolatedPluginScanner",
        "MidiFilterEngine",
        "PolymetricSequencer",
        "LinkwitzRiley4WaySplitter",
        "NativeAudioDriverTuner",
        "HardwareWatchdogService",
        "ThermalThrottlingListener",
        "BypassRelayTrigger",
        "RotaryEncoderDebouncer",
        "MultiTenantRenderQueue",
        "LockFreeTuningRemapper",
        "SidechainMatrix",
    ];

    for node_id in &new_tier89_nodes {
        let desc = registry.get(node_id);
        assert!(
            desc.is_some(),
            "Node {} missing from DspNodeRegistry",
            node_id
        );
        let desc = desc.unwrap();
        assert!(
            !desc.params.is_empty(),
            "Node {} has empty parameter list",
            node_id
        );
        assert!(
            !desc.description.is_empty(),
            "Node {} has empty description",
            node_id
        );

        let ui = DspNodeRegistry::create_node_ui(node_id);
        assert!(ui.is_some(), "create_node_ui failed for {}", node_id);
        let ui = ui.unwrap();
        assert!(
            !ui.parameters().is_empty(),
            "UI for {} has no parameters",
            node_id
        );
    }

    // Test canonical alias normalization
    assert_eq!(
        DspNodeRegistry::normalize_type_name("peakheadroom"),
        Some("PeakHeadroomAnalyzer")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("ebur128"),
        Some("EbuR128LoudnessMeter")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("ixmlparser"),
        Some("StemMetadataParser")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("drumtrigger"),
        Some("DrumReplacementTrigger")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("atmosstemsplitter"),
        Some("SurroundStemSplitterBedObject")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("controlsurfaceeditor"),
        Some("HardwareControlEditorState")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("imuheadtracker"),
        Some("HeadTrackerReceiver")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("proceduralspatialir"),
        Some("ProceduralSpatialIrGenerator")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("pluginscanner"),
        Some("IsolatedPluginScanner")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("midifilter"),
        Some("MidiFilterEngine")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("euclideansequencer"),
        Some("PolymetricSequencer")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("lr4waysplitter"),
        Some("LinkwitzRiley4WaySplitter")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("drivertuner"),
        Some("NativeAudioDriverTuner")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("watchdogservice"),
        Some("HardwareWatchdogService")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("thermallistener"),
        Some("ThermalThrottlingListener")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("relaytrigger"),
        Some("BypassRelayTrigger")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("encoderdebouncer"),
        Some("RotaryEncoderDebouncer")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("renderqueue"),
        Some("MultiTenantRenderQueue")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("sclremapper"),
        Some("LockFreeTuningRemapper")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("sidechainhub"),
        Some("SidechainMatrix")
    );

    // Test modern asset browser categorization
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let samplers = inst_folders
        .iter()
        .find(|(name, _)| *name == "Samplers & Slicers")
        .unwrap()
        .1;
    assert!(samplers.contains(&"DrumReplacementTrigger"));

    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let dyn_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Dynamics & Level")
        .unwrap()
        .1;
    assert!(dyn_items.contains(&"PeakHeadroomAnalyzer"));
    assert!(dyn_items.contains(&"EbuR128LoudnessMeter"));
    assert!(dyn_items.contains(&"SidechainMatrix"));

    let time_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Time & Reverb")
        .unwrap()
        .1;
    assert!(time_items.contains(&"ProceduralSpatialIrGenerator"));
    assert!(time_items.contains(&"SurroundStemSplitterBedObject"));
    assert!(time_items.contains(&"HeadTrackerReceiver"));

    let mod_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Modulation & Pitch")
        .unwrap()
        .1;
    assert!(mod_items.contains(&"LockFreeTuningRemapper"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let gen_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Generative & Sync")
        .unwrap()
        .1;
    assert!(gen_items.contains(&"PolymetricSequencer"));

    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"MidiFilterEngine"));

    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset: EBU R128 Master Broadcast
        view.top_bar_state.selected_preset = "EBU R128 Master Broadcast".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("EbuR128LoudnessMeter".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("EbuR128LoudnessMeter".to_string())
        );

        // Preset: Dolby Atmos Bed Splitter
        view.top_bar_state.selected_preset = "Dolby Atmos Bed Splitter".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("SurroundStemSplitterBedObject".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("SurroundStemSplitterBedObject".to_string())
        );

        // Preset: Procedural Raytraced Hall
        view.top_bar_state.selected_preset = "Procedural Raytraced Hall".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("ProceduralSpatialIrGenerator".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("ProceduralSpatialIrGenerator".to_string())
        );

        // Preset: Polymetric Euclidean Groove
        view.top_bar_state.selected_preset = "Polymetric Euclidean Groove".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("PolymetricSequencer".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("PolymetricSequencer".to_string())
        );
    }
}

#[test]
fn test_tier90_dsp_registry_485_plus_and_gesture_engine_exposure() {
    use crate::dsp_node_ui::DspNodeRegistry;
    use crate::views::modern_asset_browser::BrowserCategory;

    let inv = DspNodeRegistry::inventory();
    assert!(
        inv.len() >= 485,
        "Expected inventory count >= 485, got {}",
        inv.len()
    );

    let registry = DspNodeRegistry::new();
    assert!(
        registry.list_all().len() >= 485,
        "Expected descriptor count >= 485, got {}",
        registry.list_all().len()
    );

    let new_tier90_nodes = [
        "BellowsGestureEngine",
        "BowingGestureEngine",
        "ClavinetGestureEngine",
        "EpGestureEngine",
        "GlassGestureEngine",
        "GrandPianoGestureEngine",
        "HurdyGurdyGestureEngine",
        "KotoGestureEngine",
        "MalletGestureEngine",
        "MarkovSequenceMutator",
        "PipeOrganGestureEngine",
        "PluckGestureEngine",
        "RotaryGestureEngine",
        "ShakuhachiGestureEngine",
        "SitarGestureEngine",
        "SpatialAutomationEngine",
        "SpringGestureEngine",
        "WoodwindFingeringEngine",
        "BellowsBus",
        "SpatialBus",
    ];

    for name in &new_tier90_nodes {
        assert!(
            registry.get(name).is_some(),
            "Module {} must be in DspNodeRegistry",
            name
        );
        assert!(
            inv.iter().any(|(n, _, _)| n == name),
            "Module {} must be in inventory",
            name
        );

        let ui_node = DspNodeRegistry::create_node_ui(name);
        assert!(
            ui_node.is_some(),
            "create_node_ui must succeed for {}",
            name
        );
        let ui_node = ui_node.unwrap();
        assert!(
            !ui_node.parameters().is_empty(),
            "Module {} must have parameters exposed",
            name
        );
    }

    // Verify specific parameter presence
    let bellows = registry.get("BellowsGestureEngine").unwrap();
    assert!(bellows.params.iter().any(|p| p.id == "bellows_pressure_pa"));
    assert!(bellows.params.iter().any(|p| p.id == "push_pull_symmetry"));

    let markov = registry.get("MarkovSequenceMutator").unwrap();
    assert!(markov.params.iter().any(|p| p.id == "temperature"));
    assert!(markov.params.iter().any(|p| p.id == "mutation_rate"));

    let spatial = registry.get("SpatialAutomationEngine").unwrap();
    assert!(spatial.params.iter().any(|p| p.id == "orbit_radius_m"));
    assert!(spatial.params.iter().any(|p| p.id == "orbit_speed_cycles"));

    let piano = registry.get("GrandPianoGestureEngine").unwrap();
    assert!(piano.params.iter().any(|p| p.id == "damper_lift_pos"));
    assert!(piano.params.iter().any(|p| p.id == "una_corda_shift"));

    // Verify alias normalization
    assert_eq!(
        DspNodeRegistry::normalize_type_name("bellowsgesture"),
        Some("BellowsGestureEngine")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("markovmutator"),
        Some("MarkovSequenceMutator")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("spatialautomation"),
        Some("SpatialAutomationEngine")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("pianogesture"),
        Some("GrandPianoGestureEngine")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("bowinggesture"),
        Some("BowingGestureEngine")
    );

    // Verify Asset Browser categorization
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let phys_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Physical Models")
        .unwrap()
        .1;
    assert!(phys_items.contains(&"BowingGestureEngine"));
    assert!(phys_items.contains(&"GrandPianoGestureEngine"));
    assert!(phys_items.contains(&"HurdyGurdyGestureEngine"));

    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let time_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Time & Reverb")
        .unwrap()
        .1;
    assert!(time_items.contains(&"SpatialAutomationEngine"));
    assert!(time_items.contains(&"SpringGestureEngine"));
    assert!(time_items.contains(&"SpatialBus"));

    let mod_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Modulation & Pitch")
        .unwrap()
        .1;
    assert!(mod_items.contains(&"RotaryGestureEngine"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let gen_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Generative & Sync")
        .unwrap()
        .1;
    assert!(gen_items.contains(&"MarkovSequenceMutator"));

    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"BellowsBus"));

    // Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset: Markov Generative Matrix
        view.top_bar_state.selected_preset = "Markov Generative Matrix".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("MarkovSequenceMutator".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("MarkovSequenceMutator".to_string())
        );

        // Preset: 3D Atmos Trajectory Orbit
        view.top_bar_state.selected_preset = "3D Atmos Trajectory Orbit".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("SpatialAutomationEngine".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("SpatialAutomationEngine".to_string())
        );

        // Preset: Concert Grand Piano Escapement
        view.top_bar_state.selected_preset = "Concert Grand Piano Escapement".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("GrandPianoGestureEngine".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("GrandPianoGestureEngine".to_string())
        );

        // Preset: Bowed Violin Kinematics
        view.top_bar_state.selected_preset = "Bowed Violin Kinematics".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("BowingGestureEngine".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("BowingGestureEngine".to_string())
        );
    }
}

#[test]
fn test_tier91_dsp_registry_505_plus_and_lockfree_bus_exposure() {
    use crate::dsp_node_ui::DspNodeRegistry;
    use crate::views::modern_asset_browser::BrowserCategory;

    let inv = DspNodeRegistry::inventory();
    assert!(
        inv.len() >= 505,
        "Expected inventory count >= 505, got {}",
        inv.len()
    );

    let registry = DspNodeRegistry::new();
    assert!(
        registry.list_all().len() >= 505,
        "Expected descriptor count >= 505, got {}",
        registry.list_all().len()
    );

    let new_tier91_nodes = [
        "ArticulationBus",
        "BreathBus",
        "CadenceBus",
        "ClavinetBus",
        "EpBus",
        "FormantBus",
        "GlassBus",
        "GrandPianoBus",
        "HurdyGurdyBus",
        "KotoBus",
        "MalletBus",
        "PipeOrganBus",
        "PlectrumBus",
        "RotaryBus",
        "ShakuhachiBus",
        "SitarBus",
        "SpringBus",
        "BootToSynthEngine",
        "MidiUsbGadgetMode",
        "MultiBusEventRouter",
    ];

    for name in &new_tier91_nodes {
        assert!(
            registry.get(name).is_some(),
            "Module {} must be in DspNodeRegistry",
            name
        );
        assert!(
            inv.iter().any(|(n, _, _)| n == name),
            "Module {} must be in inventory",
            name
        );

        let ui_node = DspNodeRegistry::create_node_ui(name);
        assert!(
            ui_node.is_some(),
            "create_node_ui must succeed for {}",
            name
        );
        let ui_node = ui_node.unwrap();
        assert!(
            !ui_node.parameters().is_empty(),
            "Module {} must have parameters exposed",
            name
        );
    }

    // Verify specific parameter presence
    let articulation = registry.get("ArticulationBus").unwrap();
    assert!(articulation
        .params
        .iter()
        .any(|p| p.id == "technique_index"));
    assert!(articulation
        .params
        .iter()
        .any(|p| p.id == "bow_velocity_mps"));

    let breath = registry.get("BreathBus").unwrap();
    assert!(breath.params.iter().any(|p| p.id == "blowing_pressure_pa"));
    assert!(breath.params.iter().any(|p| p.id == "jet_distance_mm"));

    let cadence = registry.get("CadenceBus").unwrap();
    assert!(cadence.params.iter().any(|p| p.id == "harmonic_tension"));
    assert!(cadence.params.iter().any(|p| p.id == "voice_leading_cost"));

    let clav = registry.get("ClavinetBus").unwrap();
    assert!(clav.params.iter().any(|p| p.id == "key_tangent_velocity"));
    assert!(clav.params.iter().any(|p| p.id == "pickup_coil_balance"));

    let ep = registry.get("EpBus").unwrap();
    assert!(ep.params.iter().any(|p| p.id == "tine_excitation_force"));
    assert!(ep.params.iter().any(|p| p.id == "pickup_gap_mm"));

    let formant = registry.get("FormantBus").unwrap();
    assert!(formant.params.iter().any(|p| p.id == "formant_f1_hz"));
    assert!(formant
        .params
        .iter()
        .any(|p| p.id == "nasal_coupling_ratio"));

    let glass = registry.get("GlassBus").unwrap();
    assert!(glass.params.iter().any(|p| p.id == "rim_angular_vel_rads"));
    assert!(glass
        .params
        .iter()
        .any(|p| p.id == "water_level_detune_cents"));

    let piano = registry.get("GrandPianoBus").unwrap();
    assert!(piano.params.iter().any(|p| p.id == "strike_velocity"));
    assert!(piano.params.iter().any(|p| p.id == "duplex_resonance_db"));

    let gurdy = registry.get("HurdyGurdyBus").unwrap();
    assert!(gurdy.params.iter().any(|p| p.id == "crank_wheel_rpm"));
    assert!(gurdy.params.iter().any(|p| p.id == "chien_pressure_gf"));

    let plectrum = registry.get("PlectrumBus").unwrap();
    assert!(plectrum.params.iter().any(|p| p.id == "attack_velocity"));
    assert!(plectrum
        .params
        .iter()
        .any(|p| p.id == "snap_release_force_n"));

    let boot = registry.get("BootToSynthEngine").unwrap();
    assert!(boot.params.iter().any(|p| p.id == "boot_profile_mode"));
    assert!(boot.params.iter().any(|p| p.id == "startup_gain_db"));

    let router = registry.get("MultiBusEventRouter").unwrap();
    assert!(router.params.iter().any(|p| p.id == "source_bus_index"));
    assert!(router.params.iter().any(|p| p.id == "target_bus_index"));

    // Verify alias normalization
    assert_eq!(
        DspNodeRegistry::normalize_type_name("articulationbus"),
        Some("ArticulationBus")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("bowingbus"),
        Some("ArticulationBus")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("woodwindbus"),
        Some("BreathBus")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("harmoniccadencebus"),
        Some("CadenceBus")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("electricpianobus"),
        Some("EpBus")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("vocaltractbus"),
        Some("FormantBus")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("pianobus"),
        Some("GrandPianoBus")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("pluckbus"),
        Some("PlectrumBus")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("boottosynth"),
        Some("BootToSynthEngine")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("usbgadgetmode"),
        Some("MidiUsbGadgetMode")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("multibusevent"),
        Some("MultiBusEventRouter")
    );

    // Verify Asset Browser categorization
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let phys_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Physical Models")
        .unwrap()
        .1;
    assert!(phys_items.contains(&"ArticulationBus"));
    assert!(phys_items.contains(&"BreathBus"));
    assert!(phys_items.contains(&"ClavinetBus"));
    assert!(phys_items.contains(&"EpBus"));
    assert!(phys_items.contains(&"GrandPianoBus"));
    assert!(phys_items.contains(&"HurdyGurdyBus"));
    assert!(phys_items.contains(&"PlectrumBus"));

    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let time_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Time & Reverb")
        .unwrap()
        .1;
    assert!(time_items.contains(&"SpringBus"));

    let mod_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Modulation & Pitch")
        .unwrap()
        .1;
    assert!(mod_items.contains(&"RotaryBus"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let gen_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Generative & Sync")
        .unwrap()
        .1;
    assert!(gen_items.contains(&"CadenceBus"));
    assert!(gen_items.contains(&"BootToSynthEngine"));

    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"FormantBus"));
    assert!(routing_items.contains(&"MidiUsbGadgetMode"));
    assert!(routing_items.contains(&"MultiBusEventRouter"));

    // Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset: Concert Acoustic Harp Arpeggio -> PlectrumBus
        view.top_bar_state.selected_preset = "Concert Acoustic Harp Arpeggio".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("PlectrumBus".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("PlectrumBus".to_string())
        );

        // Preset: Hurdy Gurdy Chien Drone -> HurdyGurdyBus
        view.top_bar_state.selected_preset = "Hurdy Gurdy Chien Drone".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("HurdyGurdyBus".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("HurdyGurdyBus".to_string())
        );

        // Preset: Vocal Tract Formant Shaper -> FormantBus
        view.top_bar_state.selected_preset = "Vocal Tract Formant Shaper".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("FormantBus".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("FormantBus".to_string())
        );

        // Preset: Electric Piano Tine Saturation -> EpBus
        view.top_bar_state.selected_preset = "Electric Piano Tine Saturation".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("EpBus".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("EpBus".to_string())
        );
    }
}

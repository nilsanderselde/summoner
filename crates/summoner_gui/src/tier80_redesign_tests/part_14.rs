#[allow(unused_imports)]
use super::*;

#[test]
fn test_tier112_modern_gui_dsp_module_coverage_and_presets() {
    use crate::dsp_node_ui::{DspNodeCategory, DspNodeRegistry};
    use crate::views::modern_asset_browser::BrowserCategory;

    let registry = DspNodeRegistry::new();

    // 1. Verify 967 total DSP modules registered
    let total_modules = DspNodeRegistry::inventory();
    assert!(
        total_modules.len() >= 967,
        "Must have at least 967 registered DSP modules"
    );
    assert!(
        registry.list_all().len() >= 967,
        "Must have at least 967 registered DSP modules, found {}",
        registry.list_all().len()
    );

    // 2. Verify all 21 new modules exist with correct categories and tactile parameters (>= 5 params each)
    let new_modules = [
        ("AetherMacroView", DspNodeCategory::CompositeSynth),
        ("Complex32", DspNodeCategory::SpectralResynthesis),
        ("DrumMacroView", DspNodeCategory::SamplerSlicer),
        ("ModulationTargetId", DspNodeCategory::Modulation),
        ("NeuroAffectiveState", DspNodeCategory::NeuralAi),
        ("OscMappingRule", DspNodeCategory::Utility),
        ("SamplerMacroView", DspNodeCategory::SamplerSlicer),
        ("SimdPolyVoice", DspNodeCategory::Oscillator),
        ("SliceMarker", DspNodeCategory::SamplerSlicer),
        ("SongSection", DspNodeCategory::Utility),
        ("SpatialImpulseResponse", DspNodeCategory::SpatialSurround),
        ("WarpMarker", DspNodeCategory::SamplerSlicer),
        ("AtomicParam", DspNodeCategory::Modulation),
        ("ControlEvent", DspNodeCategory::DynamicsMaster),
        ("SidechainBusId", DspNodeCategory::DynamicsMaster),
        ("SpatialVector3D", DspNodeCategory::SpatialSurround),
        ("TimeSignature", DspNodeCategory::Utility),
        ("AutomationEvent", DspNodeCategory::Modulation),
        ("AutomationEventBuffer", DspNodeCategory::Modulation),
        ("Chord", DspNodeCategory::Modulation),
        ("Scale", DspNodeCategory::Modulation),
    ];

    for (name, expected_cat) in new_modules {
        let desc = registry
            .get(name)
            .unwrap_or_else(|| panic!("Module {} not found", name));
        assert_eq!(
            desc.category, expected_cat,
            "Module {} category mismatch",
            name
        );
        assert!(
            desc.params.len() >= 5,
            "Module {} must have >= 5 tactile parameters, found {}",
            name,
            desc.params.len()
        );
    }

    // 3. Verify normalization mappings
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("aethermacroview"),
        Some("AetherMacroView")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("complex32"),
        Some("Complex32")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("drummacroview"),
        Some("DrumMacroView")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("modulationtargetid"),
        Some("ModulationTargetId")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("neuroaffectivestate"),
        Some("NeuroAffectiveState")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("oscmappingrule"),
        Some("OscMappingRule")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("samplermacroview"),
        Some("SamplerMacroView")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("simdpolyvoice"),
        Some("SimdPolyVoice")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("slicemarker"),
        Some("SliceMarker")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("songsection"),
        Some("SongSection")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("spatialimpulseresponse"),
        Some("SpatialImpulseResponse")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("warpmarker"),
        Some("WarpMarker")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("atomicparam"),
        Some("AtomicParam")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("controlevent"),
        Some("ControlEvent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sidechainbusid"),
        Some("SidechainBusId")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("spatialvector3d"),
        Some("SpatialVector3D")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("timesignature"),
        Some("TimeSignature")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("automationevent"),
        Some("AutomationEvent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("automationeventbuffer"),
        Some("AutomationEventBuffer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("chord"),
        Some("Chord")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("scale"),
        Some("Scale")
    );

    // 4. Verify Asset Browser categorization
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let sampler_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Samplers & Slicers")
        .unwrap()
        .1;
    assert!(sampler_items.contains(&"DrumMacroView"));
    assert!(sampler_items.contains(&"SamplerMacroView"));
    assert!(sampler_items.contains(&"SliceMarker"));
    assert!(sampler_items.contains(&"WarpMarker"));

    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let dynamics_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Dynamics & Level")
        .unwrap()
        .1;
    assert!(dynamics_items.contains(&"ControlEvent"));
    assert!(dynamics_items.contains(&"SidechainBusId"));

    let spatial_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Time & Reverb")
        .unwrap()
        .1;
    assert!(spatial_items.contains(&"SpatialImpulseResponse"));
    assert!(spatial_items.contains(&"SpatialVector3D"));

    let mod_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Modulation & Pitch")
        .unwrap()
        .1;
    assert!(mod_items.contains(&"Complex32"));
    assert!(mod_items.contains(&"ModulationTargetId"));
    assert!(mod_items.contains(&"NeuroAffectiveState"));
    assert!(mod_items.contains(&"AtomicParam"));
    assert!(mod_items.contains(&"AutomationEvent"));
    assert!(mod_items.contains(&"AutomationEventBuffer"));
    assert!(mod_items.contains(&"Chord"));
    assert!(mod_items.contains(&"Scale"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"AetherMacroView"));
    assert!(routing_items.contains(&"OscMappingRule"));
    assert!(routing_items.contains(&"SimdPolyVoice"));
    assert!(routing_items.contains(&"SongSection"));
    assert!(routing_items.contains(&"TimeSignature"));

    // 5. Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset 1: Analog Subtractive Twin-Oscillator Performance Lead -> AetherMacroView
        view.top_bar_state.selected_preset =
            "Analog Subtractive Twin-Oscillator Performance Lead".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("AetherMacroView".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("AetherMacroView".to_string())
        );

        // Preset 2: Quantum Wavepacket Coherence Spatial Interferometer -> Complex32
        view.top_bar_state.selected_preset =
            "Quantum Wavepacket Coherence Spatial Interferometer".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("Complex32".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("Complex32".to_string())
        );

        // Preset 3: Dynamic Sidechain Matrix Ducking & Punch Controller -> ControlEvent
        view.top_bar_state.selected_preset =
            "Dynamic Sidechain Matrix Ducking & Punch Controller".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("ControlEvent".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("ControlEvent".to_string())
        );

        // Preset 4: Neo-Riemannian Microtonal Modal Harmony Matrix -> Scale
        view.top_bar_state.selected_preset =
            "Neo-Riemannian Microtonal Modal Harmony Matrix".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("Scale".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("Scale".to_string())
        );
    }
}

#[test]
fn test_tier113_modern_gui_dsp_module_coverage_and_presets() {
    use crate::dsp_node_ui::{DspNodeCategory, DspNodeRegistry};
    use crate::views::modern_asset_browser::BrowserCategory;

    let registry = DspNodeRegistry::new();

    // 1. Verify 988 total DSP modules registered
    let total_modules = DspNodeRegistry::inventory();
    assert!(
        total_modules.len() >= 988,
        "Must have at least 988 registered DSP modules, found {}",
        total_modules.len()
    );
    assert!(
        registry.list_all().len() >= 988,
        "Must have at least 988 registered DSP modules, found {}",
        registry.list_all().len()
    );

    // 2. Verify all 21 new modules exist with correct categories and tactile parameters (>= 5 params each)
    let new_modules = [
        ("Clip", DspNodeCategory::Utility),
        ("NoteEvent", DspNodeCategory::Modulation),
        ("PatternStep", DspNodeCategory::Modulation),
        ("PatternNote", DspNodeCategory::Modulation),
        ("TimelineEvaluation", DspNodeCategory::Utility),
        ("MidiLogEntry", DspNodeCategory::Utility),
        ("ParamId", DspNodeCategory::Utility),
        ("SampleHash", DspNodeCategory::Utility),
        ("RenderResult", DspNodeCategory::DynamicsMaster),
        ("Edge", DspNodeCategory::Utility),
        ("Frame", DspNodeCategory::Utility),
        ("EpGesturePattern", DspNodeCategory::AcousticPhysicalModel),
        (
            "BowingGesturePattern",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        ("KotoGesturePattern", DspNodeCategory::AcousticPhysicalModel),
        (
            "MalletGesturePattern",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "PipeOrganGesturePattern",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        ("RotaryGesturePattern", DspNodeCategory::Modulation),
        (
            "ShakuhachiGesturePattern",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "SitarGesturePattern",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "SpringGesturePattern",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "WoodwindGesturePattern",
            DspNodeCategory::AcousticPhysicalModel,
        ),
    ];

    for (name, expected_cat) in new_modules {
        let desc = registry
            .get(name)
            .unwrap_or_else(|| panic!("Module {} not found", name));
        assert_eq!(
            desc.category, expected_cat,
            "Module {} category mismatch",
            name
        );
        assert!(
            desc.params.len() >= 5,
            "Module {} must have >= 5 tactile parameters, found {}",
            name,
            desc.params.len()
        );
    }

    // 3. Verify normalization mappings
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clip"),
        Some("Clip")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("noteevent"),
        Some("NoteEvent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("patternstep"),
        Some("PatternStep")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("patternnote"),
        Some("PatternNote")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("timelineevaluation"),
        Some("TimelineEvaluation")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midilogentry"),
        Some("MidiLogEntry")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("paramid"),
        Some("ParamId")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("samplehash"),
        Some("SampleHash")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("renderresult"),
        Some("RenderResult")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("edge"),
        Some("Edge")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("frame"),
        Some("Frame")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("epgesturepattern"),
        Some("EpGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("bowinggesturepattern"),
        Some("BowingGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("kotogesturepattern"),
        Some("KotoGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("malletgesturepattern"),
        Some("MalletGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pipeorgangesturepattern"),
        Some("PipeOrganGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("rotarygesturepattern"),
        Some("RotaryGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("shakuhachigesturepattern"),
        Some("ShakuhachiGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sitargesturepattern"),
        Some("SitarGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("springgesturepattern"),
        Some("SpringGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("woodwindgesturepattern"),
        Some("WoodwindGesturePattern")
    );

    // 4. Verify Asset Browser categorization
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let phys_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Physical Models")
        .unwrap()
        .1;
    assert!(phys_items.contains(&"EpGesturePattern"));
    assert!(phys_items.contains(&"BowingGesturePattern"));
    assert!(phys_items.contains(&"KotoGesturePattern"));
    assert!(phys_items.contains(&"MalletGesturePattern"));
    assert!(phys_items.contains(&"PipeOrganGesturePattern"));
    assert!(phys_items.contains(&"ShakuhachiGesturePattern"));
    assert!(phys_items.contains(&"SitarGesturePattern"));
    assert!(phys_items.contains(&"SpringGesturePattern"));
    assert!(phys_items.contains(&"WoodwindGesturePattern"));

    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let dynamics_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Dynamics & Level")
        .unwrap()
        .1;
    assert!(dynamics_items.contains(&"RenderResult"));

    let mod_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Modulation & Pitch")
        .unwrap()
        .1;
    assert!(mod_items.contains(&"NoteEvent"));
    assert!(mod_items.contains(&"PatternStep"));
    assert!(mod_items.contains(&"PatternNote"));
    assert!(mod_items.contains(&"RotaryGesturePattern"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"Clip"));
    assert!(routing_items.contains(&"TimelineEvaluation"));
    assert!(routing_items.contains(&"MidiLogEntry"));
    assert!(routing_items.contains(&"ParamId"));
    assert!(routing_items.contains(&"SampleHash"));
    assert!(routing_items.contains(&"Edge"));
    assert!(routing_items.contains(&"Frame"));

    // 5. Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset 1: Expressive Cello Continuous Bowing Physics -> BowingGesturePattern
        view.top_bar_state.selected_preset =
            "Expressive Cello Continuous Bowing Physics".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("BowingGesturePattern".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("BowingGesturePattern".to_string())
        );

        // Preset 2: Electric Piano Tine Hammer Dynamics -> EpGesturePattern
        view.top_bar_state.selected_preset = "Electric Piano Tine Hammer Dynamics".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("EpGesturePattern".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("EpGesturePattern".to_string())
        );

        // Preset 3: Japanese Bamboo Shakuhachi Breath & Meri -> ShakuhachiGesturePattern
        view.top_bar_state.selected_preset = "Japanese Bamboo Shakuhachi Breath & Meri".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("ShakuhachiGesturePattern".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("ShakuhachiGesturePattern".to_string())
        );

        // Preset 4: Mechanical Spring Reverb Tank Perturbation -> SpringGesturePattern
        view.top_bar_state.selected_preset =
            "Mechanical Spring Reverb Tank Perturbation".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("SpringGesturePattern".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("SpringGesturePattern".to_string())
        );
    }
}

#[test]
fn test_tier114_modern_gui_dsp_module_coverage_and_presets() {
    use crate::dsp_node_ui::{DspNodeCategory, DspNodeRegistry};
    use crate::views::modern_asset_browser::BrowserCategory;

    let registry = DspNodeRegistry::new();

    // 1. Verify 1009 total DSP modules registered (crossing the 1,000 milestone!)
    let total_modules = DspNodeRegistry::inventory();
    assert!(
        total_modules.len() >= 1009,
        "Must have at least 1009 registered DSP modules, found {}",
        total_modules.len()
    );
    assert!(
        registry.list_all().len() >= 1009,
        "Must have at least 1009 registered DSP modules, found {}",
        registry.list_all().len()
    );

    // 2. Verify all 21 new modules exist with correct categories and tactile parameters (>= 5 params each)
    let new_modules = [
        (
            "BellowsGesturePattern",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "ClavinetGesturePattern",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "GlassGesturePattern",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "GrandPianoGesturePattern",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "HurdyGurdyGesturePattern",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "PluckGesturePattern",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        ("ArmonicaProfile", DspNodeCategory::AcousticPhysicalModel),
        ("CassottoProfile", DspNodeCategory::AcousticPhysicalModel),
        (
            "ChienMaterialProfile",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        ("ClavinetProfile", DspNodeCategory::AcousticPhysicalModel),
        (
            "ElectricPianoProfile",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        ("FreeReedProfile", DspNodeCategory::AcousticPhysicalModel),
        (
            "CrystalMaterialProfile",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        ("CrystallineLattice", DspNodeCategory::AcousticPhysicalModel),
        ("AcousticMaterial", DspNodeCategory::TimeSpace),
        ("AudioGraphBenchmarkConfig", DspNodeCategory::Utility),
        ("AudioGraphBenchmarkReport", DspNodeCategory::Utility),
        ("ExportSettings", DspNodeCategory::Utility),
        ("DevicePreset", DspNodeCategory::Utility),
        ("CrashAnalysisResult", DspNodeCategory::Utility),
        ("CollaborationSession", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in new_modules {
        let desc = registry
            .get(name)
            .unwrap_or_else(|| panic!("Module {} not found", name));
        assert_eq!(
            desc.category, expected_cat,
            "Module {} category mismatch",
            name
        );
        assert!(
            desc.params.len() >= 5,
            "Module {} must have >= 5 tactile parameters, found {}",
            name,
            desc.params.len()
        );
    }

    // 3. Verify normalization mappings
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("bellowsgesturepattern"),
        Some("BellowsGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("accordionbellowspattern"),
        Some("BellowsGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clavinetgesturepattern"),
        Some("ClavinetGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clavinettangentpattern"),
        Some("ClavinetGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("glassgesturepattern"),
        Some("GlassGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("armonicafrictionpattern"),
        Some("GlassGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("grandpianogesturepattern"),
        Some("GrandPianoGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pianohammerpattern"),
        Some("GrandPianoGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("hurdygurdygesturepattern"),
        Some("HurdyGurdyGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("gurdycrankpattern"),
        Some("HurdyGurdyGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pluckgesturepattern"),
        Some("PluckGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("plectrumpluckpattern"),
        Some("PluckGesturePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("armonicaprofile"),
        Some("ArmonicaProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("glassarmonicaprofile"),
        Some("ArmonicaProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cassottoprofile"),
        Some("CassottoProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("accordiontonechamber"),
        Some("CassottoProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("chienmaterialprofile"),
        Some("ChienMaterialProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("buzzchienprofile"),
        Some("ChienMaterialProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clavinetprofile"),
        Some("ClavinetProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clavinetd6profile"),
        Some("ClavinetProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("electricpianoprofile"),
        Some("ElectricPianoProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("rhodespianoprofile"),
        Some("ElectricPianoProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("freereedprofile"),
        Some("FreeReedProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("accordionreedprofile"),
        Some("FreeReedProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("crystalmaterialprofile"),
        Some("CrystalMaterialProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("fusedsilicaprofile"),
        Some("CrystalMaterialProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("crystallinelattice"),
        Some("CrystallineLattice")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("modalcrystallattice"),
        Some("CrystallineLattice")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("acousticmaterial"),
        Some("AcousticMaterial")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("roomacousticsmaterial"),
        Some("AcousticMaterial")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audiographbenchmarkconfig"),
        Some("AudioGraphBenchmarkConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dspbenchmarkconfig"),
        Some("AudioGraphBenchmarkConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audiographbenchmarkreport"),
        Some("AudioGraphBenchmarkReport")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dspbenchmarkreport"),
        Some("AudioGraphBenchmarkReport")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("exportsettings"),
        Some("ExportSettings")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audioexportsettings"),
        Some("ExportSettings")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("devicepreset"),
        Some("DevicePreset")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("modularpreset"),
        Some("DevicePreset")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("crashanalysisresult"),
        Some("CrashAnalysisResult")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dspcrashanalyzer"),
        Some("CrashAnalysisResult")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("collaborationsession"),
        Some("CollaborationSession")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cloudcollabsession"),
        Some("CollaborationSession")
    );

    // 4. Verify Asset Browser categorization
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let phys_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Physical Models")
        .unwrap()
        .1;
    assert!(phys_items.contains(&"BellowsGesturePattern"));
    assert!(phys_items.contains(&"ClavinetGesturePattern"));
    assert!(phys_items.contains(&"GlassGesturePattern"));
    assert!(phys_items.contains(&"GrandPianoGesturePattern"));
    assert!(phys_items.contains(&"HurdyGurdyGesturePattern"));
    assert!(phys_items.contains(&"PluckGesturePattern"));
    assert!(phys_items.contains(&"ArmonicaProfile"));
    assert!(phys_items.contains(&"CassottoProfile"));
    assert!(phys_items.contains(&"ChienMaterialProfile"));
    assert!(phys_items.contains(&"ClavinetProfile"));
    assert!(phys_items.contains(&"ElectricPianoProfile"));
    assert!(phys_items.contains(&"FreeReedProfile"));
    assert!(phys_items.contains(&"CrystalMaterialProfile"));
    assert!(phys_items.contains(&"CrystallineLattice"));

    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let space_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Time & Reverb")
        .unwrap()
        .1;
    assert!(space_items.contains(&"AcousticMaterial"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"AudioGraphBenchmarkConfig"));
    assert!(routing_items.contains(&"AudioGraphBenchmarkReport"));
    assert!(routing_items.contains(&"ExportSettings"));
    assert!(routing_items.contains(&"DevicePreset"));
    assert!(routing_items.contains(&"CrashAnalysisResult"));
    assert!(routing_items.contains(&"CollaborationSession"));

    // 5. Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset 1: Bellows Accordion Dual Reed Chamber Dynamics -> BellowsGesturePattern
        view.top_bar_state.selected_preset =
            "Bellows Accordion Dual Reed Chamber Dynamics".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("BellowsGesturePattern".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("BellowsGesturePattern".to_string())
        );

        // Preset 2: Clavinet Funk Dual Pickup Tangent Strike -> ClavinetGesturePattern
        view.top_bar_state.selected_preset = "Clavinet Funk Dual Pickup Tangent Strike".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("ClavinetGesturePattern".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("ClavinetGesturePattern".to_string())
        );

        // Preset 3: Franklin Lead Crystal Armonica Rotational Friction -> GlassGesturePattern
        view.top_bar_state.selected_preset =
            "Franklin Lead Crystal Armonica Rotational Friction".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("GlassGesturePattern".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("GlassGesturePattern".to_string())
        );

        // Preset 4: Concert Grand Escapement Felt Hammer Action -> GrandPianoGesturePattern
        view.top_bar_state.selected_preset =
            "Concert Grand Escapement Felt Hammer Action".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("GrandPianoGesturePattern".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("GrandPianoGesturePattern".to_string())
        );
    }
}

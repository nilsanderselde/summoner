#[allow(unused_imports)]
use super::*;

#[test]
fn test_tier109_modern_gui_dsp_module_coverage_and_presets() {
    use crate::dsp_node_ui::{DspNodeCategory, DspNodeRegistry};
    use crate::views::modern_asset_browser::BrowserCategory;

    let registry = DspNodeRegistry::new();

    // 1. Verify 904 total DSP modules registered
    let total_modules = DspNodeRegistry::inventory();
    assert!(
        total_modules.len() >= 904,
        "Must have >= 904 registered DSP modules"
    );
    assert!(
        registry.list_all().len() >= 904,
        "Must have at least 904 registered DSP modules, found {}",
        registry.list_all().len()
    );

    // 2. Verify all 21 new modules exist with correct categories and tactile parameters (>= 5 params each)
    let new_modules = [
        ("HurdyGurdyWaypoint", DspNodeCategory::AcousticPhysicalModel),
        ("GlassWaypoint", DspNodeCategory::AcousticPhysicalModel),
        ("PipeOrganWaypoint", DspNodeCategory::AcousticPhysicalModel),
        ("PluckWaypoint", DspNodeCategory::AcousticPhysicalModel),
        ("EpWaypoint", DspNodeCategory::AcousticPhysicalModel),
        ("MalletWaypoint", DspNodeCategory::AcousticPhysicalModel),
        ("RotaryWaypoint", DspNodeCategory::Modulation),
        ("ShakuhachiWaypoint", DspNodeCategory::AcousticPhysicalModel),
        ("SitarWaypoint", DspNodeCategory::AcousticPhysicalModel),
        ("SpringWaypoint", DspNodeCategory::TimeSpace),
        ("WoodwindWaypoint", DspNodeCategory::AcousticPhysicalModel),
        (
            "ArticulationBusSnapshot",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        ("EmbeddedHardwareConfig", DspNodeCategory::Utility),
        ("MpeVoiceState", DspNodeCategory::Modulation),
        ("SidechainConfig", DspNodeCategory::Modulation),
        ("HarmonicTension", DspNodeCategory::Modulation),
        ("CadenceEdge", DspNodeCategory::Modulation),
        ("HarmonicPathStep", DspNodeCategory::Modulation),
        ("HexCoordinate", DspNodeCategory::Modulation),
        ("VowelNode", DspNodeCategory::SpectralResynthesis),
        ("ToneholeParams", DspNodeCategory::AcousticPhysicalModel),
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
            "Module {} must have >= 5 tactile parameters",
            name
        );
    }

    // 3. Verify normalization mappings
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("hurdygurdywaypoint"),
        Some("HurdyGurdyWaypoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("gurdywaypoint"),
        Some("HurdyGurdyWaypoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("glasswaypoint"),
        Some("GlassWaypoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pipeorganwaypoint"),
        Some("PipeOrganWaypoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pluckwaypoint"),
        Some("PluckWaypoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("epwaypoint"),
        Some("EpWaypoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("malletwaypoint"),
        Some("MalletWaypoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("rotarywaypoint"),
        Some("RotaryWaypoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("shakuhachiwaypoint"),
        Some("ShakuhachiWaypoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sitarwaypoint"),
        Some("SitarWaypoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("springwaypoint"),
        Some("SpringWaypoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("woodwindwaypoint"),
        Some("WoodwindWaypoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("articulationbussnapshot"),
        Some("ArticulationBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("embeddedhardwareconfig"),
        Some("EmbeddedHardwareConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("mpevoicestate"),
        Some("MpeVoiceState")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sidechainconfig"),
        Some("SidechainConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("harmonictensiontelemetry"),
        Some("HarmonicTension")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cadenceedge"),
        Some("CadenceEdge")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("harmonicpathstep"),
        Some("HarmonicPathStep")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("hexcoordinate"),
        Some("HexCoordinate")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("vowelnode"),
        Some("VowelNode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("toneholeparams"),
        Some("ToneholeParams")
    );

    // 4. Verify Asset Browser categorization
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let phys_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Physical Models")
        .unwrap()
        .1;
    assert!(phys_items.contains(&"HurdyGurdyWaypoint"));
    assert!(phys_items.contains(&"GlassWaypoint"));
    assert!(phys_items.contains(&"PipeOrganWaypoint"));
    assert!(phys_items.contains(&"PluckWaypoint"));
    assert!(phys_items.contains(&"EpWaypoint"));
    assert!(phys_items.contains(&"MalletWaypoint"));
    assert!(phys_items.contains(&"ShakuhachiWaypoint"));
    assert!(phys_items.contains(&"SitarWaypoint"));
    assert!(phys_items.contains(&"WoodwindWaypoint"));
    assert!(phys_items.contains(&"ArticulationBusSnapshot"));
    assert!(phys_items.contains(&"ToneholeParams"));

    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let spatial_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Time & Reverb")
        .unwrap()
        .1;
    assert!(spatial_items.contains(&"SpringWaypoint"));

    let filter_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Filters & EQ")
        .unwrap()
        .1;
    assert!(filter_items.contains(&"VowelNode"));

    let mod_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Modulation & Pitch")
        .unwrap()
        .1;
    assert!(mod_items.contains(&"RotaryWaypoint"));
    assert!(mod_items.contains(&"MpeVoiceState"));
    assert!(mod_items.contains(&"SidechainConfig"));
    assert!(mod_items.contains(&"HarmonicTension"));
    assert!(mod_items.contains(&"CadenceEdge"));
    assert!(mod_items.contains(&"HarmonicPathStep"));
    assert!(mod_items.contains(&"HexCoordinate"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"EmbeddedHardwareConfig"));

    // 5. Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset: Hurdy-Gurdy Continuous Crank & Buzzing Chien Gesture -> HurdyGurdyWaypoint
        view.top_bar_state.selected_preset =
            "Hurdy-Gurdy Continuous Crank & Buzzing Chien Gesture".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("HurdyGurdyWaypoint".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("HurdyGurdyWaypoint".to_string())
        );

        // Preset: 6-DOF Acoustic Articulation Bowing Dynamics Bus -> ArticulationBusSnapshot
        view.top_bar_state.selected_preset =
            "6-DOF Acoustic Articulation Bowing Dynamics Bus".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("ArticulationBusSnapshot".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("ArticulationBusSnapshot".to_string())
        );

        // Preset: Phonetic IPA Vowel Formant Trajectory Matrix -> VowelNode
        view.top_bar_state.selected_preset =
            "Phonetic IPA Vowel Formant Trajectory Matrix".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("VowelNode".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("VowelNode".to_string())
        );

        // Preset: Embedded Hardware Supervisor & Thermal Throttling -> EmbeddedHardwareConfig
        view.top_bar_state.selected_preset =
            "Embedded Hardware Supervisor & Thermal Throttling".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("EmbeddedHardwareConfig".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("EmbeddedHardwareConfig".to_string())
        );
    }
}

#[test]
fn test_tier110_modern_gui_dsp_module_coverage_and_presets() {
    use crate::dsp_node_ui::{DspNodeCategory, DspNodeRegistry};
    use crate::views::modern_asset_browser::BrowserCategory;

    let registry = DspNodeRegistry::new();

    // 1. Verify 925 total DSP modules registered
    let total_modules = DspNodeRegistry::inventory();
    assert!(
        total_modules.len() >= 925,
        "Must have >= 925 registered DSP modules"
    );
    assert!(
        registry.list_all().len() >= 925,
        "Must have at least 925 registered DSP modules, found {}",
        registry.list_all().len()
    );

    // 2. Verify all 21 new modules exist with correct categories and tactile parameters (>= 5 params each)
    let new_modules = [
        ("RecordingStats", DspNodeCategory::Utility),
        ("FastPrng", DspNodeCategory::Modulation),
        ("MaskingReport", DspNodeCategory::DynamicsMaster),
        (
            "StrikeContactResult",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "ToneholeScatteringResult",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        ("SampleBuffer", DspNodeCategory::SamplerSlicer),
        ("SampleRegion", DspNodeCategory::SamplerSlicer),
        ("CloudGrain", DspNodeCategory::SamplerSlicer),
        ("AlignmentResult", DspNodeCategory::DynamicsMaster),
        ("ExtractedChordEvent", DspNodeCategory::Modulation),
        ("FrictionResult", DspNodeCategory::AcousticPhysicalModel),
        ("HarmonicPartial", DspNodeCategory::SpectralResynthesis),
        (
            "QuantumTomographyData",
            DspNodeCategory::SpectralResynthesis,
        ),
        ("WindchestConfig", DspNodeCategory::AcousticPhysicalModel),
        ("TunerResult", DspNodeCategory::Utility),
        ("VisualizerFrameData", DspNodeCategory::Utility),
        ("VisualizerPreset", DspNodeCategory::Utility),
        ("SampleMarker", DspNodeCategory::SamplerSlicer),
        ("AllocGuard", DspNodeCategory::Utility),
        ("EegBands", DspNodeCategory::Modulation),
        ("PluginStateConfig", DspNodeCategory::Utility),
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
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("recordingstats"),
        Some("RecordingStats")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("fastprng"),
        Some("FastPrng")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("maskingcollisionreport"),
        Some("MaskingReport")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("strikecontactresult"),
        Some("StrikeContactResult")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("toneholescat"),
        Some("ToneholeScatteringResult")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("samplebuffer"),
        Some("SampleBuffer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sampleregion"),
        Some("SampleRegion")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cloudgrain"),
        Some("CloudGrain")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("alignmentresult"),
        Some("AlignmentResult")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("polyphonicchordevent"),
        Some("ExtractedChordEvent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("frictionresult"),
        Some("FrictionResult")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("harmonicpartial"),
        Some("HarmonicPartial")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("blochtomography"),
        Some("QuantumTomographyData")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("windchestconfig"),
        Some("WindchestConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("tunerresult"),
        Some("TunerResult")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("visualizerframedata"),
        Some("VisualizerFrameData")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("visualizerpreset"),
        Some("VisualizerPreset")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("samplemarker"),
        Some("SampleMarker")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("allocguard"),
        Some("AllocGuard")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("eegbands"),
        Some("EegBands")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pluginstateconfig"),
        Some("PluginStateConfig")
    );

    // 4. Verify Asset Browser categorization
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let phys_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Physical Models")
        .unwrap()
        .1;
    assert!(phys_items.contains(&"StrikeContactResult"));
    assert!(phys_items.contains(&"ToneholeScatteringResult"));
    assert!(phys_items.contains(&"FrictionResult"));
    assert!(phys_items.contains(&"WindchestConfig"));

    let synth_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Synthesizers")
        .unwrap()
        .1;
    assert!(synth_items.contains(&"HarmonicPartial"));
    assert!(synth_items.contains(&"QuantumTomographyData"));

    let sampler_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Samplers & Slicers")
        .unwrap()
        .1;
    assert!(sampler_items.contains(&"SampleBuffer"));
    assert!(sampler_items.contains(&"SampleRegion"));
    assert!(sampler_items.contains(&"CloudGrain"));
    assert!(sampler_items.contains(&"SampleMarker"));

    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let dynamics_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Dynamics & Level")
        .unwrap()
        .1;
    assert!(dynamics_items.contains(&"MaskingReport"));
    assert!(dynamics_items.contains(&"AlignmentResult"));

    let mod_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Modulation & Pitch")
        .unwrap()
        .1;
    assert!(mod_items.contains(&"FastPrng"));
    assert!(mod_items.contains(&"ExtractedChordEvent"));
    assert!(mod_items.contains(&"EegBands"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"RecordingStats"));
    assert!(routing_items.contains(&"TunerResult"));
    assert!(routing_items.contains(&"VisualizerFrameData"));
    assert!(routing_items.contains(&"VisualizerPreset"));
    assert!(routing_items.contains(&"AllocGuard"));
    assert!(routing_items.contains(&"PluginStateConfig"));

    // 5. Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset 1: Live Session Lossless WAV Disk Recorder Station -> RecordingStats
        view.top_bar_state.selected_preset =
            "Live Session Lossless WAV Disk Recorder Station".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("RecordingStats".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("RecordingStats".to_string())
        );

        // Preset 2: AI Multi-Track Frequency Collision & Masking Inspector -> MaskingReport
        view.top_bar_state.selected_preset =
            "AI Multi-Track Frequency Collision & Masking Inspector".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("MaskingReport".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("MaskingReport".to_string())
        );

        // Preset 3: Acoustic Tonehole 3-Port Scattering Wave Matrix -> ToneholeScatteringResult
        view.top_bar_state.selected_preset =
            "Acoustic Tonehole 3-Port Scattering Wave Matrix".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("ToneholeScatteringResult".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("ToneholeScatteringResult".to_string())
        );

        // Preset 4: Quantum Bloch Sphere Density Matrix Tomography -> QuantumTomographyData
        view.top_bar_state.selected_preset =
            "Quantum Bloch Sphere Density Matrix Tomography".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("QuantumTomographyData".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("QuantumTomographyData".to_string())
        );
    }
}
#[test]
fn test_tier111_modern_gui_dsp_module_coverage_and_presets() {
    use crate::dsp_node_ui::{DspNodeCategory, DspNodeRegistry};
    use crate::views::modern_asset_browser::BrowserCategory;

    let registry = DspNodeRegistry::new();

    // 1. Verify 946 total DSP modules registered
    let total_modules = DspNodeRegistry::inventory();
    assert!(
        total_modules.len() >= 946,
        "Must have >= 946 registered DSP modules"
    );
    assert!(
        registry.list_all().len() >= 946,
        "Must have at least 946 registered DSP modules, found {}",
        registry.list_all().len()
    );

    // 2. Verify all 21 new modules exist with correct categories and tactile parameters (>= 5 params each)
    let new_modules = [
        ("AtomicSpatialSlot", DspNodeCategory::SpatialSurround),
        ("EqBand", DspNodeCategory::FilterEq),
        ("Grain", DspNodeCategory::SamplerSlicer),
        ("ClapMpeEvent", DspNodeCategory::Modulation),
        ("ClapProcessBuffer", DspNodeCategory::Utility),
        ("ClapSampleAccurateAutomation", DspNodeCategory::Modulation),
        ("DrumPad", DspNodeCategory::SamplerSlicer),
        ("HarmonicNode", DspNodeCategory::Modulation),
        ("MarkovChain2", DspNodeCategory::Modulation),
        ("MidiStepEvent", DspNodeCategory::Modulation),
        ("ModulationAssignment", DspNodeCategory::Modulation),
        ("ModulationTarget", DspNodeCategory::Modulation),
        ("PadTriggerEvent", DspNodeCategory::Modulation),
        ("PatternClip", DspNodeCategory::Modulation),
        ("PluginDescriptor", DspNodeCategory::Utility),
        ("PluginParamInfo", DspNodeCategory::Utility),
        ("Position3D", DspNodeCategory::SpatialSurround),
        ("ProcessContext", DspNodeCategory::Utility),
        ("RenderJob", DspNodeCategory::Utility),
        ("SampleSlice", DspNodeCategory::SamplerSlicer),
        ("SmoothParam", DspNodeCategory::Utility),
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
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("atomicspatialslot"),
        Some("AtomicSpatialSlot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("eqband"),
        Some("EqBand")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("grain"),
        Some("Grain")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clapmpeevent"),
        Some("ClapMpeEvent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clapprocessbuffer"),
        Some("ClapProcessBuffer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clapsampleaccurateautomation"),
        Some("ClapSampleAccurateAutomation")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("drumpad"),
        Some("DrumPad")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("harmonicnode"),
        Some("HarmonicNode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("markovchain2"),
        Some("MarkovChain2")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midistepevent"),
        Some("MidiStepEvent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midisteptrigger"),
        Some("MidiStepEvent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("modulationassignment"),
        Some("ModulationAssignment")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("modulationtarget"),
        Some("ModulationTarget")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("padtriggerevent"),
        Some("PadTriggerEvent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("patternclip"),
        Some("PatternClip")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("plugindescriptor"),
        Some("PluginDescriptor")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pluginparaminfo"),
        Some("PluginParamInfo")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("position3d"),
        Some("Position3D")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("processcontext"),
        Some("ProcessContext")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("renderjob"),
        Some("RenderJob")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sampleslice"),
        Some("SampleSlice")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("smoothparam"),
        Some("SmoothParam")
    );

    // 4. Verify Asset Browser categorization
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let sampler_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Samplers & Slicers")
        .unwrap()
        .1;
    assert!(sampler_items.contains(&"Grain"));
    assert!(sampler_items.contains(&"DrumPad"));
    assert!(sampler_items.contains(&"SampleSlice"));

    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let spatial_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Time & Reverb")
        .unwrap()
        .1;
    assert!(spatial_items.contains(&"AtomicSpatialSlot"));
    assert!(spatial_items.contains(&"Position3D"));

    let filter_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Filters & EQ")
        .unwrap()
        .1;
    assert!(filter_items.contains(&"EqBand"));

    let mod_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Modulation & Pitch")
        .unwrap()
        .1;
    assert!(mod_items.contains(&"ClapMpeEvent"));
    assert!(mod_items.contains(&"ClapSampleAccurateAutomation"));
    assert!(mod_items.contains(&"HarmonicNode"));
    assert!(mod_items.contains(&"MarkovChain2"));
    assert!(mod_items.contains(&"MidiStepEvent"));
    assert!(mod_items.contains(&"ModulationAssignment"));
    assert!(mod_items.contains(&"ModulationTarget"));
    assert!(mod_items.contains(&"PadTriggerEvent"));
    assert!(mod_items.contains(&"PatternClip"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"ClapProcessBuffer"));
    assert!(routing_items.contains(&"PluginDescriptor"));
    assert!(routing_items.contains(&"PluginParamInfo"));
    assert!(routing_items.contains(&"ProcessContext"));
    assert!(routing_items.contains(&"RenderJob"));
    assert!(routing_items.contains(&"SmoothParam"));

    // 5. Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset 1: Neo-Riemannian Tonnetz Harmonic Matrix Synthesizer -> HarmonicNode
        view.top_bar_state.selected_preset =
            "Neo-Riemannian Tonnetz Harmonic Matrix Synthesizer".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("HarmonicNode".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("HarmonicNode".to_string())
        );

        // Preset 2: CLAP Sub-Sample Precision Automation & MPE Rig -> ClapSampleAccurateAutomation
        view.top_bar_state.selected_preset =
            "CLAP Sub-Sample Precision Automation & MPE Rig".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("ClapSampleAccurateAutomation".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("ClapSampleAccurateAutomation".to_string())
        );

        // Preset 3: Multi-Velocity Layered Acoustic Studio Drum Station -> DrumPad
        view.top_bar_state.selected_preset =
            "Multi-Velocity Layered Acoustic Studio Drum Station".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("DrumPad".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("DrumPad".to_string())
        );

        // Preset 4: 3D Binaural Spatial Soundfield Vector Tracker -> AtomicSpatialSlot
        view.top_bar_state.selected_preset =
            "3D Binaural Spatial Soundfield Vector Tracker".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("AtomicSpatialSlot".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("AtomicSpatialSlot".to_string())
        );
    }
}

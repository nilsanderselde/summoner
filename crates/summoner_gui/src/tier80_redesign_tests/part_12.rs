#[allow(unused_imports)]
use super::*;

#[test]
fn test_tier106_modern_gui_dsp_module_coverage_and_presets() {
    use crate::dsp_node_ui::{DspNodeCategory, DspNodeRegistry};
    use crate::views::modern_asset_browser::BrowserCategory;

    let registry = DspNodeRegistry::new();

    // 1. Verify 841 total DSP modules registered
    let total_modules = DspNodeRegistry::inventory();
    assert!(
        total_modules.len() >= 841,
        "Must have >= 841 registered DSP modules"
    );

    // 2. Verify all 21 Tier 106 modules have proper schemas and >= 5 parameters
    let new_modules = [
        ("NodeGraph", DspNodeCategory::Utility),
        ("Track", DspNodeCategory::Utility),
        ("Transport", DspNodeCategory::Utility),
        ("VoicePool", DspNodeCategory::CompositeSynth),
        ("WavWriter", DspNodeCategory::Utility),
        ("ParamBus", DspNodeCategory::Modulation),
        ("FixedAudioBuffer", DspNodeCategory::Utility),
        ("MultichannelAudioBuffer", DspNodeCategory::SpatialSurround),
        ("SequenceTrack", DspNodeCategory::Modulation),
        ("SequenceEvent", DspNodeCategory::Modulation),
        ("StemMetadata", DspNodeCategory::Utility),
        ("SpectrogramArtConfig", DspNodeCategory::SpectralResynthesis),
        ("SpectrogramImage", DspNodeCategory::SpectralResynthesis),
        ("ImageNoteTrigger", DspNodeCategory::SpectralResynthesis),
        ("SpectralMorphConfig", DspNodeCategory::SpectralResynthesis),
        ("LatticePointMass", DspNodeCategory::AcousticPhysicalModel),
        ("NamModel", DspNodeCategory::DistortionSaturation),
        ("OnnxCpuSimdExecutionProvider", DspNodeCategory::Utility),
        ("DrumStepEvent", DspNodeCategory::Modulation),
        ("MixSuggestions", DspNodeCategory::Utility),
        ("TranscribedNote", DspNodeCategory::Modulation),
    ];

    for (name, expected_cat) in new_modules {
        let desc = registry
            .get(name)
            .unwrap_or_else(|| panic!("Module {} must be in registry", name));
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
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("nodegraph"),
        Some("NodeGraph")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dagaudiograph"),
        Some("NodeGraph")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("trackchannel"),
        Some("Track")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dawtransport"),
        Some("Transport")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("voicepoolengine"),
        Some("VoicePool")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("wavwriter"),
        Some("WavWriter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("parambusengine"),
        Some("ParamBus")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("fixedaudiobuffer"),
        Some("FixedAudioBuffer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("multichannelaudiobuffer"),
        Some("MultichannelAudioBuffer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sequencetrack"),
        Some("SequenceTrack")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sequenceevent"),
        Some("SequenceEvent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("stemmeta"),
        Some("StemMetadata")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("spectrogramartconfig"),
        Some("SpectrogramArtConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("spectrogramimage"),
        Some("SpectrogramImage")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("imagenotetrigger"),
        Some("ImageNoteTrigger")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("spectralmorphconfig"),
        Some("SpectralMorphConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("latticepointmass"),
        Some("LatticePointMass")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("namneuralrig"),
        Some("NamModel")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("onnxexecutionprovider"),
        Some("OnnxCpuSimdExecutionProvider")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("drumstepevent"),
        Some("DrumStepEvent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("mixsuggestionsreport"),
        Some("MixSuggestions")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("transcribednote"),
        Some("TranscribedNote")
    );

    // 4. Verify Asset Browser categorization
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let phys_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Physical Models")
        .unwrap()
        .1;
    assert!(phys_items.contains(&"LatticePointMass"));

    let synth_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Synthesizers")
        .unwrap()
        .1;
    assert!(synth_items.contains(&"SpectrogramArtConfig"));
    assert!(synth_items.contains(&"SpectrogramImage"));
    assert!(synth_items.contains(&"ImageNoteTrigger"));
    assert!(synth_items.contains(&"SpectralMorphConfig"));
    assert!(synth_items.contains(&"VoicePool"));

    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let dyn_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Dynamics & Level")
        .unwrap()
        .1;
    assert!(dyn_items.contains(&"NamModel"));

    let spatial_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Time & Reverb")
        .unwrap()
        .1;
    assert!(spatial_items.contains(&"MultichannelAudioBuffer"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let gen_sync_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Generative & Sync")
        .unwrap()
        .1;
    assert!(gen_sync_items.contains(&"SequenceTrack"));
    assert!(gen_sync_items.contains(&"SequenceEvent"));
    assert!(gen_sync_items.contains(&"DrumStepEvent"));
    assert!(gen_sync_items.contains(&"TranscribedNote"));

    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"NodeGraph"));
    assert!(routing_items.contains(&"Track"));
    assert!(routing_items.contains(&"Transport"));
    assert!(routing_items.contains(&"WavWriter"));
    assert!(routing_items.contains(&"ParamBus"));
    assert!(routing_items.contains(&"FixedAudioBuffer"));
    assert!(routing_items.contains(&"StemMetadata"));
    assert!(routing_items.contains(&"OnnxCpuSimdExecutionProvider"));
    assert!(routing_items.contains(&"MixSuggestions"));

    // 5. Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset: Neural Amp Modeler WaveNet Studio Rig -> NamModel
        view.top_bar_state.selected_preset = "Neural Amp Modeler WaveNet Studio Rig".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("NamModel".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("NamModel".to_string())
        );

        // Preset: Visual Spectrogram Image Sonification Canvas -> SpectrogramArtConfig
        view.top_bar_state.selected_preset =
            "Visual Spectrogram Image Sonification Canvas".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("SpectrogramArtConfig".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("SpectrogramArtConfig".to_string())
        );

        // Preset: Multi-Track DAW Transport & Graph Engine -> Transport
        view.top_bar_state.selected_preset = "Multi-Track DAW Transport & Graph Engine".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("Transport".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("Transport".to_string())
        );

        // Preset: Polyphonic Voice Pool & Micro-Timing Sequencer -> VoicePool
        view.top_bar_state.selected_preset =
            "Polyphonic Voice Pool & Micro-Timing Sequencer".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("VoicePool".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("VoicePool".to_string())
        );
    }
}

#[test]
fn test_tier107_modern_gui_dsp_module_coverage_and_presets() {
    use crate::dsp_node_ui::{DspNodeCategory, DspNodeRegistry};
    use crate::views::modern_asset_browser::BrowserCategory;

    let registry = DspNodeRegistry::new();

    // 1. Verify 862 total DSP modules registered
    let total_modules = DspNodeRegistry::inventory();
    assert!(
        total_modules.len() >= 862,
        "Must have >= 862 registered DSP modules"
    );
    assert!(
        registry.list_all().len() >= 862,
        "Must have at least 862 registered DSP modules, found {}",
        registry.list_all().len()
    );

    // 2. Verify all 21 new modules exist with correct categories and tactile parameters (>= 5 params each)
    let new_modules = [
        ("ClipSlot", DspNodeCategory::Modulation),
        ("Scene", DspNodeCategory::Modulation),
        ("CompLane", DspNodeCategory::Utility),
        ("CompRegion", DspNodeCategory::Utility),
        ("AudioTake", DspNodeCategory::Utility),
        ("LooperLayer", DspNodeCategory::Utility),
        ("SpatialWaypoint", DspNodeCategory::SpatialSurround),
        ("MarkovMutatorConfig", DspNodeCategory::Modulation),
        ("MarkovTransitionMatrix", DspNodeCategory::Modulation),
        ("MarkovStepEvent", DspNodeCategory::Modulation),
        ("AutomationLane", DspNodeCategory::Modulation),
        ("AutomationCurve", DspNodeCategory::Modulation),
        ("AutomationPoint", DspNodeCategory::Modulation),
        ("SessionMarker", DspNodeCategory::Utility),
        ("ExportPreset", DspNodeCategory::Utility),
        ("StemExportReport", DspNodeCategory::Utility),
        ("BatchConvertReport", DspNodeCategory::Utility),
        ("SfzRegionConfig", DspNodeCategory::SamplerSlicer),
        ("MicroCommit", DspNodeCategory::Utility),
        ("MidiControllerMapping", DspNodeCategory::Utility),
        ("PluginResourceBudget", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in new_modules {
        let desc = registry
            .get(name)
            .unwrap_or_else(|| panic!("Module {} must be in registry", name));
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
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clipslot"),
        Some("ClipSlot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("launcherslot"),
        Some("ClipSlot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("scene"),
        Some("Scene")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("scenetrigger"),
        Some("Scene")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("complane"),
        Some("CompLane")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("takelane"),
        Some("CompLane")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("compregion"),
        Some("CompRegion")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("compslice"),
        Some("CompRegion")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audiotake"),
        Some("AudioTake")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("takebuffer"),
        Some("AudioTake")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("looperlayer"),
        Some("LooperLayer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("spatialwaypoint"),
        Some("SpatialWaypoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("markovmutatorconfig"),
        Some("MarkovMutatorConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("markovtransitionmatrix"),
        Some("MarkovTransitionMatrix")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("markovstepevent"),
        Some("MarkovStepEvent")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("automationlane"),
        Some("AutomationLane")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("automationcurve"),
        Some("AutomationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("automationpoint"),
        Some("AutomationPoint")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sessionmarker"),
        Some("SessionMarker")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("exportpreset"),
        Some("ExportPreset")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("stemexportreport"),
        Some("StemExportReport")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("batchconvertreport"),
        Some("BatchConvertReport")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sfzregionconfig"),
        Some("SfzRegionConfig")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("microcommit"),
        Some("MicroCommit")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midicontrollermapping"),
        Some("MidiControllerMapping")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pluginresourcebudget"),
        Some("PluginResourceBudget")
    );

    // 4. Verify Asset Browser categorization
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let samplers_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Samplers & Slicers")
        .unwrap()
        .1;
    assert!(samplers_items.contains(&"SfzRegionConfig"));

    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let spatial_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Time & Reverb")
        .unwrap()
        .1;
    assert!(spatial_items.contains(&"LooperLayer"));
    assert!(spatial_items.contains(&"SpatialWaypoint"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let gen_sync_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Generative & Sync")
        .unwrap()
        .1;
    assert!(gen_sync_items.contains(&"ClipSlot"));
    assert!(gen_sync_items.contains(&"Scene"));
    assert!(gen_sync_items.contains(&"MarkovMutatorConfig"));
    assert!(gen_sync_items.contains(&"MarkovTransitionMatrix"));
    assert!(gen_sync_items.contains(&"MarkovStepEvent"));

    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"CompLane"));
    assert!(routing_items.contains(&"CompRegion"));
    assert!(routing_items.contains(&"AudioTake"));
    assert!(routing_items.contains(&"AutomationLane"));
    assert!(routing_items.contains(&"AutomationCurve"));
    assert!(routing_items.contains(&"AutomationPoint"));
    assert!(routing_items.contains(&"SessionMarker"));
    assert!(routing_items.contains(&"ExportPreset"));
    assert!(routing_items.contains(&"StemExportReport"));
    assert!(routing_items.contains(&"BatchConvertReport"));
    assert!(routing_items.contains(&"MicroCommit"));
    assert!(routing_items.contains(&"MidiControllerMapping"));
    assert!(routing_items.contains(&"PluginResourceBudget"));

    // 5. Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset: Live Session Clip Matrix & Scene Launcher -> ClipSlot
        view.top_bar_state.selected_preset =
            "Live Session Clip Matrix & Scene Launcher".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("ClipSlot".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("ClipSlot".to_string())
        );

        // Preset: Vocal Multi-Take Comping & Crossfade Editor -> CompLane
        view.top_bar_state.selected_preset =
            "Vocal Multi-Take Comping & Crossfade Editor".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("CompLane".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("CompLane".to_string())
        );

        // Preset: Generative Markov Algorithmic Melodic Mutator -> MarkovMutatorConfig
        view.top_bar_state.selected_preset =
            "Generative Markov Algorithmic Melodic Mutator".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("MarkovMutatorConfig".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("MarkovMutatorConfig".to_string())
        );

        // Preset: Broadcast Multi-Stem Master Export Station -> ExportPreset
        view.top_bar_state.selected_preset =
            "Broadcast Multi-Stem Master Export Station".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("ExportPreset".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("ExportPreset".to_string())
        );
    }
}

#[test]
fn test_tier108_modern_gui_dsp_module_coverage_and_presets() {
    use crate::dsp_node_ui::{DspNodeCategory, DspNodeRegistry};
    use crate::views::modern_asset_browser::BrowserCategory;

    let registry = DspNodeRegistry::new();

    // 1. Verify 883 total DSP modules registered
    let total_modules = DspNodeRegistry::inventory();
    assert!(
        total_modules.len() >= 883,
        "Must have >= 883 registered DSP modules"
    );
    assert!(
        registry.list_all().len() >= 883,
        "Must have at least 883 registered DSP modules, found {}",
        registry.list_all().len()
    );

    // 2. Verify all 21 new modules exist with correct categories and tactile parameters (>= 5 params each)
    let new_modules = [
        (
            "GrandPianoBusSnapshot",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "PipeOrganBusSnapshot",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "HurdyGurdyBusSnapshot",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        ("KotoBusSnapshot", DspNodeCategory::AcousticPhysicalModel),
        (
            "ShakuhachiBusSnapshot",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        ("SitarBusSnapshot", DspNodeCategory::AcousticPhysicalModel),
        (
            "GlassArmonicaBusSnapshot",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "ClavinetBusSnapshot",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        ("BellowsBusSnapshot", DspNodeCategory::AcousticPhysicalModel),
        ("BreathBusSnapshot", DspNodeCategory::Modulation),
        ("CadenceBusSnapshot", DspNodeCategory::Modulation),
        ("MalletBusSnapshot", DspNodeCategory::AcousticPhysicalModel),
        (
            "PlectrumBusSnapshot",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        ("FormantBusSnapshot", DspNodeCategory::SpectralResynthesis),
        ("EpBusSnapshot", DspNodeCategory::AcousticPhysicalModel),
        ("SpringBusSnapshot", DspNodeCategory::TimeSpace),
        ("RotaryBusSnapshot", DspNodeCategory::Modulation),
        ("AcousticProfile", DspNodeCategory::AcousticPhysicalModel),
        ("HarmonicProfile", DspNodeCategory::SpectralResynthesis),
        ("HammerParameters", DspNodeCategory::AcousticPhysicalModel),
        ("FrictionParameters", DspNodeCategory::AcousticPhysicalModel),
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
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("grandpianobussnapshot"),
        Some("GrandPianoBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pianosnapshot"),
        Some("GrandPianoBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pipeorganbussnapshot"),
        Some("PipeOrganBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("organsnapshot"),
        Some("PipeOrganBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("hurdygurdybussnapshot"),
        Some("HurdyGurdyBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("gurdysnapshot"),
        Some("HurdyGurdyBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("kotobussnapshot"),
        Some("KotoBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("japanesekotosnapshot"),
        Some("KotoBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("shakuhachibussnapshot"),
        Some("ShakuhachiBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("flutesnapshot"),
        Some("ShakuhachiBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sitarbussnapshot"),
        Some("SitarBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("indiansitarsnapshot"),
        Some("SitarBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("glassarmonicabussnapshot"),
        Some("GlassArmonicaBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("armonicasnapshot"),
        Some("GlassArmonicaBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clavinetbussnapshot"),
        Some("ClavinetBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("bellowsbussnapshot"),
        Some("BellowsBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("breathbussnapshot"),
        Some("BreathBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("respirationsnapshot"),
        Some("BreathBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cadencebussnapshot"),
        Some("CadenceBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("harmoniccadencesnapshot"),
        Some("CadenceBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("malletbussnapshot"),
        Some("MalletBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("plectrumbussnapshot"),
        Some("PlectrumBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("formantbussnapshot"),
        Some("FormantBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("tractformantsnapshot"),
        Some("FormantBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("epbussnapshot"),
        Some("EpBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("electricpianosnapshot"),
        Some("EpBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("springbussnapshot"),
        Some("SpringBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("springtanksnapshot"),
        Some("SpringBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("rotarybussnapshot"),
        Some("RotaryBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("rotaryhornsnapshot"),
        Some("RotaryBusSnapshot")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("acousticprofile"),
        Some("AcousticProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("harmonicprofile"),
        Some("HarmonicProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("hammerparameters"),
        Some("HammerParameters")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("frictionparameters"),
        Some("FrictionParameters")
    );

    // 4. Verify Asset Browser categorization
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let phys_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Physical Models")
        .unwrap()
        .1;
    assert!(phys_items.contains(&"GrandPianoBusSnapshot"));
    assert!(phys_items.contains(&"PipeOrganBusSnapshot"));
    assert!(phys_items.contains(&"HurdyGurdyBusSnapshot"));
    assert!(phys_items.contains(&"KotoBusSnapshot"));
    assert!(phys_items.contains(&"ShakuhachiBusSnapshot"));
    assert!(phys_items.contains(&"SitarBusSnapshot"));
    assert!(phys_items.contains(&"GlassArmonicaBusSnapshot"));
    assert!(phys_items.contains(&"ClavinetBusSnapshot"));
    assert!(phys_items.contains(&"BellowsBusSnapshot"));
    assert!(phys_items.contains(&"MalletBusSnapshot"));
    assert!(phys_items.contains(&"PlectrumBusSnapshot"));
    assert!(phys_items.contains(&"EpBusSnapshot"));
    assert!(phys_items.contains(&"AcousticProfile"));
    assert!(phys_items.contains(&"HammerParameters"));
    assert!(phys_items.contains(&"FrictionParameters"));

    let synth_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Synthesizers")
        .unwrap()
        .1;
    assert!(synth_items.contains(&"HarmonicProfile"));

    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let spatial_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Time & Reverb")
        .unwrap()
        .1;
    assert!(spatial_items.contains(&"SpringBusSnapshot"));

    let filter_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Filters & EQ")
        .unwrap()
        .1;
    assert!(filter_items.contains(&"FormantBusSnapshot"));

    let mod_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Modulation & Pitch")
        .unwrap()
        .1;
    assert!(mod_items.contains(&"RotaryBusSnapshot"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let gen_sync_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Generative & Sync")
        .unwrap()
        .1;
    assert!(gen_sync_items.contains(&"BreathBusSnapshot"));
    assert!(gen_sync_items.contains(&"CadenceBusSnapshot"));

    // 5. Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset: Concert Grand Piano Acoustic Resonance Model -> GrandPianoBusSnapshot
        view.top_bar_state.selected_preset =
            "Concert Grand Piano Acoustic Resonance Model".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("GrandPianoBusSnapshot".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("GrandPianoBusSnapshot".to_string())
        );

        // Preset: Cathedral Pipe Organ Tracker Wind Chest -> PipeOrganBusSnapshot
        view.top_bar_state.selected_preset = "Cathedral Pipe Organ Tracker Wind Chest".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("PipeOrganBusSnapshot".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("PipeOrganBusSnapshot".to_string())
        );

        // Preset: Hurdy-Gurdy Rosin Friction & Drone Resonator -> HurdyGurdyBusSnapshot
        view.top_bar_state.selected_preset =
            "Hurdy-Gurdy Rosin Friction & Drone Resonator".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("HurdyGurdyBusSnapshot".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("HurdyGurdyBusSnapshot".to_string())
        );

        // Preset: Continuous Human Breath & Wind Controller -> BreathBusSnapshot
        view.top_bar_state.selected_preset =
            "Continuous Human Breath & Wind Controller".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("BreathBusSnapshot".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("BreathBusSnapshot".to_string())
        );
    }
}

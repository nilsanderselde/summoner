#[allow(unused_imports)]
use super::*;

#[test]
fn test_tier115_modern_gui_dsp_module_coverage_and_presets() {
    use crate::dsp_node_ui::{DspNodeCategory, DspNodeRegistry};
    use crate::views::modern_asset_browser::BrowserCategory;

    let registry = DspNodeRegistry::new();

    // 1. Verify 1030 total DSP modules registered
    let total_modules = DspNodeRegistry::inventory();
    assert!(
        total_modules.len() >= 1030,
        "Must have at least 1030 registered DSP modules"
    );
    assert!(
        registry.list_all().len() >= 1030,
        "Must have at least 1030 registered DSP modules, found {}",
        registry.list_all().len()
    );

    // 2. Verify all 21 new modules exist with correct categories and tactile parameters (>= 5 params each)
    let new_modules = [
        ("PipeOrganProfile", DspNodeCategory::AcousticPhysicalModel),
        ("PlateReverbProfile", DspNodeCategory::TimeSpace),
        (
            "PluckedInstrumentProfile",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "MembraneInstrumentProfile",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "MeshMaterialProfile",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        ("RotaryCabinetModel", DspNodeCategory::Modulation),
        ("ShakuhachiProfile", DspNodeCategory::AcousticPhysicalModel),
        ("SitarProfile", DspNodeCategory::AcousticPhysicalModel),
        ("SoundboardProfile", DspNodeCategory::AcousticPhysicalModel),
        ("SpringLatticeProfile", DspNodeCategory::TimeSpace),
        (
            "TonewheelOrganProfile",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        (
            "WoodwindInstrumentProfile",
            DspNodeCategory::AcousticPhysicalModel,
        ),
        ("BellowsInterpolationCurve", DspNodeCategory::Modulation),
        ("BowingInterpolationCurve", DspNodeCategory::Modulation),
        ("ClavinetInterpolationCurve", DspNodeCategory::Modulation),
        ("EpInterpolationCurve", DspNodeCategory::Modulation),
        ("GlassInterpolationCurve", DspNodeCategory::Modulation),
        ("GrandPianoInterpolationCurve", DspNodeCategory::Modulation),
        ("HurdyGurdyInterpolationCurve", DspNodeCategory::Modulation),
        ("KotoInterpolationCurve", DspNodeCategory::Modulation),
        ("MalletInterpolationCurve", DspNodeCategory::Modulation),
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
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pipeorganprofile"),
        Some("PipeOrganProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("organplenumprofile"),
        Some("PipeOrganProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("platereverbprofile"),
        Some("PlateReverbProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("emt140profile"),
        Some("PlateReverbProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pluckedinstrumentprofile"),
        Some("PluckedInstrumentProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("acousticpluckprofile"),
        Some("PluckedInstrumentProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("membraneinstrumentprofile"),
        Some("MembraneInstrumentProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("percussionmembraneprofile"),
        Some("MembraneInstrumentProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("meshmaterialprofile"),
        Some("MeshMaterialProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("waveguidemeshprofile"),
        Some("MeshMaterialProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("rotarycabinetmodel"),
        Some("RotaryCabinetModel")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("lesliecabinetprofile"),
        Some("RotaryCabinetModel")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("shakuhachiprofile"),
        Some("ShakuhachiProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("zenfluteprofile"),
        Some("ShakuhachiProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("sitarprofile"),
        Some("SitarProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("jawarisitarprofile"),
        Some("SitarProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("soundboardprofile"),
        Some("SoundboardProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("steinwaysoundboardprofile"),
        Some("SoundboardProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("springlatticeprofile"),
        Some("SpringLatticeProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("accutronicsspringprofile"),
        Some("SpringLatticeProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("tonewheelorganprofile"),
        Some("TonewheelOrganProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("b3drawbarprofile"),
        Some("TonewheelOrganProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("woodwindinstrumentprofile"),
        Some("WoodwindInstrumentProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("acousticfluteprofile"),
        Some("WoodwindInstrumentProfile")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("bellowsinterpolationcurve"),
        Some("BellowsInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("accordionbellowscurve"),
        Some("BellowsInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("bowinginterpolationcurve"),
        Some("BowingInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cellobowingcurve"),
        Some("BowingInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clavinetinterpolationcurve"),
        Some("ClavinetInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("clavinettangentcurve"),
        Some("ClavinetInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("epinterpolationcurve"),
        Some("EpInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("electricpianotinecurve"),
        Some("EpInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("glassinterpolationcurve"),
        Some("GlassInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("armonicaspindlecurve"),
        Some("GlassInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("grandpianointerpolationcurve"),
        Some("GrandPianoInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pianohammercurve"),
        Some("GrandPianoInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("hurdygurdyinterpolationcurve"),
        Some("HurdyGurdyInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("gurdycrankcurve"),
        Some("HurdyGurdyInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("kotointerpolationcurve"),
        Some("KotoInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("kotooshitecurve"),
        Some("KotoInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("malletinterpolationcurve"),
        Some("MalletInterpolationCurve")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("tunedmalletstrikecurve"),
        Some("MalletInterpolationCurve")
    );

    // 4. Verify Asset Browser categorization
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let phys_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Physical Models")
        .unwrap()
        .1;
    assert!(phys_items.contains(&"PipeOrganProfile"));
    assert!(phys_items.contains(&"PluckedInstrumentProfile"));
    assert!(phys_items.contains(&"MembraneInstrumentProfile"));
    assert!(phys_items.contains(&"MeshMaterialProfile"));
    assert!(phys_items.contains(&"ShakuhachiProfile"));
    assert!(phys_items.contains(&"SitarProfile"));
    assert!(phys_items.contains(&"SoundboardProfile"));
    assert!(phys_items.contains(&"TonewheelOrganProfile"));
    assert!(phys_items.contains(&"WoodwindInstrumentProfile"));

    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let space_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Time & Reverb")
        .unwrap()
        .1;
    assert!(space_items.contains(&"PlateReverbProfile"));
    assert!(space_items.contains(&"SpringLatticeProfile"));

    let mod_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Modulation & Pitch")
        .unwrap()
        .1;
    assert!(mod_items.contains(&"RotaryCabinetModel"));
    assert!(mod_items.contains(&"BellowsInterpolationCurve"));
    assert!(mod_items.contains(&"BowingInterpolationCurve"));
    assert!(mod_items.contains(&"ClavinetInterpolationCurve"));
    assert!(mod_items.contains(&"EpInterpolationCurve"));
    assert!(mod_items.contains(&"GlassInterpolationCurve"));
    assert!(mod_items.contains(&"GrandPianoInterpolationCurve"));
    assert!(mod_items.contains(&"HurdyGurdyInterpolationCurve"));
    assert!(mod_items.contains(&"KotoInterpolationCurve"));
    assert!(mod_items.contains(&"MalletInterpolationCurve"));

    // 5. Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset 1: Baroque Pipe Organ Tutti Plenum & Mixture Ranks -> PipeOrganProfile
        view.top_bar_state.selected_preset =
            "Baroque Pipe Organ Tutti Plenum & Mixture Ranks".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("PipeOrganProfile".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("PipeOrganProfile".to_string())
        );

        // Preset 2: Vintage EMT-140 Cold-Rolled Steel Suspension Reverb -> PlateReverbProfile
        view.top_bar_state.selected_preset =
            "Vintage EMT-140 Cold-Rolled Steel Suspension Reverb".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("PlateReverbProfile".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("PlateReverbProfile".to_string())
        );

        // Preset 3: Concert Steinway D 9-Foot Resonant Soundboard -> SoundboardProfile
        view.top_bar_state.selected_preset =
            "Concert Steinway D 9-Foot Resonant Soundboard".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("SoundboardProfile".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("SoundboardProfile".to_string())
        );

        // Preset 4: Classic B3 Tonewheel Organ Full Gospel Drawbars -> TonewheelOrganProfile
        view.top_bar_state.selected_preset =
            "Classic B3 Tonewheel Organ Full Gospel Drawbars".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("TonewheelOrganProfile".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("TonewheelOrganProfile".to_string())
        );
    }
}

#[test]
fn test_tier116_modern_gui_dsp_module_coverage_and_presets() {
    use crate::dsp_node_ui::{DspNodeCategory, DspNodeRegistry};
    use crate::views::modern_asset_browser::BrowserCategory;

    let registry = DspNodeRegistry::new();

    // 1. Verify exactly 1051 total DSP modules registered
    let total_modules = DspNodeRegistry::inventory();
    assert!(
        total_modules.len() >= 1051,
        "Must have at least 1051 registered DSP modules"
    );
    assert!(
        registry.list_all().len() >= 1051,
        "Must have at least 1051 registered DSP modules, found {}",
        registry.list_all().len()
    );

    // 2. Verify all 21 new modules exist with correct categories and tactile parameters (>= 5 params each)
    let new_modules = [
        ("MacroRackLuaDevice", DspNodeCategory::Utility),
        ("LuaDspContext", DspNodeCategory::Utility),
        ("LuaRandomEngine", DspNodeCategory::Modulation),
        ("LuaMidiMessage", DspNodeCategory::Utility),
        ("LuaDspObjectMetatable", DspNodeCategory::Utility),
        ("LuaEventSystem", DspNodeCategory::Utility),
        ("LuaTimer", DspNodeCategory::Modulation),
        ("LuaUiWidget", DspNodeCategory::Utility),
        ("LuaUiLayout", DspNodeCategory::Utility),
        ("LuaPainterBuffer", DspNodeCategory::Utility),
        ("LuaMidiInputSubscriber", DspNodeCategory::Utility),
        ("LuaCoroutinePattern", DspNodeCategory::Modulation),
        ("BlockSizePerformance", DspNodeCategory::Utility),
        ("PeerNode", DspNodeCategory::Utility),
        ("ZkPatchProof", DspNodeCategory::Utility),
        ("UserPresence", DspNodeCategory::Utility),
        ("RenderTaskBlock", DspNodeCategory::Utility),
        ("MarketplacePreset", DspNodeCategory::Utility),
        ("PermissionToken", DspNodeCategory::Utility),
        ("PendingMutation", DspNodeCategory::Utility),
        ("OfflineCrdtQueue", DspNodeCategory::Utility),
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
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("macrorackluadevice"),
        Some("MacroRackLuaDevice")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luamacrorack"),
        Some("MacroRackLuaDevice")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luadspcontext"),
        Some("LuaDspContext")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luadspctx"),
        Some("LuaDspContext")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luarandomengine"),
        Some("LuaRandomEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("stochasticlua"),
        Some("LuaRandomEngine")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luamidimessage"),
        Some("LuaMidiMessage")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luamiditransformer"),
        Some("LuaMidiMessage")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luadspobjectmetatable"),
        Some("LuaDspObjectMetatable")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luametatable"),
        Some("LuaDspObjectMetatable")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luaeventsystem"),
        Some("LuaEventSystem")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("audiopubsub"),
        Some("LuaEventSystem")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luatimer"),
        Some("LuaTimer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luatempoclock"),
        Some("LuaTimer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luauiwidget"),
        Some("LuaUiWidget")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("scriptuiwidget"),
        Some("LuaUiWidget")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luauilayout"),
        Some("LuaUiLayout")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luaflexbox"),
        Some("LuaUiLayout")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luapainterbuffer"),
        Some("LuaPainterBuffer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("vectorpainterlua"),
        Some("LuaPainterBuffer")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luamidiinputsubscriber"),
        Some("LuaMidiInputSubscriber")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("midisubscriberlua"),
        Some("LuaMidiInputSubscriber")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("luacoroutinepattern"),
        Some("LuaCoroutinePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("coroutinepattern"),
        Some("LuaCoroutinePattern")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("blocksizeperformance"),
        Some("BlockSizePerformance")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("dsplatencyprofiler"),
        Some("BlockSizePerformance")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("peernode"),
        Some("PeerNode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("webrtcpeer"),
        Some("PeerNode")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("zkpatchproof"),
        Some("ZkPatchProof")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("patchverifierzk"),
        Some("ZkPatchProof")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("userpresence"),
        Some("UserPresence")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("presencehud"),
        Some("UserPresence")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("rendertaskblock"),
        Some("RenderTaskBlock")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("distributedrender"),
        Some("RenderTaskBlock")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("marketplacepreset"),
        Some("MarketplacePreset")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("presetmanifest"),
        Some("MarketplacePreset")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("permissiontoken"),
        Some("PermissionToken")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("rbacsecuritytoken"),
        Some("PermissionToken")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pendingmutation"),
        Some("PendingMutation")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("crdtmutation"),
        Some("PendingMutation")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("offlinecrdtqueue"),
        Some("OfflineCrdtQueue")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("deltareconciliation"),
        Some("OfflineCrdtQueue")
    );

    // 4. Verify Asset Browser categorization
    let fx_folders = BrowserCategory::AudioFx.default_folders();
    let mod_items = fx_folders
        .iter()
        .find(|(name, _)| *name == "Modulation & Pitch")
        .unwrap()
        .1;
    assert!(mod_items.contains(&"LuaRandomEngine"));
    assert!(mod_items.contains(&"LuaTimer"));
    assert!(mod_items.contains(&"LuaCoroutinePattern"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let gen_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Generative & Sync")
        .unwrap()
        .1;
    assert!(gen_items.contains(&"MacroRackLuaDevice"));
    assert!(gen_items.contains(&"LuaDspContext"));
    assert!(gen_items.contains(&"LuaMidiMessage"));
    assert!(gen_items.contains(&"LuaDspObjectMetatable"));
    assert!(gen_items.contains(&"LuaEventSystem"));
    assert!(gen_items.contains(&"LuaUiWidget"));
    assert!(gen_items.contains(&"LuaUiLayout"));
    assert!(gen_items.contains(&"LuaPainterBuffer"));
    assert!(gen_items.contains(&"LuaMidiInputSubscriber"));

    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"BlockSizePerformance"));
    assert!(routing_items.contains(&"PeerNode"));
    assert!(routing_items.contains(&"ZkPatchProof"));
    assert!(routing_items.contains(&"UserPresence"));
    assert!(routing_items.contains(&"RenderTaskBlock"));
    assert!(routing_items.contains(&"MarketplacePreset"));
    assert!(routing_items.contains(&"PermissionToken"));
    assert!(routing_items.contains(&"PendingMutation"));
    assert!(routing_items.contains(&"OfflineCrdtQueue"));

    // 5. Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset 1: Scriptable Real-Time Lua Device & Macro Control Surface -> MacroRackLuaDevice
        view.top_bar_state.selected_preset =
            "Scriptable Real-Time Lua Device & Macro Control Surface".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("MacroRackLuaDevice".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("MacroRackLuaDevice".to_string())
        );

        // Preset 2: Stochastic Chaos Modulation & Algorithmic Random Generator -> LuaRandomEngine
        view.top_bar_state.selected_preset =
            "Stochastic Chaos Modulation & Algorithmic Random Generator".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("LuaRandomEngine".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("LuaRandomEngine".to_string())
        );

        // Preset 3: Decentralized WebRTC Low-Latency Audio Peer Streamer -> PeerNode
        view.top_bar_state.selected_preset =
            "Decentralized WebRTC Low-Latency Audio Peer Streamer".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("PeerNode".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("PeerNode".to_string())
        );

        // Preset 4: Zero-Knowledge Cryptographic DSP Patch & State Verifier -> ZkPatchProof
        view.top_bar_state.selected_preset =
            "Zero-Knowledge Cryptographic DSP Patch & State Verifier".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("ZkPatchProof".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("ZkPatchProof".to_string())
        );
    }
}

#[test]
fn test_tier117_modern_gui_dsp_module_coverage_and_presets() {
    use crate::dsp_node_ui::{DspNodeCategory, DspNodeRegistry};
    use crate::views::modern_asset_browser::BrowserCategory;

    let registry = DspNodeRegistry::new();

    // 1. Verify exactly 1072 total DSP modules registered
    let total_modules = DspNodeRegistry::inventory();
    assert!(
        total_modules.len() >= 1072,
        "Must have at least 1072 registered DSP modules"
    );
    assert!(
        registry.list_all().len() >= 1072,
        "Must have at least 1072 registered DSP modules, found {}",
        registry.list_all().len()
    );

    // 2. Verify all 21 new modules exist with correct categories and tactile parameters (>= 5 params each)
    let new_modules = [
        ("ToneholeGrid", DspNodeCategory::AcousticPhysicalModel),
        ("IdiophoneResonator", DspNodeCategory::AcousticPhysicalModel),
        ("AutoUpdateChecker", DspNodeCategory::Utility),
        ("UpdateInstaller", DspNodeCategory::Utility),
        ("RollbackManager", DspNodeCategory::Utility),
        ("CrashReporter", DspNodeCategory::Utility),
        ("UsageTelemetry", DspNodeCategory::Utility),
        ("PrivacyPolicyProvider", DspNodeCategory::Utility),
        ("GdprComplianceExporter", DspNodeCategory::Utility),
        ("FactoryResetManager", DspNodeCategory::Utility),
        ("SystemSettingsBackup", DspNodeCategory::Utility),
        ("PersistentLogin", DspNodeCategory::Utility),
        ("CloudRenderJobSubmission", DspNodeCategory::Utility),
        ("CloudCollaborationWorkspace", DspNodeCategory::Utility),
        ("OfflineModeIndicator", DspNodeCategory::Utility),
        ("CloudStorageQuota", DspNodeCategory::Utility),
        ("PluginRatingReview", DspNodeCategory::Utility),
        ("PluginBlacklist", DspNodeCategory::Utility),
        ("PluginConflictDetector", DspNodeCategory::Utility),
        ("PluginStateBackup", DspNodeCategory::Utility),
        ("OfflineLocalProjectManager", DspNodeCategory::Utility),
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
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("toneholegrid"),
        Some("ToneholeGrid")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("woodwindtoneholes"),
        Some("ToneholeGrid")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("idiophoneresonator"),
        Some("IdiophoneResonator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("marimbawood"),
        Some("IdiophoneResonator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("autoupdatechecker"),
        Some("AutoUpdateChecker")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("updatechecker"),
        Some("AutoUpdateChecker")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("updateinstaller"),
        Some("UpdateInstaller")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("patchinstaller"),
        Some("UpdateInstaller")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("rollbackmanager"),
        Some("RollbackManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("versionrollback"),
        Some("RollbackManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("crashreporter"),
        Some("CrashReporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("panicdump"),
        Some("CrashReporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("usagetelemetry"),
        Some("UsageTelemetry")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("telemetrymanager"),
        Some("UsageTelemetry")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("privacypolicyprovider"),
        Some("PrivacyPolicyProvider")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("privacypolicy"),
        Some("PrivacyPolicyProvider")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("gdprcomplianceexporter"),
        Some("GdprComplianceExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("userdataexport"),
        Some("GdprComplianceExporter")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("factoryresetmanager"),
        Some("FactoryResetManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("factoryreset"),
        Some("FactoryResetManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("systemsettingsbackup"),
        Some("SystemSettingsBackup")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("settingsbackup"),
        Some("SystemSettingsBackup")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("persistentlogin"),
        Some("PersistentLogin")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cloudlogin"),
        Some("PersistentLogin")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cloudrenderjobsubmission"),
        Some("CloudRenderJobSubmission")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("distributedstemrender"),
        Some("CloudRenderJobSubmission")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cloudcollaborationworkspace"),
        Some("CloudCollaborationWorkspace")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("studiocollab"),
        Some("CloudCollaborationWorkspace")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("offlinemodeindicator"),
        Some("OfflineModeIndicator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("airgapindicator"),
        Some("OfflineModeIndicator")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("cloudstoragequota"),
        Some("CloudStorageQuota")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("storagequotamonitor"),
        Some("CloudStorageQuota")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pluginratingreview"),
        Some("PluginRatingReview")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pluginreview"),
        Some("PluginRatingReview")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pluginblacklist"),
        Some("PluginBlacklist")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("quarantineplugins"),
        Some("PluginBlacklist")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pluginconflictdetector"),
        Some("PluginConflictDetector")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("driverconflicts"),
        Some("PluginConflictDetector")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("pluginstatebackup"),
        Some("PluginStateBackup")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("preupdatesnapshot"),
        Some("PluginStateBackup")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("offlinelocalprojectmanager"),
        Some("OfflineLocalProjectManager")
    );
    assert_eq!(
        crate::dsp_node_ui::DspNodeRegistry::normalize_type_name("airgappedproject"),
        Some("OfflineLocalProjectManager")
    );

    // 4. Verify Asset Browser categorization
    let inst_folders = BrowserCategory::Instruments.default_folders();
    let phys_items = inst_folders
        .iter()
        .find(|(name, _)| *name == "Physical Models")
        .unwrap()
        .1;
    assert!(phys_items.contains(&"ToneholeGrid"));
    assert!(phys_items.contains(&"IdiophoneResonator"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    let routing_items = midi_folders
        .iter()
        .find(|(name, _)| *name == "Transforms & Routing")
        .unwrap()
        .1;
    assert!(routing_items.contains(&"AutoUpdateChecker"));
    assert!(routing_items.contains(&"UpdateInstaller"));
    assert!(routing_items.contains(&"RollbackManager"));
    assert!(routing_items.contains(&"CrashReporter"));
    assert!(routing_items.contains(&"UsageTelemetry"));
    assert!(routing_items.contains(&"PrivacyPolicyProvider"));
    assert!(routing_items.contains(&"GdprComplianceExporter"));
    assert!(routing_items.contains(&"FactoryResetManager"));
    assert!(routing_items.contains(&"SystemSettingsBackup"));
    assert!(routing_items.contains(&"PersistentLogin"));
    assert!(routing_items.contains(&"CloudRenderJobSubmission"));
    assert!(routing_items.contains(&"CloudCollaborationWorkspace"));
    assert!(routing_items.contains(&"OfflineModeIndicator"));
    assert!(routing_items.contains(&"CloudStorageQuota"));
    assert!(routing_items.contains(&"PluginRatingReview"));
    assert!(routing_items.contains(&"PluginBlacklist"));
    assert!(routing_items.contains(&"PluginConflictDetector"));
    assert!(routing_items.contains(&"PluginStateBackup"));
    assert!(routing_items.contains(&"OfflineLocalProjectManager"));

    // 5. Verify Novice Presets synchronize in AwardWinningGuiView
    #[cfg(feature = "gui")]
    {
        let mut view = crate::views::award_winning_gui_view::AwardWinningGuiView::default();
        let ctx = eframe::egui::Context::default();

        // Preset 1: Concert Flute 6-Tonehole Acoustic Resonant Waveguide -> ToneholeGrid
        view.top_bar_state.selected_preset =
            "Concert Flute 6-Tonehole Acoustic Resonant Waveguide".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("ToneholeGrid".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("ToneholeGrid".to_string())
        );

        // Preset 2: African Rosewood Concert Marimba Modal Resonator Bank -> IdiophoneResonator
        view.top_bar_state.selected_preset =
            "African Rosewood Concert Marimba Modal Resonator Bank".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("IdiophoneResonator".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("IdiophoneResonator".to_string())
        );

        // Preset 3: Air-Gapped Zero-Cloud Sovereign Project Workspace -> OfflineLocalProjectManager
        view.top_bar_state.selected_preset =
            "Air-Gapped Zero-Cloud Sovereign Project Workspace".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("OfflineLocalProjectManager".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("OfflineLocalProjectManager".to_string())
        );

        // Preset 4: Crash-Proof Third-Party Audio Plugin Sandbox Shield -> PluginBlacklist
        view.top_bar_state.selected_preset =
            "Crash-Proof Third-Party Audio Plugin Sandbox Shield".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("PluginBlacklist".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("PluginBlacklist".to_string())
        );
    }
}

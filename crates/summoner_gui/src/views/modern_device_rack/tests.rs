use super::*;

#[test]
fn test_modern_device_rack_defaults() {
    let state = ModernDeviceRackState::default();
    assert!(state.is_enabled);
    assert_eq!(state.selected_node_kind.as_deref(), Some("AetherSynth"));
    assert_eq!(state.device_name, "Synth 1");
}

#[test]
#[cfg(feature = "gui")]
fn test_modern_device_rack_headless_rendering_dynamic_modules() {
    let mut state = ModernDeviceRackState::default();
    let ctx = egui::Context::default();

    let modules_to_test = [
        "AetherSynth",
        "DemucsV4Separator",
        "SingingSynthesisNode",
        "AiAutonomousMasteringEngine",
        "PluckedStringNode",
        "BowedString",
        "FilterSVF",
        "NavierStokesFluidNode",
    ];

    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            for mod_kind in modules_to_test {
                state.selected_node_kind = Some(mod_kind.to_string());
                show_modern_device_rack(ui, &mut state, None);
            }
        });
    });

    assert!(!state.node_param_values.is_empty());
}

#[test]
#[cfg(feature = "gui")]
fn test_modern_device_rack_drawer_minimize_expand_toggle() {
    let mut state = ModernDeviceRackState::default();
    let ctx = egui::Context::default();

    // 1. Initial expanded state
    assert!(!state.is_minimized);
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            show_modern_device_rack(ui, &mut state, None);
        });
    });

    // 2. Collapse to drawer mode
    state.is_minimized = true;
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            show_modern_device_rack(ui, &mut state, None);
        });
    });
    assert!(state.is_minimized);

    // 3. Expand back to full modular rack
    state.is_minimized = false;
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            show_modern_device_rack(ui, &mut state, None);
        });
    });
    assert!(!state.is_minimized);
}

#[test]
#[cfg(feature = "gui")]
fn test_modern_device_rack_dynamic_faders_and_aux_reflection() {
    let mut state = ModernDeviceRackState::default();
    let ctx = egui::Context::default();

    // Test with AI Mastering Engine (contains multiple parameters spanning faders & aux)
    state.selected_node_kind = Some("AiAutonomousMasteringEngine".to_string());
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            show_modern_device_rack(ui, &mut state, None);
        });
    });

    assert!(state.node_param_values.contains_key("target_lufs"));
    assert!(state.node_param_values.contains_key("ceiling_db"));
    assert!(state.node_param_values.contains_key("punch"));
}

#[test]
#[cfg(feature = "gui")]
fn test_modern_device_rack_expanded_pro_params_drawer() {
    let mut state = ModernDeviceRackState::default();
    let ctx = egui::Context::default();

    state.selected_node_kind = Some("AetherSynth".to_string());
    state.is_expanded_params = true;

    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            show_modern_device_rack(ui, &mut state, None);
        });
    });

    assert!(state.is_expanded_params);
    assert!(!state.node_param_values.is_empty());
    assert!(state.node_param_values.contains_key("cutoff"));
}

#[test]
#[cfg(feature = "gui")]
fn test_modern_device_rack_with_context_and_live_parambus() {
    let mut state = ModernDeviceRackState::default();
    let ctx = egui::Context::default();
    let mut bus = summoner_core::param_bus::ParamBus::new();
    bus.register(summoner_core::param_bus::ParamId(1000), 0.5);
    bus.register(summoner_core::param_bus::ParamId(1001), 0.5);

    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            show_modern_device_rack_with_context(ui, &mut state, None, Some(&bus), 1);
        });
    });

    assert_eq!(state.device_name, "Synth 1");
}

use super::*;

#[test]
fn test_modern_inspector_defaults() {
    let state = ModernInspectorState::default();
    assert_eq!(state.target_name, "Synth 1");
    assert_eq!(state.selected_node_kind.as_deref(), Some("AetherSynth"));
    assert_eq!(state.gain_db, 0.0);
    assert!(!state.is_collapsed);
}

#[test]
#[cfg(feature = "gui")]
fn test_modern_inspector_headless_rendering_with_context() {
    let mut state = ModernInspectorState::default();
    let ctx = egui::Context::default();
    let bus = summoner_core::param_bus::ParamBus::new();

    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            show_modern_inspector_with_context(ui, &mut state, Some(&bus), 2);
        });
    });

    assert!(!state.node_param_values.is_empty());
}

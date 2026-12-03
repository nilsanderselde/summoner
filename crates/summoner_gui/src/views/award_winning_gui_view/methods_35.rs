// Summoner - Live Loop Slicer, 64-Band Vocoder Matrix & Chiptune Tracker HUD Wiring (V1.2)
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::*;
use summoner_core::node::NodeEvent;
use summoner_core::param_bus::{ParamBus, ParamId};

impl AwardWinningGuiView {
    /// Open the Loop Slicer HUD and synchronize transient slices from `SliceSamplerNode`.
    pub fn open_loop_slicer_hud(&mut self) {
        self.loop_slicer_view
            .sync_from_slice_sampler(&self.loop_slicer_node);
        self.show_loop_slicer_modal = true;
    }

    pub fn close_loop_slicer_hud(&mut self) {
        self.show_loop_slicer_modal = false;
    }

    pub fn is_loop_slicer_hud_open(&self) -> bool {
        self.show_loop_slicer_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_loop_slicer_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_loop_slicer_modal {
            return;
        }

        let mut is_open = self.show_loop_slicer_modal;
        let mut close_modal = false;

        egui::Window::new("✂ Audio Loop Slicer & Beat Repeat Matrix HUD")
            .id(egui::Id::new("loop_slicer_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(700.0, 520.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("SliceSamplerNode Transient Auto-Slicer")
                            .font(FontId::proportional(11.0))
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                    if ui.button("🔄 Sync Slices").clicked() {
                        self.loop_slicer_view
                            .sync_from_slice_sampler(&self.loop_slicer_node);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕ Close").clicked() {
                            close_modal = true;
                        }
                    });
                });
                ui.separator();
                self.loop_slicer_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_loop_slicer_modal = is_open;
    }

    /// Open the 64-Band Harmonic Vocoder Matrix HUD.
    pub fn open_vocoder_matrix_hud(&mut self) {
        self.show_vocoder_matrix_modal = true;
    }

    pub fn close_vocoder_matrix_hud(&mut self) {
        self.show_vocoder_matrix_modal = false;
    }

    pub fn is_vocoder_matrix_hud_open(&self) -> bool {
        self.show_vocoder_matrix_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_vocoder_matrix_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_vocoder_matrix_modal {
            return;
        }

        let mut is_open = self.show_vocoder_matrix_modal;
        let mut close_modal = false;

        egui::Window::new("🎛 64-Band Harmonic Vocoder Matrix HUD")
            .id(egui::Id::new("vocoder_matrix_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(720.0, 520.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("VocoderNode 16/64-Band Live Spectral Matrix")
                            .font(FontId::proportional(11.0))
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕ Close").clicked() {
                            close_modal = true;
                        }
                    });
                });
                ui.separator();
                self.vocoder_matrix_view
                    .show_with_node(ui, Some(&mut self.vocoder_matrix_node));
            });

        if close_modal {
            is_open = false;
        }
        self.show_vocoder_matrix_modal = is_open;
    }

    /// Convert active chiptune tracker inspector values into `ParamId(0..=4)` events
    /// and publish them onto the shared `ParamBus`.
    pub fn sync_chiptune_tracker_params(&self, param_bus: &ParamBus) -> [NodeEvent; 5] {
        let events = crate::dsp_node_ui::chiptune_tracker_param_events(
            &self.device_rack_state.node_param_values,
        );
        for ev in events {
            if let NodeEvent::SetParam { id, value } = ev {
                param_bus.set(ParamId(id), value);
            }
        }
        events
    }
}

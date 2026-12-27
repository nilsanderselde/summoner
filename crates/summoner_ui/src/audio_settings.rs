// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Compact Audio Device & Buffer Settings modal window.

use egui::{Context, RichText};
use summoner_engine::{
    AudioDeviceInfo, AudioDeviceManager, AudioEngineSettings, MidiDeviceManager, MidiPortInfo,
};

const BUFFER_SIZES: &[u32] = &[128, 256, 512, 1024, 2048];
const SAMPLE_RATES: &[u32] = &[44_100, 48_000, 88_200, 96_000];

/// Live engine diagnostics shown inside the Audio Settings window.
pub struct EngineStats {
    pub cpu_load_pct: f32,
    pub xruns: u64,
    pub reconnects: u32,
}

/// Render the Audio Settings window when `open` is true.
/// Returns `true` when the user clicks "Apply & Restart Engine".
pub fn show(
    ctx: &Context,
    open: &mut bool,
    settings: &mut AudioEngineSettings,
    cached_devices: &mut Option<Vec<AudioDeviceInfo>>,
    cached_midi_ports: &mut Option<Vec<MidiPortInfo>>,
    stats: EngineStats,
) -> bool {
    let EngineStats {
        cpu_load_pct,
        xruns,
        reconnects,
    } = stats;
    if !*open {
        return false;
    }

    let devices = cached_devices
        .get_or_insert_with(AudioDeviceManager::list_output_devices)
        .clone();
    let midi_ports = cached_midi_ports
        .get_or_insert_with(MidiDeviceManager::list_input_ports)
        .clone();
    let mut refresh = false;
    let mut apply_now = false;

    egui::Window::new("Audio Settings")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .default_width(360.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Output Device:");
                let current_label = settings
                    .output_device_name
                    .as_deref()
                    .unwrap_or("System Default");
                egui::ComboBox::from_id_source("audio_out_dev")
                    .selected_text(current_label)
                    .width(210.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut settings.output_device_name,
                            None,
                            "System Default",
                        );
                        for d in devices.iter() {
                            let label = if d.is_default {
                                format!("{} (default)", d.name)
                            } else {
                                d.name.clone()
                            };
                            ui.selectable_value(
                                &mut settings.output_device_name,
                                Some(d.name.clone()),
                                label,
                            );
                        }
                    });
                if ui
                    .small_button("↻")
                    .on_hover_text("Refresh devices")
                    .clicked()
                {
                    refresh = true;
                }
            });

            ui.horizontal(|ui| {
                ui.label("Sample Rate:");
                let sr_label = settings
                    .requested_sample_rate
                    .map(|r| format!("{r} Hz"))
                    .unwrap_or_else(|| "Device Default".to_string());
                egui::ComboBox::from_id_source("audio_sr")
                    .selected_text(sr_label)
                    .width(140.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut settings.requested_sample_rate,
                            None,
                            "Device Default",
                        );
                        for &sr in SAMPLE_RATES {
                            ui.selectable_value(
                                &mut settings.requested_sample_rate,
                                Some(sr),
                                format!("{sr} Hz"),
                            );
                        }
                    });
            });

            ui.horizontal(|ui| {
                ui.label("Buffer Size:");
                let buf_label = settings
                    .requested_buffer_size
                    .map(|b| format!("{b} samples"))
                    .unwrap_or_else(|| "Device Default".to_string());
                egui::ComboBox::from_id_source("audio_buf")
                    .selected_text(buf_label)
                    .width(140.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut settings.requested_buffer_size,
                            None,
                            "Device Default",
                        );
                        for &bs in BUFFER_SIZES {
                            ui.selectable_value(
                                &mut settings.requested_buffer_size,
                                Some(bs),
                                format!("{bs} samples"),
                            );
                        }
                    });
            });

            ui.horizontal(|ui| {
                ui.label("MIDI Input:");
                let midi_label = settings
                    .midi_input_device_name
                    .as_deref()
                    .unwrap_or("Auto / First Port");
                egui::ComboBox::from_id_source("audio_midi_in")
                    .selected_text(midi_label)
                    .width(210.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut settings.midi_input_device_name,
                            None,
                            "Auto / First Port",
                        );
                        for mp in midi_ports.iter() {
                            ui.selectable_value(
                                &mut settings.midi_input_device_name,
                                Some(mp.name.clone()),
                                &mp.name,
                            );
                        }
                    });
            });

            ui.separator();
            ui.label(
                RichText::new(format!(
                    "CPU: {cpu_load_pct:.1}%   |   XRuns: {xruns}   |   Reconnects: {reconnects}"
                ))
                .small()
                .monospace(),
            );

            ui.add_space(6.0);
            if ui
                .button(RichText::new("Apply & Restart Engine").strong())
                .clicked()
            {
                apply_now = true;
            }
        });

    if refresh {
        *cached_devices = Some(AudioDeviceManager::list_output_devices());
        *cached_midi_ports = Some(MidiDeviceManager::list_input_ports());
    }
    apply_now
}

// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Compact Audio Device & Buffer Settings modal window.

use egui::{Context, RichText};
use std::path::Path;
use summoner_engine::{
    run_loopback_matrix_diagnostic, AudioDeviceInfo, AudioDeviceManager, AudioEngineSettings,
    HardwareLatencyMatrixReport, MidiDeviceManager, MidiPortInfo, NodeFactory,
};
use summoner_project::schema::ProjectConfig;

const BUFFER_SIZES: &[u32] = &[128, 256, 512, 1024, 2048];
const SAMPLE_RATES: &[u32] = &[44_100, 48_000, 88_200, 96_000];

/// Live engine & project diagnostics shown inside the Audio Settings window.
pub struct EngineStats<'a> {
    pub cpu_load_pct: f32,
    pub xruns: u64,
    pub reconnects: u32,
    pub project: &'a ProjectConfig,
    pub project_path: Option<&'a Path>,
}

/// Render the Audio Settings window when `open` is true.
/// Returns `true` when the user clicks "Apply & Restart Engine".
pub fn show(
    ctx: &Context,
    open: &mut bool,
    settings: &mut AudioEngineSettings,
    cached_devices: &mut Option<Vec<AudioDeviceInfo>>,
    cached_midi_ports: &mut Option<Vec<MidiPortInfo>>,
    stats: EngineStats<'_>,
) -> bool {
    let EngineStats {
        cpu_load_pct,
        xruns,
        reconnects,
        project,
        project_path,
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
    let in_devs_id = egui::Id::new("audio_settings_input_devices");
    let midi_out_id = egui::Id::new("audio_settings_midi_out_ports");
    let midi_clock_id = egui::Id::new("audio_settings_midi_clock_out");
    let probe_budget_id = egui::Id::new("audio_settings_probe_budget_ms");
    let probe_report_id = egui::Id::new("audio_settings_probe_report");

    let input_devices: Vec<AudioDeviceInfo> = ctx
        .data(|d| d.get_temp::<Vec<AudioDeviceInfo>>(in_devs_id))
        .unwrap_or_else(|| {
            let list = AudioDeviceManager::list_input_devices();
            ctx.data_mut(|d| d.insert_temp(in_devs_id, list.clone()));
            list
        });
    let midi_out_ports: Vec<MidiPortInfo> = ctx
        .data(|d| d.get_temp::<Vec<MidiPortInfo>>(midi_out_id))
        .unwrap_or_else(|| {
            let list = MidiDeviceManager::list_output_ports();
            ctx.data_mut(|d| d.insert_temp(midi_out_id, list.clone()));
            list
        });
    let mut midi_clock_out: Option<String> = ctx
        .data(|d| d.get_temp::<Option<String>>(midi_clock_id))
        .unwrap_or(None);
    let mut probe_budget_ms: f64 = ctx.data(|d| d.get_temp(probe_budget_id)).unwrap_or(12.0);
    let mut probe_report: Option<HardwareLatencyMatrixReport> =
        ctx.data(|d| d.get_temp(probe_report_id));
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
                ui.checkbox(&mut settings.enable_input, "Enable Audio Input");
                ui.checkbox(&mut settings.wasapi_exclusive, "Exclusive Mode");
            });
            ui.horizontal(|ui| {
                ui.label("Input Device:");
                let in_label = settings
                    .input_device_name
                    .as_deref()
                    .unwrap_or("System Default");
                egui::ComboBox::from_id_source("audio_in_dev")
                    .selected_text(in_label)
                    .width(210.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut settings.input_device_name,
                            None,
                            "System Default",
                        );
                        for d in &input_devices {
                            ui.selectable_value(
                                &mut settings.input_device_name,
                                Some(d.name.clone()),
                                &d.name,
                            );
                        }
                    });
            });

            ui.horizontal(|ui| {
                ui.checkbox(&mut settings.enable_midi, "Enable MIDI Input");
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
            ui.horizontal(|ui| {
                ui.label("MIDI Clock Out:");
                let clk_label = midi_clock_out.as_deref().unwrap_or("Off");
                egui::ComboBox::from_id_source("audio_midi_clock_out")
                    .selected_text(clk_label)
                    .width(150.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut midi_clock_out, None, "Off");
                        for mp in &midi_out_ports {
                            ui.selectable_value(
                                &mut midi_clock_out,
                                Some(mp.name.clone()),
                                &mp.name,
                            );
                        }
                    });
                let ticks_per_sec = project.transport.bpm * 24.0 / 60.0;
                ui.label(
                    RichText::new(format!("{ticks_per_sec:.1} Hz"))
                        .small()
                        .color(egui::Color32::from_rgb(0x94, 0xa3, 0xb8)),
                )
                .on_hover_text("24 PPQN MIDI Clock rate at current project BPM");
            });

            ui.separator();
            ui.label(
                RichText::new(format!(
                    "CPU: {cpu_load_pct:.1}%   |   XRuns: {xruns}   |   Reconnects: {reconnects}"
                ))
                .small()
                .monospace(),
            );

            ui.add_space(4.0);
            ui.collapsing("Project Diagnostics", |ui| {
                let warnings = validate_project_diagnostics(project, project_path);
                let track_nodes: usize = project.tracks.iter().map(|t| t.nodes.len()).sum();
                ui.label(
                    RichText::new(format!(
                        "Tracks: {}  |  Track Devices: {}  |  Master Devices: {}",
                        project.tracks.len(),
                        track_nodes,
                        project.master_nodes.len()
                    ))
                    .small()
                    .monospace(),
                );
                if warnings.is_empty() {
                    ui.label(
                        RichText::new("OK: all device kinds registered and clip files found.")
                            .small()
                            .color(egui::Color32::from_rgb(0x34, 0xd3, 0x99)),
                    );
                } else {
                    for w in warnings.iter().take(6) {
                        ui.label(
                            RichText::new(format!("WARN: {w}"))
                                .small()
                                .color(egui::Color32::from_rgb(0xf5, 0x9e, 0x0b)),
                        );
                    }
                    if warnings.len() > 6 {
                        ui.label(
                            RichText::new(format!("...and {} more warning(s)", warnings.len() - 6))
                                .small()
                                .weak(),
                        );
                    }
                }
            });

            ui.add_space(4.0);
            ui.collapsing("Hardware Latency Probe (latency-probe)", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Budget:");
                    for b in [8.0_f64, 12.0, 20.0] {
                        ui.selectable_value(&mut probe_budget_ms, b, format!("{b:.0} ms"));
                    }
                    if ui
                        .button("Run Latency Probe")
                        .on_hover_text(
                            "Run chirp loopback RTL + MIDI 2.0 UMP + BLE-MIDI diagnostic (matches summon latency-probe)",
                        )
                        .clicked()
                    {
                        let sr = settings
                            .requested_sample_rate
                            .unwrap_or(project.transport.sample_rate)
                            .max(8_000);
                        let bs = settings.requested_buffer_size.unwrap_or(128).max(16) as usize;
                        probe_report =
                            Some(run_loopback_matrix_diagnostic(sr, bs, probe_budget_ms));
                    }
                });
                if let Some(ref rep) = probe_report {
                    let badge_col = if rep.passed {
                        egui::Color32::from_rgb(0x34, 0xd3, 0x99)
                    } else {
                        egui::Color32::from_rgb(0xf5, 0x9e, 0x0b)
                    };
                    ui.label(
                        RichText::new(format!(
                            "{}  RTL: {:.2} ms ({:.1} smp, conf {:.0}%)",
                            if rep.passed { "[PASS]" } else { "[FAIL]" },
                            rep.measured_ms,
                            rep.measured_samples,
                            rep.detection_confidence * 100.0
                        ))
                        .small()
                        .strong()
                        .color(badge_col),
                    );
                    ui.label(
                        RichText::new(format!(
                            "Endpoints: {}  |  UMP: {}/256  |  BLE-MIDI: {}/64",
                            rep.host_audio_devices,
                            rep.midi2_ump_events_verified,
                            rep.ble_midi_events_verified
                        ))
                        .small()
                        .monospace(),
                    );
                }
            });

            ui.add_space(6.0);
            if ui
                .button(RichText::new("Apply & Restart Engine").strong())
                .clicked()
            {
                apply_now = true;
            }
        });

    ctx.data_mut(|d| {
        d.insert_temp(midi_clock_id, midi_clock_out);
        d.insert_temp(probe_budget_id, probe_budget_ms);
        if let Some(rep) = probe_report {
            d.insert_temp(probe_report_id, rep);
        }
    });

    if refresh {
        *cached_devices = Some(AudioDeviceManager::list_output_devices());
        *cached_midi_ports = Some(MidiDeviceManager::list_input_ports());
        ctx.data_mut(|d| {
            d.insert_temp(in_devs_id, AudioDeviceManager::list_input_devices());
            d.insert_temp(midi_out_id, MidiDeviceManager::list_output_ports());
        });
    }
    apply_now
}

fn validate_project_diagnostics(
    project: &ProjectConfig,
    project_path: Option<&Path>,
) -> Vec<String> {
    let mut warnings = Vec::new();
    let known = NodeFactory::registered_kinds();
    let base_dir = project_path.and_then(|p| p.parent());
    for track in &project.tracks {
        for (ni, node) in track.nodes.iter().enumerate() {
            if !known.iter().any(|&k| k.eq_ignore_ascii_case(&node.kind)) {
                warnings.push(format!(
                    "Track '{}' node #{ni}: unknown device '{}'",
                    track.name, node.kind
                ));
            }
        }
        for (ci, clip) in track.audio_clips.iter().enumerate() {
            let raw = clip.file_path.as_deref().unwrap_or("").trim();
            if raw.is_empty() || raw.starts_with("pack://") || raw.starts_with("summoner://") {
                continue;
            }
            let p = Path::new(raw);
            let exists = if p.is_absolute() {
                p.exists()
            } else {
                base_dir.is_some_and(|d| d.join(p).exists()) || p.exists()
            };
            if !exists {
                warnings.push(format!(
                    "Track '{}' audio clip #{ci}: missing '{}'",
                    track.name, raw
                ));
            }
        }
    }
    for (ni, node) in project.master_nodes.iter().enumerate() {
        if !known.iter().any(|&k| k.eq_ignore_ascii_case(&node.kind)) {
            warnings.push(format!("Master node #{ni}: unknown device '{}'", node.kind));
        }
    }
    warnings
}

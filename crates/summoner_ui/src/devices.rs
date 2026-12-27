// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Devices view: horizontal signal-chain rack with breadcrumbs and starter chains.

use crate::catalog;
use crate::command::{Command, DeviceTarget};
use crate::session::Session;
use crate::theme;
use egui::{RichText, Rounding, Stroke, Ui};
use std::collections::HashMap;
use summoner_project::schema::VoiceMode;

/// Ephemeral UI state passed into the Devices view.
pub struct DevicesState<'a> {
    pub selected_track_id: Option<u64>,
    pub target_master: &'a mut bool,
    pub show_picker: &'a mut bool,
    pub search: &'a mut String,
    pub filter: &'a mut catalog::DeviceBrowserFilter,
    pub new_param_names: &'a mut HashMap<usize, String>,
    pub chain_clipboard: &'a mut Option<Vec<summoner_project::schema::NodeConfig>>,
}

/// Cross-view actions emitted by the Devices view.
pub enum DeviceAction {
    AutomateParam {
        track_id: u64,
        node_idx: usize,
        param_id: String,
    },
    AuditionTrack(u64),
}

/// Render the Devices signal-chain rack inside the central panel.
pub fn show(ui: &mut Ui, session: &mut Session, state: DevicesState<'_>) -> Option<DeviceAction> {
    let pal = theme::palette(ui.ctx());
    let mut action = None;
    let target = match state.selected_track_id {
        Some(tid) if !*state.target_master => DeviceTarget::Track(tid),
        _ => DeviceTarget::Master,
    };

    // Header bar: Track vs Master switcher + quick Track voice/tuning controls + Add Device
    ui.horizontal_wrapped(|ui| {
        if let Some(tid) = state.selected_track_id {
            let tname = session
                .project
                .tracks
                .iter()
                .find(|t| t.id == tid)
                .map(|t| t.name.as_str())
                .unwrap_or("Track");
            let active = !*state.target_master;
            if ui
                .selectable_label(active, RichText::new(format!("Track: {tname}")).strong())
                .clicked()
            {
                *state.target_master = false;
            }
        }
        if ui
            .selectable_label(
                *state.target_master || state.selected_track_id.is_none(),
                RichText::new("Master Bus").strong(),
            )
            .clicked()
        {
            *state.target_master = true;
        }

        if let DeviceTarget::Track(tid) = target {
            if let Some(track) = session.project.tracks.iter().find(|t| t.id == tid).cloned() {
                ui.separator();
                ui.label(RichText::new("Voice").small().color(pal.text_muted));
                egui::ComboBox::from_id_source("dev_voice_mode")
                    .selected_text(format!("{:?}", track.voice_mode))
                    .width(72.0)
                    .show_ui(ui, |ui| {
                        for mode in [VoiceMode::Poly, VoiceMode::Mono, VoiceMode::Legato] {
                            if ui
                                .selectable_label(track.voice_mode == mode, format!("{mode:?}"))
                                .clicked()
                            {
                                session.apply(Command::SetTrackVoiceMode {
                                    track_id: tid,
                                    mode,
                                });
                            }
                        }
                    });

                ui.label(RichText::new("Tuning").small().color(pal.text_muted));
                let tuning_label = catalog::active_tuning_label(
                    track.tuning_edo,
                    track.tuning_scl_path.as_deref(),
                );
                egui::ComboBox::from_id_source("dev_tuning")
                    .selected_text(tuning_label)
                    .width(98.0)
                    .show_ui(ui, |ui| {
                        for tc in catalog::TUNING_CHOICES {
                            let active = track.tuning_edo == tc.edo
                                && track.tuning_scl_path.as_deref() == tc.scl_preset;
                            if ui.selectable_label(active, tc.label).clicked() {
                                session.apply(Command::SetTrackTuningPreset {
                                    track_id: tid,
                                    edo: tc.edo,
                                    scl_path: tc.scl_preset.map(|s| s.to_string()),
                                    root_hz: track.tuning_root_hz,
                                });
                            }
                        }
                    });

                let mut root_hz = track.tuning_root_hz.unwrap_or(440.0);
                if ui
                    .add(
                        egui::DragValue::new(&mut root_hz)
                            .range(100.0..=1000.0)
                            .speed(0.5)
                            .suffix(" Hz")
                            .fixed_decimals(1),
                    )
                    .on_hover_text("Tuning reference A4 frequency")
                    .changed()
                {
                    session.apply(Command::SetTrackTuning {
                        track_id: tid,
                        edo: track.tuning_edo,
                        root_hz: Some(root_hz),
                    });
                }
            }
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let label = if *state.show_picker {
                "Close Picker"
            } else {
                "+ Add Device"
            };
            let btn = egui::Button::new(RichText::new(label).strong().color(pal.on_accent))
                .fill(pal.accent);
            if ui.add(btn).clicked() {
                *state.show_picker = !*state.show_picker;
            }
            let has_nodes = match target {
                DeviceTarget::Track(tid) => session
                    .project
                    .tracks
                    .iter()
                    .find(|t| t.id == tid)
                    .is_some_and(|t| !t.nodes.is_empty()),
                DeviceTarget::Master => !session.project.master_nodes.is_empty(),
            };
            if has_nodes
                && ui
                    .small_button("Clear")
                    .on_hover_text("Remove all devices from this chain")
                    .clicked()
            {
                session.apply(Command::ApplyDeviceChain {
                    target,
                    kinds: Vec::new(),
                });
            }
            if ui
                .add_enabled(
                    state.chain_clipboard.is_some(),
                    egui::Button::new("Paste").small(),
                )
                .on_hover_text("Replace this chain with copied devices & parameters")
                .clicked()
            {
                if let Some(nodes) = state.chain_clipboard.clone() {
                    session.apply(Command::ReplaceDeviceNodes { target, nodes });
                }
            }
            if has_nodes
                && ui
                    .small_button("Copy")
                    .on_hover_text("Copy this device chain (with all parameter values)")
                    .clicked()
            {
                let copied = match target {
                    DeviceTarget::Track(tid) => session
                        .project
                        .tracks
                        .iter()
                        .find(|t| t.id == tid)
                        .map(|t| t.nodes.clone())
                        .unwrap_or_default(),
                    DeviceTarget::Master => session.project.master_nodes.clone(),
                };
                *state.chain_clipboard = Some(copied);
            }
            if let DeviceTarget::Track(tid) = target {
                if ui
                    .small_button("♪ Test")
                    .on_hover_text("Play a test note through this track's device chain")
                    .clicked()
                {
                    action = Some(DeviceAction::AuditionTrack(tid));
                }
                let is_frozen = session
                    .project
                    .tracks
                    .iter()
                    .find(|t| t.id == tid)
                    .is_some_and(|t| t.is_frozen);
                let frz_btn = egui::Button::new(
                    RichText::new(if is_frozen {
                        "❄ Unfreeze"
                    } else {
                        "❄ Freeze"
                    })
                    .small()
                    .color(if is_frozen { pal.on_accent } else { pal.text }),
                )
                .fill(if is_frozen {
                    pal.solo_cyan
                } else {
                    pal.surface
                });
                if ui
                    .add(frz_btn)
                    .on_hover_text(
                        "Freeze track DSP to audio buffer (saves CPU; channel strip stays live)",
                    )
                    .clicked()
                {
                    session.apply(Command::ToggleTrackFreeze { track_id: tid });
                }
            }
        });
    });

    // Snapshot nodes to render signal breadcrumb & rack cleanly
    let nodes = match target {
        DeviceTarget::Track(tid) => session
            .project
            .tracks
            .iter()
            .find(|t| t.id == tid)
            .map(|t| t.nodes.clone())
            .unwrap_or_default(),
        DeviceTarget::Master => session.project.master_nodes.clone(),
    };

    // Signal flow breadcrumb
    let active_sc = match target {
        DeviceTarget::Track(tid) => session
            .project
            .sidechain_routes
            .iter()
            .find(|r| r.dest_track_id == tid && r.enabled)
            .cloned(),
        DeviceTarget::Master => None,
    };
    let sc_source_name = active_sc.as_ref().and_then(|r| {
        session
            .project
            .tracks
            .iter()
            .find(|t| t.id == r.source_track_id)
            .map(|t| t.name.clone())
    });

    let flow = match target {
        DeviceTarget::Track(_) => {
            let mut parts = vec!["Sequencer".to_string()];
            for n in &nodes {
                parts.push(n.kind.clone());
            }
            parts.push("Mixer".to_string());
            parts.push("Master".to_string());
            parts.join("  →  ")
        }
        DeviceTarget::Master => {
            let mut parts = vec!["All Tracks".to_string()];
            for n in &nodes {
                parts.push(n.kind.clone());
            }
            parts.push("Output".to_string());
            parts.join("  →  ")
        }
    };
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(flow).small().color(pal.text_muted));
        if let Some(ref src_name) = sc_source_name {
            ui.label(
                RichText::new(format!("SC ← {src_name}"))
                    .small()
                    .strong()
                    .color(pal.solo_cyan),
            );
        }
    });

    // Track-level Sidechain Routing strip (backed by GraphRunner sidechain_routes)
    if let DeviceTarget::Track(tid) = target {
        let other_tracks: Vec<(u64, String)> = session
            .project
            .tracks
            .iter()
            .filter(|t| t.id != tid)
            .map(|t| (t.id, t.name.clone()))
            .collect();
        let cur_label = sc_source_name.as_deref().unwrap_or("Off");
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("SC:").small().color(pal.text_muted));
            egui::ComboBox::from_id_source("device_sc_source")
                .selected_text(cur_label)
                .width(120.0)
                .show_ui(ui, |ui| {
                    if ui.selectable_label(active_sc.is_none(), "Off").clicked() {
                        session.apply(Command::SetTrackSidechain {
                            dest_track_id: tid,
                            source_track_id: None,
                            threshold_db: -18.0,
                            ratio: 4.0,
                            release_ms: 120.0,
                            route_to_aux_input: false,
                        });
                    }
                    for (oid, oname) in &other_tracks {
                        let is_sel = active_sc.as_ref().is_some_and(|r| r.source_track_id == *oid);
                        if ui.selectable_label(is_sel, oname).clicked() {
                            let (thr, ratio, rel, aux) = active_sc
                                .as_ref()
                                .map(|r| {
                                    (r.threshold_db, r.ratio, r.release_ms, r.route_to_aux_input)
                                })
                                .unwrap_or((-18.0, 4.0, 120.0, false));
                            session.apply(Command::SetTrackSidechain {
                                dest_track_id: tid,
                                source_track_id: Some(*oid),
                                threshold_db: thr,
                                ratio,
                                release_ms: rel,
                                route_to_aux_input: aux,
                            });
                        }
                    }
                });

            if let Some(ref sc) = active_sc {
                let mut thr = sc.threshold_db;
                let mut ratio = sc.ratio;
                let mut rel = sc.release_ms;
                let aux = sc.route_to_aux_input;
                let src_id = sc.source_track_id;

                let mode_btn = egui::Button::new(
                    RichText::new(if aux { "Aux" } else { "Duck" })
                        .small()
                        .color(pal.on_accent),
                )
                .fill(if aux {
                    pal.mute_amber
                } else {
                    pal.solo_cyan
                });
                if ui
                    .add(mode_btn)
                    .on_hover_text(
                        "Duck: dynamic sidechain compression | Aux: route audio into external input (e.g. Vocoder)",
                    )
                    .clicked()
                {
                    session.apply(Command::SetTrackSidechain {
                        dest_track_id: tid,
                        source_track_id: Some(src_id),
                        threshold_db: thr,
                        ratio,
                        release_ms: rel,
                        route_to_aux_input: !aux,
                    });
                }

                if !aux {
                    let thr_resp = ui
                        .add(
                            egui::DragValue::new(&mut thr)
                                .range(-60.0..=0.0)
                                .speed(0.5)
                                .fixed_decimals(1)
                                .prefix("Thr ")
                                .suffix(" dB"),
                        )
                        .on_hover_text("Sidechain ducking threshold");
                    let ratio_resp = ui
                        .add(
                            egui::DragValue::new(&mut ratio)
                                .range(1.0..=20.0)
                                .speed(0.1)
                                .fixed_decimals(1)
                                .prefix("Ratio ")
                                .suffix(":1"),
                        )
                        .on_hover_text("Sidechain ducking ratio");
                    let rel_resp = ui
                        .add(
                            egui::DragValue::new(&mut rel)
                                .range(10.0..=1000.0)
                                .speed(2.0)
                                .fixed_decimals(0)
                                .prefix("Rel ")
                                .suffix(" ms"),
                        )
                        .on_hover_text("Sidechain ducking release time");
                    if thr_resp.changed() || ratio_resp.changed() || rel_resp.changed() {
                        session.apply(Command::SetTrackSidechain {
                            dest_track_id: tid,
                            source_track_id: Some(src_id),
                            threshold_db: thr,
                            ratio,
                            release_ms: rel,
                            route_to_aux_input: false,
                        });
                    }
                }
            }

            ui.separator();
            ui.label(RichText::new("MIDI:").small().color(pal.text_muted));
            let midi_ch_opt = session
                .project
                .tracks
                .iter()
                .find(|t| t.id == tid)
                .and_then(|t| t.midi_channel_filter);
            let midi_ch_label = match midi_ch_opt {
                None => "Omni".to_string(),
                Some(c) => format!("Ch {c}"),
            };
            egui::ComboBox::from_id_source("device_midi_channel")
                .selected_text(midi_ch_label)
                .width(64.0)
                .show_ui(ui, |ui| {
                    if ui.selectable_label(midi_ch_opt.is_none(), "Omni").clicked() {
                        session.apply(Command::SetTrackMidiChannel {
                            track_id: tid,
                            channel: None,
                        });
                    }
                    for ch in 1u8..=16 {
                        if ui
                            .selectable_label(midi_ch_opt == Some(ch), format!("Ch {ch}"))
                            .clicked()
                        {
                            session.apply(Command::SetTrackMidiChannel {
                                track_id: tid,
                                channel: Some(ch),
                            });
                        }
                    }
                });

            ui.separator();
            ui.label(RichText::new("Note:").small().color(pal.text_muted));
            let mut note_buf = session
                .project
                .tracks
                .iter()
                .find(|t| t.id == tid)
                .map(|t| t.comments.clone())
                .unwrap_or_default();
            if ui
                .add(
                    egui::TextEdit::singleline(&mut note_buf)
                        .hint_text("Track notes (shown on hover in sidebar)")
                        .desired_width(210.0),
                )
                .changed()
            {
                session.apply(Command::SetTrackComments {
                    track_id: tid,
                    comments: note_buf,
                });
            }
        });
    }

    // Optional collapsible device picker
    if *state.show_picker {
        ui.add_space(4.0);
        egui::Frame::none()
            .fill(pal.surface)
            .stroke(Stroke::new(1.0_f32, pal.border))
            .rounding(Rounding::same(8.0))
            .inner_margin(egui::Margin::same(10.0))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Search").small().color(pal.text_muted));
                    ui.add(
                        egui::TextEdit::singleline(state.search)
                            .hint_text("Filter all registered instruments & effects...")
                            .desired_width(240.0),
                    );
                    if !state.search.is_empty() && ui.button("Clear").clicked() {
                        state.search.clear();
                    }
                    ui.separator();
                    for &f in catalog::DeviceBrowserFilter::ALL {
                        if ui.selectable_label(*state.filter == f, f.label()).clicked() {
                            *state.filter = f;
                        }
                    }
                });

                let query = state.search.trim().to_ascii_lowercase();
                if query.is_empty() && *state.filter == catalog::DeviceBrowserFilter::All {
                    let chains = match target {
                        DeviceTarget::Track(_) => catalog::QUICK_TRACK_CHAINS,
                        DeviceTarget::Master => catalog::QUICK_MASTER_CHAINS,
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new("Starter Chains:")
                                .small()
                                .strong()
                                .color(pal.mute_amber),
                        );
                        for ch in chains {
                            if ui
                                .button(ch.label)
                                .on_hover_text(format!("Replace chain: {}", ch.kinds.join(" → ")))
                                .clicked()
                            {
                                session.apply(Command::ApplyDeviceChain {
                                    target,
                                    kinds: ch.kinds.iter().map(|s| s.to_string()).collect(),
                                });
                            }
                        }
                    });
                    if matches!(target, DeviceTarget::Track(_)) {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new("Instruments:")
                                    .small()
                                    .strong()
                                    .color(pal.accent),
                            );
                            for p in catalog::QUICK_INSTRUMENTS {
                                if ui.button(p.label).on_hover_text(p.kind).clicked() {
                                    session.apply(Command::AddDevice {
                                        target,
                                        kind: p.kind.to_string(),
                                    });
                                }
                            }
                        });
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new("Effects:")
                                .small()
                                .strong()
                                .color(pal.play_green),
                        );
                        for p in catalog::QUICK_EFFECTS {
                            if ui.button(p.label).on_hover_text(p.kind).clicked() {
                                session.apply(Command::AddDevice {
                                    target,
                                    kind: p.kind.to_string(),
                                });
                            }
                        }
                    });
                } else {
                    let matches: Vec<&'static str> = catalog::all_device_kinds()
                        .into_iter()
                        .filter(|k| {
                            state.filter.matches(k)
                                && (query.is_empty() || k.to_ascii_lowercase().contains(&query))
                        })
                        .take(40)
                        .collect();
                    if matches.is_empty() {
                        ui.label(RichText::new("No matching devices.").color(pal.text_muted));
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            for kind in matches {
                                if ui.button(kind).clicked() {
                                    session.apply(Command::AddDevice {
                                        target,
                                        kind: kind.to_string(),
                                    });
                                }
                            }
                        });
                    }
                }
            });
    }

    ui.separator();

    if nodes.is_empty() {
        ui.centered_and_justified(|ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(
                        "No devices yet — click + Add Device to insert a synth or effect.",
                    )
                    .color(pal.text_muted),
                );
                if ui.button("+ Add Device").clicked() {
                    *state.show_picker = true;
                }
            });
        });
        return action;
    }

    let len = nodes.len();
    egui::ScrollArea::horizontal()
        .id_source("device_chain_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                for (i, node) in nodes.iter().enumerate() {
                    if i > 0 {
                        ui.vertical_centered(|ui| {
                            ui.add_space(60.0);
                            ui.label(RichText::new("→").size(18.0).color(pal.text_muted));
                        });
                    }

                    let defaults = catalog::default_params_for_kind(&node.kind);
                    egui::Frame::none()
                        .fill(pal.card)
                        .stroke(Stroke::new(1.0_f32, pal.border))
                        .rounding(Rounding::same(8.0))
                        .inner_margin(egui::Margin::same(10.0))
                        .show(ui, |ui| {
                            ui.set_width(240.0);
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&node.kind).strong().color(pal.text),
                                    )
                                    .truncate(),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .small_button("×")
                                            .on_hover_text("Remove device")
                                            .clicked()
                                        {
                                            session.apply(Command::RemoveDevice {
                                                target,
                                                node_idx: i,
                                            });
                                        }
                                        if ui
                                            .small_button("⧉")
                                            .on_hover_text("Duplicate device")
                                            .clicked()
                                        {
                                            session.apply(Command::DuplicateDevice {
                                                target,
                                                node_idx: i,
                                            });
                                        }
                                        if ui
                                            .small_button("↺")
                                            .on_hover_text("Reset parameters to defaults")
                                            .clicked()
                                        {
                                            session.apply(Command::ResetDeviceParams {
                                                target,
                                                node_idx: i,
                                            });
                                        }
                                        if ui
                                            .add_enabled(
                                                i + 1 < len,
                                                egui::Button::new(">").small(),
                                            )
                                            .on_hover_text("Move right")
                                            .clicked()
                                        {
                                            session.apply(Command::MoveDevice {
                                                target,
                                                from_idx: i,
                                                to_idx: i + 1,
                                            });
                                        }
                                        if ui
                                            .add_enabled(i > 0, egui::Button::new("<").small())
                                            .on_hover_text("Move left")
                                            .clicked()
                                        {
                                            session.apply(Command::MoveDevice {
                                                target,
                                                from_idx: i,
                                                to_idx: i - 1,
                                            });
                                        }
                                    },
                                );
                            });
                            ui.separator();

                            let mut keys: Vec<String> = node.params.keys().cloned().collect();
                            keys.sort();
                            if keys.is_empty() {
                                ui.label(
                                    RichText::new("Using default DSP settings.")
                                        .small()
                                        .color(pal.text_muted),
                                );
                            }
                            for k in keys {
                                let Some(&val) = node.params.get(&k) else {
                                    continue;
                                };
                                let spec = catalog::param_spec(&k);
                                let min = spec.min.min(val);
                                let max = spec.max.max(val);
                                let default_val = defaults.get(&k).copied().unwrap_or(0.0);
                                let mut cur = val;
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(&k).small().color(pal.text_muted));
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui
                                                .small_button("×")
                                                .on_hover_text("Remove param")
                                                .clicked()
                                            {
                                                session.apply(Command::RemoveDeviceParam {
                                                    target,
                                                    node_idx: i,
                                                    param: k.clone(),
                                                });
                                            }
                                            if let DeviceTarget::Track(tid) = target {
                                                let existing_mod = session
                                                    .project
                                                    .modulation_links
                                                    .iter()
                                                    .find(|m| {
                                                        m.dest_track_id == tid
                                                            && m.dest_node_idx == Some(i)
                                                            && m.param_id == k
                                                    })
                                                    .cloned();
                                                let mod_label = if existing_mod.is_some() {
                                                    RichText::new("Mod*")
                                                        .small()
                                                        .strong()
                                                        .color(pal.solo_cyan)
                                                } else {
                                                    RichText::new("Mod")
                                                        .small()
                                                        .color(pal.text_muted)
                                                };
                                                let mod_sources: Vec<(u64, String)> = session
                                                    .project
                                                    .tracks
                                                    .iter()
                                                    .filter(|t| t.id != tid)
                                                    .map(|t| (t.id, t.name.clone()))
                                                    .collect();
                                                ui.menu_button(mod_label, |ui| {
                                                    use summoner_project::schema::ModulationLinkMode;
                                                    ui.set_min_width(176.0);
                                                    let src_name = existing_mod
                                                        .as_ref()
                                                        .and_then(|m| {
                                                            mod_sources
                                                                .iter()
                                                                .find(|(id, _)| {
                                                                    *id == m.source_track_id
                                                                })
                                                                .map(|(_, n)| n.as_str())
                                                        })
                                                        .unwrap_or("Off");
                                                    egui::ComboBox::from_id_source((
                                                        "dev_mod_src",
                                                        tid,
                                                        i,
                                                        &k,
                                                    ))
                                                    .selected_text(format!("Src: {src_name}"))
                                                    .width(150.0)
                                                    .show_ui(ui, |ui| {
                                                        if ui
                                                            .selectable_label(
                                                                existing_mod.is_none(),
                                                                "Off",
                                                            )
                                                            .clicked()
                                                        {
                                                            session.apply(
                                                                Command::SetParamModulation {
                                                                    dest_track_id: tid,
                                                                    dest_node_idx: i,
                                                                    param_id: k.clone(),
                                                                    source_track_id: None,
                                                                    min,
                                                                    max,
                                                                    depth: 1.0,
                                                                    inverted: false,
                                                                    mode: ModulationLinkMode::EnvelopeFollower,
                                                                },
                                                            );
                                                        }
                                                        for (sid, sname) in &mod_sources {
                                                            let is_sel = existing_mod
                                                                .as_ref()
                                                                .is_some_and(|m| {
                                                                    m.source_track_id == *sid
                                                                });
                                                            if ui
                                                                .selectable_label(is_sel, sname)
                                                                .clicked()
                                                            {
                                                                let (m_min, m_max, depth, inv, mode) =
                                                                    existing_mod
                                                                        .as_ref()
                                                                        .map(|m| {
                                                                            (
                                                                                m.min, m.max,
                                                                                m.depth,
                                                                                m.inverted, m.mode,
                                                                            )
                                                                        })
                                                                        .unwrap_or((
                                                                            min,
                                                                            max,
                                                                            1.0,
                                                                            false,
                                                                            ModulationLinkMode::EnvelopeFollower,
                                                                        ));
                                                                session.apply(
                                                                    Command::SetParamModulation {
                                                                        dest_track_id: tid,
                                                                        dest_node_idx: i,
                                                                        param_id: k.clone(),
                                                                        source_track_id: Some(*sid),
                                                                        min: m_min,
                                                                        max: m_max,
                                                                        depth,
                                                                        inverted: inv,
                                                                        mode,
                                                                    },
                                                                );
                                                            }
                                                        }
                                                    });

                                                    if let Some(ref ml) = existing_mod {
                                                        let mut m_min = ml.min;
                                                        let mut m_max = ml.max;
                                                        let mut depth = ml.depth;
                                                        let mut inv = ml.inverted;
                                                        let mut mode = ml.mode;
                                                        let mut changed = false;
                                                        ui.horizontal(|ui| {
                                                            for (m, lbl) in [
                                                                (
                                                                    ModulationLinkMode::EnvelopeFollower,
                                                                    "Env",
                                                                ),
                                                                (
                                                                    ModulationLinkMode::BipolarAudio,
                                                                    "LFO±",
                                                                ),
                                                                (
                                                                    ModulationLinkMode::UnipolarPositive,
                                                                    "LFO+",
                                                                ),
                                                            ] {
                                                                if ui
                                                                    .selectable_label(
                                                                        mode == m,
                                                                        lbl,
                                                                    )
                                                                    .clicked()
                                                                {
                                                                    mode = m;
                                                                    changed = true;
                                                                }
                                                            }
                                                        });
                                                        changed |= ui
                                                            .add(
                                                                egui::DragValue::new(&mut m_min)
                                                                    .speed(0.1)
                                                                    .prefix("Min "),
                                                            )
                                                            .changed();
                                                        changed |= ui
                                                            .add(
                                                                egui::DragValue::new(&mut m_max)
                                                                    .speed(0.1)
                                                                    .prefix("Max "),
                                                            )
                                                            .changed();
                                                        changed |= ui
                                                            .add(
                                                                egui::Slider::new(
                                                                    &mut depth,
                                                                    0.0..=2.0,
                                                                )
                                                                .text("Depth"),
                                                            )
                                                            .changed();
                                                        changed |= ui
                                                            .checkbox(&mut inv, "Invert")
                                                            .changed();
                                                        if changed {
                                                            session.apply(
                                                                Command::SetParamModulation {
                                                                    dest_track_id: tid,
                                                                    dest_node_idx: i,
                                                                    param_id: k.clone(),
                                                                    source_track_id: Some(
                                                                        ml.source_track_id,
                                                                    ),
                                                                    min: m_min,
                                                                    max: m_max,
                                                                    depth,
                                                                    inverted: inv,
                                                                    mode,
                                                                },
                                                            );
                                                        }
                                                    }
                                                });
                                                if ui
                                                    .small_button("⚡")
                                                    .on_hover_text(
                                                        "Automate parameter in Sequencer",
                                                    )
                                                    .clicked()
                                                {
                                                    action = Some(DeviceAction::AutomateParam {
                                                        track_id: tid,
                                                        node_idx: i,
                                                        param_id: k.clone(),
                                                    });
                                                }
                                            }
                                        },
                                    );
                                });
                                let slider = egui::Slider::new(&mut cur, min..=max)
                                    .logarithmic(spec.logarithmic && min > 0.0)
                                    .suffix(spec.unit);
                                let resp = ui
                                    .add(slider)
                                    .on_hover_text("Double-click to reset to default");
                                if resp.double_clicked() {
                                    session.apply(Command::SetDeviceParam {
                                        target,
                                        node_idx: i,
                                        param: k,
                                        value: default_val,
                                    });
                                } else if resp.changed() {
                                    session.apply(Command::SetDeviceParam {
                                        target,
                                        node_idx: i,
                                        param: k,
                                        value: cur,
                                    });
                                }
                            }

                            ui.separator();
                            let buf = state.new_param_names.entry(i).or_default();
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::TextEdit::singleline(buf)
                                        .hint_text("param name")
                                        .desired_width(116.0),
                                );
                                if ui.button("+").on_hover_text("Add typed param").clicked()
                                    && !buf.trim().is_empty()
                                {
                                    let p_name = buf.trim().to_string();
                                    let spec = catalog::param_spec(&p_name);
                                    let init = if spec.min >= 0.0 {
                                        (spec.min + spec.max) * 0.25
                                    } else {
                                        0.0
                                    };
                                    session.apply(Command::SetDeviceParam {
                                        target,
                                        node_idx: i,
                                        param: p_name,
                                        value: init,
                                    });
                                    buf.clear();
                                }
                                ui.menu_button("▾", |ui| {
                                    for &pname in catalog::known_params_for_kind(&node.kind) {
                                        if node.params.contains_key(pname) {
                                            continue;
                                        }
                                        if ui.button(pname).clicked() {
                                            let spec = catalog::param_spec(pname);
                                            let init = if spec.min >= 0.0 {
                                                (spec.min + spec.max) * 0.25
                                            } else {
                                                0.0
                                            };
                                            session.apply(Command::SetDeviceParam {
                                                target,
                                                node_idx: i,
                                                param: pname.to_string(),
                                                value: init,
                                            });
                                            ui.close_menu();
                                        }
                                    }
                                });
                            });
                        });
                }
            });
        });
    action
}

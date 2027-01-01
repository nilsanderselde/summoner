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
    pub midi_learn_target: &'a mut Option<crate::device_mod::MidiLearnTarget>,
}

/// Cross-view actions emitted by the Devices view.
pub enum DeviceAction {
    AutomateParam {
        target: DeviceTarget,
        node_idx: usize,
        param_id: String,
    },
    AutomateMacro(String),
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
                .selectable_label(
                    active,
                    RichText::new(format!("Track: {tname}"))
                        .strong()
                        .color(pal.text),
                )
                .clicked()
            {
                *state.target_master = false;
            }
        }
        if ui
            .selectable_label(
                *state.target_master || state.selected_track_id.is_none(),
                RichText::new("Master Bus").strong().color(pal.text),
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
                let tuning_label = catalog::active_track_tuning_label(
                    track.tuning_edo,
                    track.tuning_scl_path.as_deref(),
                    session.project.tuning_file.as_deref(),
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
                        ui.separator();
                        if ui.button("Load Track .scl...").clicked() {
                            if let Some(p) = crate::file_dialog::open_scl_file() {
                                session.apply(Command::SetTrackTuningPreset {
                                    track_id: tid,
                                    edo: None,
                                    scl_path: Some(p.to_string_lossy().to_string()),
                                    root_hz: track.tuning_root_hz,
                                });
                            }
                            ui.close_menu();
                        }
                        if ui.button("Load Project .scl...").clicked() {
                            if let Some(p) = crate::file_dialog::open_scl_file() {
                                session.apply(Command::SetProjectTuningFile(Some(
                                    p.to_string_lossy().to_string(),
                                )));
                            }
                            ui.close_menu();
                        }
                        if session.project.tuning_file.is_some()
                            && ui.button("Clear Project .scl").clicked()
                        {
                            session.apply(Command::SetProjectTuningFile(None));
                            ui.close_menu();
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

                let mut fine = track.fine_tune_cents;
                let fine_resp = ui
                    .add(
                        egui::DragValue::new(&mut fine)
                            .range(-100.0..=100.0)
                            .speed(0.5)
                            .suffix(" c")
                            .fixed_decimals(1),
                    )
                    .on_hover_text("Track fine tune in cents (double-click to reset)");
                if fine_resp.double_clicked() {
                    session.apply(Command::SetTrackFineTuneCents {
                        track_id: tid,
                        cents: 0.0,
                    });
                } else if fine_resp.changed() {
                    session.apply(Command::SetTrackFineTuneCents {
                        track_id: tid,
                        cents: fine,
                    });
                }
            }
        }
    });

    // Snapshot nodes early for A/B compare & Preset Browser header buttons
    let header_nodes = match target {
        DeviceTarget::Track(tid) => session
            .project
            .tracks
            .iter()
            .find(|t| t.id == tid)
            .map(|t| t.nodes.clone())
            .unwrap_or_default(),
        DeviceTarget::Master => session.project.master_nodes.clone(),
    };
    let mut show_preset_browser = false;

    // Row 2 of header: Add Device + chain actions (never overlaps Row 1)
    ui.horizontal_wrapped(|ui| {
        let label = if *state.show_picker {
            "Close Picker"
        } else {
            "+ Add Device"
        };
        let btn =
            egui::Button::new(RichText::new(label).strong().color(pal.on_accent)).fill(pal.accent);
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
            .small_button("Load Preset")
            .on_hover_text("Append a saved device preset (.toml)")
            .clicked()
        {
            if let Some(path) = crate::file_dialog::open_preset_toml() {
                if let Ok(preset) = summoner_project::preset::DevicePreset::load_preset(&path) {
                    session.apply(Command::InsertDeviceNode {
                        target,
                        node: summoner_project::schema::NodeConfig {
                            kind: preset.device_kind,
                            params: preset.params,
                            plugin_state: None,
                        },
                    });
                }
            }
        }
        show_preset_browser =
            crate::preset_browser::draw_ab_and_browser_buttons(ui, session, target, &header_nodes);
        crate::plugin_ui::show_header_plugin_menu(ui, session, target);
        crate::node_graph_ui::show_package_menu(ui, session, target);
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
                .small_button("Test")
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
                RichText::new(if is_frozen { "Unfreeze" } else { "Freeze" })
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
            if has_nodes {
                let pg_id = egui::Id::new(("dev_show_patch_graph", tid));
                let has_cables = session
                    .project
                    .tracks
                    .iter()
                    .find(|t| t.id == tid)
                    .is_some_and(|t| !t.connections.is_empty());
                let mut pg_open = ui.data(|d| d.get_temp::<bool>(pg_id)).unwrap_or(has_cables);
                let pg_btn =
                    egui::Button::new(RichText::new("Patch Graph").small().color(if pg_open {
                        pal.on_accent
                    } else {
                        pal.text
                    }))
                    .fill(if pg_open { pal.accent } else { pal.surface });
                if ui
                    .add(pg_btn)
                    .on_hover_text("Toggle visual modular patch-cable DAG editor")
                    .clicked()
                {
                    pg_open = !pg_open;
                    ui.data_mut(|d| d.insert_temp(pg_id, pg_open));
                }
            }
        }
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

    if show_preset_browser {
        ui.add_space(4.0);
        if let Some(a) =
            crate::preset_browser::draw_preset_browser_drawer(ui, session, target, &nodes)
        {
            action = Some(a);
        }
        ui.add_space(4.0);
    }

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
            parts.join("  >  ")
        }
        DeviceTarget::Master => {
            let mut parts = vec!["All Tracks".to_string()];
            for n in &nodes {
                parts.push(n.kind.clone());
            }
            parts.push("Output".to_string());
            parts.join("  >  ")
        }
    };
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(flow).small().color(pal.text_muted));
        if let Some(ref src_name) = sc_source_name {
            ui.label(
                RichText::new(format!("SC < {src_name}"))
                    .small()
                    .strong()
                    .color(pal.solo_cyan),
            );
        }
        if let DeviceTarget::Track(tid) = target {
            if let Some(preset_uri) = session
                .project
                .tracks
                .iter()
                .find(|t| t.id == tid)
                .and_then(|t| t.instrument_preset.clone())
            {
                let leaf = preset_uri.rsplit('/').next().unwrap_or(preset_uri.as_str());
                if ui
                    .small_button(format!("Preset: {leaf} ×"))
                    .on_hover_text(format!(
                        "Track instrument preset: {preset_uri} (click to clear)"
                    ))
                    .clicked()
                {
                    session.apply(Command::SetTrackInstrumentPreset {
                        track_id: tid,
                        preset_uri: None,
                    });
                }
            }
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

                let sc_aud = session
                    .project
                    .tracks
                    .iter()
                    .find(|t| t.id == tid)
                    .is_some_and(|t| t.sidechain_audition);
                let listen_btn = egui::Button::new(
                    RichText::new("Listen")
                        .small()
                        .color(if sc_aud { pal.on_accent } else { pal.text }),
                )
                .fill(if sc_aud { pal.solo_cyan } else { pal.surface });
                if ui
                    .add(listen_btn)
                    .on_hover_text("Audition the incoming sidechain key signal")
                    .clicked()
                {
                    session.apply(Command::ToggleTrackSidechainAudition { track_id: tid });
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
            let (cur_split, cur_layers) = session
                .project
                .tracks
                .iter()
                .find(|t| t.id == tid)
                .map(|t| (t.split_key, t.layer_target_ids.clone()))
                .unwrap_or((None, Vec::new()));
            let sl_lbl = match (cur_split, cur_layers.len()) {
                (Some(sk), n) if n > 0 => {
                    format!("Split {}->{n}", catalog::midi_note_name(sk as f64))
                }
                (Some(sk), _) => format!("Split {}", catalog::midi_note_name(sk as f64)),
                (None, n) if n > 0 => format!("Layer ({n})"),
                _ => "Split/Layer".to_string(),
            };
            ui.menu_button(RichText::new(sl_lbl).small(), |ui| {
                ui.label(RichText::new("Keyboard Split Key").small().strong());
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(cur_split.is_none(), "Off")
                        .clicked()
                    {
                        session.apply(Command::SetTrackSplitAndLayers {
                            track_id: tid,
                            split_key: None,
                            layer_target_ids: cur_layers.clone(),
                        });
                    }
                    for (k, lbl) in [(36u8, "C2"), (48, "C3"), (60, "C4"), (72, "C5")] {
                        if ui.selectable_label(cur_split == Some(k), lbl).clicked() {
                            session.apply(Command::SetTrackSplitAndLayers {
                                track_id: tid,
                                split_key: Some(k),
                                layer_target_ids: cur_layers.clone(),
                            });
                        }
                    }
                });
                if let Some(sk) = cur_split {
                    let mut sk_val = sk;
                    if ui
                        .add(
                            egui::DragValue::new(&mut sk_val)
                                .range(0..=127)
                                .prefix("Note "),
                        )
                        .on_hover_text("Notes below play here; notes >= split route to layer targets")
                        .changed()
                    {
                        session.apply(Command::SetTrackSplitAndLayers {
                            track_id: tid,
                            split_key: Some(sk_val),
                            layer_target_ids: cur_layers.clone(),
                        });
                    }
                }
                ui.separator();
                ui.label(RichText::new("Layer / Upper-Zone Targets").small().strong());
                let playable_targets: Vec<(u64, String)> = session
                    .project
                    .tracks
                    .iter()
                    .filter(|t| {
                        t.id != tid
                            && !t.is_vca
                            && !t.is_return_track
                            && !t.is_folder_track
                            && !t.is_bus_track
                    })
                    .map(|t| (t.id, t.name.clone()))
                    .collect();
                for (oid, oname) in playable_targets {
                    let mut checked = cur_layers.contains(&oid);
                    if ui.checkbox(&mut checked, oname).changed() {
                        let mut next_layers = cur_layers.clone();
                        if checked {
                            if !next_layers.contains(&oid) {
                                next_layers.push(oid);
                            }
                        } else {
                            next_layers.retain(|&id| id != oid);
                        }
                        session.apply(Command::SetTrackSplitAndLayers {
                            track_id: tid,
                            split_key: cur_split,
                            layer_target_ids: next_layers,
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
                        .hint_text("Track notes (sidebar tooltip)")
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

    if let Some(mname) =
        crate::device_mod::show_macros_bar(ui, session, pal, state.midi_learn_target)
    {
        action = Some(DeviceAction::AutomateMacro(mname));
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
                                .on_hover_text(format!("Replace chain: {}", ch.kinds.join(" > ")))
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

    if let DeviceTarget::Track(tid) = target {
        if !nodes.is_empty() {
            let pg_id = egui::Id::new(("dev_show_patch_graph", tid));
            let has_cables = session
                .project
                .tracks
                .iter()
                .find(|t| t.id == tid)
                .is_some_and(|t| !t.connections.is_empty());
            let pg_open = ui.data(|d| d.get_temp::<bool>(pg_id)).unwrap_or(has_cables);
            if pg_open {
                crate::node_graph_ui::show_patch_graph(ui, session, tid, &pal);
                ui.add_space(6.0);
            }
        }
    }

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
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                for (i, node) in nodes.iter().enumerate() {
                    if i > 0 {
                        ui.vertical(|ui| {
                            ui.add_space(90.0);
                            ui.label(RichText::new(">").size(18.0).color(pal.text_muted));
                        });
                    }

                    let defaults = catalog::default_params_for_kind(&node.kind);
                    let card_accent = device_accent_color(&node.kind, &pal);
                    let card_resp = egui::Frame::none()
                        .fill(pal.card)
                        .stroke(Stroke::new(1.0_f32, pal.border))
                        .rounding(Rounding::same(8.0))
                        .inner_margin(egui::Margin::same(10.0))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(246.0);
                                // Brushed hardware faceplate accent strip
                                let (strip_rect, _) = ui.allocate_exact_size(
                                    egui::vec2(246.0, 3.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().rect_filled(
                                    strip_rect,
                                    Rounding::same(1.5),
                                    card_accent,
                                );
                                ui.add_space(4.0);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&node.kind).strong().color(pal.text),
                                    )
                                    .truncate(),
                                );
                                ui.add_space(2.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 3.0;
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
                                    if ui
                                        .add_enabled(i + 1 < len, egui::Button::new(">").small())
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
                                        .small_button("Save")
                                        .on_hover_text("Save device preset (.toml)")
                                        .clicked()
                                    {
                                        let def_name = format!("{}.preset.toml", node.kind);
                                        if let Some(path) =
                                            crate::file_dialog::save_preset_toml(&def_name)
                                        {
                                            let mut preset =
                                                summoner_project::preset::DevicePreset::new(
                                                    &node.kind, &node.kind,
                                                );
                                            preset.params = node.params.clone();
                                            let _ = preset.save_preset(&path);
                                        }
                                    }
                                    let mut_resp = ui.small_button("Mut").on_hover_text(
                                    "Click: mutate patch (35%) • Right-click: full random patch",
                                );
                                    if mut_resp.clicked() || mut_resp.secondary_clicked() {
                                        let seed_id = egui::Id::new(("dev_mut_seed", i));
                                        let seed = ui
                                            .data_mut(|d| d.get_temp::<u64>(seed_id))
                                            .unwrap_or(1)
                                            .wrapping_add(1);
                                        ui.data_mut(|d| d.insert_temp(seed_id, seed));
                                        session.apply(Command::RandomizeDeviceParams {
                                            target,
                                            node_idx: i,
                                            amount: if mut_resp.secondary_clicked() {
                                                1.0
                                            } else {
                                                0.35
                                            },
                                            seed,
                                        });
                                    }
                                    if ui
                                        .small_button("Rst")
                                        .on_hover_text("Reset parameters to defaults")
                                        .clicked()
                                    {
                                        session.apply(Command::ResetDeviceParams {
                                            target,
                                            node_idx: i,
                                        });
                                    }
                                    if ui
                                        .small_button("Dup")
                                        .on_hover_text("Duplicate device")
                                        .clicked()
                                    {
                                        session.apply(Command::DuplicateDevice {
                                            target,
                                            node_idx: i,
                                        });
                                    }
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
                                });
                                crate::plugin_ui::show_plugin_card_row(
                                    ui, session, target, i, node, &pal,
                                );
                                if catalog::device_supports_sample_bank(&node.kind) {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        let is_ir = node.kind == "ConvolutionReverb";
                                        let default_lbl = if is_ir {
                                            "Built-in Hall IR"
                                        } else {
                                            "Built-in Bank"
                                        };
                                        let hover_lbl = if is_ir {
                                            "Load impulse response (.wav / .flac / .ogg / .mp3)"
                                        } else {
                                            "Load .sfz / .sf2 / .wav / .flac bank"
                                        };
                                        let clear_lbl = if is_ir {
                                            "Revert to built-in hall IR"
                                        } else {
                                            "Revert to built-in sample bank"
                                        };
                                        let bank_label = node
                                            .plugin_state
                                            .as_ref()
                                            .and_then(|ps| {
                                                std::path::Path::new(&ps.plugin_path)
                                                    .file_name()
                                                    .and_then(|n| n.to_str())
                                            })
                                            .unwrap_or(default_lbl);
                                        ui.label(
                                            RichText::new(bank_label).small().color(pal.text_muted),
                                        );
                                        if ui
                                            .small_button("Load...")
                                            .on_hover_text(hover_lbl)
                                            .clicked()
                                        {
                                            if let Some(path) =
                                                crate::file_dialog::open_sampler_bank_file()
                                            {
                                                session.apply(Command::SetDeviceSamplePath {
                                                    target,
                                                    node_idx: i,
                                                    path: Some(path.to_string_lossy().to_string()),
                                                });
                                            }
                                        }
                                        if node.plugin_state.is_some()
                                            && ui
                                                .small_button("x")
                                                .on_hover_text(clear_lbl)
                                                .clicked()
                                        {
                                            session.apply(Command::SetDeviceSamplePath {
                                                target,
                                                node_idx: i,
                                                path: None,
                                            });
                                        }
                                    });
                                }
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
                                egui::Grid::new(("device_knobs_grid", i))
                                    .num_columns(3)
                                    .spacing([8.0, 8.0])
                                    .show(ui, |ui| {
                                        for (ki, k) in keys.into_iter().enumerate() {
                                            let Some(&val) = node.params.get(&k) else {
                                                continue;
                                            };
                                            let spec = catalog::param_spec(&k);
                                            let min = spec.min.min(val);
                                            let max = spec.max.max(val);
                                            let default_val =
                                                defaults.get(&k).copied().unwrap_or(0.0);
                                            let bipolar = min < 0.0 && max > 0.0;
                                            let mut cur = val;
                                            ui.vertical_centered(|ui| {
                                                ui.set_width(72.0);
                                                let (changed, reset) = crate::knob::rotary_knob(
                                                    ui,
                                                    ui.id().with(("dev_knob", i, &k)),
                                                    &mut cur,
                                                    &crate::knob::KnobSpec {
                                                        label: &k,
                                                        unit: spec.unit,
                                                        min,
                                                        max,
                                                        default: default_val,
                                                        logarithmic: spec.logarithmic && min > 0.0,
                                                        bipolar,
                                                        accent: pal.accent,
                                                        diameter: 42.0,
                                                    },
                                                );
                                                if reset {
                                                    session.apply(Command::SetDeviceParam {
                                                        target,
                                                        node_idx: i,
                                                        param: k.clone(),
                                                        value: default_val,
                                                    });
                                                } else if changed {
                                                    session.apply(Command::SetDeviceParam {
                                                        target,
                                                        node_idx: i,
                                                        param: k.clone(),
                                                        value: cur,
                                                    });
                                                }
                                                ui.horizontal(|ui| {
                                                    if let DeviceTarget::Track(tid) = target {
                                                        crate::device_mod::show_param_mod_menu(
                                                            ui,
                                                            session,
                                                            pal,
                                                            tid,
                                                            i,
                                                            &k,
                                                            min,
                                                            max,
                                                            state.midi_learn_target,
                                                        );
                                                    }
                                                    if ui
                                                        .small_button("A")
                                                        .on_hover_text(
                                                            "Automate parameter in Sequencer",
                                                        )
                                                        .clicked()
                                                    {
                                                        action =
                                                            Some(DeviceAction::AutomateParam {
                                                                target,
                                                                node_idx: i,
                                                                param_id: k.clone(),
                                                            });
                                                    }
                                                    if ui
                                                        .small_button("×")
                                                        .on_hover_text("Remove param")
                                                        .clicked()
                                                    {
                                                        session.apply(Command::RemoveDeviceParam {
                                                            target,
                                                            node_idx: i,
                                                            param: k,
                                                        });
                                                    }
                                                });
                                            });
                                            if (ki + 1) % 3 == 0 {
                                                ui.end_row();
                                            }
                                        }
                                    });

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
                                    ui.menu_button("v", |ui| {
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
                        });
                    // Subtle rack-mount corner screw dots on the hardware faceplate
                    let cr = card_resp.response.rect;
                    let screw_col = egui::Color32::from_rgba_unmultiplied(255, 255, 255, 28);
                    let screw_core = egui::Color32::from_rgba_unmultiplied(0, 0, 0, 80);
                    for pt in [
                        egui::Pos2::new(cr.left() + 6.0, cr.top() + 6.0),
                        egui::Pos2::new(cr.right() - 6.0, cr.top() + 6.0),
                        egui::Pos2::new(cr.left() + 6.0, cr.bottom() - 6.0),
                        egui::Pos2::new(cr.right() - 6.0, cr.bottom() - 6.0),
                    ] {
                        ui.painter().circle_filled(pt, 2.2, screw_col);
                        ui.painter().circle_filled(pt, 1.0, screw_core);
                    }
                }
            });
        });
    action
}

fn device_accent_color(kind: &str, pal: &theme::Palette) -> egui::Color32 {
    let k = kind.to_ascii_lowercase();
    if k.contains("synth")
        || k.contains("drum")
        || k.contains("kick")
        || k.contains("snare")
        || k.contains("hat")
        || k.contains("bass")
        || k.contains("sampler")
        || k.contains("osc")
        || k.contains("piano")
    {
        pal.accent
    } else if k.contains("filter") || k.contains("eq") || k.contains("formant") {
        pal.play_green
    } else if k.contains("comp")
        || k.contains("limit")
        || k.contains("sat")
        || k.contains("dist")
        || k.contains("clip")
        || k.contains("drive")
        || k.contains("gate")
    {
        pal.mute_amber
    } else if k.contains("delay")
        || k.contains("reverb")
        || k.contains("chorus")
        || k.contains("phaser")
        || k.contains("flanger")
    {
        egui::Color32::from_rgb(167, 139, 250)
    } else {
        pal.solo_cyan
    }
}

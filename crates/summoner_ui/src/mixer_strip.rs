// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Individual Mixer channel strip, Master strip, and vertical stereo meter widgets.

use crate::command::Command;
use crate::mixer::MixerAction;
use crate::session::Session;
use crate::theme;
use egui::{Color32, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui};

pub struct ChannelStripCtx<'a> {
    pub return_tracks: &'a [(u64, String)],
    pub bus_names: &'a [String],
    pub folders: &'a [(u64, String)],
    pub folder_collapsed: Option<bool>,
    pub child_count: usize,
    pub color: Color32,
    pub selected: bool,
    pub silenced: bool,
    pub peaks: (f32, f32),
    pub height: f32,
    pub midi_learn_target: &'a mut Option<crate::device_mod::MidiLearnTarget>,
}

pub fn draw_channel_strip(
    ui: &mut Ui,
    session: &mut Session,
    track: &summoner_project::schema::TrackConfig,
    ctx: ChannelStripCtx<'_>,
) -> Option<MixerAction> {
    let ChannelStripCtx {
        return_tracks,
        bus_names,
        folders,
        folder_collapsed,
        child_count,
        color,
        selected,
        silenced,
        peaks,
        height,
        midi_learn_target,
    } = ctx;
    let pal = theme::palette(ui.ctx());
    let mut action = None;
    egui::Frame::none()
        .fill(pal.panel)
        .stroke(Stroke::new(
            if selected { 1.5_f32 } else { 1.0_f32 },
            if selected { color } else { pal.border },
        ))
        .rounding(Rounding::same(8.0))
        .inner_margin(egui::Margin::symmetric(8.0, 8.0))
        .show(ui, |ui| {
            ui.set_width(134.0);
            ui.set_min_height(height - 24.0);

            ui.vertical_centered(|ui| {
                let (bar_rect, _) = ui.allocate_exact_size(egui::vec2(108.0, 5.0), Sense::hover());
                ui.painter()
                    .rect_filled(bar_rect, Rounding::same(2.0), color);

                let name_color = if silenced { pal.text_muted } else { pal.text };
                let mut strip_label = if track.is_frozen {
                    format!("[F] {}", track.name)
                } else if track.is_folder_track {
                    format!("{} [FLD]", track.name)
                } else if track.is_vca {
                    format!("{} [VCA{}]", track.name, track.vca_group.unwrap_or(1))
                } else if track.is_bus_track {
                    format!("{} [BUS]", track.name)
                } else if track.is_return_track {
                    format!("{} [RET]", track.name)
                } else {
                    track.name.clone()
                };
                if !track.is_vca {
                    if let Some(vg) = track.vca_group {
                        strip_label.push_str(&format!(" [V{vg}]"));
                    }
                }
                if let Some(mg) = track.mute_group {
                    strip_label.push_str(&format!(" [G{mg}]"));
                }
                if track.input_monitoring {
                    strip_label.push_str(" [IN]");
                }
                let name_btn = ui.add(
                    egui::Label::new(RichText::new(strip_label).strong().color(name_color))
                        .truncate()
                        .sense(Sense::click()),
                );
                if name_btn.double_clicked() {
                    action = Some(MixerAction::OpenTrackDevices(track.id));
                } else if name_btn.clicked() {
                    action = Some(MixerAction::SelectTrack(track.id));
                }
                if let Some(is_collapsed) = folder_collapsed {
                    let toggle_lbl = if is_collapsed {
                        format!("> {child_count} trk")
                    } else {
                        format!("v {child_count} trk")
                    };
                    if ui
                        .small_button(toggle_lbl)
                        .on_hover_text("Collapse or expand folder children")
                        .clicked()
                    {
                        action = Some(MixerAction::ToggleFolderCollapse(track.id));
                    }
                }

                let fx_label = if track.nodes.is_empty() {
                    "No FX".to_string()
                } else {
                    format!("{} FX", track.nodes.len())
                };
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new(fx_label).small())
                                .min_size(egui::vec2(48.0, 20.0)),
                        )
                        .on_hover_text("Open Devices for this track")
                        .clicked()
                    {
                        action = Some(MixerAction::OpenTrackDevices(track.id));
                    }
                    let has_auto = session
                        .project
                        .automation_lanes
                        .iter()
                        .any(|l| l.track_id == track.id && !l.events.is_empty());
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Auto").small().color(if has_auto {
                                pal.on_accent
                            } else {
                                pal.text
                            }))
                            .fill(if has_auto { pal.accent } else { pal.surface })
                            .min_size(egui::vec2(40.0, 20.0)),
                        )
                        .on_hover_text("Automate volume fade / curve")
                        .clicked()
                    {
                        action = Some(MixerAction::AutomateTrackVolume(track.id));
                    }
                });

                ui.add_space(6.0);

                // Skeuomorphic rotary Pan pot
                let mut pan = track.pan;
                let (pan_changed, pan_reset) = crate::knob::rotary_knob(
                    ui,
                    ui.id().with(("mixer_pan_knob", track.id)),
                    &mut pan,
                    &crate::knob::KnobSpec {
                        label: "Pan",
                        unit: "pan",
                        min: -1.0,
                        max: 1.0,
                        default: 0.0,
                        logarithmic: false,
                        bipolar: true,
                        accent: color,
                        diameter: 32.0,
                    },
                );
                if pan_reset {
                    session.apply(Command::SetTrackPan {
                        track_id: track.id,
                        pan: 0.0,
                    });
                } else if pan_changed {
                    session.apply(Command::SetTrackPan {
                        track_id: track.id,
                        pan,
                    });
                }

                // Stereo width rotary pot + phase flip & DC block buttons
                ui.horizontal(|ui| {
                    let mut width = track.stereo_width;
                    let (w_changed, w_reset) = crate::knob::rotary_knob(
                        ui,
                        ui.id().with(("mixer_width_knob", track.id)),
                        &mut width,
                        &crate::knob::KnobSpec {
                            min: 0.0,
                            max: 2.0,
                            default: 1.0,
                            bipolar: false,
                            logarithmic: false,
                            diameter: 24.0,
                            accent: pal.accent,
                            label: "Wid",
                            unit: "",
                        },
                    );
                    if w_reset {
                        session.apply(Command::SetTrackStereoWidth {
                            track_id: track.id,
                            width: 1.0,
                        });
                    } else if w_changed {
                        session.apply(Command::SetTrackStereoWidth {
                            track_id: track.id,
                            width,
                        });
                    }

                    let phase_btn =
                        egui::Button::new(RichText::new("Ph").small().color(if track.phase_flip {
                            pal.on_accent
                        } else {
                            pal.text_muted
                        }))
                        .fill(if track.phase_flip {
                            pal.mute_amber
                        } else {
                            pal.surface
                        })
                        .min_size(egui::vec2(22.0, 18.0));
                    if ui
                        .add(phase_btn)
                        .on_hover_text("Invert track polarity (phase flip)")
                        .clicked()
                    {
                        session.apply(Command::ToggleTrackPhaseFlip { track_id: track.id });
                    }

                    let dc_btn =
                        egui::Button::new(RichText::new("DC").small().color(if track.dc_block {
                            pal.on_accent
                        } else {
                            pal.text_muted
                        }))
                        .fill(if track.dc_block {
                            pal.mute_amber
                        } else {
                            pal.surface
                        })
                        .min_size(egui::vec2(24.0, 18.0));
                    if ui
                        .add(dc_btn)
                        .on_hover_text("DC blocker high-pass (~5 Hz)")
                        .clicked()
                    {
                        session.apply(Command::ToggleTrackDcBlock { track_id: track.id });
                    }
                });

                // Low-cut (HPF) & High-cut (LPF) rotary console filter pots
                ui.horizontal(|ui| {
                    let grid_w = 64.0 * 2.0 + 4.0;
                    let pad = ((ui.available_width() - grid_w) * 0.5).max(0.0);
                    if pad > 0.0 {
                        ui.add_space(pad);
                    }
                    egui::Grid::new(("mixer_filters_grid", track.id))
                        .num_columns(2)
                        .min_col_width(64.0)
                        .spacing([4.0, 2.0])
                        .show(ui, |ui| {
                            let mut lc = track.low_cut_hz.unwrap_or(20.0);
                            let mut lc_changed = false;
                            let mut lc_reset = false;
                            ui.allocate_ui_with_layout(
                                egui::vec2(64.0, 0.0),
                                egui::Layout::top_down(egui::Align::Center),
                                |ui| {
                                    ui.set_width(64.0);
                                    (lc_changed, lc_reset) = crate::knob::rotary_knob(
                                        ui,
                                        ui.id().with(("mixer_hpf_knob", track.id)),
                                        &mut lc,
                                        &crate::knob::KnobSpec {
                                            min: 20.0,
                                            max: 2000.0,
                                            default: 20.0,
                                            bipolar: false,
                                            logarithmic: true,
                                            diameter: 24.0,
                                            accent: if track.low_cut_hz.is_some() {
                                                pal.play_green
                                            } else {
                                                pal.text_muted
                                            },
                                            label: "HPF",
                                            unit: "Hz",
                                        },
                                    );
                                },
                            );
                            if lc_reset {
                                session.apply(Command::SetTrackFilters {
                                    track_id: track.id,
                                    low_cut_hz: None,
                                    high_cut_hz: track.high_cut_hz,
                                });
                            } else if lc_changed {
                                session.apply(Command::SetTrackFilters {
                                    track_id: track.id,
                                    low_cut_hz: if lc <= 21.0 { None } else { Some(lc) },
                                    high_cut_hz: track.high_cut_hz,
                                });
                            }

                            let mut hc = track.high_cut_hz.unwrap_or(20_000.0);
                            let mut hc_changed = false;
                            let mut hc_reset = false;
                            ui.allocate_ui_with_layout(
                                egui::vec2(64.0, 0.0),
                                egui::Layout::top_down(egui::Align::Center),
                                |ui| {
                                    ui.set_width(64.0);
                                    (hc_changed, hc_reset) = crate::knob::rotary_knob(
                                        ui,
                                        ui.id().with(("mixer_lpf_knob", track.id)),
                                        &mut hc,
                                        &crate::knob::KnobSpec {
                                            min: 500.0,
                                            max: 20_000.0,
                                            default: 20_000.0,
                                            bipolar: false,
                                            logarithmic: true,
                                            diameter: 24.0,
                                            accent: if track.high_cut_hz.is_some() {
                                                pal.play_green
                                            } else {
                                                pal.text_muted
                                            },
                                            label: "LPF",
                                            unit: "Hz",
                                        },
                                    );
                                },
                            );
                            if hc_reset {
                                session.apply(Command::SetTrackFilters {
                                    track_id: track.id,
                                    low_cut_hz: track.low_cut_hz,
                                    high_cut_hz: None,
                                });
                            } else if hc_changed {
                                session.apply(Command::SetTrackFilters {
                                    track_id: track.id,
                                    low_cut_hz: track.low_cut_hz,
                                    high_cut_hz: if hc >= 19_900.0 { None } else { Some(hc) },
                                });
                            }
                            ui.end_row();
                        });
                });

                // Gain staging trim (In/Out dB) & stereo Pan Law popover
                let trim_modified = track.input_gain_db.abs() > 0.05
                    || track.output_gain_db.abs() > 0.05
                    || track.pan_law != summoner_core::panner::PanLaw::default()
                    || track.mute_group.is_some()
                    || (!track.is_vca && track.vca_group.is_some())
                    || track.parent_folder_id.is_some()
                    || track.input_monitoring
                    || track.automation_mode == summoner_project::schema::AutomationMode::Off
                    || track.solo_mode != summoner_project::schema::SoloMode::SoloInPlace;
                let trim_label = if trim_modified {
                    RichText::new("Trim* v").small().color(pal.accent)
                } else {
                    RichText::new("Trim v").small().color(pal.text_muted)
                };
                ui.menu_button(trim_label, |ui| {
                    ui.set_min_width(168.0);
                    let mut in_db = track.input_gain_db;
                    let in_resp = ui
                        .add(
                            egui::Slider::new(&mut in_db, -24.0..=24.0)
                                .fixed_decimals(1)
                                .text("In")
                                .suffix(" dB"),
                        )
                        .on_hover_text("Input trim before inserts (double-click resets)");
                    if in_resp.double_clicked() {
                        session.apply(Command::SetTrackTrimDb {
                            track_id: track.id,
                            input_gain_db: 0.0,
                            output_gain_db: track.output_gain_db,
                        });
                    } else if in_resp.changed() {
                        session.apply(Command::SetTrackTrimDb {
                            track_id: track.id,
                            input_gain_db: in_db,
                            output_gain_db: track.output_gain_db,
                        });
                    }
                    let mut out_db = track.output_gain_db;
                    let out_resp = ui
                        .add(
                            egui::Slider::new(&mut out_db, -24.0..=24.0)
                                .fixed_decimals(1)
                                .text("Out")
                                .suffix(" dB"),
                        )
                        .on_hover_text("Output trim after inserts (double-click resets)");
                    if out_resp.double_clicked() {
                        session.apply(Command::SetTrackTrimDb {
                            track_id: track.id,
                            input_gain_db: track.input_gain_db,
                            output_gain_db: 0.0,
                        });
                    } else if out_resp.changed() {
                        session.apply(Command::SetTrackTrimDb {
                            track_id: track.id,
                            input_gain_db: track.input_gain_db,
                            output_gain_db: out_db,
                        });
                    }
                    ui.separator();
                    ui.label(RichText::new("Pan Law").small().color(pal.text_muted));
                    ui.horizontal_wrapped(|ui| {
                        use summoner_core::panner::PanLaw;
                        for law in [
                            PanLaw::Linear0dB,
                            PanLaw::EqualPower3dB,
                            PanLaw::Compensated3dB,
                            PanLaw::EqualPower4_5dB,
                            PanLaw::Linear6dB,
                        ] {
                            if ui
                                .selectable_label(track.pan_law == law, law.label())
                                .clicked()
                            {
                                session.apply(Command::SetTrackPanLaw {
                                    track_id: track.id,
                                    pan_law: law,
                                });
                            }
                        }
                    });
                    ui.separator();
                    ui.label(RichText::new("Mute Group").small().color(pal.text_muted));
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .selectable_label(track.mute_group.is_none(), "Off")
                            .clicked()
                        {
                            session.apply(Command::SetTrackMuteGroup {
                                track_id: track.id,
                                group: None,
                            });
                        }
                        for g in 1u32..=4 {
                            if ui
                                .selectable_label(track.mute_group == Some(g), format!("G{g}"))
                                .clicked()
                            {
                                session.apply(Command::SetTrackMuteGroup {
                                    track_id: track.id,
                                    group: Some(g),
                                });
                            }
                        }
                    });
                    if !track.is_vca {
                        ui.separator();
                        ui.label(RichText::new("VCA Group").small().color(pal.text_muted));
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .selectable_label(track.vca_group.is_none(), "Off")
                                .clicked()
                            {
                                session.apply(Command::SetTrackVcaGroup {
                                    track_id: track.id,
                                    group: None,
                                });
                            }
                            for g in 1u32..=4 {
                                if ui
                                    .selectable_label(track.vca_group == Some(g), format!("V{g}"))
                                    .clicked()
                                {
                                    session.apply(Command::SetTrackVcaGroup {
                                        track_id: track.id,
                                        group: Some(g),
                                    });
                                }
                            }
                        });
                    }
                    ui.separator();
                    ui.label(RichText::new("Solo Mode").small().color(pal.text_muted));
                    ui.horizontal(|ui| {
                        use summoner_project::schema::SoloMode;
                        for mode in [SoloMode::SoloInPlace, SoloMode::Pfl, SoloMode::Afl] {
                            if ui
                                .selectable_label(track.solo_mode == mode, mode.label())
                                .clicked()
                            {
                                session.apply(Command::SetTrackSoloMode {
                                    track_id: track.id,
                                    mode,
                                });
                            }
                        }
                    });
                    if !track.is_vca
                        && !track.is_bus_track
                        && !track.is_return_track
                        && !track.is_folder_track
                    {
                        ui.separator();
                        let mut in_mon = track.input_monitoring;
                        if ui
                            .toggle_value(&mut in_mon, "Input Monitoring")
                            .on_hover_text("Route live hardware input into this track's DSP chain")
                            .changed()
                        {
                            session
                                .apply(Command::ToggleTrackInputMonitoring { track_id: track.id });
                        }
                        let mut in_echo = track.input_echo;
                        if ui
                            .toggle_value(&mut in_echo, "Input Echo")
                            .on_hover_text("Monitor live hardware input echo on this track")
                            .changed()
                        {
                            session.apply(Command::ToggleTrackInputEcho { track_id: track.id });
                        }
                        let ch_label = |pair: Option<(usize, usize)>| match pair {
                            None => "Default".to_string(),
                            Some((l, r)) => format!("{}-{}", l + 1, r + 1),
                        };
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("HW In").small().color(pal.text_muted));
                            egui::ComboBox::from_id_source(("mx_hw_in", track.id))
                                .selected_text(ch_label(track.hardware_input_channels))
                                .width(66.0)
                                .show_ui(ui, |ui| {
                                    for pair in [
                                        None,
                                        Some((0, 1)),
                                        Some((2, 3)),
                                        Some((4, 5)),
                                        Some((6, 7)),
                                    ] {
                                        if ui
                                            .selectable_label(
                                                track.hardware_input_channels == pair,
                                                ch_label(pair),
                                            )
                                            .clicked()
                                        {
                                            session.apply(Command::SetTrackHardwareIo {
                                                track_id: track.id,
                                                input_channels: pair,
                                                output_channels: track.hardware_output_channels,
                                            });
                                        }
                                    }
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("HW Out").small().color(pal.text_muted));
                            egui::ComboBox::from_id_source(("mx_hw_out", track.id))
                                .selected_text(ch_label(track.hardware_output_channels))
                                .width(66.0)
                                .show_ui(ui, |ui| {
                                    for pair in [
                                        None,
                                        Some((0, 1)),
                                        Some((2, 3)),
                                        Some((4, 5)),
                                        Some((6, 7)),
                                    ] {
                                        if ui
                                            .selectable_label(
                                                track.hardware_output_channels == pair,
                                                ch_label(pair),
                                            )
                                            .clicked()
                                        {
                                            session.apply(Command::SetTrackHardwareIo {
                                                track_id: track.id,
                                                input_channels: track.hardware_input_channels,
                                                output_channels: pair,
                                            });
                                        }
                                    }
                                });
                        });
                    }
                    if !track.is_vca {
                        let mut auto_read =
                            track.automation_mode != summoner_project::schema::AutomationMode::Off;
                        if ui
                            .toggle_value(&mut auto_read, "Auto Read")
                            .on_hover_text("Enable or bypass automation playback for this track")
                            .changed()
                        {
                            session.apply(Command::ToggleTrackAutomationEnabled {
                                track_id: track.id,
                            });
                        }
                    }
                    ui.separator();
                    ui.label(
                        RichText::new("MIDI CC")
                            .small()
                            .strong()
                            .color(pal.text_muted),
                    );
                    crate::device_mod::show_cc_learn_row(
                        ui,
                        session,
                        pal,
                        Some(track.id),
                        "track.gain",
                        "Vol: ",
                        0.0,
                        1.5,
                        midi_learn_target,
                    );
                    crate::device_mod::show_cc_learn_row(
                        ui,
                        session,
                        pal,
                        Some(track.id),
                        "track.pan",
                        "Pan: ",
                        -1.0,
                        1.0,
                        midi_learn_target,
                    );
                    if !track.is_vca && !folders.is_empty() {
                        ui.separator();
                        ui.label(RichText::new("Folder").small().color(pal.text_muted));
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .selectable_label(track.parent_folder_id.is_none(), "None")
                                .clicked()
                            {
                                session.apply(Command::SetTrackParentFolder {
                                    track_id: track.id,
                                    parent_folder_id: None,
                                });
                            }
                            for (fid, fname) in folders {
                                if *fid == track.id {
                                    continue;
                                }
                                if ui
                                    .selectable_label(track.parent_folder_id == Some(*fid), fname)
                                    .clicked()
                                {
                                    session.apply(Command::SetTrackParentFolder {
                                        track_id: track.id,
                                        parent_folder_id: Some(*fid),
                                    });
                                }
                            }
                        });
                    }
                });

                // Output bus routing selector (when sub-bus tracks exist)
                if !track.is_bus_track && !track.is_return_track && !bus_names.is_empty() {
                    let cur_out = track.bus_target.as_deref().unwrap_or("Master");
                    egui::ComboBox::from_id_source(("mixer_bus_out", track.id))
                        .selected_text(format!("Out: {cur_out}"))
                        .width(102.0)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(track.bus_target.is_none(), "Master")
                                .clicked()
                            {
                                session.apply(Command::SetTrackBusTarget {
                                    track_id: track.id,
                                    bus_target: None,
                                });
                            }
                            for bname in bus_names {
                                let is_sel = track.bus_target.as_deref() == Some(bname.as_str());
                                if ui.selectable_label(is_sel, bname).clicked() {
                                    session.apply(Command::SetTrackBusTarget {
                                        track_id: track.id,
                                        bus_target: Some(bname.clone()),
                                    });
                                }
                            }
                        });
                }

                // Aux send controls (when return tracks exist)
                if !track.is_return_track && !return_tracks.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        for (ri, (ret_id, ret_name)) in return_tracks.iter().take(3).enumerate() {
                            let existing =
                                track.sends.iter().find(|s| s.target_track_id == *ret_id);
                            let mut cur_amt = existing.map(|s| s.amount).unwrap_or(0.0);
                            let is_pre = existing.is_some_and(|s| s.is_pre_fader);
                            let is_muted = existing.is_some_and(|s| s.muted);
                            let send_label = format!("S{}", ri + 1);
                            let (changed, reset) = crate::knob::rotary_knob(
                                ui,
                                ui.id().with(("mixer_send_knob", track.id, *ret_id)),
                                &mut cur_amt,
                                &crate::knob::KnobSpec {
                                    min: 0.0,
                                    max: 1.0,
                                    default: 0.0,
                                    bipolar: false,
                                    logarithmic: false,
                                    diameter: 24.0,
                                    accent: if is_muted {
                                        pal.mute_amber
                                    } else {
                                        pal.solo_cyan
                                    },
                                    label: &send_label,
                                    unit: "",
                                },
                            );
                            if reset {
                                session.apply(Command::SetTrackSend {
                                    source_track_id: track.id,
                                    target_return_id: *ret_id,
                                    amount: 0.0,
                                });
                            } else if changed {
                                session.apply(Command::SetTrackSend {
                                    source_track_id: track.id,
                                    target_return_id: *ret_id,
                                    amount: cur_amt,
                                });
                            }
                            if cur_amt > 0.001 {
                                let pre_btn = egui::Button::new(
                                    RichText::new(if is_pre { "Pre" } else { "Post" })
                                        .small()
                                        .color(if is_pre {
                                            pal.on_accent
                                        } else {
                                            pal.text_muted
                                        }),
                                )
                                .fill(if is_pre { pal.accent } else { pal.surface })
                                .min_size(egui::vec2(28.0, 16.0));
                                if ui
                                    .add(pre_btn)
                                    .on_hover_text(format!(
                                        "Toggle Pre/Post-Fader send to {ret_name}"
                                    ))
                                    .clicked()
                                {
                                    session.apply(Command::ToggleTrackSendPreFader {
                                        source_track_id: track.id,
                                        target_return_id: *ret_id,
                                    });
                                }
                                let sm_btn = egui::Button::new(RichText::new("M").small().color(
                                    if is_muted {
                                        pal.on_accent
                                    } else {
                                        pal.text_muted
                                    },
                                ))
                                .fill(if is_muted {
                                    pal.mute_amber
                                } else {
                                    pal.surface
                                })
                                .min_size(egui::vec2(18.0, 16.0));
                                if ui
                                    .add(sm_btn)
                                    .on_hover_text("Mute / unmute this aux send")
                                    .clicked()
                                {
                                    session.apply(Command::ToggleTrackSendMute {
                                        source_track_id: track.id,
                                        target_return_id: *ret_id,
                                    });
                                }
                            }
                        }
                    });
                }

                ui.add_space(4.0);

                // Stereo LED meter + skeuomorphic console fader
                let fader_h = (height - 280.0).clamp(90.0, 240.0);
                let shown_peaks = if silenced { (0.0, 0.0) } else { peaks };
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    draw_stereo_vertical_meter(ui, shown_peaks.0, shown_peaks.1, 16.0, fader_h, 20);
                    ui.add_space(10.0);
                    let mut gain = track.gain;
                    let (changed, reset) = crate::knob::console_fader(
                        ui,
                        ui.id().with(("mixer_gain_fader", track.id)),
                        &mut gain,
                        &crate::knob::FaderSpec {
                            min: 0.0,
                            max: 1.5,
                            default: 1.0,
                            unity: 1.0,
                            height: fader_h,
                            accent: color,
                        },
                    );
                    if reset {
                        session.apply(Command::SetTrackGain {
                            track_id: track.id,
                            gain: 1.0,
                        });
                    } else if changed {
                        session.apply(Command::SetTrackGain {
                            track_id: track.id,
                            gain,
                        });
                    }
                });

                ui.label(
                    RichText::new(format_db(track.gain))
                        .monospace()
                        .small()
                        .color(pal.text),
                );

                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    let mute_btn =
                        egui::Button::new(RichText::new("M").strong().color(if track.muted {
                            pal.on_accent
                        } else {
                            pal.text
                        }))
                        .fill(if track.muted {
                            pal.mute_amber
                        } else {
                            pal.surface
                        })
                        .min_size(egui::vec2(36.0, 26.0));
                    if ui.add(mute_btn).on_hover_text("Mute track").clicked() {
                        session.apply(Command::ToggleTrackMute { track_id: track.id });
                    }

                    let solo_btn =
                        egui::Button::new(RichText::new("S").strong().color(if track.soloed {
                            pal.on_accent
                        } else {
                            pal.text
                        }))
                        .fill(if track.soloed {
                            pal.solo_cyan
                        } else {
                            pal.surface
                        })
                        .min_size(egui::vec2(36.0, 26.0));
                    if ui.add(solo_btn).on_hover_text("Solo track").clicked() {
                        session.apply(Command::ToggleTrackSolo { track_id: track.id });
                    }

                    let ss_btn =
                        egui::Button::new(RichText::new("SS").small().color(if track.solo_safe {
                            pal.on_accent
                        } else {
                            pal.text_muted
                        }))
                        .fill(if track.solo_safe {
                            pal.solo_cyan
                        } else {
                            pal.surface
                        })
                        .min_size(egui::vec2(28.0, 26.0));
                    if ui
                        .add(ss_btn)
                        .on_hover_text("Solo-Safe: keep audible when other tracks are soloed")
                        .clicked()
                    {
                        session.apply(Command::ToggleTrackSoloSafe { track_id: track.id });
                    }
                });
            });
        });

    action
}

pub(super) fn draw_stereo_vertical_meter(
    ui: &mut Ui,
    peak_l: f32,
    peak_r: f32,
    width: f32,
    height: f32,
    segments: usize,
) {
    draw_stereo_vertical_meter_with_scale(ui, peak_l, peak_r, width, height, segments, None, false);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_stereo_vertical_meter_with_scale(
    ui: &mut Ui,
    peak_l: f32,
    peak_r: f32,
    width: f32,
    height: f32,
    segments: usize,
    k_scale: Option<&str>,
    show_scale: bool,
) {
    let pal = theme::palette(ui.ctx());
    let ruler_w = if show_scale { 22.0 } else { 0.0 };
    let (full_rect, _) =
        ui.allocate_exact_size(egui::vec2(width + ruler_w, height), Sense::hover());
    let rect = Rect::from_min_size(full_rect.min, egui::vec2(width, height));
    let p = ui.painter();
    // Recessed dark LED meter trough
    p.rect_filled(rect, Rounding::same(3.5), Color32::from_rgb(8, 11, 15));
    p.rect_stroke(rect, Rounding::same(3.5), Stroke::new(1.0_f32, pal.border));

    let gap = 2.0;
    let seg_h = ((rect.height() - 4.0 - gap * (segments as f32 - 1.0)) / segments as f32).max(1.5);
    let col_w = ((rect.width() - 6.0) * 0.5).max(3.0);

    for (ch, peak) in [peak_l, peak_r].into_iter().enumerate() {
        let clamped = peak.clamp(0.0, 1.0);
        let active_count = (clamped * segments as f32).ceil() as usize;
        let x0 = rect.left() + 2.0 + ch as f32 * (col_w + 2.0);
        for i in 0..segments {
            let y_bot = rect.bottom() - 2.0 - i as f32 * (seg_h + gap);
            let seg_rect =
                Rect::from_min_max(Pos2::new(x0, y_bot - seg_h), Pos2::new(x0 + col_w, y_bot));
            if i < active_count {
                let frac = (i + 1) as f32 / segments as f32;
                let col = if frac > 0.88 {
                    pal.meter_red
                } else if frac > 0.68 {
                    pal.meter_yellow
                } else {
                    pal.meter_green
                };
                p.rect_filled(
                    seg_rect.expand(0.7),
                    Rounding::same(1.5),
                    Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 55),
                );
                p.rect_filled(seg_rect, Rounding::same(1.0), col);
            } else {
                p.rect_filled(
                    seg_rect,
                    Rounding::same(1.0),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 14),
                );
            }
        }
    }

    if show_scale {
        let rx = rect.right() + 2.0;
        let ticks: &[(f32, &str, bool)] = match k_scale {
            Some("K-12") => &[
                (1.0, "+12", false),
                (0.75, "0K", true),
                (0.50, "-6", false),
                (0.25, "-18", false),
            ],
            Some("K-14") => &[
                (1.0, "+14", false),
                (0.70, "0K", true),
                (0.45, "-6", false),
                (0.20, "-18", false),
            ],
            Some("K-20") => &[
                (1.0, "+20", false),
                (0.60, "0K", true),
                (0.35, "-6", false),
                (0.15, "-18", false),
            ],
            _ => &[
                (1.0, "0", false),
                (0.75, "-6", false),
                (0.50, "-12", false),
                (0.25, "-24", false),
                (0.06, "-48", false),
            ],
        };
        for &(frac, label, is_ref) in ticks {
            let y = rect.bottom() - 2.0 - frac * (rect.height() - 4.0);
            let tick_col = if is_ref {
                pal.play_green
            } else {
                pal.text_muted
            };
            p.line_segment(
                [Pos2::new(rx - 1.0, y), Pos2::new(rx + 2.5, y)],
                Stroke::new(if is_ref { 1.2_f32 } else { 0.7_f32 }, tick_col),
            );
            p.text(
                Pos2::new(rx + 3.5, y),
                egui::Align2::LEFT_CENTER,
                label,
                egui::FontId::monospace(7.0),
                tick_col,
            );
        }
    }
}

pub(super) fn format_db(linear: f32) -> String {
    if linear <= 0.0001 {
        "-inf dB".to_string()
    } else {
        format!("{:+.1} dB", 20.0 * linear.log10())
    }
}

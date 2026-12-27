// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Individual Mixer channel strip, Master strip, and vertical stereo meter widgets.

use crate::command::Command;
use crate::mixer::MixerAction;
use crate::scope::{self, ScopeBuffer};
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
            ui.set_width(118.0);
            ui.set_min_height(height - 24.0);

            ui.vertical_centered(|ui| {
                let (bar_rect, _) = ui.allocate_exact_size(egui::vec2(108.0, 5.0), Sense::hover());
                ui.painter()
                    .rect_filled(bar_rect, Rounding::same(2.0), color);

                let name_color = if silenced { pal.text_muted } else { pal.text };
                let mut strip_label = if track.is_frozen {
                    format!("❄ {}", track.name)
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
                        format!("▸ {child_count} trk")
                    } else {
                        format!("▾ {child_count} trk")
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

                // Pan slider
                let mut pan = track.pan;
                let pan_label = if pan.abs() < 0.02 {
                    "C".to_string()
                } else if pan < 0.0 {
                    format!("L{:.0}", -pan * 100.0)
                } else {
                    format!("R{:.0}", pan * 100.0)
                };
                ui.label(
                    RichText::new(format!("Pan {pan_label}"))
                        .small()
                        .color(pal.text_muted),
                );
                let pan_resp = ui.add(
                    egui::Slider::new(&mut pan, -1.0..=1.0)
                        .show_value(false)
                        .smart_aim(false),
                );
                if pan_resp.double_clicked() {
                    session.apply(Command::SetTrackPan {
                        track_id: track.id,
                        pan: 0.0,
                    });
                } else if pan_resp.changed() {
                    session.apply(Command::SetTrackPan {
                        track_id: track.id,
                        pan,
                    });
                }

                // Stereo width & phase flip row
                ui.horizontal(|ui| {
                    let mut width_pct = track.stereo_width * 100.0;
                    let w_resp = ui
                        .add(
                            egui::DragValue::new(&mut width_pct)
                                .range(0.0..=200.0)
                                .speed(2.0)
                                .fixed_decimals(0)
                                .prefix("W ")
                                .suffix("%"),
                        )
                        .on_hover_text("Stereo width (double-click resets to 100%)");
                    if w_resp.double_clicked() {
                        session.apply(Command::SetTrackStereoWidth {
                            track_id: track.id,
                            width: 1.0,
                        });
                    } else if w_resp.changed() {
                        session.apply(Command::SetTrackStereoWidth {
                            track_id: track.id,
                            width: width_pct / 100.0,
                        });
                    }

                    let phase_btn =
                        egui::Button::new(RichText::new("Ø").small().color(if track.phase_flip {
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

                // Low-cut (HPF) & High-cut (LPF) filter row
                ui.horizontal(|ui| {
                    let mut lc = track.low_cut_hz.unwrap_or(0.0);
                    let lc_resp = ui
                        .add(
                            egui::DragValue::new(&mut lc)
                                .range(0.0..=2000.0)
                                .speed(5.0)
                                .fixed_decimals(0)
                                .custom_formatter(|v, _| {
                                    if v < 15.0 {
                                        "LC-".to_string()
                                    } else {
                                        format!("L{:.0}", v)
                                    }
                                }),
                        )
                        .on_hover_text("Low-cut HPF Hz (0 = off, double-click resets)");
                    if lc_resp.double_clicked() {
                        session.apply(Command::SetTrackFilters {
                            track_id: track.id,
                            low_cut_hz: None,
                            high_cut_hz: track.high_cut_hz,
                        });
                    } else if lc_resp.changed() {
                        session.apply(Command::SetTrackFilters {
                            track_id: track.id,
                            low_cut_hz: if lc < 15.0 { None } else { Some(lc) },
                            high_cut_hz: track.high_cut_hz,
                        });
                    }

                    let mut hc = track.high_cut_hz.unwrap_or(20_000.0);
                    let hc_resp = ui
                        .add(
                            egui::DragValue::new(&mut hc)
                                .range(500.0..=20_000.0)
                                .speed(50.0)
                                .fixed_decimals(0)
                                .custom_formatter(|v, _| {
                                    if v >= 19_950.0 {
                                        "HC-".to_string()
                                    } else if v >= 1000.0 {
                                        format!("H{:.1}k", v / 1000.0)
                                    } else {
                                        format!("H{:.0}", v)
                                    }
                                }),
                        )
                        .on_hover_text("High-cut LPF Hz (20k = off, double-click resets)");
                    if hc_resp.double_clicked() {
                        session.apply(Command::SetTrackFilters {
                            track_id: track.id,
                            low_cut_hz: track.low_cut_hz,
                            high_cut_hz: None,
                        });
                    } else if hc_resp.changed() {
                        session.apply(Command::SetTrackFilters {
                            track_id: track.id,
                            low_cut_hz: track.low_cut_hz,
                            high_cut_hz: if hc >= 19_950.0 { None } else { Some(hc) },
                        });
                    }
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
                    RichText::new("Trim* ▾").small().color(pal.accent)
                } else {
                    RichText::new("Trim ▾").small().color(pal.text_muted)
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
                            let cur_amt = existing.map(|s| s.amount).unwrap_or(0.0);
                            let is_pre = existing.is_some_and(|s| s.is_pre_fader);
                            let mut pct = cur_amt * 100.0;
                            if ui
                                .add(
                                    egui::DragValue::new(&mut pct)
                                        .range(0.0..=100.0)
                                        .speed(1.0)
                                        .fixed_decimals(0)
                                        .prefix(format!("S{} ", ri + 1)),
                                )
                                .on_hover_text(format!("Send to {ret_name} (%)"))
                                .changed()
                            {
                                session.apply(Command::SetTrackSend {
                                    source_track_id: track.id,
                                    target_return_id: *ret_id,
                                    amount: pct / 100.0,
                                });
                            }
                            if cur_amt > 0.001 {
                                let is_muted = existing.is_some_and(|s| s.muted);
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
                                    .on_hover_text("Toggle Pre-Fader / Post-Fader send")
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

                // Stereo mini-meter + vertical Gain fader
                let fader_h = (height - 266.0).clamp(90.0, 240.0);
                let shown_peaks = if silenced { (0.0, 0.0) } else { peaks };
                ui.horizontal(|ui| {
                    ui.add_space(16.0);
                    draw_stereo_vertical_meter(ui, shown_peaks.0, shown_peaks.1, 16.0, fader_h, 20);
                    ui.add_space(12.0);
                    let mut gain = track.gain;
                    ui.spacing_mut().slider_width = fader_h;
                    let gain_resp = ui.add(
                        egui::Slider::new(&mut gain, 0.0..=1.5)
                            .vertical()
                            .show_value(false),
                    );
                    if gain_resp.double_clicked() {
                        session.apply(Command::SetTrackGain {
                            track_id: track.id,
                            gain: 1.0,
                        });
                    } else if gain_resp.changed() {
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

pub fn draw_master_strip(
    ui: &mut Ui,
    session: &mut Session,
    peaks: (f32, f32),
    master_lufs: f32,
    scope: &ScopeBuffer,
    height: f32,
) -> Option<MixerAction> {
    let pal = theme::palette(ui.ctx());
    let mut action = None;
    egui::Frame::none()
        .fill(pal.card)
        .stroke(Stroke::new(1.5_f32, pal.accent))
        .rounding(Rounding::same(8.0))
        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
        .show(ui, |ui| {
            ui.set_width(136.0);
            ui.set_min_height(height - 24.0);

            ui.vertical_centered(|ui| {
                ui.label(RichText::new("MASTER").strong().color(pal.accent));

                let mfx_label = if session.project.master_nodes.is_empty() {
                    "No Master FX".to_string()
                } else {
                    format!("{} Master FX", session.project.master_nodes.len())
                };
                if ui
                    .add(
                        egui::Button::new(RichText::new(mfx_label).small())
                            .min_size(egui::vec2(106.0, 20.0)),
                    )
                    .clicked()
                {
                    action = Some(MixerAction::OpenMasterDevices);
                }
                ui.menu_button(RichText::new("Chain ▾").small(), |ui| {
                    for preset in crate::catalog::QUICK_MASTER_CHAINS {
                        if ui
                            .button(preset.label)
                            .on_hover_text(format!("Load chain: {}", preset.kinds.join(" → ")))
                            .clicked()
                        {
                            session.apply(Command::ApplyDeviceChain {
                                target: crate::command::DeviceTarget::Master,
                                kinds: preset.kinds.iter().map(|k| (*k).to_string()).collect(),
                            });
                            ui.close_menu();
                        }
                    }
                    if !session.project.master_nodes.is_empty() {
                        ui.separator();
                        if ui.button("Clear Master FX").clicked() {
                            session.apply(Command::ReplaceDeviceNodes {
                                target: crate::command::DeviceTarget::Master,
                                nodes: Vec::new(),
                            });
                            ui.close_menu();
                        }
                    }
                });
                let has_master_auto = session.project.automation_lanes.iter().any(|l| {
                    let (n, p) = l.resolved_target();
                    n.is_none() && p.eq_ignore_ascii_case("master.gain") && !l.events.is_empty()
                });
                if ui
                    .add(
                        egui::Button::new(RichText::new("Master Fade / Auto").small().color(
                            if has_master_auto {
                                pal.on_accent
                            } else {
                                pal.text
                            },
                        ))
                        .fill(if has_master_auto {
                            pal.accent
                        } else {
                            pal.surface
                        })
                        .min_size(egui::vec2(118.0, 20.0)),
                    )
                    .on_hover_text("Automate Master volume fade-in / fade-out")
                    .clicked()
                {
                    action = Some(MixerAction::AutomateMasterVolume);
                }

                ui.add_space(6.0);
                scope::draw(ui, scope, egui::vec2(124.0, 44.0));
                ui.add_space(8.0);

                let fader_h = (height - 280.0).clamp(96.0, 240.0);
                ui.horizontal(|ui| {
                    ui.add_space(20.0);
                    draw_stereo_vertical_meter(ui, peaks.0, peaks.1, 26.0, fader_h, 24);
                    ui.add_space(16.0);
                    let mut trim = session.project.transport.master_trim_db;
                    ui.spacing_mut().slider_width = fader_h;
                    let resp = ui.add(
                        egui::Slider::new(&mut trim, -24.0..=6.0)
                            .vertical()
                            .show_value(false),
                    );
                    if resp.double_clicked() {
                        session.apply(Command::SetMasterTrimDb(0.0));
                    } else if resp.changed() {
                        session.apply(Command::SetMasterTrimDb(trim));
                    }
                });

                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "Trim {:+.1} dB",
                        session.project.transport.master_trim_db
                    ))
                    .monospace()
                    .small()
                    .color(pal.text),
                );
                let peak_max = peaks.0.max(peaks.1);
                ui.label(
                    RichText::new(format!("Peak {}", format_db(peak_max)))
                        .monospace()
                        .small()
                        .color(pal.text_muted),
                );
                let lufs_txt = if master_lufs <= -69.5 {
                    "-inf LUFS".to_string()
                } else {
                    format!("{master_lufs:.1} LUFS")
                };
                ui.label(
                    RichText::new(lufs_txt)
                        .monospace()
                        .small()
                        .color(pal.text_muted),
                );
                if peaks.0 >= 0.99 || peaks.1 >= 0.99 {
                    ui.label(
                        RichText::new("CLIP")
                            .small()
                            .strong()
                            .color(Color32::from_rgb(0xef, 0x44, 0x44))
                            .background_color(Color32::from_rgba_unmultiplied(
                                0xef, 0x44, 0x44, 0x28,
                            )),
                    );
                }

                ui.add_space(6.0);
                let mut tune = session.project.transport.master_tune_cents;
                let tune_resp = ui
                    .add(
                        egui::DragValue::new(&mut tune)
                            .range(-50.0..=50.0)
                            .speed(0.5)
                            .prefix("Tune ")
                            .suffix(" c")
                            .fixed_decimals(1),
                    )
                    .on_hover_text("Master pitch tuning in cents (double-click resets)");
                if tune_resp.double_clicked() {
                    session.apply(Command::SetMasterTuneCents(0.0));
                } else if tune_resp.changed() {
                    session.apply(Command::SetMasterTuneCents(tune));
                }

                ui.add_space(6.0);
                ui.separator();
                let ref_id = session.project.reference_track_id;
                let ref_name = ref_id
                    .and_then(|id| {
                        session
                            .project
                            .tracks
                            .iter()
                            .find(|t| t.id == id)
                            .map(|t| t.name.clone())
                    })
                    .unwrap_or_else(|| "Off".to_string());
                let tracks_list: Vec<(u64, String)> = session
                    .project
                    .tracks
                    .iter()
                    .map(|t| (t.id, t.name.clone()))
                    .collect();
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_source("master_ref_track")
                        .selected_text(format!("Ref: {ref_name}"))
                        .width(74.0)
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(ref_id.is_none(), "Off").clicked() {
                                session.apply(Command::SetReferenceTrack(None));
                            }
                            for (tid, tname) in &tracks_list {
                                if ui.selectable_label(ref_id == Some(*tid), tname).clicked() {
                                    session.apply(Command::SetReferenceTrack(Some(*tid)));
                                }
                            }
                        });
                    if ref_id.is_some() {
                        let ref_on = session.project.reference_ab_active;
                        let ab_btn = egui::Button::new(
                            RichText::new(if ref_on { "REF" } else { "MIX" })
                                .small()
                                .strong()
                                .color(if ref_on { pal.on_accent } else { pal.text }),
                        )
                        .fill(if ref_on {
                            pal.mute_amber
                        } else {
                            pal.surface
                        });
                        if ui
                            .add(ab_btn)
                            .on_hover_text(
                                "Switch live output between Main Mix and Reference Track",
                            )
                            .clicked()
                        {
                            session.apply(Command::ToggleReferenceAb);
                        }
                    }
                });
            });
        });
    action
}

fn draw_stereo_vertical_meter(
    ui: &mut Ui,
    peak_l: f32,
    peak_r: f32,
    width: f32,
    height: f32,
    segments: usize,
) {
    let pal = theme::palette(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(3.0), pal.bg);
    p.rect_stroke(rect, Rounding::same(3.0), Stroke::new(1.0_f32, pal.border));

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
            let col = if i < active_count {
                let frac = (i + 1) as f32 / segments as f32;
                if frac > 0.88 {
                    pal.meter_red
                } else if frac > 0.68 {
                    pal.meter_yellow
                } else {
                    pal.meter_green
                }
            } else {
                pal.surface
            };
            p.rect_filled(seg_rect, Rounding::same(1.0), col);
        }
    }
}

fn format_db(linear: f32) -> String {
    if linear <= 0.0001 {
        "-inf dB".to_string()
    } else {
        format!("{:+.1} dB", 20.0 * linear.log10())
    }
}

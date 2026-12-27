// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Mixer view: channel strips with stereo meters, `+ Track` templates, and Master scope/LUFS.

use crate::catalog;
use crate::command::Command;
use crate::mixer_strip;
use crate::scope::ScopeBuffer;
use crate::session::Session;
use crate::theme;
use egui::{RichText, Rounding, Stroke, Ui};

/// Navigation & creation actions emitted by the Mixer view.
pub enum MixerAction {
    SelectTrack(u64),
    OpenTrackDevices(u64),
    OpenMasterDevices,
    AutomateTrackVolume(u64),
    AutomateMasterVolume,
    AddTrackTemplate { name: String, instrument: String },
    AddReturnTrack { name: String, effect_kind: String },
    AddBusTrack(String),
    AddVcaTrack { name: String, group: u32 },
}

/// Live telemetry passed into the Mixer console each frame.
pub struct MixerMeters<'a> {
    pub track_peaks: &'a [(f32, f32)],
    pub master_peaks: (f32, f32),
    pub master_lufs: f32,
    pub scope: &'a ScopeBuffer,
}

/// Render the Mixer console inside the central panel.
pub fn show(
    ui: &mut Ui,
    session: &mut Session,
    selected_track_id: &mut Option<u64>,
    meters: MixerMeters<'_>,
) -> Option<MixerAction> {
    let pal = theme::palette(ui.ctx());
    let mut action = None;
    let solo_count = session.project.tracks.iter().filter(|t| t.soloed).count();
    let mute_count = session.project.tracks.iter().filter(|t| t.muted).count();
    let any_solo = solo_count > 0;
    let any_mute = mute_count > 0;

    if any_mute || any_solo {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("MIXER")
                    .small()
                    .strong()
                    .color(pal.text_muted),
            );
            if any_mute
                && ui
                    .small_button(format!("Unmute All ({mute_count})"))
                    .on_hover_text("Clear mute on all tracks")
                    .clicked()
            {
                session.apply(Command::ClearAllMutes);
            }
            if any_solo
                && ui
                    .small_button(format!("Clear Solos ({solo_count})"))
                    .on_hover_text("Clear solo on all tracks")
                    .clicked()
            {
                session.apply(Command::ClearAllSolos);
            }
        });
    }

    let strip_h = (ui.available_height() - 16.0).max(320.0);

    ui.horizontal_top(|ui| {
        let master_w = 160.0;
        let tracks_w = (ui.available_width() - master_w - 12.0).max(200.0);
        ui.allocate_ui_with_layout(
            egui::vec2(tracks_w, strip_h),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                egui::ScrollArea::horizontal()
                    .id_source("mixer_tracks_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            let return_tracks: Vec<(u64, String)> = session
                                .project
                                .tracks
                                .iter()
                                .filter(|t| t.is_return_track)
                                .map(|t| (t.id, t.name.clone()))
                                .collect();
                            let bus_names: Vec<String> = session
                                .project
                                .tracks
                                .iter()
                                .filter(|t| t.is_bus_track)
                                .map(|t| t.name.clone())
                                .collect();
                            let tracks_snapshot = session.project.tracks.clone();
                            for (idx, track) in tracks_snapshot.iter().enumerate() {
                                let t_col = theme::track_color(track, idx);
                                let selected = *selected_track_id == Some(track.id);
                                let peaks =
                                    meters.track_peaks.get(idx).copied().unwrap_or((0.0, 0.0));
                                let silenced = track.muted || (any_solo && !track.soloed);
                                if let Some(a) = mixer_strip::draw_channel_strip(
                                    ui,
                                    session,
                                    track,
                                    &return_tracks,
                                    &bus_names,
                                    t_col,
                                    selected,
                                    silenced,
                                    peaks,
                                    strip_h,
                                ) {
                                    action = Some(a);
                                }
                            }

                            // Trailing + Track template menu
                            egui::Frame::none()
                                .fill(pal.surface)
                                .stroke(Stroke::new(1.0_f32, pal.border))
                                .rounding(Rounding::same(8.0))
                                .inner_margin(egui::Margin::symmetric(8.0, 12.0))
                                .show(ui, |ui| {
                                    ui.set_width(96.0);
                                    ui.set_min_height(strip_h - 32.0);
                                    ui.vertical_centered(|ui| {
                                        ui.add_space((strip_h * 0.35).max(16.0));
                                        ui.menu_button(
                                            RichText::new("+ Track ▾").strong(),
                                            |ui| {
                                                for tpl in catalog::QUICK_TRACK_TEMPLATES {
                                                    if ui.button(tpl.label).clicked() {
                                                        action =
                                                            Some(MixerAction::AddTrackTemplate {
                                                                name: tpl.default_name.to_string(),
                                                                instrument: tpl
                                                                    .instrument
                                                                    .to_string(),
                                                            });
                                                        ui.close_menu();
                                                    }
                                                }
                                                ui.separator();
                                                ui.label(
                                                    RichText::new("FX Returns")
                                                        .small()
                                                        .color(pal.text_muted),
                                                );
                                                for tpl in catalog::QUICK_RETURN_TEMPLATES {
                                                    if ui.button(tpl.label).clicked() {
                                                        action =
                                                            Some(MixerAction::AddReturnTrack {
                                                                name: tpl.default_name.to_string(),
                                                                effect_kind: tpl
                                                                    .instrument
                                                                    .to_string(),
                                                            });
                                                        ui.close_menu();
                                                    }
                                                }
                                                ui.separator();
                                                ui.label(
                                                    RichText::new("Sub-Buses")
                                                        .small()
                                                        .color(pal.text_muted),
                                                );
                                                for bus_name in ["Drum Bus", "Synth Bus", "Sub-Bus"]
                                                {
                                                    if ui.button(bus_name).clicked() {
                                                        action = Some(MixerAction::AddBusTrack(
                                                            bus_name.to_string(),
                                                        ));
                                                        ui.close_menu();
                                                    }
                                                }
                                                ui.separator();
                                                ui.label(
                                                    RichText::new("VCA Masters")
                                                        .small()
                                                        .color(pal.text_muted),
                                                );
                                                for g in 1u32..=2 {
                                                    let vname = format!("VCA {g}");
                                                    if ui.button(&vname).clicked() {
                                                        action = Some(MixerAction::AddVcaTrack {
                                                            name: vname,
                                                            group: g,
                                                        });
                                                        ui.close_menu();
                                                    }
                                                }
                                            },
                                        );
                                    });
                                });
                        });
                    });
            },
        );

        // Pinned Master strip on the right
        if let Some(a) = mixer_strip::draw_master_strip(
            ui,
            session,
            meters.master_peaks,
            meters.master_lufs,
            meters.scope,
            strip_h,
        ) {
            action = Some(a);
        }
    });

    action
}

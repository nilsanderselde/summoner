// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Pinned Master channel strip extracted from `mixer_strip.rs`.

use crate::command::Command;
use crate::mixer::MixerAction;
use crate::scope::{self, ScopeBuffer};
use crate::session::Session;
use crate::theme;
use egui::{Color32, RichText, Rounding, Stroke, Ui};

pub fn draw_master_strip(
    ui: &mut Ui,
    session: &mut Session,
    peaks: (f32, f32),
    master_lufs: f32,
    telemetry: &summoner_engine::MasterTelemetrySnapshot,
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
                ui.menu_button(RichText::new("Chain v").small(), |ui| {
                    for preset in crate::catalog::QUICK_MASTER_CHAINS {
                        if ui
                            .button(preset.label)
                            .on_hover_text(format!("Load chain: {}", preset.kinds.join(" > ")))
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

                let fader_h = (height - 310.0).clamp(84.0, 224.0);
                ui.horizontal(|ui| {
                    ui.add_space(6.0);
                    crate::mixer_strip::draw_stereo_vertical_meter_with_scale(
                        ui,
                        peaks.0,
                        peaks.1,
                        24.0,
                        fader_h,
                        24,
                        session.project.k_system_scale.as_deref(),
                        true,
                    );
                    ui.add_space(6.0);
                    let mut trim = session.project.transport.master_trim_db;
                    let (changed, reset) = crate::knob::console_fader(
                        ui,
                        ui.id().with("mixer_master_fader"),
                        &mut trim,
                        &crate::knob::FaderSpec {
                            min: -24.0,
                            max: 6.0,
                            default: 0.0,
                            unity: 0.0,
                            height: fader_h,
                            accent: pal.accent,
                        },
                    );
                    if reset {
                        session.apply(Command::SetMasterTrimDb(0.0));
                    } else if changed {
                        session.apply(Command::SetMasterTrimDb(trim));
                    }
                });

                ui.add_space(6.0);
                // Recessed hardware LCD telemetry readout (Trim / Peak / LUFS / CLIP)
                egui::Frame::none()
                    .fill(Color32::from_rgb(10, 14, 18))
                    .stroke(Stroke::new(
                        1.0_f32,
                        if peaks.0 >= 0.99 || peaks.1 >= 0.99 {
                            Color32::from_rgb(0xef, 0x44, 0x44)
                        } else {
                            pal.border
                        },
                    ))
                    .rounding(Rounding::same(4.0))
                    .inner_margin(egui::Margin::symmetric(8.0, 4.0))
                    .show(ui, |ui| {
                        ui.set_min_width(108.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "Trim {:+.1} dB",
                                    session.project.transport.master_trim_db
                                ))
                                .monospace()
                                .small()
                                .color(pal.solo_cyan),
                            );
                            let peak_max = peaks.0.max(peaks.1);
                            ui.label(
                                RichText::new(format!(
                                    "Peak {}",
                                    crate::mixer_strip::format_db(peak_max)
                                ))
                                .monospace()
                                .small()
                                .color(pal.play_green),
                            );
                            let lufs_txt = if master_lufs <= -69.5 {
                                "M -inf LUFS".to_string()
                            } else {
                                format!("M {master_lufs:.1} LUFS")
                            };
                            ui.label(
                                RichText::new(lufs_txt)
                                    .monospace()
                                    .small()
                                    .color(pal.text_muted),
                            );
                            let s_txt = if telemetry.short_term_lufs <= -69.5 {
                                "S -inf | I -inf".to_string()
                            } else {
                                format!(
                                    "S {:.1} | I {:.1}",
                                    telemetry.short_term_lufs, telemetry.integrated_lufs
                                )
                            };
                            ui.label(
                                RichText::new(s_txt)
                                    .monospace()
                                    .small()
                                    .color(pal.text_muted),
                            );
                            if telemetry.true_peak_db > -119.0 {
                                ui.label(
                                    RichText::new(format!(
                                        "TP {:+.1} dBTP",
                                        telemetry.true_peak_db
                                    ))
                                    .monospace()
                                    .small()
                                    .color(
                                        if telemetry.true_peak_db >= -0.1 {
                                            pal.meter_red
                                        } else {
                                            pal.solo_cyan
                                        },
                                    ),
                                );
                            }
                            crate::analyzer::draw_phase_correlation_bar(
                                ui,
                                telemetry.phase_correlation,
                                108.0,
                            );
                            if let Some(ks) = crate::catalog::parse_k_system_scale(
                                session.project.k_system_scale.as_deref(),
                            ) {
                                let k_lbl =
                                    session.project.k_system_scale.as_deref().unwrap_or("K");
                                let (txt, col) = if master_lufs <= -69.5 {
                                    (format!("{k_lbl} -inf"), pal.text_muted)
                                } else {
                                    let hr = crate::catalog::k_system_headroom(master_lufs, ks);
                                    let c = if hr > 4.0 {
                                        pal.meter_red
                                    } else if hr > 0.0 {
                                        pal.mute_amber
                                    } else {
                                        pal.play_green
                                    };
                                    (format!("{k_lbl} {hr:+.1} dBr"), c)
                                };
                                ui.label(RichText::new(txt).monospace().small().color(col));
                            }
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
                        });
                    });

                ui.add_space(6.0);
                let cur_k = session.project.k_system_scale.as_deref().unwrap_or("dBFS");
                egui::ComboBox::from_id_source("master_k_system_scale")
                    .selected_text(format!("Meter: {cur_k}"))
                    .width(96.0)
                    .show_ui(ui, |ui| {
                        for (val, lbl) in [
                            (None, "dBFS (Peak/LUFS)"),
                            (Some("K-12"), "K-12 (Broadcast)"),
                            (Some("K-14"), "K-14 (Pop/EDM)"),
                            (Some("K-20"), "K-20 (Cinema)"),
                        ] {
                            let is_sel = session.project.k_system_scale.as_deref() == val;
                            if ui.selectable_label(is_sel, lbl).clicked() {
                                session.apply(Command::SetKSystemScale(val.map(|s| s.to_string())));
                            }
                        }
                    });

                ui.add_space(6.0);
                let mut tune = session.project.transport.master_tune_cents;
                let (tune_changed, tune_reset) = crate::knob::rotary_knob(
                    ui,
                    ui.id().with("mixer_master_tune_knob"),
                    &mut tune,
                    &crate::knob::KnobSpec {
                        min: -50.0,
                        max: 50.0,
                        default: 0.0,
                        bipolar: true,
                        logarithmic: false,
                        diameter: 28.0,
                        accent: pal.accent,
                        label: "Tune",
                        unit: "c",
                    },
                );
                if tune_reset {
                    session.apply(Command::SetMasterTuneCents(0.0));
                } else if tune_changed {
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

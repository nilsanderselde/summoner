// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Macro knob bar, macro bindings, and cross-track modulation popover for `devices.rs`.

use crate::command::Command;
use crate::session::Session;
use crate::theme::Palette;
use egui::{RichText, Rounding, Stroke, Ui};
use summoner_project::schema::ModulationLinkMode;

/// Render the horizontal performance Macro Knobs bar. Returns a macro name if Automate (`⚡`) is clicked.
/// Render a compact `Ch X CC Y [×]` badge or `Learn CC` button for any mappable target.
#[allow(clippy::too_many_arguments)]
pub(crate) fn show_cc_learn_row(
    ui: &mut Ui,
    session: &mut Session,
    pal: Palette,
    track_id: Option<u64>,
    param_id: &str,
    label_prefix: &str,
    min_val: f32,
    max_val: f32,
    midi_learn_target: &mut Option<MidiLearnTarget>,
) {
    let existing_cc = session
        .project
        .midi_mappings
        .iter()
        .enumerate()
        .find(|(_, m)| m.track_id == track_id && m.param_id == param_id)
        .map(|(idx, m)| (idx, m.channel, m.cc));
    if let Some((map_idx, ch, cc)) = existing_cc {
        ui.horizontal(|ui| {
            let ch_lbl = if ch == 0 {
                "Omni".to_string()
            } else {
                format!("Ch {ch}")
            };
            ui.label(
                RichText::new(format!("{label_prefix}{ch_lbl} CC {cc}"))
                    .small()
                    .color(pal.accent),
            );
            if ui
                .small_button("×")
                .on_hover_text("Remove MIDI CC mapping")
                .clicked()
            {
                session.apply(Command::RemoveMidiMapping { index: map_idx });
            }
        });
    } else {
        let is_learning = midi_learn_target
            .as_ref()
            .is_some_and(|(lt, lp, _, _)| *lt == track_id && lp == param_id);
        let lbl = if is_learning {
            "Listening...".to_string()
        } else if label_prefix.is_empty() {
            "Learn CC".to_string()
        } else {
            format!("Learn {label_prefix}")
        };
        let btn = egui::Button::new(RichText::new(lbl).small().color(if is_learning {
            pal.on_accent
        } else {
            pal.text
        }))
        .fill(if is_learning {
            pal.mute_amber
        } else {
            pal.surface
        });
        if ui
            .add(btn)
            .on_hover_text("Move any hardware MIDI knob/slider to bind it")
            .clicked()
        {
            if is_learning {
                *midi_learn_target = None;
            } else {
                *midi_learn_target = Some((track_id, param_id.to_string(), min_val, max_val));
            }
        }
    }
}

pub fn show_macros_bar(
    ui: &mut Ui,
    session: &mut Session,
    pal: Palette,
    midi_learn_target: &mut Option<MidiLearnTarget>,
) -> Option<String> {
    let mut automate_macro = None;
    let macros = session.project.macro_bindings.clone();
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("MACROS")
                .small()
                .strong()
                .color(pal.text_muted),
        );
        if ui
            .small_button("+ Macro")
            .on_hover_text("Add a multi-target macro knob (automatable in Sequencer)")
            .clicked()
        {
            let name = format!("Macro {}", macros.len() + 1);
            session.apply(Command::AddMacro { name });
        }
        for (mi, m) in macros.iter().enumerate() {
            egui::Frame::none()
                .fill(pal.surface)
                .stroke(Stroke::new(1.0_f32, pal.border))
                .rounding(Rounding::same(5.0))
                .inner_margin(egui::Margin::symmetric(6.0, 2.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.menu_button(
                            RichText::new(&m.name).small().strong().color(pal.accent),
                            |ui| {
                                let buf_id = egui::Id::new(("macro_rename_buf", mi));
                                let mut buf = ui
                                    .ctx()
                                    .data_mut(|d| d.get_temp::<String>(buf_id))
                                    .unwrap_or_else(|| m.name.clone());
                                ui.add(egui::TextEdit::singleline(&mut buf).desired_width(120.0));
                                ui.horizontal(|ui| {
                                    if ui.button("Apply").clicked() && !buf.trim().is_empty() {
                                        session.apply(Command::RenameMacro {
                                            macro_idx: mi,
                                            name: buf.clone(),
                                        });
                                        ui.close_menu();
                                    }
                                    for preset in ["Energy", "Filter", "Space", "Grit"] {
                                        if ui.small_button(preset).clicked() {
                                            session.apply(Command::RenameMacro {
                                                macro_idx: mi,
                                                name: preset.to_string(),
                                            });
                                            buf = preset.to_string();
                                            ui.close_menu();
                                        }
                                    }
                                });
                                ui.ctx().data_mut(|d| d.insert_temp(buf_id, buf));
                                ui.separator();
                                ui.label(
                                    RichText::new("MIDI CC")
                                        .small()
                                        .strong()
                                        .color(pal.text_muted),
                                );
                                show_cc_learn_row(
                                    ui,
                                    session,
                                    pal,
                                    None,
                                    &format!("macro.{}", m.name),
                                    "",
                                    0.0,
                                    1.0,
                                    midi_learn_target,
                                );
                            },
                        )
                        .response
                        .on_hover_text("Click to rename macro");
                        let mut pct = m.value * 100.0;
                        let (changed, reset) = crate::knob::rotary_knob(
                            ui,
                            ui.id().with(("macro_knob", mi)),
                            &mut pct,
                            &crate::knob::KnobSpec {
                                label: "",
                                unit: "%",
                                min: 0.0,
                                max: 100.0,
                                default: 50.0,
                                logarithmic: false,
                                bipolar: false,
                                accent: pal.accent,
                                diameter: 30.0,
                            },
                        );
                        if reset {
                            session.apply(Command::SetMacroValue {
                                macro_idx: mi,
                                value: 0.5,
                            });
                        } else if changed {
                            session.apply(Command::SetMacroValue {
                                macro_idx: mi,
                                value: pct / 100.0,
                            });
                        }
                        if !m.targets.is_empty() {
                            ui.label(
                                RichText::new(format!("[{}]", m.targets.len()))
                                    .small()
                                    .color(pal.text_muted),
                            );
                        }
                        if ui
                            .small_button("⚡")
                            .on_hover_text("Automate this macro in Sequencer")
                            .clicked()
                        {
                            automate_macro = Some(m.name.clone());
                        }
                        if ui
                            .small_button("×")
                            .on_hover_text("Remove macro knob")
                            .clicked()
                        {
                            session.apply(Command::RemoveMacro { macro_idx: mi });
                        }
                    });
                });
        }
    });
    automate_macro
}

/// Render the `Mod` / `Mod*` popover combining cross-track envelope/LFO modulation and macro bindings.
/// Ephemeral MIDI Learn target: `(track_id, param_id, min_val, max_val)`.
pub type MidiLearnTarget = (Option<u64>, String, f32, f32);

#[allow(clippy::too_many_arguments)]
pub fn show_param_mod_menu(
    ui: &mut Ui,
    session: &mut Session,
    pal: Palette,
    tid: u64,
    node_idx: usize,
    param_id: &str,
    min: f32,
    max: f32,
    midi_learn_target: &mut Option<MidiLearnTarget>,
) {
    let existing_mod = session
        .project
        .modulation_links
        .iter()
        .find(|m| {
            m.dest_track_id == tid && m.dest_node_idx == Some(node_idx) && m.param_id == param_id
        })
        .cloned();
    let has_macro_bind = session.project.macro_bindings.iter().any(|mb| {
        mb.targets
            .iter()
            .any(|t| t.track_id == tid && t.node_idx == Some(node_idx) && t.param_id == param_id)
    });
    let mod_label = if existing_mod.is_some() || has_macro_bind {
        RichText::new("Mod*").small().strong().color(pal.solo_cyan)
    } else {
        RichText::new("Mod").small().color(pal.text_muted)
    };
    let mod_sources: Vec<(u64, String)> = session
        .project
        .tracks
        .iter()
        .filter(|t| t.id != tid)
        .map(|t| (t.id, t.name.clone()))
        .collect();
    let macros_snap = session.project.macro_bindings.clone();

    ui.menu_button(mod_label, |ui| {
        ui.set_min_width(184.0);
        ui.label(
            RichText::new("Cross-Track Link")
                .small()
                .strong()
                .color(pal.text_muted),
        );
        let src_name = existing_mod
            .as_ref()
            .and_then(|m| {
                mod_sources
                    .iter()
                    .find(|(id, _)| *id == m.source_track_id)
                    .map(|(_, n)| n.as_str())
            })
            .unwrap_or("Off");
        egui::ComboBox::from_id_source(("dev_mod_src", tid, node_idx, param_id))
            .selected_text(format!("Src: {src_name}"))
            .width(156.0)
            .show_ui(ui, |ui| {
                if ui.selectable_label(existing_mod.is_none(), "Off").clicked() {
                    session.apply(Command::SetParamModulation {
                        dest_track_id: tid,
                        dest_node_idx: node_idx,
                        param_id: param_id.to_string(),
                        source_track_id: None,
                        min,
                        max,
                        depth: 1.0,
                        inverted: false,
                        mode: ModulationLinkMode::EnvelopeFollower,
                    });
                }
                for (sid, sname) in &mod_sources {
                    let is_sel = existing_mod
                        .as_ref()
                        .is_some_and(|m| m.source_track_id == *sid);
                    if ui.selectable_label(is_sel, sname).clicked() {
                        let (m_min, m_max, depth, inv, mode) = existing_mod
                            .as_ref()
                            .map(|m| (m.min, m.max, m.depth, m.inverted, m.mode))
                            .unwrap_or((
                                min,
                                max,
                                1.0,
                                false,
                                ModulationLinkMode::EnvelopeFollower,
                            ));
                        session.apply(Command::SetParamModulation {
                            dest_track_id: tid,
                            dest_node_idx: node_idx,
                            param_id: param_id.to_string(),
                            source_track_id: Some(*sid),
                            min: m_min,
                            max: m_max,
                            depth,
                            inverted: inv,
                            mode,
                        });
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
                    (ModulationLinkMode::EnvelopeFollower, "Env"),
                    (ModulationLinkMode::BipolarAudio, "LFO±"),
                    (ModulationLinkMode::UnipolarPositive, "LFO+"),
                ] {
                    if ui.selectable_label(mode == m, lbl).clicked() {
                        mode = m;
                        changed = true;
                    }
                }
            });
            changed |= ui
                .add(egui::DragValue::new(&mut m_min).speed(0.1).prefix("Min "))
                .changed();
            changed |= ui
                .add(egui::DragValue::new(&mut m_max).speed(0.1).prefix("Max "))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut depth, 0.0..=2.0).text("Depth"))
                .changed();
            changed |= ui.checkbox(&mut inv, "Invert").changed();
            if changed {
                session.apply(Command::SetParamModulation {
                    dest_track_id: tid,
                    dest_node_idx: node_idx,
                    param_id: param_id.to_string(),
                    source_track_id: Some(ml.source_track_id),
                    min: m_min,
                    max: m_max,
                    depth,
                    inverted: inv,
                    mode,
                });
            }
        }

        if !macros_snap.is_empty() {
            ui.separator();
            ui.label(
                RichText::new("Macro Bindings")
                    .small()
                    .strong()
                    .color(pal.text_muted),
            );
            for (mi, mb) in macros_snap.iter().enumerate() {
                let bound = mb.targets.iter().find(|t| {
                    t.track_id == tid && t.node_idx == Some(node_idx) && t.param_id == param_id
                });
                let mut is_bound = bound.is_some();
                if ui.checkbox(&mut is_bound, &mb.name).changed() {
                    if is_bound {
                        session.apply(Command::BindMacroTarget {
                            macro_idx: mi,
                            track_id: tid,
                            node_idx,
                            param_id: param_id.to_string(),
                            min,
                            max,
                            inverted: false,
                        });
                    } else {
                        session.apply(Command::UnbindMacroTarget {
                            macro_idx: mi,
                            track_id: tid,
                            node_idx,
                            param_id: param_id.to_string(),
                        });
                    }
                }
                if let Some(t) = bound {
                    let mut inv = t.inverted;
                    if ui
                        .checkbox(&mut inv, format!("  Invert {}", mb.name))
                        .changed()
                    {
                        session.apply(Command::BindMacroTarget {
                            macro_idx: mi,
                            track_id: tid,
                            node_idx,
                            param_id: param_id.to_string(),
                            min: t.min,
                            max: t.max,
                            inverted: inv,
                        });
                    }
                }
            }
        }
        ui.separator();
        ui.label(
            RichText::new("MIDI CC")
                .small()
                .strong()
                .color(pal.text_muted),
        );
        let map_key = format!("n{node_idx}.{param_id}");
        let existing_cc = session
            .project
            .midi_mappings
            .iter()
            .enumerate()
            .find(|(_, m)| m.track_id == Some(tid) && m.param_id == map_key)
            .map(|(idx, m)| (idx, m.channel, m.cc));
        if let Some((map_idx, ch, cc)) = existing_cc {
            ui.horizontal(|ui| {
                let ch_lbl = if ch == 0 {
                    "Omni".to_string()
                } else {
                    format!("Ch {ch}")
                };
                ui.label(
                    RichText::new(format!("{ch_lbl} CC {cc}"))
                        .small()
                        .color(pal.accent),
                );
                if ui
                    .small_button("×")
                    .on_hover_text("Remove MIDI CC mapping")
                    .clicked()
                {
                    session.apply(Command::RemoveMidiMapping { index: map_idx });
                }
            });
        } else {
            let is_learning = midi_learn_target
                .as_ref()
                .is_some_and(|(lt, lp, _, _)| *lt == Some(tid) && lp == &map_key);
            ui.horizontal_wrapped(|ui| {
                let lbl = if is_learning {
                    "Listening..."
                } else {
                    "Learn CC"
                };
                let btn = egui::Button::new(RichText::new(lbl).small().color(if is_learning {
                    pal.on_accent
                } else {
                    pal.text
                }))
                .fill(if is_learning {
                    pal.mute_amber
                } else {
                    pal.surface
                });
                if ui
                    .add(btn)
                    .on_hover_text(
                        "Move any hardware MIDI knob/slider to bind it to this parameter",
                    )
                    .clicked()
                {
                    if is_learning {
                        *midi_learn_target = None;
                    } else {
                        *midi_learn_target = Some((Some(tid), map_key.clone(), min, max));
                    }
                }
                for quick_cc in [1u8, 74u8] {
                    if ui
                        .small_button(format!("CC{quick_cc}"))
                        .on_hover_text(format!("Quick-bind Omni CC {quick_cc}"))
                        .clicked()
                    {
                        session.apply(Command::UpsertMidiMapping {
                            channel: 0,
                            cc: quick_cc,
                            track_id: Some(tid),
                            param_id: map_key.clone(),
                            min_val: min,
                            max_val: max,
                        });
                    }
                }
            });
        }
    });
}

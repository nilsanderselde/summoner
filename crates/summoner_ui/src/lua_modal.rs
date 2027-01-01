// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Lua Scripts & Automation editor/runner modal (`eval-script` / `test-scripts` / `list-scripts`).

use crate::command::Command;
use crate::session::Session;
use crate::theme;
use egui::{Context, RichText};
use summoner_project::media_export::LuaScriptEngine;

/// Ephemeral UI state for the Lua Scripts modal.
#[derive(Debug, Clone)]
pub struct LuaModalState {
    pub selected_idx: usize,
    pub scratch_code: String,
    pub output_log: String,
}

impl Default for LuaModalState {
    fn default() -> Self {
        Self {
            selected_idx: 0,
            scratch_code: "bpm * 2".to_string(),
            output_log: "Ready — click Eval Script or Run All Tests.".to_string(),
        }
    }
}

/// Render the Lua Scripts & Automation modal window when `open` is true.
pub fn show(
    ctx: &Context,
    open: &mut bool,
    session: &mut Session,
    state: &mut LuaModalState,
    selected_track_id: Option<u64>,
    selected_clip_idx: usize,
) {
    if !*open {
        return;
    }
    let pal = theme::palette(ctx);
    egui::Window::new("Lua Scripts & Automation")
        .open(open)
        .resizable(true)
        .collapsible(false)
        .default_width(520.0)
        .default_height(400.0)
        .show(ctx, |ui| {
            // Toolbar: + New Script, Community Templates, selector, Delete
            ui.horizontal_wrapped(|ui| {
                if ui.button("+ New Script").clicked() {
                    let next = session.project.scripts.len() + 1;
                    session.apply(Command::AddLuaScript {
                        name: format!("Script {next}"),
                        script: "bpm * 2".to_string(),
                    });
                    state.selected_idx = session.project.scripts.len().saturating_sub(1);
                }
                ui.menu_button("Community Templates v", |ui| {
                    for tpl in LuaScriptEngine::list_community_scripts() {
                        if ui
                            .button(format!("{} — {}", tpl.name, tpl.description))
                            .clicked()
                        {
                            session.apply(Command::AddLuaScript {
                                name: tpl.name,
                                script: tpl.code,
                            });
                            state.selected_idx = session.project.scripts.len().saturating_sub(1);
                            ui.close_menu();
                        }
                    }
                    ui.separator();
                    if ui.button("DSP Gain Pass-Through").clicked() {
                        session.apply(Command::AddLuaScript {
                            name: "DSP Unity Test".to_string(),
                            script: "function process(in_sample) return in_sample end".to_string(),
                        });
                        state.selected_idx = session.project.scripts.len().saturating_sub(1);
                        ui.close_menu();
                    }
                });

                if !session.project.scripts.is_empty() {
                    if state.selected_idx >= session.project.scripts.len() {
                        state.selected_idx = session.project.scripts.len() - 1;
                    }
                    let sel_name = session.project.scripts[state.selected_idx].name.clone();
                    egui::ComboBox::from_id_source("lua_script_select")
                        .selected_text(sel_name)
                        .width(150.0)
                        .show_ui(ui, |ui| {
                            for (i, s) in session.project.scripts.iter().enumerate() {
                                ui.selectable_value(&mut state.selected_idx, i, &s.name);
                            }
                        });
                    if ui
                        .small_button("Delete")
                        .on_hover_text("Remove selected project script")
                        .clicked()
                    {
                        session.apply(Command::RemoveLuaScript {
                            index: state.selected_idx,
                        });
                        state.selected_idx = state
                            .selected_idx
                            .min(session.project.scripts.len().saturating_sub(1));
                    }
                }
            });

            ui.separator();

            let (active_code, active_sandbox) =
                if let Some(script_cfg) = session.project.scripts.get(state.selected_idx).cloned() {
                    let mut name = script_cfg.name.clone();
                    let mut code = script_cfg.script.clone();
                    let mut cc_enabled = script_cfg.bound_cc.is_some();
                    let mut cc_num = script_cfg.bound_cc.unwrap_or(1);
                    let mut lane = script_cfg.bound_lane.clone().unwrap_or_default();
                    let mut sandbox_fs = script_cfg.sandbox_fs;
                    let mut dirty = false;

                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Name:").small().color(pal.text_muted));
                        if ui
                            .add(egui::TextEdit::singleline(&mut name).desired_width(130.0))
                            .changed()
                        {
                            dirty = true;
                        }
                        if ui.checkbox(&mut cc_enabled, "CC").changed() {
                            dirty = true;
                        }
                        if cc_enabled
                            && ui
                                .add(egui::DragValue::new(&mut cc_num).range(0..=127))
                                .changed()
                        {
                            dirty = true;
                        }
                        ui.label(RichText::new("Lane:").small().color(pal.text_muted));
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut lane)
                                    .desired_width(100.0)
                                    .hint_text("optional"),
                            )
                            .changed()
                        {
                            dirty = true;
                        }
                        if ui
                            .checkbox(&mut sandbox_fs, "Allow FS")
                            .on_hover_text("Permit sandboxed file I/O within project directory")
                            .changed()
                        {
                            dirty = true;
                        }
                    });

                    if ui
                        .add(
                            egui::TextEdit::multiline(&mut code)
                                .code_editor()
                                .desired_rows(8)
                                .desired_width(f32::INFINITY),
                        )
                        .changed()
                    {
                        dirty = true;
                    }

                    if dirty {
                        session.apply(Command::UpdateLuaScript {
                            index: state.selected_idx,
                            name,
                            script: code.clone(),
                            bound_cc: cc_enabled.then_some(cc_num),
                            bound_lane: (!lane.trim().is_empty()).then_some(lane),
                            sandbox_fs,
                        });
                    }
                    (code, sandbox_fs)
                } else {
                    ui.label(
                        RichText::new(
                            "No project scripts saved yet — scratchpad mode (click + New Script to persist in TOML):",
                        )
                        .small()
                        .color(pal.text_muted),
                    );
                    ui.add(
                        egui::TextEdit::multiline(&mut state.scratch_code)
                            .code_editor()
                            .desired_rows(6)
                            .desired_width(f32::INFINITY),
                    );
                    (state.scratch_code.clone(), false)
                };

            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(RichText::new("Eval Script").strong())
                    .on_hover_text("Evaluate script against active project (matches summon eval-script)")
                    .clicked()
                {
                    let proj_dir = session.path.as_deref().and_then(|p| p.parent());
                    match crate::session_scripts::eval_project_lua_script(
                        &session.project,
                        &active_code,
                        active_sandbox,
                        proj_dir,
                    ) {
                        Ok(res) => {
                            state.output_log = res.clone();
                            session.apply(Command::SetProjectLuaState(Some(res)));
                        }
                        Err(e) => {
                            state.output_log = format!("ERROR: {e}");
                        }
                    }
                }
                if ui
                    .button("Run All Tests")
                    .on_hover_text("Run unit tests across project.scripts (matches summon test-scripts)")
                    .clicked()
                {
                    let results =
                        crate::session_scripts::run_all_project_lua_tests(&session.project);
                    let lines: Vec<String> = results
                        .iter()
                        .map(|r| {
                            let tag = if r.passed { "PASS" } else { "FAIL" };
                            format!("[{tag}] {}: {}", r.test_name, r.message)
                        })
                        .collect();
                    state.output_log = lines.join("\n");
                }
                if let Some(tid) = selected_track_id {
                    if ui
                        .button("Generate Clip")
                        .on_hover_text("Generate scripted 4-step pattern into selected clip")
                        .clicked()
                    {
                        let engine = LuaScriptEngine::new();
                        match engine.generate_clip_script(&active_code) {
                            Ok(steps) => {
                                session.apply(Command::PasteClipSteps {
                                    track_id: tid,
                                    clip_idx: selected_clip_idx,
                                    steps,
                                });
                                state.output_log = "Applied generated Lua steps to clip.".into();
                            }
                            Err(e) => {
                                state.output_log = format!("ERROR: {e}");
                            }
                        }
                    }
                }
            });

            ui.separator();
            ui.label(RichText::new("Output Console:").small().color(pal.text_muted));
            egui::Frame::none()
                .fill(pal.surface)
                .stroke(egui::Stroke::new(1.0_f32, pal.border))
                .rounding(egui::Rounding::same(4.0))
                .inner_margin(egui::Margin::same(6.0))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    egui::ScrollArea::vertical()
                        .max_height(100.0)
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(&state.output_log)
                                    .monospace()
                                    .small()
                                    .color(pal.text),
                            );
                        });
                });
        });
}

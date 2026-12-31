// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Session mutations and headless evaluation helpers for `project.scripts` & `project.lua_state`.

use std::path::Path;
use summoner_project::media_export::{LuaScriptEngine, LuaTestResult, LuaTestRunner};
use summoner_project::schema::{LuaScriptConfig, ProjectConfig};

pub fn add_lua_script(project: &mut ProjectConfig, name: String, script: String) -> bool {
    let trimmed = name.trim();
    let final_name = if trimmed.is_empty() {
        format!("Script {}", project.scripts.len() + 1)
    } else {
        trimmed.to_string()
    };
    project.scripts.push(LuaScriptConfig {
        name: final_name,
        script,
        bound_cc: None,
        bound_lane: None,
        sandbox_fs: false,
    });
    true
}

pub fn update_lua_script(
    project: &mut ProjectConfig,
    index: usize,
    name: String,
    script: String,
    bound_cc: Option<u8>,
    bound_lane: Option<String>,
    sandbox_fs: bool,
) -> bool {
    let Some(entry) = project.scripts.get_mut(index) else {
        return false;
    };
    let next_lane = bound_lane
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let next_cc = bound_cc.map(|c| c.min(127));
    if entry.name == name
        && entry.script == script
        && entry.bound_cc == next_cc
        && entry.bound_lane == next_lane
        && entry.sandbox_fs == sandbox_fs
    {
        return false;
    }
    entry.name = name;
    entry.script = script;
    entry.bound_cc = next_cc;
    entry.bound_lane = next_lane;
    entry.sandbox_fs = sandbox_fs;
    true
}

pub fn remove_lua_script(project: &mut ProjectConfig, index: usize) -> bool {
    if index >= project.scripts.len() {
        return false;
    }
    project.scripts.remove(index);
    true
}

pub fn set_project_lua_state(project: &mut ProjectConfig, state: Option<String>) -> bool {
    let normalized = state.filter(|s| !s.trim().is_empty());
    if project.lua_state == normalized {
        return false;
    }
    project.lua_state = normalized;
    true
}

/// Evaluate a Lua script against `project` honoring sandbox checks (matches `summon eval-script`).
pub fn eval_project_lua_script(
    project: &ProjectConfig,
    code: &str,
    sandbox_fs: bool,
    project_dir: Option<&Path>,
) -> Result<String, String> {
    let engine = LuaScriptEngine::new();
    engine.check_sandboxing(code, sandbox_fs, project_dir)?;
    engine.eval_script(code, project)
}

/// Run Lua unit tests over every script in `project.scripts` (matches `summon test-scripts`).
pub fn run_all_project_lua_tests(project: &ProjectConfig) -> Vec<LuaTestResult> {
    let engine = LuaScriptEngine::new();
    let runner = LuaTestRunner;
    let eval_one = |name: &str, code: &str| match engine.eval_script(code, project) {
        Ok(eval_msg) => {
            let block_res = runner.test_block(name, code);
            if block_res.passed {
                LuaTestResult {
                    test_name: name.to_string(),
                    passed: true,
                    message: eval_msg,
                }
            } else {
                block_res
            }
        }
        Err(err) => LuaTestResult {
            test_name: name.to_string(),
            passed: false,
            message: err,
        },
    };
    if project.scripts.is_empty() {
        vec![eval_one(
            "default_macro_test",
            "function process(in_sample) return in_sample end",
        )]
    } else {
        project
            .scripts
            .iter()
            .enumerate()
            .map(|(idx, s)| {
                let name = if s.name.trim().is_empty() {
                    format!("script_{}", idx + 1)
                } else {
                    s.name.clone()
                };
                eval_one(&name, &s.script)
            })
            .collect()
    }
}

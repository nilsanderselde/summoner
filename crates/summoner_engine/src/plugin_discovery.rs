// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! UI-facing third-party plugin discovery and `NodeConfig` builder (VST3/CLAP/LV2/AU).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use summoner_dsp::plugin_host::{scan_plugin_directory, PluginDescriptor, PluginFormat};
use summoner_dsp::plugin_scanner::{
    default_audiounit_search_paths, default_clap_search_paths, default_lv2_search_paths,
    default_vst3_search_paths, PluginBlacklist, PluginProcessSandbox,
};
use summoner_project::schema::{NodeConfig, PluginStateConfig};

/// UI-friendly metadata for a discovered third-party audio plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredPlugin {
    pub name: String,
    pub vendor: String,
    pub format: String,
    pub path: PathBuf,
    pub category: String,
}

fn format_label(fmt: PluginFormat) -> &'static str {
    match fmt {
        PluginFormat::Vst3 => "VST3",
        PluginFormat::Clap => "CLAP",
        PluginFormat::Vst2 => "VST2",
        PluginFormat::Lv2 => "LV2",
        PluginFormat::AudioUnit => "AudioUnit",
    }
}

fn from_descriptor(desc: PluginDescriptor) -> DiscoveredPlugin {
    DiscoveredPlugin {
        name: desc.name,
        vendor: desc.vendor,
        format: format_label(desc.format).to_string(),
        path: desc.path,
        category: desc.category,
    }
}

/// Return OS-standard search directories for VST3, CLAP, LV2, and AudioUnit plugins.
pub fn default_plugin_search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    dirs.extend(default_vst3_search_paths());
    dirs.extend(default_clap_search_paths());
    dirs.extend(default_lv2_search_paths());
    dirs.extend(default_audiounit_search_paths());
    dirs
}

/// Recursively scan a single directory for VST3/CLAP/LV2/AudioUnit plugins, sorted & deduplicated.
pub fn scan_plugins_in_dir(dir: &Path) -> Vec<DiscoveredPlugin> {
    let mut out: Vec<DiscoveredPlugin> = scan_plugin_directory(dir)
        .into_iter()
        .map(from_descriptor)
        .collect();
    out.sort_by(|a, b| {
        a.name
            .cmp(&b.name)
            .then_with(|| a.format.cmp(&b.format))
            .then_with(|| a.path.cmp(&b.path))
    });
    let mut seen = HashSet::new();
    out.retain(|p| seen.insert(p.path.clone()));
    out
}

/// Scan all OS-standard plugin folders plus any caller-provided extra directories.
pub fn scan_system_plugins(extra_dirs: &[PathBuf]) -> Vec<DiscoveredPlugin> {
    let mut out = Vec::new();
    for dir in default_plugin_search_dirs()
        .into_iter()
        .chain(extra_dirs.iter().cloned())
    {
        if dir.is_dir() {
            out.extend(scan_plugins_in_dir(&dir));
        }
    }
    out.sort_by(|a, b| {
        a.name
            .cmp(&b.name)
            .then_with(|| a.format.cmp(&b.format))
            .then_with(|| a.path.cmp(&b.path))
    });
    let mut seen = HashSet::new();
    out.retain(|p| seen.insert(p.path.clone()));
    out
}

/// Inspect a single plugin file or bundle directory via the isolated sandbox scanner.
pub fn inspect_plugin_file(path: &Path) -> Result<DiscoveredPlugin, String> {
    if path.is_dir() {
        let found = scan_plugins_in_dir(path);
        if let Some(first) = found.into_iter().next() {
            return Ok(first);
        }
    }
    let mut blacklist = PluginBlacklist::new();
    PluginProcessSandbox::scan_isolated(path, 5000, &mut blacklist)
        .map(from_descriptor)
        .map_err(|report| {
            format!(
                "Plugin scan failed ({}): {}",
                report.exit_code, report.signature
            )
        })
}

/// Build a ready-to-insert `NodeConfig` hosting the given discovered plugin.
pub fn node_config_for_plugin(plugin: &DiscoveredPlugin) -> NodeConfig {
    let mut params = HashMap::new();
    params.insert("gain".to_string(), 1.0);
    params.insert("cutoff".to_string(), 1000.0);
    params.insert("mix".to_string(), 1.0);
    params.insert("bypass".to_string(), 0.0);

    let mut state_params = HashMap::new();
    state_params.insert("Gain".to_string(), 1.0);
    state_params.insert("Cutoff".to_string(), 1000.0);
    state_params.insert("Mix".to_string(), 1.0);

    NodeConfig {
        kind: "PluginNode".to_string(),
        params,
        plugin_state: Some(PluginStateConfig {
            plugin_name: plugin.name.clone(),
            plugin_path: plugin.path.to_string_lossy().into_owned(),
            format: plugin.format.clone(),
            is_bypassed: false,
            state_base64: String::new(),
            parameters: state_params,
        }),
    }
}

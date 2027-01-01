// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Device-chain mutations separated from `session.rs`.

use crate::catalog;
use crate::command::DeviceTarget;
use summoner_project::schema::{NodeConfig, ProjectConfig};

pub fn devices_mut(
    project: &mut ProjectConfig,
    target: DeviceTarget,
) -> Option<&mut Vec<NodeConfig>> {
    match target {
        DeviceTarget::Track(id) => project
            .tracks
            .iter_mut()
            .find(|t| t.id == id)
            .map(|t| &mut t.nodes),
        DeviceTarget::Master => Some(&mut project.master_nodes),
    }
}

pub fn apply_device_chain(
    project: &mut ProjectConfig,
    target: DeviceTarget,
    kinds: Vec<String>,
) -> bool {
    let Some(nodes) = devices_mut(project, target) else {
        return false;
    };
    let next_nodes: Vec<NodeConfig> = kinds
        .into_iter()
        .filter(|k| !k.trim().is_empty())
        .map(|k| {
            let params = catalog::default_params_for_kind(&k);
            NodeConfig {
                kind: k,
                params,
                plugin_state: None,
            }
        })
        .collect();
    *nodes = next_nodes;
    if let DeviceTarget::Track(tid) = target {
        if let Some(track) = project.tracks.iter_mut().find(|t| t.id == tid) {
            track.connections.clear();
        }
    }
    true
}

pub fn replace_device_nodes(
    project: &mut ProjectConfig,
    target: DeviceTarget,
    next_nodes: Vec<NodeConfig>,
) -> bool {
    let Some(nodes) = devices_mut(project, target) else {
        return false;
    };
    if *nodes == next_nodes {
        return false;
    }
    *nodes = next_nodes;
    if let DeviceTarget::Track(tid) = target {
        if let Some(track) = project.tracks.iter_mut().find(|t| t.id == tid) {
            track.connections.clear();
        }
    }
    true
}

pub fn add_device(project: &mut ProjectConfig, target: DeviceTarget, kind: String) -> bool {
    let trimmed = kind.trim();
    if trimmed.is_empty() {
        return false;
    }
    let Some(nodes) = devices_mut(project, target) else {
        return false;
    };
    nodes.push(NodeConfig {
        kind: trimmed.to_string(),
        params: catalog::default_params_for_kind(trimmed),
        plugin_state: None,
    });
    true
}

pub fn insert_device_node(
    project: &mut ProjectConfig,
    target: DeviceTarget,
    node: NodeConfig,
) -> bool {
    if node.kind.trim().is_empty() {
        return false;
    }
    let Some(nodes) = devices_mut(project, target) else {
        return false;
    };
    nodes.push(node);
    true
}

fn parse_prefix_idx<'a>(param_id: &'a str, prefixes: &[&str]) -> Option<(&'a str, usize, &'a str)> {
    let prefix_len = prefixes
        .iter()
        .find(|p| {
            param_id.len() > p.len()
                && param_id
                    .get(..p.len())
                    .is_some_and(|head| head.eq_ignore_ascii_case(p))
        })?
        .len();
    let (prefix, rest) = param_id.split_at(prefix_len);
    let (idx_str, param) = rest.split_once('.')?;
    if idx_str.is_empty() || !idx_str.bytes().all(|b| b.is_ascii_digit()) || param.is_empty() {
        return None;
    }
    let idx = idx_str.parse::<usize>().ok()?;
    Some((prefix, idx, param))
}

fn parse_node_prefix(param_id: &str) -> Option<(&str, usize, &str)> {
    parse_prefix_idx(param_id, &["node.", "n"])
}

fn parse_master_node_prefix(param_id: &str) -> Option<(&str, usize, &str)> {
    parse_prefix_idx(param_id, &["master.node.", "master."])
}

fn remap_prefixed_param_with(
    param_id: &mut String,
    parse: fn(&str) -> Option<(&str, usize, &str)>,
    remap: &impl Fn(usize) -> Option<usize>,
) -> bool {
    let Some((prefix, idx, param_name)) = parse(param_id) else {
        return true;
    };
    match remap(idx) {
        Some(new_idx) => {
            if new_idx != idx {
                *param_id = format!("{prefix}{new_idx}.{param_name}");
            }
            true
        }
        None => false,
    }
}

fn remap_opt_node_idx(slot: &mut Option<usize>, remap: &impl Fn(usize) -> Option<usize>) -> bool {
    match *slot {
        Some(idx) => match remap(idx) {
            Some(new_idx) => {
                *slot = Some(new_idx);
                true
            }
            None => false,
        },
        None => true,
    }
}

type NodePrefixParser = fn(&str) -> Option<(&str, usize, &str)>;

fn remap_device_bindings(
    project: &mut ProjectConfig,
    target: DeviceTarget,
    remap: impl Fn(usize) -> Option<usize>,
) {
    let (auto_tid, parse_auto_prefix): (u64, NodePrefixParser) = match target {
        DeviceTarget::Track(tid) => (tid, parse_node_prefix),
        DeviceTarget::Master => (0, parse_master_node_prefix),
    };
    project.automation_lanes.retain_mut(|lane| {
        if lane.track_id != auto_tid {
            return true;
        }
        match lane.node_idx {
            Some(idx) => {
                let Some(new_idx) = remap(idx) else {
                    return false;
                };
                lane.node_idx = Some(new_idx);
                if let Some((prefix, p_idx, param_name)) = parse_auto_prefix(&lane.param_id) {
                    match remap(p_idx) {
                        Some(new_p_idx) if new_p_idx != p_idx => {
                            lane.param_id = format!("{prefix}{new_p_idx}.{param_name}");
                        }
                        None => {
                            lane.param_id = param_name.to_string();
                        }
                        _ => {}
                    }
                }
                true
            }
            None => remap_prefixed_param_with(&mut lane.param_id, parse_auto_prefix, &remap),
        }
    });
    if let DeviceTarget::Track(tid) = target {
        project.modulation_links.retain_mut(|m| {
            if m.dest_track_id != tid {
                return true;
            }
            remap_opt_node_idx(&mut m.dest_node_idx, &remap)
        });
        project.sidechain_routes.retain_mut(|r| {
            if r.dest_track_id != tid {
                return true;
            }
            remap_opt_node_idx(&mut r.dest_node_idx, &remap)
        });
        for mb in &mut project.macro_bindings {
            mb.targets.retain_mut(|t| {
                if t.track_id != tid {
                    return true;
                }
                remap_opt_node_idx(&mut t.node_idx, &remap)
            });
        }
    }
    let mapping_tid = match target {
        DeviceTarget::Track(tid) => Some(tid),
        DeviceTarget::Master => None,
    };
    project.midi_mappings.retain_mut(|m| {
        if m.track_id != mapping_tid {
            return true;
        }
        remap_prefixed_param_with(&mut m.param_id, parse_node_prefix, &remap)
    });
}

pub fn remove_device(project: &mut ProjectConfig, target: DeviceTarget, node_idx: usize) -> bool {
    let Some(nodes) = devices_mut(project, target) else {
        return false;
    };
    if node_idx >= nodes.len() {
        return false;
    }
    nodes.remove(node_idx);
    if let DeviceTarget::Track(tid) = target {
        if let Some(track) = project.tracks.iter_mut().find(|t| t.id == tid) {
            crate::session_graph::prune_connections_for_removed_node(
                &mut track.connections,
                node_idx,
            );
        }
    }
    remap_device_bindings(project, target, |idx| {
        if idx == node_idx {
            None
        } else if idx > node_idx {
            Some(idx - 1)
        } else {
            Some(idx)
        }
    });
    true
}

pub fn move_device(
    project: &mut ProjectConfig,
    target: DeviceTarget,
    from_idx: usize,
    to_idx: usize,
) -> bool {
    let Some(nodes) = devices_mut(project, target) else {
        return false;
    };
    if from_idx >= nodes.len() || to_idx >= nodes.len() || from_idx == to_idx {
        return false;
    }
    let node = nodes.remove(from_idx);
    nodes.insert(to_idx, node);
    if let DeviceTarget::Track(tid) = target {
        if let Some(track) = project.tracks.iter_mut().find(|t| t.id == tid) {
            crate::session_graph::remap_connections_for_moved_node(
                &mut track.connections,
                from_idx,
                to_idx,
            );
        }
    }
    remap_device_bindings(project, target, |idx| {
        if idx == from_idx {
            Some(to_idx)
        } else if from_idx < to_idx && idx > from_idx && idx <= to_idx {
            Some(idx - 1)
        } else if to_idx < from_idx && idx >= to_idx && idx < from_idx {
            Some(idx + 1)
        } else {
            Some(idx)
        }
    });
    true
}

pub fn duplicate_device(
    project: &mut ProjectConfig,
    target: DeviceTarget,
    node_idx: usize,
) -> bool {
    let Some(nodes) = devices_mut(project, target) else {
        return false;
    };
    let Some(src) = nodes.get(node_idx).cloned() else {
        return false;
    };
    nodes.insert(node_idx + 1, src);
    remap_device_bindings(project, target, |idx| {
        Some(if idx > node_idx { idx + 1 } else { idx })
    });
    true
}

pub fn reset_device_params(
    project: &mut ProjectConfig,
    target: DeviceTarget,
    node_idx: usize,
) -> bool {
    let Some(nodes) = devices_mut(project, target) else {
        return false;
    };
    let Some(node) = nodes.get_mut(node_idx) else {
        return false;
    };
    let defaults = catalog::default_params_for_kind(&node.kind);
    if node.params == defaults {
        return false;
    }
    node.params = defaults;
    true
}

pub fn randomize_device_params(
    project: &mut ProjectConfig,
    target: DeviceTarget,
    node_idx: usize,
    amount: f32,
    seed: u64,
) -> bool {
    if !amount.is_finite() {
        return false;
    }
    let Some(nodes) = devices_mut(project, target) else {
        return false;
    };
    let Some(node) = nodes.get_mut(node_idx) else {
        return false;
    };
    if node.params.is_empty() {
        return false;
    }
    let mut keys: Vec<String> = node.params.keys().cloned().collect();
    keys.sort();
    let amt = amount.clamp(0.05, 1.0);
    let mut state = seed ^ 0x9e37_79b9_7f4a_7c15;
    let mut changed = false;
    for k in keys {
        let Some(&cur) = node.params.get(&k) else {
            continue;
        };
        let spec = catalog::param_spec(&k);
        let lower = k.to_ascii_lowercase();
        let (lo, hi) =
            if lower.contains("gain") || lower.contains("level") || lower.contains("volume") {
                (spec.min.max(0.2), spec.max.min(0.95))
            } else {
                (spec.min, spec.max)
            };
        if hi <= lo {
            continue;
        }
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let u = ((state >> 40) as f32) / ((1u64 << 24) as f32);
        let target_val = lo + u * (hi - lo);
        let next = (cur + (target_val - cur) * amt).clamp(lo, hi);
        if (next - cur).abs() > 1e-5 {
            node.params.insert(k, next);
            changed = true;
        }
    }
    changed
}

pub fn set_device_param(
    project: &mut ProjectConfig,
    target: DeviceTarget,
    node_idx: usize,
    param: String,
    value: f32,
) -> bool {
    if !value.is_finite() {
        return false;
    }
    let trimmed = param.trim();
    if trimmed.is_empty() {
        return false;
    }
    let Some(nodes) = devices_mut(project, target) else {
        return false;
    };
    let Some(node) = nodes.get_mut(node_idx) else {
        return false;
    };
    if let Some(&prev) = node.params.get(trimmed) {
        if (prev - value).abs() < 1e-5 {
            return false;
        }
    }
    node.params.insert(trimmed.to_string(), value);
    true
}

pub fn remove_device_param(
    project: &mut ProjectConfig,
    target: DeviceTarget,
    node_idx: usize,
    param: String,
) -> bool {
    let Some(nodes) = devices_mut(project, target) else {
        return false;
    };
    let Some(node) = nodes.get_mut(node_idx) else {
        return false;
    };
    node.params.remove(&param).is_some()
}

pub fn set_device_sample_path(
    project: &mut ProjectConfig,
    target: DeviceTarget,
    node_idx: usize,
    path: Option<String>,
) -> bool {
    let Some(nodes) = devices_mut(project, target) else {
        return false;
    };
    let Some(node) = nodes.get_mut(node_idx) else {
        return false;
    };
    match path.map(|p| p.trim().to_string()).filter(|p| !p.is_empty()) {
        Some(p) => {
            if node
                .plugin_state
                .as_ref()
                .is_some_and(|ps| ps.plugin_path == p && ps.format == "sample_bank")
            {
                return false;
            }
            let name = std::path::Path::new(&p)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&p)
                .to_string();
            node.plugin_state = Some(summoner_project::schema::PluginStateConfig {
                plugin_name: name,
                plugin_path: p,
                format: "sample_bank".to_string(),
                is_bypassed: false,
                state_base64: String::new(),
                parameters: std::collections::HashMap::new(),
            });
            true
        }
        None => {
            if node.plugin_state.is_none() {
                return false;
            }
            node.plugin_state = None;
            true
        }
    }
}

pub fn set_device_plugin_state(
    project: &mut ProjectConfig,
    target: DeviceTarget,
    node_idx: usize,
    plugin_state: Option<summoner_project::schema::PluginStateConfig>,
) -> bool {
    let Some(nodes) = devices_mut(project, target) else {
        return false;
    };
    let Some(node) = nodes.get_mut(node_idx) else {
        return false;
    };
    if node.plugin_state == plugin_state {
        return false;
    }
    let bypass_val = plugin_state
        .as_ref()
        .map(|ps| if ps.is_bypassed { 1.0 } else { 0.0 })
        .unwrap_or(0.0);
    node.plugin_state = plugin_state;
    node.params.insert("bypass".to_string(), bypass_val);
    true
}

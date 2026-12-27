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

pub fn remove_device(project: &mut ProjectConfig, target: DeviceTarget, node_idx: usize) -> bool {
    let Some(nodes) = devices_mut(project, target) else {
        return false;
    };
    if node_idx >= nodes.len() {
        return false;
    }
    nodes.remove(node_idx);
    if let DeviceTarget::Track(tid) = target {
        project.modulation_links.retain_mut(|m| {
            if m.dest_track_id != tid {
                return true;
            }
            match m.dest_node_idx {
                Some(idx) if idx == node_idx => false,
                Some(idx) if idx > node_idx => {
                    m.dest_node_idx = Some(idx - 1);
                    true
                }
                _ => true,
            }
        });
        for mb in &mut project.macro_bindings {
            mb.targets.retain_mut(|t| {
                if t.track_id != tid {
                    return true;
                }
                match t.node_idx {
                    Some(idx) if idx == node_idx => false,
                    Some(idx) if idx > node_idx => {
                        t.node_idx = Some(idx - 1);
                        true
                    }
                    _ => true,
                }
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
        let Some(rest) = m.param_id.strip_prefix('n') else {
            return true;
        };
        let Some((idx_str, param_name)) = rest.split_once('.') else {
            return true;
        };
        let Ok(idx) = idx_str.parse::<usize>() else {
            return true;
        };
        if idx == node_idx {
            false
        } else if idx > node_idx {
            m.param_id = format!("n{}.{param_name}", idx - 1);
            true
        } else {
            true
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

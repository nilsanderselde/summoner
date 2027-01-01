// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Modular patch-cable DAG connection helpers (`TrackConfig::connections`) and
//! BLAKE3-verified `.summondevice` package export/import (`summoner_project::device_package`).

use crate::catalog;
use crate::command::DeviceTarget;
use summoner_project::device_package::{
    decode_rack_package_json, encode_rack_package_json, DeviceCapability, DeviceMacroParam,
    DevicePackage, DeviceSandbox, DeviceType, SemVer,
};
use summoner_project::schema::{ConnectionConfig, NodeConfig, ProjectConfig};

/// Parse `"n0:1"` or `"n2"` into `(node_idx, port_idx)`.
pub fn parse_endpoint(spec: &str) -> Option<(usize, usize)> {
    if let Some((node_str, port_str)) = spec.split_once(':') {
        let n = node_str
            .trim()
            .trim_start_matches('n')
            .parse::<usize>()
            .ok()?;
        let p = port_str.trim().parse::<usize>().ok()?;
        Some((n, p))
    } else {
        let n = spec.trim().trim_start_matches('n').parse::<usize>().ok()?;
        Some((n, 0))
    }
}

/// Return `true` if adding directed edge `from_node -> to_node` creates a self-loop or cycle.
pub fn would_create_cycle(
    node_count: usize,
    existing: &[ConnectionConfig],
    from_node: usize,
    to_node: usize,
) -> bool {
    if from_node == to_node {
        return true;
    }
    if node_count == 0 || from_node >= node_count || to_node >= node_count {
        return true;
    }
    let mut visited = vec![false; node_count];
    let mut stack = vec![to_node];
    while let Some(cur) = stack.pop() {
        if cur == from_node {
            return true;
        }
        if visited[cur] {
            continue;
        }
        visited[cur] = true;
        for conn in existing {
            if let (Some((fn_idx, _)), Some((tn_idx, _))) =
                (parse_endpoint(&conn.from), parse_endpoint(&conn.to))
            {
                if fn_idx == cur && tn_idx < node_count && !visited[tn_idx] {
                    stack.push(tn_idx);
                }
            }
        }
    }
    false
}

/// Return `true` if adding directed track-level routing edge `from_track_id -> to_track_id`
/// (bus target, active aux send, or sidechain/aux route) creates a self-loop or feedback cycle.
pub fn would_create_track_routing_cycle(
    project: &ProjectConfig,
    from_track_id: u64,
    to_track_id: u64,
) -> bool {
    if from_track_id == to_track_id {
        return true;
    }
    let mut edges: Vec<(u64, u64)> = Vec::new();
    for t in &project.tracks {
        if let Some(ref target_name) = t.bus_target {
            if let Some(bus) = project
                .tracks
                .iter()
                .find(|b| b.is_bus_track && b.name == *target_name)
            {
                edges.push((t.id, bus.id));
            }
        }
        for s in &t.sends {
            if s.amount > 0.001 {
                edges.push((t.id, s.target_track_id));
            }
        }
    }
    for r in &project.sidechain_routes {
        edges.push((r.source_track_id, r.dest_track_id));
    }

    let mut visited = std::collections::HashSet::new();
    let mut stack = vec![to_track_id];
    while let Some(cur) = stack.pop() {
        if cur == from_track_id {
            return true;
        }
        if !visited.insert(cur) {
            continue;
        }
        for &(src, dst) in &edges {
            if src == cur && !visited.contains(&dst) {
                stack.push(dst);
            }
        }
    }
    false
}

/// Estimate instantaneous sidechain compressor gain reduction in dB (`-48.0..=0.0`).
pub fn estimate_sidechain_gr_db(source_peak: f32, threshold_db: f32, ratio: f32) -> f32 {
    if !source_peak.is_finite()
        || source_peak <= 1e-6
        || !threshold_db.is_finite()
        || !ratio.is_finite()
        || ratio <= 1.0
    {
        return 0.0;
    }
    let in_db = 20.0 * source_peak.log10();
    let over = (in_db - threshold_db).max(0.0);
    (-over * (1.0 - 1.0 / ratio.max(1.0))).clamp(-48.0, 0.0)
}

pub fn add_track_connection(
    project: &mut ProjectConfig,
    track_id: u64,
    from_node: usize,
    from_port: usize,
    to_node: usize,
    to_port: usize,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let n = track.nodes.len();
    if from_node >= n || to_node >= n {
        return false;
    }
    if would_create_cycle(n, &track.connections, from_node, to_node) {
        return false;
    }
    let from = format!("n{from_node}:{from_port}");
    let to = format!("n{to_node}:{to_port}");
    if track
        .connections
        .iter()
        .any(|c| c.from == from && c.to == to)
    {
        return false;
    }
    track.connections.push(ConnectionConfig { from, to });
    true
}

pub fn remove_track_connection(
    project: &mut ProjectConfig,
    track_id: u64,
    conn_idx: usize,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    if conn_idx >= track.connections.len() {
        return false;
    }
    track.connections.remove(conn_idx);
    true
}

pub fn set_track_connections(
    project: &mut ProjectConfig,
    track_id: u64,
    connections: Vec<ConnectionConfig>,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let n = track.nodes.len();
    let mut cleaned: Vec<ConnectionConfig> = Vec::new();
    for conn in connections {
        let (Some((fn_idx, fp)), Some((tn_idx, tp))) =
            (parse_endpoint(&conn.from), parse_endpoint(&conn.to))
        else {
            continue;
        };
        if fn_idx >= n || tn_idx >= n || would_create_cycle(n, &cleaned, fn_idx, tn_idx) {
            continue;
        }
        let norm = ConnectionConfig {
            from: format!("n{fn_idx}:{fp}"),
            to: format!("n{tn_idx}:{tp}"),
        };
        if !cleaned.contains(&norm) {
            cleaned.push(norm);
        }
    }
    if track.connections == cleaned {
        return false;
    }
    track.connections = cleaned;
    true
}

pub fn apply_track_graph_preset(
    project: &mut ProjectConfig,
    track_id: u64,
    parallel: bool,
) -> bool {
    let n = match project.tracks.iter().find(|t| t.id == track_id) {
        Some(t) => t.nodes.len(),
        None => return false,
    };
    if n < 2 {
        return false;
    }
    let mut conns = Vec::new();
    if !parallel || n == 2 {
        for i in 0..(n - 1) {
            conns.push(ConnectionConfig {
                from: format!("n{i}:0"),
                to: format!("n{}:0", i + 1),
            });
        }
    } else {
        // Fan out n0 -> n1 and n0 -> n2; merge into n3 (if present) and chain the rest.
        conns.push(ConnectionConfig {
            from: "n0:0".to_string(),
            to: "n1:0".to_string(),
        });
        conns.push(ConnectionConfig {
            from: "n0:0".to_string(),
            to: "n2:0".to_string(),
        });
        if n >= 4 {
            conns.push(ConnectionConfig {
                from: "n1:0".to_string(),
                to: "n3:0".to_string(),
            });
            conns.push(ConnectionConfig {
                from: "n2:0".to_string(),
                to: "n3:0".to_string(),
            });
            for i in 3..(n - 1) {
                conns.push(ConnectionConfig {
                    from: format!("n{i}:0"),
                    to: format!("n{}:0", i + 1),
                });
            }
        }
    }
    set_track_connections(project, track_id, conns)
}

/// Remove edges touching `removed_idx` and decrement indices greater than `removed_idx`.
pub fn prune_connections_for_removed_node(
    connections: &mut Vec<ConnectionConfig>,
    removed_idx: usize,
) {
    connections.retain_mut(|conn| {
        let (Some((fn_idx, fp)), Some((tn_idx, tp))) =
            (parse_endpoint(&conn.from), parse_endpoint(&conn.to))
        else {
            return false;
        };
        if fn_idx == removed_idx || tn_idx == removed_idx {
            return false;
        }
        let new_f = if fn_idx > removed_idx {
            fn_idx - 1
        } else {
            fn_idx
        };
        let new_t = if tn_idx > removed_idx {
            tn_idx - 1
        } else {
            tn_idx
        };
        conn.from = format!("n{new_f}:{fp}");
        conn.to = format!("n{new_t}:{tp}");
        true
    });
}

/// Remap connection node indices after moving a device from `from_idx` to `to_idx`.
pub fn remap_connections_for_moved_node(
    connections: &mut [ConnectionConfig],
    from_idx: usize,
    to_idx: usize,
) {
    let map_idx = |idx: usize| -> usize {
        if idx == from_idx {
            to_idx
        } else if from_idx < to_idx && idx > from_idx && idx <= to_idx {
            idx - 1
        } else if to_idx < from_idx && idx >= to_idx && idx < from_idx {
            idx + 1
        } else {
            idx
        }
    };
    for conn in connections.iter_mut() {
        if let (Some((fn_idx, fp)), Some((tn_idx, tp))) =
            (parse_endpoint(&conn.from), parse_endpoint(&conn.to))
        {
            conn.from = format!("n{}:{fp}", map_idx(fn_idx));
            conn.to = format!("n{}:{tp}", map_idx(tn_idx));
        }
    }
}

fn sanitize_pkg_id(raw: &str) -> String {
    let mut s: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    while s.contains("__") {
        s = s.replace("__", "_");
    }
    let trimmed = s.trim_matches('_');
    if trimmed.is_empty() {
        "custom_rack".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Export a track or master device rack (including DAG `connections`) as a BLAKE3-signed
/// `.summondevice` ZIP archive.
pub fn export_target_to_summondevice_bytes(
    project: &ProjectConfig,
    target: DeviceTarget,
    pkg_name: &str,
    author: &str,
) -> Result<Vec<u8>, String> {
    let (nodes, connections) = match target {
        DeviceTarget::Track(tid) => {
            let track = project
                .tracks
                .iter()
                .find(|t| t.id == tid)
                .ok_or_else(|| format!("Track {tid} not found"))?;
            (track.nodes.clone(), track.connections.clone())
        }
        DeviceTarget::Master => (project.master_nodes.clone(), Vec::new()),
    };
    if nodes.is_empty() {
        return Err("No devices in chain to package".to_string());
    }

    let first_kind = nodes[0].kind.to_ascii_lowercase();
    let dev_type = if first_kind.contains("synth")
        || first_kind.contains("osc")
        || first_kind.contains("piano")
        || first_kind.contains("organ")
        || first_kind.contains("sampler")
    {
        DeviceType::Instrument
    } else {
        DeviceType::AudioEffect
    };

    let clean_name = if pkg_name.trim().is_empty() {
        "Summoner Rack"
    } else {
        pkg_name.trim()
    };
    let pkg_id = format!("com.summoner.rack.{}", sanitize_pkg_id(clean_name));
    let dsp_code = format!(
        "// Summoner Device Rack Package: {clean_name}\n// Nodes: {}, Cables: {}\nout1 = in1;\nout2 = in2;\n",
        nodes.len(),
        connections.len()
    );

    let mut pkg = DevicePackage::new(
        &pkg_id,
        clean_name,
        if author.trim().is_empty() {
            "Summoner User"
        } else {
            author.trim()
        },
        SemVer::new(1, 0, 0),
        dev_type,
        vec![DeviceCapability::PureDsp, DeviceCapability::MidiAccess],
        &dsp_code,
    );

    let mut default_preset = std::collections::HashMap::new();
    for (ni, node) in nodes.iter().enumerate() {
        for (pk, &pv) in &node.params {
            let spec = catalog::param_spec(pk);
            let macro_id = format!("n{ni}.{pk}");
            let min_v = spec.min.min(pv);
            let max_v = spec.max.max(pv).max(min_v + 1e-4);
            pkg.add_parameter(DeviceMacroParam::new(
                &macro_id,
                &format!("{} {}", node.kind, pk),
                min_v,
                max_v,
                pv,
                spec.unit,
            ));
            default_preset.insert(macro_id, pv);
        }
    }
    if !default_preset.is_empty() {
        pkg.add_preset("Default", default_preset);
    }

    let payload_bytes = encode_rack_package_json(&nodes, &connections)?;
    pkg.add_sample_asset("rack.json", payload_bytes);

    pkg.export_to_bytes()
        .map_err(|e| format!("Failed to pack .summondevice: {e}"))
}

/// Import and BLAKE3-verify a `.summondevice` ZIP archive under the default `DeviceSandbox`.
pub fn import_summondevice_bytes(
    bytes: &[u8],
) -> Result<(String, Vec<NodeConfig>, Vec<ConnectionConfig>), String> {
    let sandbox = DeviceSandbox::default();
    let pkg = DevicePackage::import_from_bytes(bytes, Some(&sandbox))
        .map_err(|e| format!("Invalid .summondevice package: {e}"))?;

    if let Some(rack_bytes) = pkg.sample_assets.get("rack.json") {
        let payload = decode_rack_package_json(rack_bytes)?;
        if payload.nodes.is_empty() {
            return Err(".summondevice rack payload contains no nodes".to_string());
        }
        return Ok((pkg.manifest.name, payload.nodes, payload.connections));
    }

    // Fallback for standalone Gen DSP packages without an embedded rack layout.
    let mut params = std::collections::HashMap::new();
    if let Some(preset) = pkg.presets.get("Default") {
        params.extend(preset.iter().map(|(k, &v)| (k.clone(), v)));
    }
    let node = NodeConfig {
        kind: "GenCodeNode".to_string(),
        params,
        plugin_state: None,
    };
    Ok((pkg.manifest.name, vec![node], Vec::new()))
}

pub fn import_device_package_into_target(
    project: &mut ProjectConfig,
    target: DeviceTarget,
    nodes: Vec<NodeConfig>,
    connections: Vec<ConnectionConfig>,
) -> bool {
    if nodes.is_empty() {
        return false;
    }
    match target {
        DeviceTarget::Track(tid) => {
            let Some(track) = project.tracks.iter_mut().find(|t| t.id == tid) else {
                return false;
            };
            let base = track.nodes.len();
            track.nodes.extend(nodes);
            if !connections.is_empty() {
                for conn in connections {
                    if let (Some((fn_idx, fp)), Some((tn_idx, tp))) =
                        (parse_endpoint(&conn.from), parse_endpoint(&conn.to))
                    {
                        let shifted = ConnectionConfig {
                            from: format!("n{}:{fp}", base + fn_idx),
                            to: format!("n{}:{tp}", base + tn_idx),
                        };
                        if !track.connections.contains(&shifted) {
                            track.connections.push(shifted);
                        }
                    }
                }
            }
            true
        }
        DeviceTarget::Master => {
            project.master_nodes.extend(nodes);
            true
        }
    }
}

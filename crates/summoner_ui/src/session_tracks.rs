// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Transport, track CRUD, mixer, harmony, and tuning mutations separated from `session.rs`.

use crate::catalog;
use crate::session_starter::{empty_clip, TRACK_PALETTE};
use summoner_project::schema::{NodeConfig, ProjectConfig, TrackConfig, VoiceMode};

pub fn set_bpm(project: &mut ProjectConfig, bpm: f64) -> bool {
    if !bpm.is_finite() {
        return false;
    }
    let next = bpm.clamp(20.0, 300.0);
    if (project.transport.bpm - next).abs() < 1e-6 {
        return false;
    }
    project.transport.bpm = next;
    true
}

pub fn set_loop_enabled(project: &mut ProjectConfig, enabled: bool) -> bool {
    if project.loop_enabled == enabled {
        return false;
    }
    project.loop_enabled = enabled;
    true
}

pub fn set_loop_range(project: &mut ProjectConfig, start: f64, end: f64) -> bool {
    if !start.is_finite() || !end.is_finite() {
        return false;
    }
    let s = start.max(0.0);
    let e = end.max(s + 0.25);
    if (project.loop_start_beat - s).abs() < 1e-6 && (project.loop_end_beat - e).abs() < 1e-6 {
        return false;
    }
    project.loop_start_beat = s;
    project.loop_end_beat = e;
    true
}

pub fn set_master_trim_db(project: &mut ProjectConfig, db: f32) -> bool {
    if !db.is_finite() {
        return false;
    }
    let next = db.clamp(-36.0, 12.0);
    if (project.transport.master_trim_db - next).abs() < 1e-5 {
        return false;
    }
    project.transport.master_trim_db = next;
    true
}

pub fn set_master_tune_cents(project: &mut ProjectConfig, cents: f32) -> bool {
    if !cents.is_finite() {
        return false;
    }
    let next = cents.clamp(-100.0, 100.0);
    if (project.transport.master_tune_cents - next).abs() < 1e-5 {
        return false;
    }
    project.transport.master_tune_cents = next;
    true
}

pub fn add_track(project: &mut ProjectConfig, name: String, instrument: String) -> bool {
    let id = project.next_track_id();
    let color = TRACK_PALETTE[project.tracks.len() % TRACK_PALETTE.len()];
    let nodes = if instrument.trim().is_empty() {
        Vec::new()
    } else {
        vec![NodeConfig {
            params: catalog::default_params_for_kind(&instrument),
            kind: instrument,
            plugin_state: None,
        }]
    };
    let clip_name = format!("{name} 1");
    project.tracks.push(TrackConfig {
        id,
        name,
        gain: 0.8,
        color: Some(color),
        nodes,
        clips: vec![empty_clip(0.0, 16, 0.25, &clip_name)],
        ..Default::default()
    });
    true
}

pub fn remove_track(project: &mut ProjectConfig, track_id: u64) -> bool {
    let removed_bus_name = project
        .tracks
        .iter()
        .find(|t| t.id == track_id && t.is_bus_track)
        .map(|t| t.name.clone());
    let before = project.tracks.len();
    project.tracks.retain(|t| t.id != track_id);
    if project.tracks.len() == before {
        return false;
    }
    if project.reference_track_id == Some(track_id) {
        project.reference_track_id = None;
        project.reference_ab_active = false;
    }
    project
        .sidechain_routes
        .retain(|r| r.source_track_id != track_id && r.dest_track_id != track_id);
    project
        .modulation_links
        .retain(|m| m.source_track_id != track_id && m.dest_track_id != track_id);
    project
        .midi_mappings
        .retain(|m| m.track_id != Some(track_id));
    for mb in &mut project.macro_bindings {
        mb.targets.retain(|t| t.track_id != track_id);
    }
    for t in &mut project.tracks {
        t.sends.retain(|s| s.target_track_id != track_id);
        t.layer_target_ids.retain(|&id| id != track_id);
        if t.sidechain_source_track_id == Some(track_id) {
            t.sidechain_source_track_id = None;
            t.sidechain_audition = false;
        }
        if t.parent_folder_id == Some(track_id) {
            t.parent_folder_id = None;
        }
        if let Some(ref bus_name) = removed_bus_name {
            if t.bus_target.as_deref() == Some(bus_name.as_str()) {
                t.bus_target = None;
                t.send_to_master = true;
            }
        }
    }
    true
}

pub fn rename_track(project: &mut ProjectConfig, track_id: u64, name: String) -> bool {
    let (old_name, is_bus) = {
        let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
            return false;
        };
        if track.name == name {
            return false;
        }
        let old = track.name.clone();
        let bus = track.is_bus_track;
        track.name = name.clone();
        (old, bus)
    };
    if is_bus {
        for t in &mut project.tracks {
            if t.bus_target.as_deref() == Some(old_name.as_str()) {
                t.bus_target = Some(name.clone());
            }
        }
    }
    true
}

pub fn set_track_gain(project: &mut ProjectConfig, track_id: u64, gain: f32) -> bool {
    if !gain.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let next = gain.clamp(0.0, 2.0);
    if (track.gain - next).abs() < 1e-5 {
        return false;
    }
    track.gain = next;
    true
}

pub fn set_track_pan(project: &mut ProjectConfig, track_id: u64, pan: f32) -> bool {
    if !pan.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let next = pan.clamp(-1.0, 1.0);
    if (track.pan - next).abs() < 1e-5 {
        return false;
    }
    track.pan = next;
    true
}

pub fn toggle_track_mute(project: &mut ProjectConfig, track_id: u64) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    track.muted = !track.muted;
    true
}

pub fn toggle_track_solo(project: &mut ProjectConfig, track_id: u64) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    track.soloed = !track.soloed;
    true
}

pub fn set_track_harmony(
    project: &mut ProjectConfig,
    track_id: u64,
    root_note: u8,
    scale_type: String,
    scale_lock: bool,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let root = root_note % 12;
    if track.root_note == root && track.scale_type == scale_type && track.scale_lock == scale_lock {
        return false;
    }
    track.root_note = root;
    track.scale_type = scale_type;
    track.scale_lock = scale_lock;
    true
}

pub fn set_track_tuning(
    project: &mut ProjectConfig,
    track_id: u64,
    edo: Option<u32>,
    root_hz: Option<f32>,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let next_hz = root_hz
        .filter(|h| h.is_finite())
        .map(|h| h.clamp(20.0, 2000.0));
    if track.tuning_edo == edo && track.tuning_root_hz == next_hz {
        return false;
    }
    track.tuning_edo = edo;
    track.tuning_root_hz = next_hz;
    true
}

pub fn set_track_voice_mode(project: &mut ProjectConfig, track_id: u64, mode: VoiceMode) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    if track.voice_mode == mode {
        return false;
    }
    track.voice_mode = mode;
    true
}

pub fn toggle_track_input_monitoring(project: &mut ProjectConfig, track_id: u64) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    if track.is_vca || track.is_bus_track || track.is_return_track || track.is_folder_track {
        return false;
    }
    track.input_monitoring = !track.input_monitoring;
    true
}

pub fn toggle_track_automation_enabled(project: &mut ProjectConfig, track_id: u64) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    if track.is_vca {
        return false;
    }
    track.automation_mode =
        if track.automation_mode == summoner_project::schema::AutomationMode::Off {
            summoner_project::schema::AutomationMode::Read
        } else {
            summoner_project::schema::AutomationMode::Off
        };
    true
}

pub fn set_sample_rate(project: &mut ProjectConfig, sample_rate: u32) -> bool {
    if !matches!(sample_rate, 44_100 | 48_000 | 96_000) {
        return false;
    }
    if project.transport.sample_rate == sample_rate {
        return false;
    }
    project.transport.sample_rate = sample_rate;
    true
}

pub fn apply_harmony_to_all_tracks(
    project: &mut ProjectConfig,
    root_note: u8,
    scale_type: String,
    scale_lock: bool,
) -> bool {
    let trimmed = scale_type.trim();
    if trimmed.is_empty() {
        return false;
    }
    let root = root_note % 12;
    let mut changed = false;
    for t in &mut project.tracks {
        if t.is_vca || t.is_return_track || t.is_folder_track {
            continue;
        }
        if t.root_note != root || t.scale_type != trimmed || t.scale_lock != scale_lock {
            t.root_note = root;
            t.scale_type = trimmed.to_string();
            t.scale_lock = scale_lock;
            changed = true;
        }
    }
    changed
}

pub fn set_track_fine_tune_cents(project: &mut ProjectConfig, track_id: u64, cents: f32) -> bool {
    if !cents.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let next = cents.clamp(-100.0, 100.0);
    if (track.fine_tune_cents - next).abs() < 1e-4 {
        return false;
    }
    track.fine_tune_cents = next;
    true
}

pub fn set_track_split_and_layers(
    project: &mut ProjectConfig,
    track_id: u64,
    split_key: Option<u8>,
    layer_target_ids: Vec<u64>,
) -> bool {
    let valid_ids: std::collections::HashSet<u64> = project
        .tracks
        .iter()
        .filter(|t| t.id != track_id)
        .map(|t| t.id)
        .collect();
    let mut cleaned = Vec::new();
    for id in layer_target_ids {
        if valid_ids.contains(&id) && !cleaned.contains(&id) {
            cleaned.push(id);
        }
    }
    let next_split = split_key.map(|k| k.min(127));
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    if track.split_key == next_split && track.layer_target_ids == cleaned {
        return false;
    }
    track.split_key = next_split;
    track.layer_target_ids = cleaned;
    true
}

pub fn toggle_track_sidechain_audition(project: &mut ProjectConfig, track_id: u64) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    track.sidechain_audition = !track.sidechain_audition;
    true
}

pub fn set_project_tuning_file(project: &mut ProjectConfig, path: Option<String>) -> bool {
    let cleaned = path.and_then(|p| {
        let t = p.trim();
        if t.is_empty() {
            None
        } else {
            Some(t.to_string())
        }
    });
    if project.tuning_file == cleaned {
        return false;
    }
    project.tuning_file = cleaned;
    true
}

pub fn set_k_system_scale(project: &mut ProjectConfig, scale: Option<String>) -> bool {
    let normalized = scale.and_then(|s| match s.trim().to_ascii_uppercase().as_str() {
        "K-12" | "K12" => Some("K-12".to_string()),
        "K-14" | "K14" => Some("K-14".to_string()),
        "K-20" | "K20" => Some("K-20".to_string()),
        _ => None,
    });
    if project.k_system_scale == normalized {
        return false;
    }
    project.k_system_scale = normalized;
    true
}

pub fn toggle_track_input_echo(project: &mut ProjectConfig, track_id: u64) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    track.input_echo = !track.input_echo;
    true
}

pub fn set_track_hardware_io(
    project: &mut ProjectConfig,
    track_id: u64,
    input_channels: Option<(usize, usize)>,
    output_channels: Option<(usize, usize)>,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let in_norm = input_channels.map(|(l, r)| (l.min(31), r.min(31)));
    let out_norm = output_channels.map(|(l, r)| (l.min(31), r.min(31)));
    if track.hardware_input_channels == in_norm && track.hardware_output_channels == out_norm {
        return false;
    }
    track.hardware_input_channels = in_norm;
    track.hardware_output_channels = out_norm;
    true
}

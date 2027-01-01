// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Sub-bus routing, track freeze/unfreeze, and audio clip helpers separated from `session.rs`.

use crate::catalog;
use crate::session_starter::TRACK_PALETTE;
use summoner_project::audio_clip::AudioClipConfig;
use summoner_project::schema::{
    MacroBindingConfig, MacroTargetConfig, ModulationLinkConfig, ModulationLinkMode, NodeConfig,
    ProjectConfig, SoloMode, TrackConfig,
};

/// Strip raw PCM freeze buffers from a cloned project (used before TOML saves and undo snapshots).
pub fn strip_frozen_buffers(project: &mut ProjectConfig) {
    for t in &mut project.tracks {
        if t.frozen_buffer.is_some() || t.is_frozen {
            t.frozen_buffer = None;
            t.is_frozen = false;
        }
    }
}

pub fn add_bus_track(project: &mut ProjectConfig, name: String) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return false;
    }
    // Ensure unique bus name so `bus_target` resolves unambiguously.
    let mut final_name = trimmed.to_string();
    let mut suffix = 2u32;
    while project
        .tracks
        .iter()
        .any(|t| t.is_bus_track && t.name.eq_ignore_ascii_case(&final_name))
    {
        final_name = format!("{trimmed} {suffix}");
        suffix += 1;
    }
    let id = project.next_track_id();
    let color = TRACK_PALETTE[project.tracks.len() % TRACK_PALETTE.len()];
    let nodes = vec![NodeConfig {
        kind: "CompressorNode".to_string(),
        params: catalog::default_params_for_kind("CompressorNode"),
        plugin_state: None,
    }];
    project.tracks.push(TrackConfig {
        id,
        name: final_name,
        gain: 0.85,
        color: Some(color),
        is_bus_track: true,
        solo_safe: true,
        send_to_master: true,
        nodes,
        ..Default::default()
    });
    true
}

pub fn set_track_bus_target(
    project: &mut ProjectConfig,
    track_id: u64,
    bus_target: Option<String>,
) -> bool {
    let target_bus_id = if let Some(ref target_name) = bus_target {
        let Some(bus) = project
            .tracks
            .iter()
            .find(|t| t.is_bus_track && t.name == *target_name)
        else {
            return false;
        };
        Some(bus.id)
    } else {
        None
    };
    if let Some(bus_id) = target_bus_id {
        if crate::session_graph::would_create_track_routing_cycle(project, track_id, bus_id) {
            return false;
        }
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    if track.is_bus_track || track.is_return_track {
        return false;
    }
    let next_master = bus_target.is_none();
    if track.bus_target == bus_target && track.send_to_master == next_master {
        return false;
    }
    track.bus_target = bus_target;
    track.send_to_master = next_master;
    true
}

pub fn toggle_track_freeze(project: &mut ProjectConfig, track_id: u64) -> bool {
    let Some(is_frozen) = project
        .tracks
        .iter()
        .find(|t| t.id == track_id)
        .map(|t| t.is_frozen)
    else {
        return false;
    };
    if is_frozen {
        summoner_engine::unfreeze_track(project, track_id)
    } else {
        summoner_engine::freeze_track_in_place(project, track_id, None).is_ok()
    }
}

pub fn import_audio_clip(
    project: &mut ProjectConfig,
    track_id: u64,
    file_path: String,
    name: String,
    start_beat: f64,
    duration_beats: f64,
) -> bool {
    let fp = file_path.trim();
    if fp.is_empty() || !start_beat.is_finite() || !duration_beats.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let next_idx = track.audio_clips.len() + 1;
    let id = format!("ac_{}_{}", track_id, next_idx);
    let label = if name.trim().is_empty() {
        format!("Audio {next_idx}")
    } else {
        name.trim().to_string()
    };
    let mut clip = AudioClipConfig::new(
        id.clone(),
        label,
        id,
        start_beat.max(0.0),
        duration_beats.clamp(0.25, 256.0),
    );
    clip.file_path = Some(fp.to_string());
    track.audio_clips.push(clip);
    true
}

pub fn remove_audio_clip(project: &mut ProjectConfig, track_id: u64, clip_idx: usize) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    if clip_idx >= track.audio_clips.len() {
        return false;
    }
    track.audio_clips.remove(clip_idx);
    true
}

pub fn set_audio_clip_props(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    gain: f32,
    pitch_shift_semitones: f64,
    harmonize_to_project_scale: bool,
) -> bool {
    if !gain.is_finite() || !pitch_shift_semitones.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track.audio_clips.get_mut(clip_idx) else {
        return false;
    };
    let next_gain = gain.clamp(0.0, 2.0);
    let next_pitch = pitch_shift_semitones.clamp(-24.0, 24.0);
    if (clip.gain - next_gain).abs() < 1e-5
        && (clip.pitch_shift_semitones - next_pitch).abs() < 1e-5
        && clip.harmonize_to_project_scale == harmonize_to_project_scale
    {
        return false;
    }
    clip.gain = next_gain;
    clip.pitch_shift_semitones = next_pitch;
    clip.harmonize_to_project_scale = harmonize_to_project_scale;
    true
}

pub fn set_audio_clip_timing(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    start_beat: f64,
    duration_beats: f64,
) -> bool {
    if !start_beat.is_finite() || !duration_beats.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track.audio_clips.get_mut(clip_idx) else {
        return false;
    };
    let next_start = start_beat.max(0.0);
    let next_dur = duration_beats.clamp(0.25, 256.0);
    if (clip.start_beat - next_start).abs() < 1e-6 && (clip.duration_beats - next_dur).abs() < 1e-6
    {
        return false;
    }
    clip.start_beat = next_start;
    clip.duration_beats = next_dur;
    true
}

#[allow(clippy::too_many_arguments)]
pub fn set_audio_clip_warp(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    warp_enabled: bool,
    warp_mode: summoner_project::audio_clip::ClipWarpMode,
    formant_shift_semitones: f32,
    warp_grain_ms: f32,
    warp_flux: f32,
) -> bool {
    if !formant_shift_semitones.is_finite() || !warp_grain_ms.is_finite() || !warp_flux.is_finite()
    {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track.audio_clips.get_mut(clip_idx) else {
        return false;
    };
    let next_formant = formant_shift_semitones.clamp(-12.0, 12.0);
    let next_grain = warp_grain_ms.clamp(5.0, 200.0);
    let next_flux = warp_flux.clamp(0.0, 1.0);
    if clip.warp_enabled == warp_enabled
        && clip.warp_mode == warp_mode
        && (clip.formant_shift_semitones - next_formant).abs() < 1e-4
        && (clip.warp_grain_ms - next_grain).abs() < 1e-4
        && (clip.warp_flux - next_flux).abs() < 1e-4
    {
        return false;
    }
    clip.warp_enabled = warp_enabled;
    clip.warp_mode = warp_mode;
    clip.formant_shift_semitones = next_formant;
    clip.warp_grain_ms = next_grain;
    clip.warp_flux = next_flux;
    true
}

#[allow(clippy::too_many_arguments)]
pub fn set_audio_clip_playback(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    pan: f32,
    fade_in_beats: f64,
    fade_out_beats: f64,
    is_reversed: bool,
    muted: bool,
) -> bool {
    if !pan.is_finite() || !fade_in_beats.is_finite() || !fade_out_beats.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track.audio_clips.get_mut(clip_idx) else {
        return false;
    };
    let max_fade = clip.duration_beats.max(0.0);
    let next_pan = pan.clamp(-1.0, 1.0);
    let next_fi = fade_in_beats.clamp(0.0, max_fade);
    let next_fo = fade_out_beats.clamp(0.0, max_fade);
    if (clip.pan - next_pan).abs() < 1e-4
        && (clip.fade_in_beats - next_fi).abs() < 1e-6
        && (clip.fade_out_beats - next_fo).abs() < 1e-6
        && clip.is_reversed == is_reversed
        && clip.muted == muted
    {
        return false;
    }
    clip.pan = next_pan;
    clip.fade_in_beats = next_fi;
    clip.fade_out_beats = next_fo;
    clip.is_reversed = is_reversed;
    clip.muted = muted;
    true
}

pub fn set_audio_clip_loop_and_curves(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    loop_enabled: bool,
    loop_length_beats: f64,
    fade_in_curve: summoner_project::audio_clip::FadeCurve,
    fade_out_curve: summoner_project::audio_clip::FadeCurve,
) -> bool {
    if !loop_length_beats.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track.audio_clips.get_mut(clip_idx) else {
        return false;
    };
    let next_len = loop_length_beats.clamp(0.25, 256.0);
    if clip.loop_enabled == loop_enabled
        && (clip.loop_length_beats - next_len).abs() < 1e-6
        && clip.fade_in_curve == fade_in_curve
        && clip.fade_out_curve == fade_out_curve
    {
        return false;
    }
    clip.loop_enabled = loop_enabled;
    clip.loop_length_beats = next_len;
    clip.fade_in_curve = fade_in_curve;
    clip.fade_out_curve = fade_out_curve;
    true
}

pub fn set_audio_clip_stretch_and_offset(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    time_stretch_ratio: f64,
    offset_beats: f64,
) -> bool {
    if !time_stretch_ratio.is_finite() || !offset_beats.is_finite() {
        return false;
    }
    let sr = project.transport.sample_rate.max(1) as f64;
    let bpm = project.transport.bpm.max(1.0);
    let next_stretch = time_stretch_ratio.clamp(0.25, 4.0);
    let next_offset_frames = (offset_beats.max(0.0) * 60.0 / bpm * sr).round() as u64;
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track.audio_clips.get_mut(clip_idx) else {
        return false;
    };
    if (clip.time_stretch_ratio - next_stretch).abs() < 1e-4
        && clip.offset_frames == next_offset_frames
    {
        return false;
    }
    clip.time_stretch_ratio = next_stretch;
    clip.offset_frames = next_offset_frames;
    true
}

pub fn set_track_trim_db(
    project: &mut ProjectConfig,
    track_id: u64,
    input_gain_db: f32,
    output_gain_db: f32,
) -> bool {
    if !input_gain_db.is_finite() || !output_gain_db.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let in_db = input_gain_db.clamp(-24.0, 24.0);
    let out_db = output_gain_db.clamp(-24.0, 24.0);
    if (track.input_gain_db - in_db).abs() < 1e-4 && (track.output_gain_db - out_db).abs() < 1e-4 {
        return false;
    }
    track.input_gain_db = in_db;
    track.output_gain_db = out_db;
    true
}

pub fn set_track_pan_law(
    project: &mut ProjectConfig,
    track_id: u64,
    pan_law: summoner_core::panner::PanLaw,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    if track.pan_law == pan_law {
        return false;
    }
    track.pan_law = pan_law;
    true
}

pub fn set_track_comments(project: &mut ProjectConfig, track_id: u64, comments: String) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    if track.comments == comments {
        return false;
    }
    track.comments = comments;
    true
}

pub fn set_track_midi_channel(
    project: &mut ProjectConfig,
    track_id: u64,
    channel: Option<u8>,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let next = channel.map(|c| c.clamp(1, 16));
    if track.midi_channel_filter == next {
        return false;
    }
    track.midi_channel_filter = next;
    true
}

pub fn set_reference_track(project: &mut ProjectConfig, track_id: Option<u64>) -> bool {
    if let Some(id) = track_id {
        if !project.tracks.iter().any(|t| t.id == id) {
            return false;
        }
    }
    let next_ab = if track_id.is_none() {
        false
    } else {
        project.reference_ab_active
    };
    if project.reference_track_id == track_id && project.reference_ab_active == next_ab {
        return false;
    }
    project.reference_track_id = track_id;
    project.reference_ab_active = next_ab;
    true
}

pub fn toggle_reference_ab(project: &mut ProjectConfig) -> bool {
    if project.reference_track_id.is_none() {
        return false;
    }
    project.reference_ab_active = !project.reference_ab_active;
    true
}

#[allow(clippy::too_many_arguments)]
pub fn set_param_modulation(
    project: &mut ProjectConfig,
    dest_track_id: u64,
    dest_node_idx: usize,
    param_id: String,
    source_track_id: Option<u64>,
    min: f32,
    max: f32,
    depth: f32,
    inverted: bool,
    mode: ModulationLinkMode,
) -> bool {
    let trimmed = param_id.trim();
    if trimmed.is_empty() || !min.is_finite() || !max.is_finite() || !depth.is_finite() {
        return false;
    }
    if !project.tracks.iter().any(|t| t.id == dest_track_id) {
        return false;
    }
    let next_link = match source_track_id {
        None => None,
        Some(src_id) => {
            if src_id == dest_track_id || !project.tracks.iter().any(|t| t.id == src_id) {
                return false;
            }
            Some(ModulationLinkConfig {
                source_track_id: src_id,
                dest_track_id,
                dest_node_idx: Some(dest_node_idx),
                param_id: trimmed.to_string(),
                min,
                max,
                attack_ms: 5.0,
                release_ms: 80.0,
                depth: depth.clamp(0.0, 2.0),
                inverted,
                mode,
                enabled: true,
            })
        }
    };
    let mut next_links: Vec<ModulationLinkConfig> = project
        .modulation_links
        .iter()
        .filter(|m| {
            !(m.dest_track_id == dest_track_id
                && m.dest_node_idx == Some(dest_node_idx)
                && m.param_id == trimmed)
        })
        .cloned()
        .collect();
    if let Some(link) = next_link {
        next_links.push(link);
    }
    if next_links == project.modulation_links {
        return false;
    }
    project.modulation_links = next_links;
    true
}

pub fn add_macro(project: &mut ProjectConfig, name: String) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return false;
    }
    let mut final_name = trimmed.to_string();
    let mut suffix = 2u32;
    while project
        .macro_bindings
        .iter()
        .any(|m| m.name.eq_ignore_ascii_case(&final_name))
    {
        final_name = format!("{trimmed} {suffix}");
        suffix += 1;
    }
    project.macro_bindings.push(MacroBindingConfig {
        name: final_name,
        value: 0.5,
        targets: Vec::new(),
    });
    true
}

pub fn rename_macro(project: &mut ProjectConfig, macro_idx: usize, name: String) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() || macro_idx >= project.macro_bindings.len() {
        return false;
    }
    let old_name = project.macro_bindings[macro_idx].name.clone();
    if old_name == trimmed {
        return false;
    }
    if project
        .macro_bindings
        .iter()
        .enumerate()
        .any(|(i, m)| i != macro_idx && m.name.eq_ignore_ascii_case(trimmed))
    {
        return false;
    }
    project.macro_bindings[macro_idx].name = trimmed.to_string();
    let old_param = format!("macro.{old_name}");
    let new_param = format!("macro.{trimmed}");
    for lane in &mut project.automation_lanes {
        if lane.param_id.eq_ignore_ascii_case(&old_param) {
            lane.param_id = new_param.clone();
        }
    }
    for m in &mut project.midi_mappings {
        if m.track_id.is_none() && m.param_id.eq_ignore_ascii_case(&old_param) {
            m.param_id = new_param.clone();
        }
    }
    true
}

/// Parse Standard MIDI File bytes into a playable `ProjectConfig` (adds default `AetherSynth` on bare tracks).
pub fn import_smf_bytes(bytes: &[u8], name: &str) -> Result<ProjectConfig, String> {
    let smf = summoner_project::smf::SmfData::parse(bytes)?;
    let mut proj = smf.to_project(name);
    for (idx, track) in proj.tracks.iter_mut().enumerate() {
        if track.color.is_none() {
            track.color = Some(TRACK_PALETTE[idx % TRACK_PALETTE.len()]);
        }
        if track.nodes.is_empty() {
            track.nodes.push(NodeConfig {
                kind: "AetherSynth".to_string(),
                params: catalog::default_params_for_kind("AetherSynth"),
                plugin_state: None,
            });
        }
    }
    Ok(proj)
}

/// Export a `ProjectConfig` to Standard MIDI File (Format 1) bytes.
pub fn export_smf_bytes(project: &ProjectConfig) -> Vec<u8> {
    summoner_project::smf::SmfData::from_project(project).to_bytes()
}

pub fn add_vca_track(project: &mut ProjectConfig, name: String, group: u32) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return false;
    }
    let grp = group.clamp(1, 4);
    let id = project.next_track_id();
    let color = TRACK_PALETTE[project.tracks.len() % TRACK_PALETTE.len()];
    project.tracks.push(TrackConfig {
        id,
        name: trimmed.to_string(),
        gain: 1.0,
        color: Some(color),
        is_vca: true,
        vca_group: Some(grp),
        send_to_master: false,
        solo_safe: true,
        ..Default::default()
    });
    true
}

pub fn add_folder_track(project: &mut ProjectConfig, name: String) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return false;
    }
    let id = project.next_track_id();
    let color = TRACK_PALETTE[project.tracks.len() % TRACK_PALETTE.len()];
    project.tracks.push(TrackConfig {
        id,
        name: trimmed.to_string(),
        gain: 1.0,
        color: Some(color),
        is_folder_track: true,
        send_to_master: false,
        solo_safe: true,
        ..Default::default()
    });
    true
}

pub fn set_track_parent_folder(
    project: &mut ProjectConfig,
    track_id: u64,
    parent_folder_id: Option<u64>,
) -> bool {
    if let Some(pid) = parent_folder_id {
        if pid == track_id {
            return false;
        }
        let Some(parent) = project.tracks.iter().find(|t| t.id == pid) else {
            return false;
        };
        if !parent.is_folder_track {
            return false;
        }
        // Reject cycles by walking ancestors up from `pid`.
        let mut cursor = parent.parent_folder_id;
        let mut hops = 0usize;
        while let Some(anc) = cursor {
            if anc == track_id || hops > project.tracks.len() {
                return false;
            }
            cursor = project
                .tracks
                .iter()
                .find(|t| t.id == anc)
                .and_then(|t| t.parent_folder_id);
            hops += 1;
        }
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    if track.is_vca || track.parent_folder_id == parent_folder_id {
        return false;
    }
    track.parent_folder_id = parent_folder_id;
    true
}

pub fn set_track_vca_group(project: &mut ProjectConfig, track_id: u64, group: Option<u32>) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    if track.is_vca {
        return false;
    }
    let next = group.map(|g| g.clamp(1, 4));
    if track.vca_group == next {
        return false;
    }
    track.vca_group = next;
    true
}

pub fn set_track_solo_mode(project: &mut ProjectConfig, track_id: u64, mode: SoloMode) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    if track.solo_mode == mode {
        return false;
    }
    track.solo_mode = mode;
    true
}

pub fn apply_mixer_snapshot(
    project: &mut ProjectConfig,
    snapshot: &summoner_project::mixer_snapshots::MixerSnapshot,
) -> bool {
    let before = project.tracks.clone();
    snapshot.apply(project);
    project.tracks != before
}

pub fn morph_mixer_snapshots(
    project: &mut ProjectConfig,
    a: &summoner_project::mixer_snapshots::MixerSnapshot,
    b: &summoner_project::mixer_snapshots::MixerSnapshot,
    t: f32,
) -> bool {
    if !t.is_finite() {
        return false;
    }
    let alpha = t.clamp(0.0, 1.0);
    let before = project.tracks.clone();
    for track in &mut project.tracks {
        let (Some(sa), Some(sb)) = (a.track_states.get(&track.id), b.track_states.get(&track.id))
        else {
            continue;
        };
        track.gain = sa.gain + (sb.gain - sa.gain) * alpha;
        track.pan = sa.pan + (sb.pan - sa.pan) * alpha;
        track.send_level = sa.send_level + (sb.send_level - sa.send_level) * alpha;
        track.muted = if alpha < 0.5 { sa.muted } else { sb.muted };
        track.soloed = if alpha < 0.5 { sa.soloed } else { sb.soloed };
        for (node_idx, node) in track.nodes.iter_mut().enumerate() {
            let (Some(pa), Some(pb)) =
                (sa.node_params.get(&node_idx), sb.node_params.get(&node_idx))
            else {
                continue;
            };
            for (k, &va) in pa {
                if let Some(&vb) = pb.get(k) {
                    node.params.insert(k.clone(), va + (vb - va) * alpha);
                }
            }
        }
    }
    project.tracks != before
}

pub fn remove_macro(project: &mut ProjectConfig, macro_idx: usize) -> bool {
    if macro_idx >= project.macro_bindings.len() {
        return false;
    }
    let removed_name = project.macro_bindings.remove(macro_idx).name;
    let removed_param = format!("macro.{removed_name}");
    project
        .midi_mappings
        .retain(|m| !(m.track_id.is_none() && m.param_id.eq_ignore_ascii_case(&removed_param)));
    true
}

pub fn set_macro_value(project: &mut ProjectConfig, macro_idx: usize, value: f32) -> bool {
    if !value.is_finite() {
        return false;
    }
    let Some(m) = project.macro_bindings.get_mut(macro_idx) else {
        return false;
    };
    let next = value.clamp(0.0, 1.0);
    if (m.value - next).abs() < 1e-5 {
        return false;
    }
    m.value = next;
    true
}

#[allow(clippy::too_many_arguments)]
pub fn bind_macro_target(
    project: &mut ProjectConfig,
    macro_idx: usize,
    track_id: u64,
    node_idx: usize,
    param_id: String,
    min: f32,
    max: f32,
    inverted: bool,
) -> bool {
    let trimmed = param_id.trim();
    if trimmed.is_empty() || !min.is_finite() || !max.is_finite() {
        return false;
    }
    let Some(m) = project.macro_bindings.get_mut(macro_idx) else {
        return false;
    };
    let next = MacroTargetConfig {
        track_id,
        node_idx: Some(node_idx),
        param_id: trimmed.to_string(),
        min,
        max,
        inverted,
    };
    if let Some(existing) = m
        .targets
        .iter_mut()
        .find(|t| t.track_id == track_id && t.node_idx == Some(node_idx) && t.param_id == trimmed)
    {
        if *existing == next {
            return false;
        }
        *existing = next;
    } else {
        m.targets.push(next);
    }
    true
}

pub fn unbind_macro_target(
    project: &mut ProjectConfig,
    macro_idx: usize,
    track_id: u64,
    node_idx: usize,
    param_id: String,
) -> bool {
    let Some(m) = project.macro_bindings.get_mut(macro_idx) else {
        return false;
    };
    let before = m.targets.len();
    m.targets.retain(|t| {
        !(t.track_id == track_id && t.node_idx == Some(node_idx) && t.param_id == param_id)
    });
    m.targets.len() != before
}

pub fn upsert_midi_mapping(
    project: &mut ProjectConfig,
    channel: u8,
    cc: u8,
    track_id: Option<u64>,
    param_id: String,
    min_val: f32,
    max_val: f32,
) -> bool {
    let trimmed = param_id.trim();
    if trimmed.is_empty() || !min_val.is_finite() || !max_val.is_finite() {
        return false;
    }
    let ch = channel.min(16);
    let cc_num = cc.min(127);
    let next = summoner_project::schema::MidiMappingConfig {
        channel: ch,
        cc: cc_num,
        param_id: trimmed.to_string(),
        track_id,
        mode: summoner_project::schema::ControllerMappingMode::default(),
        min_val,
        max_val,
        soft_takeover: false,
        device_name: None,
    };
    if let Some(existing) = project
        .midi_mappings
        .iter_mut()
        .find(|m| m.track_id == track_id && m.param_id == trimmed)
    {
        if *existing == next {
            return false;
        }
        *existing = next;
    } else {
        project.midi_mappings.push(next);
    }
    true
}

pub fn remove_midi_mapping(project: &mut ProjectConfig, index: usize) -> bool {
    if index >= project.midi_mappings.len() {
        return false;
    }
    project.midi_mappings.remove(index);
    true
}

fn parse_master_node_param(param_id: &str) -> Option<(usize, &str)> {
    let prefix_len = ["master.node.", "master."]
        .iter()
        .find(|p| {
            param_id.len() > p.len()
                && param_id
                    .get(..p.len())
                    .is_some_and(|head| head.eq_ignore_ascii_case(p))
        })?
        .len();
    let rest = &param_id[prefix_len..];
    let (idx_str, param_name) = rest.split_once('.')?;
    if idx_str.is_empty() || !idx_str.bytes().all(|b| b.is_ascii_digit()) || param_name.is_empty() {
        return None;
    }
    let idx = idx_str.parse::<usize>().ok()?;
    Some((idx, param_name))
}

/// Apply an incoming hardware MIDI CC event (`channel_0based` 0..=15, `cc` 0..=127, `value_7bit` 0..=127)
/// to any matching `project.midi_mappings` entries.
pub fn apply_midi_cc(
    session: &mut crate::session::Session,
    channel_0based: u8,
    cc: u8,
    value_7bit: u8,
) -> bool {
    let matches: Vec<summoner_project::schema::MidiMappingConfig> = session
        .project
        .midi_mappings
        .iter()
        .filter(|m| (m.channel == 0 || m.channel == channel_0based + 1) && m.cc == cc)
        .cloned()
        .collect();
    if matches.is_empty() {
        return false;
    }
    let norm = (value_7bit.min(127) as f32) / 127.0;
    let mut any = false;
    for m in matches {
        let val = m.min_val + norm * (m.max_val - m.min_val);
        if let Some(macro_name) = m.param_id.strip_prefix("macro.") {
            if let Some(macro_idx) = session
                .project
                .macro_bindings
                .iter()
                .position(|mb| mb.name == macro_name)
            {
                any |= session.apply(crate::command::Command::SetMacroValue {
                    macro_idx,
                    value: val,
                });
            }
        } else if m.param_id == "track.gain" {
            if let Some(tid) = m.track_id {
                any |= session.apply(crate::command::Command::SetTrackGain {
                    track_id: tid,
                    gain: val,
                });
            }
        } else if m.param_id == "track.pan" {
            if let Some(tid) = m.track_id {
                any |= session.apply(crate::command::Command::SetTrackPan {
                    track_id: tid,
                    pan: val,
                });
            }
        } else if m.param_id == "track.send_level" {
            if let Some(tid) = m.track_id {
                let target_return_id = session
                    .project
                    .tracks
                    .iter()
                    .find(|t| t.id == tid)
                    .and_then(|t| t.sends.first().map(|s| s.target_track_id))
                    .or_else(|| {
                        session
                            .project
                            .tracks
                            .iter()
                            .find(|t| t.is_return_track && t.id != tid)
                            .map(|t| t.id)
                    });
                if let Some(ret_id) = target_return_id {
                    any |= session.apply(crate::command::Command::SetTrackSend {
                        source_track_id: tid,
                        target_return_id: ret_id,
                        amount: val,
                    });
                }
            }
        } else if m.param_id == "master.gain" {
            // Accept either dB ranges (e.g. -24..=12 matching master_trim_db) or
            // linear gain ranges (e.g. 0..=1.5 matching automation_view's master.gain).
            let db = if m.min_val >= 0.0 && m.max_val >= 0.0 && m.min_val <= 2.0 && m.max_val <= 2.0
            {
                if val <= 1e-4 {
                    -36.0
                } else {
                    20.0 * val.log10()
                }
            } else {
                val
            };
            any |= session.apply(crate::command::Command::SetMasterTrimDb(db));
        } else if let Some((node_idx, param_name)) = parse_master_node_param(&m.param_id) {
            any |= session.apply(crate::command::Command::SetDeviceParam {
                target: crate::command::DeviceTarget::Master,
                node_idx,
                param: param_name.to_string(),
                value: val,
            });
        } else if let Some(rest) = m.param_id.strip_prefix('n') {
            if let Some((idx_str, param_name)) = rest.split_once('.') {
                if let Ok(node_idx) = idx_str.parse::<usize>() {
                    let target = match m.track_id {
                        Some(tid) => crate::command::DeviceTarget::Track(tid),
                        None => crate::command::DeviceTarget::Master,
                    };
                    any |= session.apply(crate::command::Command::SetDeviceParam {
                        target,
                        node_idx,
                        param: param_name.to_string(),
                        value: val,
                    });
                }
            }
        }
    }
    any
}

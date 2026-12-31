// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use super::super::factory::NodeFactory;
use super::super::pdc::{
    compute_topological_pdc, ChannelMeter, MasterMeterTelemetry, PdcDelayBuffer,
    WorkStealingGraphScheduler,
};
use super::super::schedule::{
    build_schedule_with_transport_offset_and_tuning, decode_wav_stereo_at_rate,
    is_mixer_automation_param, parse_master_node_param, parse_node_port,
    resolve_lane_events_with_transport, resolve_param_id_for_kind, CompiledAudioClip,
    CompiledMasterAutomationLane, CompiledModulationLink, CompiledSidechainRoute, TrackMeta,
};
use super::super::worker_pool::RtWorkerPool;
use super::{GraphRunner, TrackFilters, MAX_RUNNER_BLOCK_SIZE};
use summoner_core::graph::{Edge, NodeGraph};
use summoner_core::track::Track;
use summoner_dsp::filters::{DcBlockFilter, HighCutFilter, LowCutFilter};
use summoner_project::schema::ProjectConfig;

fn expand_macro_automation_lanes(
    project: &ProjectConfig,
) -> std::borrow::Cow<'_, [summoner_project::schema::AutomationLaneConfig]> {
    if project.macro_bindings.is_empty() {
        return std::borrow::Cow::Borrowed(&project.automation_lanes);
    }
    let mut expanded = project.automation_lanes.clone();
    for binding in &project.macro_bindings {
        if binding.targets.is_empty() {
            continue;
        }
        let macro_param = format!("macro.{}", binding.name);
        let matching: Vec<_> = project
            .automation_lanes
            .iter()
            .filter(|l| {
                l.param_id.eq_ignore_ascii_case(&macro_param)
                    || l.param_id.eq_ignore_ascii_case(&binding.name)
            })
            .collect();
        for target in &binding.targets {
            if matching.is_empty() {
                let norm = binding.value.clamp(0.0, 1.0);
                let t = if target.inverted { 1.0 - norm } else { norm };
                let val = target.min + t * (target.max - target.min);
                expanded.push(summoner_project::schema::AutomationLaneConfig {
                    track_id: target.track_id,
                    param_id: target.param_id.clone(),
                    node_idx: target.node_idx,
                    events: vec![summoner_project::schema::AutomationEventConfig::at_frame(
                        0, val,
                    )],
                });
            } else {
                for src_lane in &matching {
                    let mapped_events = src_lane
                        .events
                        .iter()
                        .map(|ev| {
                            let norm = ev.value.clamp(0.0, 1.0);
                            let t = if target.inverted { 1.0 - norm } else { norm };
                            let mut mapped = *ev;
                            mapped.value = target.min + t * (target.max - target.min);
                            mapped
                        })
                        .collect();
                    expanded.push(summoner_project::schema::AutomationLaneConfig {
                        track_id: target.track_id,
                        param_id: target.param_id.clone(),
                        node_idx: target.node_idx,
                        events: mapped_events,
                    });
                }
            }
        }
    }
    std::borrow::Cow::Owned(expanded)
}

impl GraphRunner {
    pub fn new(project: &ProjectConfig) -> Self {
        type DecodedStereoPair = (std::sync::Arc<Vec<f32>>, std::sync::Arc<Vec<f32>>);
        let library_resolver = summoner_project::library::LibraryResolver::for_project(project);
        let tempo_map =
            (!project.transport.tempo_points.is_empty()).then(|| project.transport.to_tempo_map());
        let expanded_lanes = expand_macro_automation_lanes(project);
        let mut tracks = Vec::new();
        let mut track_meta = Vec::new();
        let mut track_node_offsets = Vec::with_capacity(project.tracks.len());
        let mut decoded_wav_cache: std::collections::HashMap<String, DecodedStereoPair> =
            std::collections::HashMap::new();
        let has_split_or_layer = project
            .tracks
            .iter()
            .any(|t| t.split_key.is_some() || !t.layer_target_ids.is_empty());
        let effective_tracks: std::borrow::Cow<'_, [summoner_project::schema::TrackConfig]> =
            if has_split_or_layer {
                let mut cloned = project.tracks.clone();
                let mut forwarded: Vec<(u64, summoner_project::schema::SequenceConfig)> =
                    Vec::new();
                for src in &mut cloned {
                    let split = src.split_key;
                    if split.is_none() && src.layer_target_ids.is_empty() {
                        continue;
                    }
                    let src_id = src.id;
                    let targets: Vec<u64> = src
                        .layer_target_ids
                        .iter()
                        .copied()
                        .filter(|&id| id != src_id)
                        .collect();
                    if !targets.is_empty() {
                        for seq in src.sequence.iter().chain(src.clips.iter()) {
                            let mut copy = seq.clone();
                            if let Some(sk) = split {
                                for step in &mut copy.steps {
                                    if step.active
                                        && (step.note.round().clamp(0.0, 127.0) as u8) < sk
                                    {
                                        step.active = false;
                                    }
                                }
                            }
                            if copy.steps.iter().any(|s| s.active && !s.muted) {
                                for &tid in &targets {
                                    forwarded.push((tid, copy.clone()));
                                }
                            }
                        }
                    }
                    if let Some(sk) = split {
                        for seq in src.sequence.iter_mut().chain(src.clips.iter_mut()) {
                            for step in &mut seq.steps {
                                if step.active && step.note.round().clamp(0.0, 127.0) as u8 >= sk {
                                    step.active = false;
                                }
                            }
                        }
                    }
                }
                for (tid, clip) in forwarded {
                    if let Some(dst) = cloned.iter_mut().find(|t| t.id == tid) {
                        dst.clips.push(clip);
                    }
                }
                std::borrow::Cow::Owned(cloned)
            } else {
                std::borrow::Cow::Borrowed(&project.tracks)
            };

        for (t_i, tc) in effective_tracks.iter().enumerate() {
            let mut track = Track::new(tc.id, tc.name.clone(), tc.channels);
            track.gain = tc.gain;
            track.pan = tc.pan;
            track.muted = tc.muted;
            track.soloed = tc.soloed;
            track.solo_safe = tc.solo_safe;
            track.phase_flip = tc.phase_flip;
            track.input_gain_db = tc.input_gain_db;
            track.output_gain_db = tc.output_gain_db;
            track.tuning_edo = tc.tuning_edo;
            track.tuning_root_hz = tc.tuning_root_hz;
            track.fine_tune_cents = tc.fine_tune_cents;
            track.input_monitoring = tc.input_monitoring || tc.input_echo;
            track.armed_for_recording = tc.record_armed;

            let effective_sc_src = tc.sidechain_source_track_id.or_else(|| {
                project
                    .sidechain_routes
                    .iter()
                    .find(|r| r.enabled && r.dest_track_id == tc.id)
                    .map(|r| r.source_track_id)
            });
            let mut layer_target_indices = [0usize; 4];
            let mut layer_target_len = 0usize;
            for &lid in &project.tracks[t_i].layer_target_ids {
                if lid == tc.id || layer_target_len >= 4 {
                    continue;
                }
                if let Some(l_idx) = project.tracks.iter().position(|t| t.id == lid) {
                    layer_target_indices[layer_target_len] = l_idx;
                    layer_target_len += 1;
                }
            }

            track_meta.push(TrackMeta {
                id: tc.id,
                name: tc.name.clone(),
                is_return_track: tc.is_return_track,
                is_bus_track: tc.is_bus_track,
                is_vca: tc.is_vca,
                vca_target_ids: tc.vca_target_ids.clone(),
                vca_group: tc.vca_group,
                mute_group: tc.mute_group,
                solo_safe: tc.solo_safe,
                send_to_master: tc.send_to_master,
                bus_target: tc.bus_target.clone(),
                sidechain_source_track_id: effective_sc_src,
                sidechain_audition: tc.sidechain_audition,
                sends: tc.sends.clone(),
                legacy_send_level: tc.send_level,
                hardware_input_channels: tc.hardware_input_channels,
                hardware_output_channels: tc.hardware_output_channels,
                automation_enabled: tc.automation_mode
                    != summoner_project::schema::AutomationMode::Off,
                is_folder_track: tc.is_folder_track,
                parent_folder_id: tc.parent_folder_id,
                pan_law: tc.pan_law,
                stereo_width: tc.stereo_width,
                solo_mode: tc.solo_mode,
                split_key: tc.split_key,
                layer_target_indices,
                layer_target_len,
            });

            let mut node_offset: usize = 0;
            if !tc.connections.is_empty() {
                let mut dag =
                    NodeGraph::new(tc.name.clone(), MAX_RUNNER_BLOCK_SIZE, tc.channels.max(2));
                dag.parallel_execution = false;
                for nc in &tc.nodes {
                    if let Some(node) =
                        NodeFactory::create_node_with_rate(nc, project.transport.sample_rate)
                    {
                        dag.add_node(node);
                    } else {
                        eprintln!("Warning: Unknown node kind '{}'", nc.kind);
                    }
                }
                for conn in &tc.connections {
                    if let (Some((f_node, f_port)), Some((t_node, t_port))) =
                        (parse_node_port(&conn.from), parse_node_port(&conn.to))
                    {
                        dag.add_edge(Edge {
                            from_node: f_node,
                            from_port: f_port,
                            to_node: t_node,
                            to_port: t_port,
                        });
                    }
                }
                dag.compile();
                track.add_node(Box::new(dag));
            } else {
                if let Some(ref preset_uri) = tc.instrument_preset {
                    match crate::pack_loader::load_instrument_preset_node(
                        &library_resolver,
                        preset_uri,
                        project.transport.sample_rate,
                    ) {
                        Ok(node) => {
                            track.add_node(node);
                            node_offset = 1;
                        }
                        Err(e) => {
                            eprintln!(
                                "Warning: Failed to load instrument_preset '{}': {}",
                                preset_uri, e
                            );
                        }
                    }
                }
                for nc in &tc.nodes {
                    if let Some(node) =
                        NodeFactory::create_node_with_rate(nc, project.transport.sample_rate)
                    {
                        track.add_node(node);
                    } else {
                        eprintln!("Warning: Unknown node kind '{}'", nc.kind);
                    }
                }
            }
            track_node_offsets.push(node_offset);
            let events = build_schedule_with_transport_offset_and_tuning(
                tc,
                &expanded_lanes,
                &project.transport,
                node_offset,
                project.tuning_file.as_deref(),
            );
            track.set_schedule(events);
            tracks.push(track);
        }
        let mut track_filters = Vec::new();
        for tc in &project.tracks {
            let dc_block = if tc.dc_block {
                Some([DcBlockFilter::new(), DcBlockFilter::new()])
            } else {
                None
            };
            let low_cut = tc
                .low_cut_hz
                .map(|hz| [LowCutFilter::new(hz), LowCutFilter::new(hz)]);
            let high_cut = tc
                .high_cut_hz
                .map(|hz| [HighCutFilter::new(hz), HighCutFilter::new(hz)]);
            track_filters.push(TrackFilters {
                dc_block,
                low_cut,
                high_cut,
            });
        }

        // Calculate topological PDC delays across Regular -> Folder -> Return -> Bus (M2.2)
        let (pdc_delays, total_pdc_latency_samples) = compute_topological_pdc(&tracks, &track_meta);
        let mut pdc_buffers = Vec::with_capacity(tracks.len());
        for delay in pdc_delays {
            pdc_buffers.push(PdcDelayBuffer::new(delay));
        }
        let worker_count = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4);
        let scheduler = WorkStealingGraphScheduler::new(&track_meta, worker_count);
        let max_stage_width = (0..4)
            .map(|stage| scheduler.stage_slice(stage).len())
            .max()
            .unwrap_or(0);
        let worker_pool = if max_stage_width >= 2 && worker_count > 1 {
            Some(RtWorkerPool::new(
                (worker_count - 1).min(max_stage_width - 1).min(7),
            ))
        } else {
            None
        };

        let mut track_buffers = Vec::with_capacity(project.tracks.len());
        let mut track_in_buffers = Vec::with_capacity(project.tracks.len());
        let mut track_post_fader_buffers = Vec::with_capacity(project.tracks.len());
        let mut track_audio_clips = Vec::with_capacity(project.tracks.len());
        let mut frozen_buffers = Vec::with_capacity(project.tracks.len());
        let mut track_mixer_lanes = Vec::with_capacity(project.tracks.len());
        for tc in &project.tracks {
            track_buffers.push([
                Box::new([0.0f32; MAX_RUNNER_BLOCK_SIZE]),
                Box::new([0.0f32; MAX_RUNNER_BLOCK_SIZE]),
            ]);
            track_in_buffers.push([
                Box::new([0.0f32; MAX_RUNNER_BLOCK_SIZE]),
                Box::new([0.0f32; MAX_RUNNER_BLOCK_SIZE]),
            ]);
            track_post_fader_buffers.push([
                Box::new([0.0f32; MAX_RUNNER_BLOCK_SIZE]),
                Box::new([0.0f32; MAX_RUNNER_BLOCK_SIZE]),
            ]);
            frozen_buffers.push(if tc.is_frozen {
                tc.frozen_buffer.clone()
            } else {
                None
            });
            let mut mixer_lanes: Vec<summoner_project::schema::AutomationLaneConfig> =
                expanded_lanes
                    .iter()
                    .filter(|l| {
                        let (target_node, clean_param) = l.resolved_target();
                        l.track_id == tc.id
                            && target_node.is_none()
                            && is_mixer_automation_param(clean_param)
                    })
                    .cloned()
                    .collect();
            for lane in &mut mixer_lanes {
                lane.events = resolve_lane_events_with_transport(
                    lane,
                    &project.transport,
                    tempo_map.as_ref(),
                );
            }
            track_mixer_lanes.push(mixer_lanes);

            let mut compiled_clips = Vec::with_capacity(tc.audio_clips.len());
            let any_lane_solo = tc.arranger_lanes.iter().any(|l| l.soloed);
            for clip in &tc.audio_clips {
                let lane_silenced = tc
                    .arranger_lanes
                    .iter()
                    .find(|l| l.lane_index == clip.lane_index)
                    .map(|l| l.muted || (any_lane_solo && !l.soloed))
                    .unwrap_or(any_lane_solo);
                if lane_silenced {
                    continue;
                }
                let resolved_path = clip.file_path.as_deref().or_else(|| {
                    project
                        .assets
                        .iter()
                        .find(|a| a.id == clip.asset_id)
                        .map(|a| a.path.as_str())
                });
                if let Some(p_str) = resolved_path {
                    let cached = if let Some(pair) = decoded_wav_cache.get(p_str) {
                        Some(pair.clone())
                    } else {
                        let path = std::path::Path::new(p_str);
                        let decoded_opt = if path.is_file() {
                            decode_wav_stereo_at_rate(path, project.transport.sample_rate).or_else(
                                || {
                                    crate::pack_loader::decode_audio_uri_stereo_at_rate(
                                        &library_resolver,
                                        p_str,
                                        project.transport.sample_rate,
                                    )
                                },
                            )
                        } else {
                            crate::pack_loader::decode_audio_uri_stereo_at_rate(
                                &library_resolver,
                                p_str,
                                project.transport.sample_rate,
                            )
                        };
                        if let Some((sl, sr)) = decoded_opt {
                            let pair = (std::sync::Arc::new(sl), std::sync::Arc::new(sr));
                            decoded_wav_cache.insert(p_str.to_string(), pair.clone());
                            Some(pair)
                        } else {
                            None
                        }
                    };
                    if let Some((samples_l, samples_r)) = cached {
                        let mut effective_pitch_semitones = clip.pitch_shift_semitones as f32;
                        if clip.harmonize_to_project_scale && !samples_l.is_empty() {
                            let (key_root, _) = if !project.transport.key_points.is_empty() {
                                project.transport.active_key_at_beat(clip.start_beat)
                            } else {
                                (tc.root_note, tc.scale_type.as_str())
                            };
                            let analysis = summoner_dsp::detect_bpm_and_key(
                                &samples_l,
                                project.transport.sample_rate,
                            );
                            let mut delta =
                                (key_root % 12) as i32 - (analysis.root_note % 12) as i32;
                            if delta > 6 {
                                delta -= 12;
                            } else if delta < -6 {
                                delta += 12;
                            }
                            effective_pitch_semitones += delta as f32;
                        }

                        let needs_warp = clip.warp_enabled
                            || clip.harmonize_to_project_scale
                            || !clip.warp_markers.is_empty()
                            || effective_pitch_semitones.abs() > 1e-3
                            || ((clip.time_stretch_ratio - 1.0).abs() > 1e-3
                                && clip.warp_mode
                                    != summoner_project::audio_clip::ClipWarpMode::RePitch);

                        if needs_warp && !samples_l.is_empty() {
                            let total_src = samples_l.len().min(samples_r.len());
                            let start = (clip.offset_frames as usize).min(total_src);
                            let end = clip
                                .duration_frames
                                .map(|d| (start + d as usize).min(total_src))
                                .unwrap_or(total_src);
                            let src_l = &samples_l[start..end];
                            let src_r = &samples_r[start..end];
                            let frames_per_beat = (project.transport.sample_rate as f64 * 60.0)
                                / project.transport.bpm.max(1.0);
                            let target_len =
                                ((clip.duration_beats * frames_per_beat).round() as usize).max(1);
                            let mode = match clip.warp_mode {
                                summoner_project::audio_clip::ClipWarpMode::Beats => {
                                    summoner_dsp::WarpMode::Beats
                                }
                                summoner_project::audio_clip::ClipWarpMode::Tones => {
                                    summoner_dsp::WarpMode::Tones
                                }
                                summoner_project::audio_clip::ClipWarpMode::Texture => {
                                    summoner_dsp::WarpMode::Texture
                                }
                                summoner_project::audio_clip::ClipWarpMode::Complex => {
                                    summoner_dsp::WarpMode::Complex
                                }
                                summoner_project::audio_clip::ClipWarpMode::RePitch => {
                                    summoner_dsp::WarpMode::RePitch
                                }
                                summoner_project::audio_clip::ClipWarpMode::SpectralIdm => {
                                    summoner_dsp::WarpMode::SpectralIdm
                                }
                            };
                            let mut engine =
                                summoner_dsp::ElasticWarpEngine::new(project.transport.sample_rate)
                                    .with_mode(mode)
                                    .with_pitch_semitones(effective_pitch_semitones)
                                    .with_formant_semitones(clip.formant_shift_semitones)
                                    .with_grain_ms(clip.warp_grain_ms)
                                    .with_flux(clip.warp_flux);

                            for m in &clip.warp_markers {
                                let rel_src = (m.source_frame as usize).saturating_sub(start);
                                let tgt_frame = ((m.target_beat * frames_per_beat).round()
                                    as usize)
                                    .min(target_len);
                                engine.add_marker(rel_src, tgt_frame);
                            }
                            let (wl, wr) = engine.warp_stereo(src_l, src_r, target_len);
                            compiled_clips.push(CompiledAudioClip {
                                config: clip.clone(),
                                samples_l: std::sync::Arc::new(wl),
                                samples_r: std::sync::Arc::new(wr),
                                pre_warped: true,
                            });
                        } else {
                            compiled_clips.push(CompiledAudioClip {
                                config: clip.clone(),
                                samples_l: std::sync::Arc::clone(&samples_l),
                                samples_r: std::sync::Arc::clone(&samples_r),
                                pre_warped: false,
                            });
                        }
                    }
                }
            }
            track_audio_clips.push(compiled_clips);
        }

        let mut sidechain_routes = Vec::new();
        for r in &project.sidechain_routes {
            if !r.enabled {
                continue;
            }
            if let (Some(src_idx), Some(dest_idx)) = (
                project
                    .tracks
                    .iter()
                    .position(|t| t.id == r.source_track_id),
                project.tracks.iter().position(|t| t.id == r.dest_track_id),
            ) {
                if src_idx != dest_idx {
                    let dest_offset = track_node_offsets.get(dest_idx).copied().unwrap_or(0);
                    sidechain_routes.push(CompiledSidechainRoute {
                        source_idx: src_idx,
                        dest_idx,
                        dest_node_idx: r.dest_node_idx.map(|idx| idx + dest_offset),
                        send_gain: r.send_gain,
                        is_pre_fader: r.is_pre_fader,
                        hpf_hz: r.hpf_hz,
                        lpf_hz: r.lpf_hz,
                        threshold_db: r.threshold_db,
                        ratio: r.ratio,
                        attack_ms: r.attack_ms,
                        release_ms: r.release_ms,
                        route_to_aux_input: r.route_to_aux_input,
                        env_state: 0.0,
                        hpf_state: 0.0,
                        lpf_state: 0.0,
                        current_gr_db: 0.0,
                    });
                }
            }
        }
        let track_telemetry = vec![[ChannelMeter::default(); 2]; tracks.len()];
        let reference_track_idx = project
            .reference_track_id
            .and_then(|id| project.tracks.iter().position(|t| t.id == id));
        let reference_ab_active = project.reference_ab_active;

        let mut modulation_links = Vec::new();
        for m in &project.modulation_links {
            if !m.enabled {
                continue;
            }
            if let (Some(src_idx), Some(dest_idx)) = (
                project
                    .tracks
                    .iter()
                    .position(|t| t.id == m.source_track_id),
                project.tracks.iter().position(|t| t.id == m.dest_track_id),
            ) {
                let dest_kind = m
                    .dest_node_idx
                    .and_then(|idx| project.tracks[dest_idx].nodes.get(idx))
                    .map(|n| n.kind.as_str());
                let dest_offset = track_node_offsets.get(dest_idx).copied().unwrap_or(0);
                modulation_links.push(CompiledModulationLink {
                    source_idx: src_idx,
                    dest_idx,
                    dest_node_idx: m.dest_node_idx.map(|idx| idx + dest_offset),
                    param_id: resolve_param_id_for_kind(dest_kind, &m.param_id),
                    min: m.min,
                    max: m.max,
                    attack_ms: m.attack_ms,
                    release_ms: m.release_ms,
                    depth: m.depth.clamp(0.0, 2.0),
                    inverted: m.inverted,
                    mode: m.mode,
                    env_state: 0.0,
                    last_value: m.min,
                });
            }
        }

        let mut master_gain_lane: Option<summoner_project::schema::AutomationLaneConfig> =
            expanded_lanes
                .iter()
                .find(|l| {
                    let (target_node, clean_param) = l.resolved_target();
                    target_node.is_none() && clean_param.eq_ignore_ascii_case("master.gain")
                })
                .cloned();
        if let Some(ref mut lane) = master_gain_lane {
            lane.events =
                resolve_lane_events_with_transport(lane, &project.transport, tempo_map.as_ref());
        }

        let mut master_nodes = Vec::with_capacity(project.master_nodes.len());
        for nc in &project.master_nodes {
            if let Some(node) =
                NodeFactory::create_node_with_rate(nc, project.transport.sample_rate)
            {
                master_nodes.push(node);
            } else {
                eprintln!("Warning: Unknown master_nodes kind '{}'", nc.kind);
            }
        }

        let mut master_node_lanes = Vec::new();
        for lane in expanded_lanes.iter() {
            let target = if let Some((idx, param)) = parse_master_node_param(&lane.param_id) {
                Some((idx, param))
            } else if lane.track_id == 0 {
                let (target_node, clean_param) = lane.resolved_target();
                target_node.and_then(|idx| {
                    if clean_param.eq_ignore_ascii_case("master.gain") {
                        None
                    } else {
                        Some((idx, clean_param))
                    }
                })
            } else {
                None
            };
            if let Some((node_idx, clean_param)) = target {
                if node_idx < master_nodes.len() && !lane.events.is_empty() {
                    let target_kind = project.master_nodes.get(node_idx).map(|n| n.kind.as_str());
                    let param_id = resolve_param_id_for_kind(target_kind, clean_param);
                    let events = resolve_lane_events_with_transport(
                        lane,
                        &project.transport,
                        tempo_map.as_ref(),
                    );
                    master_node_lanes.push(CompiledMasterAutomationLane {
                        node_idx,
                        param_id,
                        events,
                    });
                }
            }
        }

        Self {
            tracks,
            track_meta,
            track_filters,
            pdc_buffers,
            total_pdc_latency_samples,
            scheduler,
            parallel_execution: true,
            worker_pool,
            track_audio_clips,
            frozen_buffers,
            track_mixer_lanes,
            sidechain_routes,
            modulation_links,
            track_telemetry,
            reference_track_idx,
            reference_ab_active,
            master_trim_db: project.transport.master_trim_db,
            master_gain_lane,
            master_nodes,
            master_node_lanes,
            telemetry: MasterMeterTelemetry::default(),
            true_peak_meter: summoner_dsp::TruePeakMeter::new(),
            lufs_meter: summoner_dsp::EbuR128LoudnessMeter::default(),
            scratch_l: Box::new([0.0f32; MAX_RUNNER_BLOCK_SIZE]),
            scratch_r: Box::new([0.0f32; MAX_RUNNER_BLOCK_SIZE]),
            track_buffers,
            track_in_buffers,
            track_post_fader_buffers,
        }
    }
}

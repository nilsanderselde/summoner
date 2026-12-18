// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use super::factory::NodeFactory;
use super::pdc::{
    compute_topological_pdc, ChannelMeter, MasterMeterTelemetry, PdcDelayBuffer, SoakTestReport,
    WorkStealingGraphScheduler,
};
use super::schedule::{
    build_schedule_with_transport, decode_wav_stereo_at_rate, eval_sorted_events_at_frame,
    is_mixer_automation_param, parse_node_port, CompiledAudioClip, CompiledSidechainRoute,
    TrackMeta,
};
use super::worker_pool::{RtWorkerPool, SyncSliceMut};
use summoner_core::graph::{Edge, NodeGraph};
use summoner_core::track::Track;
use summoner_dsp::filters::{DcBlockFilter, HighCutFilter, LowCutFilter};
use summoner_project::schema::ProjectConfig;

pub(super) const MAX_RUNNER_BLOCK_SIZE: usize = 8192;

pub struct TrackFilters {
    pub dc_block: Option<[DcBlockFilter; 2]>,
    pub low_cut: Option<[LowCutFilter; 2]>,
    pub high_cut: Option<[HighCutFilter; 2]>,
}

pub struct GraphRunner {
    pub tracks: Vec<Track>,
    pub track_meta: Vec<TrackMeta>,
    pub track_filters: Vec<TrackFilters>,
    pub pdc_buffers: Vec<PdcDelayBuffer>,
    pub total_pdc_latency_samples: usize,
    pub scheduler: WorkStealingGraphScheduler,
    pub parallel_execution: bool,
    worker_pool: Option<RtWorkerPool>,
    pub track_audio_clips: Vec<Vec<CompiledAudioClip>>,
    pub frozen_buffers: Vec<Option<Vec<f32>>>,
    pub track_mixer_lanes: Vec<Vec<summoner_project::schema::AutomationLaneConfig>>,
    pub sidechain_routes: Vec<CompiledSidechainRoute>,
    pub track_telemetry: Vec<[ChannelMeter; 2]>,
    pub reference_track_idx: Option<usize>,
    pub reference_ab_active: bool,
    pub master_trim_db: f32,
    pub telemetry: MasterMeterTelemetry,
    pub true_peak_meter: summoner_dsp::TruePeakMeter,
    pub lufs_meter: summoner_dsp::EbuR128LoudnessMeter,
    scratch_l: Box<[f32; MAX_RUNNER_BLOCK_SIZE]>,
    scratch_r: Box<[f32; MAX_RUNNER_BLOCK_SIZE]>,
    track_buffers: Vec<[Box<[f32; MAX_RUNNER_BLOCK_SIZE]>; 2]>,
    track_in_buffers: Vec<[Box<[f32; MAX_RUNNER_BLOCK_SIZE]>; 2]>,
    track_post_fader_buffers: Vec<[Box<[f32; MAX_RUNNER_BLOCK_SIZE]>; 2]>,
}

impl GraphRunner {
    pub fn new(project: &ProjectConfig) -> Self {
        type DecodedStereoPair = (std::sync::Arc<Vec<f32>>, std::sync::Arc<Vec<f32>>);
        let library_resolver = summoner_project::library::LibraryResolver::for_project(project);
        let mut tracks = Vec::new();
        let mut track_meta = Vec::new();
        let mut decoded_wav_cache: std::collections::HashMap<String, DecodedStereoPair> =
            std::collections::HashMap::new();
        for tc in &project.tracks {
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
            track.input_monitoring = tc.input_monitoring;
            track.armed_for_recording = tc.record_armed;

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
                sidechain_source_track_id: tc.sidechain_source_track_id,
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
            });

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
                        Ok(node) => track.add_node(node),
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
            let events =
                build_schedule_with_transport(tc, &project.automation_lanes, &project.transport);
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
            let mut mixer_lanes: Vec<summoner_project::schema::AutomationLaneConfig> = project
                .automation_lanes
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
                lane.events = lane
                    .resolved_sorted_events(project.transport.sample_rate, project.transport.bpm);
            }
            track_mixer_lanes.push(mixer_lanes);

            let mut compiled_clips = Vec::with_capacity(tc.audio_clips.len());
            for clip in &tc.audio_clips {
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
                    sidechain_routes.push(CompiledSidechainRoute {
                        source_idx: src_idx,
                        dest_idx,
                        dest_node_idx: r.dest_node_idx,
                        send_gain: r.send_gain,
                        is_pre_fader: r.is_pre_fader,
                        hpf_hz: r.hpf_hz,
                        lpf_hz: r.lpf_hz,
                        threshold_db: r.threshold_db,
                        ratio: r.ratio,
                        attack_ms: r.attack_ms,
                        release_ms: r.release_ms,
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
            track_telemetry,
            reference_track_idx,
            reference_ab_active,
            master_trim_db: project.transport.master_trim_db,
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

    /// Returns the post-fader, post-pan, post-sidechain stereo block `(left, right)`
    /// captured for `track_idx` during the most recent `process_block` call (zero-alloc).
    pub fn track_post_fader_block(
        &self,
        track_idx: usize,
        block_size: usize,
    ) -> Option<(&[f32], &[f32])> {
        let len = block_size.min(MAX_RUNNER_BLOCK_SIZE);
        self.track_post_fader_buffers
            .get(track_idx)
            .map(|buf| (&buf[0][..len], &buf[1][..len]))
    }

    pub fn process_block(
        &mut self,
        block_size: usize,
        ctx: &summoner_core::node::ProcessContext,
        out_buffers: &mut [&mut [summoner_core::audio::Sample]],
    ) {
        self.process_block_with_input(block_size, ctx, None, out_buffers);
    }

    /// Enable or disable parallel multi-core stage execution (always zero-alloc).
    pub fn set_parallel_execution(&mut self, enabled: bool) {
        self.parallel_execution = enabled;
    }

    /// Number of background OS worker threads attached to this `GraphRunner`.
    pub fn active_worker_count(&self) -> usize {
        self.worker_pool
            .as_ref()
            .map_or(0, RtWorkerPool::worker_count)
    }

    /// Total stage batches executed by background worker threads (diagnostic counter).
    pub fn parallel_batches_executed(&self) -> u64 {
        self.worker_pool
            .as_ref()
            .map_or(0, RtWorkerPool::worker_batches_executed)
    }

    /// Borrow the left channel output buffer rendered for track `track_idx` during the last block.
    pub fn track_buffer_left(&self, track_idx: usize) -> Option<&[f32]> {
        self.track_buffers.get(track_idx).map(|b| &b[0][..])
    }

    /// Recompute full cross-bus/folder/return topological PDC offsets after graph/node edits (M2.2).
    pub fn recalculate_pdc(&mut self) {
        let (delays, total) = compute_topological_pdc(&self.tracks, &self.track_meta);
        self.total_pdc_latency_samples = total;
        for (buf, delay) in self.pdc_buffers.iter_mut().zip(delays) {
            buf.set_delay(delay);
        }
    }

    pub fn total_pdc_latency_samples(&self) -> usize {
        self.total_pdc_latency_samples
    }

    pub fn track_pdc_delay_samples(&self, track_idx: usize) -> usize {
        self.pdc_buffers
            .get(track_idx)
            .map_or(0, |b| b.delay_samples())
    }

    /// Execute a multi-track headless soak and deterministic mutation fuzz check (M2.3 / REL-3).
    pub fn run_zero_alloc_soak_and_fuzz(
        num_tracks: usize,
        blocks: usize,
        block_size: usize,
    ) -> Result<SoakTestReport, String> {
        use summoner_core::allocator::AllocGuard;
        let bs = block_size.clamp(16, MAX_RUNNER_BLOCK_SIZE);

        let build_proj = || {
            let mut proj = summoner_project::create_default_project("M2 Soak Session");
            proj.tracks.clear();
            let reg_count = num_tracks.saturating_sub(2);
            for idx in 0..reg_count {
                proj.tracks.push(summoner_project::schema::TrackConfig {
                    id: (idx + 1) as u64,
                    name: format!("Synth {}", idx + 1),
                    gain: 0.25,
                    bus_target: if idx % 2 == 0 {
                        Some("Main Bus".to_string())
                    } else {
                        None
                    },
                    is_frozen: true,
                    frozen_buffer: Some(vec![0.01f32; bs * 2]),
                    ..Default::default()
                });
            }
            if num_tracks >= 2 {
                proj.tracks.push(summoner_project::schema::TrackConfig {
                    id: (reg_count + 1) as u64,
                    name: "FX Return".to_string(),
                    is_return_track: true,
                    ..Default::default()
                });
                proj.tracks.push(summoner_project::schema::TrackConfig {
                    id: (reg_count + 2) as u64,
                    name: "Main Bus".to_string(),
                    is_bus_track: true,
                    ..Default::default()
                });
            }
            proj
        };

        let proj_a = build_proj();
        let proj_b = build_proj();
        let mut runner_a = GraphRunner::new(&proj_a);
        let mut runner_b = GraphRunner::new(&proj_b);

        let mut out_l = vec![0.0f32; bs];
        let mut out_r = vec![0.0f32; bs];
        let mut out_b_l = vec![0.0f32; bs];
        let mut out_b_r = vec![0.0f32; bs];
        let ctx = summoner_core::node::ProcessContext::new(48000, 128.0, 0);

        // Warm-up block
        runner_a.process_block(bs, &ctx, &mut [&mut out_l, &mut out_r]);
        runner_b.process_block(bs, &ctx, &mut [&mut out_b_l, &mut out_b_r]);

        let mut peak_abs = 0.0f32;
        let mut nan_or_inf = false;
        let track_len = runner_a.tracks.len().max(1);

        {
            let _guard = AllocGuard::new();
            for blk in 0..blocks {
                let mut blk_ctx = ctx.clone();
                blk_ctx.frame_position = (blk * bs) as u64;
                let mut_idx = blk % track_len;
                runner_a.tracks[mut_idx].gain = if blk % 4 == 0 { 0.5 } else { 0.25 };
                runner_b.tracks[mut_idx].gain = runner_a.tracks[mut_idx].gain;

                runner_a.process_block(bs, &blk_ctx, &mut [&mut out_l, &mut out_r]);
                runner_b.process_block(bs, &blk_ctx, &mut [&mut out_b_l, &mut out_b_r]);

                for i in 0..bs {
                    let s = out_l[i].abs().max(out_r[i].abs());
                    if !out_l[i].is_finite() || !out_r[i].is_finite() {
                        nan_or_inf = true;
                    }
                    if s > peak_abs {
                        peak_abs = s;
                    }
                }
            }
        }

        let deterministic_parity = out_l
            .iter()
            .zip(out_b_l.iter())
            .all(|(a, b)| (a - b).abs() < 1e-6)
            && out_r
                .iter()
                .zip(out_b_r.iter())
                .all(|(a, b)| (a - b).abs() < 1e-6);

        Ok(SoakTestReport {
            num_tracks: runner_a.tracks.len(),
            blocks_rendered: blocks,
            frames_rendered: (blocks * bs) as u64,
            nan_or_inf_detected: nan_or_inf,
            peak_abs_sample: peak_abs,
            tasks_dispatched: runner_a.scheduler.tasks_dispatched,
            deterministic_parity,
        })
    }

    #[allow(clippy::needless_range_loop)]
    pub fn process_block_with_input(
        &mut self,
        block_size: usize,
        ctx: &summoner_core::node::ProcessContext,
        in_buffers: Option<&[&[summoner_core::audio::Sample]]>,
        out_buffers: &mut [&mut [summoner_core::audio::Sample]],
    ) {
        let block_size = block_size.min(MAX_RUNNER_BLOCK_SIZE);
        for out in out_buffers.iter_mut() {
            out[..block_size].fill(0.0);
        }
        for tb in self.track_buffers.iter_mut() {
            tb[0][..block_size].fill(0.0);
            tb[1][..block_size].fill(0.0);
        }
        for tib in self.track_in_buffers.iter_mut() {
            tib[0][..block_size].fill(0.0);
            tib[1][..block_size].fill(0.0);
        }
        for tpf in self.track_post_fader_buffers.iter_mut() {
            tpf[0][..block_size].fill(0.0);
            tpf[1][..block_size].fill(0.0);
        }

        let any_soloed = self.tracks.iter().any(|t| t.soloed);
        let master_trim = 10.0f32.powf(self.master_trim_db / 20.0);

        // Mute groups evaluation
        let mut muted_groups = [false; 32];
        for (idx, meta) in self.track_meta.iter().enumerate() {
            if let Some(g) = meta.mute_group {
                let g_idx = (g as usize) % 32;
                if self.tracks[idx].muted {
                    muted_groups[g_idx] = true;
                }
            }
        }

        // VCA evaluation, Folder mute inheritance, and solo routing propagation (all stack-only / zero-alloc)
        const MAX_FAST_MIX_TRACKS: usize = 512;
        let num_tracks = self.tracks.len();
        let mut vca_gains = [1.0f32; MAX_FAST_MIX_TRACKS];
        let mut vca_muted = [false; MAX_FAST_MIX_TRACKS];
        let mut folder_muted = [false; MAX_FAST_MIX_TRACKS];
        let mut implicit_solo_safe = [false; MAX_FAST_MIX_TRACKS];

        for (vca_idx, vca_meta) in self.track_meta.iter().enumerate() {
            if vca_meta.is_vca && vca_idx < MAX_FAST_MIX_TRACKS {
                let vca_gain = self.tracks[vca_idx].gain;
                let is_v_muted = self.tracks[vca_idx].muted;
                for (t_idx, t_meta) in self.track_meta.iter().enumerate() {
                    if t_idx == vca_idx || t_idx >= MAX_FAST_MIX_TRACKS {
                        continue;
                    }
                    let matches_target = vca_meta.vca_target_ids.contains(&t_meta.id);
                    let matches_group =
                        vca_meta.vca_group.is_some() && vca_meta.vca_group == t_meta.vca_group;
                    if matches_target || matches_group {
                        vca_gains[t_idx] *= vca_gain;
                        if is_v_muted {
                            vca_muted[t_idx] = true;
                        }
                    }
                }
            }
        }

        for idx in 0..num_tracks.min(MAX_FAST_MIX_TRACKS) {
            if let Some(fid) = self.track_meta[idx].parent_folder_id {
                if let Some(f_idx) = self.track_meta.iter().position(|m| m.id == fid) {
                    if self.tracks[f_idx].muted {
                        folder_muted[idx] = true;
                    }
                }
            }
        }

        if any_soloed {
            // Downward propagation: soloing a folder or subgroup bus keeps its direct child tracks audible
            for idx in 0..num_tracks.min(MAX_FAST_MIX_TRACKS) {
                if self.tracks[idx].soloed
                    && (self.track_meta[idx].is_folder_track || self.track_meta[idx].is_bus_track)
                {
                    let parent_id = self.track_meta[idx].id;
                    let parent_name = &self.track_meta[idx].name;
                    for c_idx in 0..num_tracks.min(MAX_FAST_MIX_TRACKS) {
                        if c_idx == idx {
                            continue;
                        }
                        let c_meta = &self.track_meta[c_idx];
                        let in_folder = self.track_meta[idx].is_folder_track
                            && c_meta.parent_folder_id == Some(parent_id);
                        let in_bus = self.track_meta[idx].is_bus_track
                            && c_meta.bus_target.as_deref().is_some_and(|b| {
                                b == parent_name || b.parse::<u64>().ok() == Some(parent_id)
                            });
                        if in_folder || in_bus {
                            implicit_solo_safe[c_idx] = true;
                        }
                    }
                }
            }
            // Upward propagation: soloed/active tracks keep parent folders, buses, and targeted returns audible
            for _ in 0..3 {
                for idx in 0..num_tracks.min(MAX_FAST_MIX_TRACKS) {
                    if !(self.tracks[idx].soloed || implicit_solo_safe[idx]) {
                        continue;
                    }
                    if let Some(fid) = self.track_meta[idx].parent_folder_id {
                        if let Some(f_idx) = self.track_meta.iter().position(|m| m.id == fid) {
                            if f_idx < MAX_FAST_MIX_TRACKS {
                                implicit_solo_safe[f_idx] = true;
                            }
                        }
                    }
                    if let Some(ref bus_name) = self.track_meta[idx].bus_target {
                        if let Some(b_idx) = self.track_meta.iter().position(|m| {
                            m.name == *bus_name || bus_name.parse::<u64>().ok() == Some(m.id)
                        }) {
                            if b_idx < MAX_FAST_MIX_TRACKS {
                                implicit_solo_safe[b_idx] = true;
                            }
                        }
                    }
                    for send in &self.track_meta[idx].sends {
                        if !send.muted && send.amount > 0.0 {
                            if let Some(r_idx) = self
                                .track_meta
                                .iter()
                                .position(|m| m.id == send.target_track_id)
                            {
                                if r_idx < MAX_FAST_MIX_TRACKS {
                                    implicit_solo_safe[r_idx] = true;
                                }
                            }
                        }
                    }
                    if self.track_meta[idx].legacy_send_level > 0.0 {
                        if let Some(r_idx) = self.track_meta.iter().position(|m| m.is_return_track)
                        {
                            if r_idx < MAX_FAST_MIX_TRACKS {
                                implicit_solo_safe[r_idx] = true;
                            }
                        }
                    }
                }
            }
        }

        let ref_ab_idx = if self.reference_ab_active {
            self.reference_track_idx.filter(|&i| i < num_tracks)
        } else {
            None
        };
        let any_pfl = any_soloed
            && ref_ab_idx.is_none()
            && (0..num_tracks).any(|i| {
                self.tracks[i].soloed
                    && self.track_meta[i].solo_mode == summoner_project::schema::SoloMode::Pfl
            });

        // Process in 4 topological stages using lock-free atomic stage work-stealing claims:
        // Stage 0: Regular audio/synth tracks
        // Stage 1: Folder stack tracks (receive children)
        // Stage 2: Return tracks (receive aux sends)
        // Stage 3: Subgroup bus tracks (receive subgroup routing / folders)
        let mix_flags = StageMixFlags {
            ref_ab_idx,
            any_soloed,
            muted_groups: &muted_groups,
            folder_muted: &folder_muted,
            vca_muted: &vca_muted,
            implicit_solo_safe: &implicit_solo_safe,
        };
        let out_channels_cap = out_buffers.len().min(2);
        let parallel_enabled = self.parallel_execution;

        for stage in 0..4 {
            let stage_len = self.scheduler.stage_slice(stage).len();
            if stage_len == 0 {
                continue;
            }
            self.scheduler.reset_stage();
            self.scheduler.tasks_dispatched += stage_len as u64;

            // Phase A: Disjoint per-track DSP synthesis/insert chain & PDC across RT worker pool.
            {
                let scheduler = &self.scheduler;
                let tracks_view = SyncSliceMut::new(&mut self.tracks);
                let filters_view = SyncSliceMut::new(&mut self.track_filters);
                let pdc_view = SyncSliceMut::new(&mut self.pdc_buffers);
                let track_in_view = SyncSliceMut::new(&mut self.track_in_buffers);
                let track_buf_view = SyncSliceMut::new(&mut self.track_buffers);
                let track_meta = &self.track_meta;
                let frozen_buffers = &self.frozen_buffers;
                let track_audio_clips = &self.track_audio_clips;
                let worker_pool = &self.worker_pool;

                let phase_a_work = || {
                    while let Some(track_idx) = scheduler.claim_next(stage) {
                        let meta = &track_meta[track_idx];
                        // Safety: `WorkStealingGraphScheduler::claim_next` assigns each `track_idx`
                        // in `stage` exclusively to a single thread; `tracks`, `track_filters`,
                        // `pdc_buffers`, `track_in_buffers`, and `track_buffers` are indexed solely
                        // at `track_idx` with no cross-track aliasing.
                        let track = unsafe { tracks_view.get_mut_disjoint(track_idx) };
                        if !track_is_audible_in_stage(
                            track_idx,
                            track.muted,
                            track.soloed,
                            meta,
                            &mix_flags,
                        ) {
                            continue;
                        }
                        let frozen = frozen_buffers.get(track_idx).and_then(|f| f.as_deref());
                        if frozen.is_none() && meta.sidechain_audition {
                            continue;
                        }
                        let filters = unsafe { filters_view.get_mut_disjoint(track_idx) };
                        let pdc = unsafe { pdc_view.get_mut_disjoint(track_idx) };
                        let track_in = unsafe { track_in_view.get_mut_disjoint(track_idx) };
                        let track_out = unsafe { track_buf_view.get_mut_disjoint(track_idx) };
                        let clips = track_audio_clips
                            .get(track_idx)
                            .map(Vec::as_slice)
                            .unwrap_or(&[]);

                        process_single_track_dsp(
                            block_size,
                            out_channels_cap,
                            ctx,
                            in_buffers,
                            track,
                            meta,
                            clips,
                            frozen,
                            filters,
                            pdc,
                            track_in,
                            track_out,
                        );
                    }
                };

                if parallel_enabled && stage_len >= 2 {
                    if let Some(ref pool) = worker_pool {
                        pool.execute_stage(&phase_a_work);
                    } else {
                        phase_a_work();
                    }
                } else {
                    phase_a_work();
                }
            }

            // Phase B: Fixed-order deterministic sidechain ducking, telemetry, sends & bus/master mix.
            for stage_pos in 0..stage_len {
                let track_idx = self.scheduler.stage_slice(stage)[stage_pos];
                let meta = &self.track_meta[track_idx];
                if !track_is_audible_in_stage(
                    track_idx,
                    self.tracks[track_idx].muted,
                    self.tracks[track_idx].soloed,
                    meta,
                    &mix_flags,
                ) {
                    continue;
                }

                let frozen = self
                    .frozen_buffers
                    .get(track_idx)
                    .and_then(|f| f.as_deref());
                if frozen.is_none() && meta.sidechain_audition {
                    self.scratch_l[..block_size].fill(0.0);
                    self.scratch_r[..block_size].fill(0.0);
                    if let Some(src_id) = meta.sidechain_source_track_id {
                        if let Some(src_idx) = self.track_meta.iter().position(|m| m.id == src_id) {
                            let src_l = &self.track_buffers[src_idx][0][..block_size];
                            let src_r = &self.track_buffers[src_idx][1][..block_size];
                            self.scratch_l[..block_size].copy_from_slice(src_l);
                            self.scratch_r[..block_size].copy_from_slice(src_r);
                        }
                    }
                    self.pdc_buffers[track_idx].process_block(
                        &mut self.scratch_l[..block_size],
                        &mut self.scratch_r[..block_size],
                    );
                    self.track_buffers[track_idx][0][..block_size]
                        .copy_from_slice(&self.scratch_l[..block_size]);
                    self.track_buffers[track_idx][1][..block_size]
                        .copy_from_slice(&self.scratch_r[..block_size]);
                } else {
                    self.scratch_l[..block_size]
                        .copy_from_slice(&self.track_buffers[track_idx][0][..block_size]);
                    self.scratch_r[..block_size]
                        .copy_from_slice(&self.track_buffers[track_idx][1][..block_size]);
                }

                let track = &self.tracks[track_idx];

                // Apply Sidechain Matrix dynamic ducking routes targeting this track (zero-alloc)
                let sc_sr = ctx.sample_rate.max(1) as f32;
                for route in &mut self.sidechain_routes {
                    if route.dest_idx == track_idx && route.source_idx < self.track_buffers.len() {
                        let atk_s = (route.attack_ms * 0.001).max(0.0001);
                        let rel_s = (route.release_ms * 0.001).max(0.001);
                        let atk_coeff = (-1.0 / (atk_s * sc_sr)).exp();
                        let rel_coeff = (-1.0 / (rel_s * sc_sr)).exp();
                        let hpf_alpha = if route.hpf_hz > 1.0 {
                            (2.0 * std::f32::consts::PI * route.hpf_hz / sc_sr).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        let lpf_alpha = if route.lpf_hz > 1.0 && route.lpf_hz < sc_sr * 0.45 {
                            (2.0 * std::f32::consts::PI * route.lpf_hz / sc_sr).clamp(0.0, 1.0)
                        } else {
                            1.0
                        };
                        let ratio = route.ratio.max(1.0);
                        let src_l = &self.track_buffers[route.source_idx][0];
                        let src_r = &self.track_buffers[route.source_idx][1];
                        for i in 0..block_size {
                            let raw = (src_l[i] + src_r[i]) * 0.5 * route.send_gain;
                            let mut det_sig = raw;
                            if hpf_alpha > 0.0 {
                                route.hpf_state += hpf_alpha * (det_sig - route.hpf_state);
                                det_sig -= route.hpf_state;
                            }
                            if lpf_alpha < 1.0 {
                                route.lpf_state += lpf_alpha * (det_sig - route.lpf_state);
                                det_sig = route.lpf_state;
                            }
                            let det = det_sig.abs();
                            let coeff = if det > route.env_state {
                                atk_coeff
                            } else {
                                rel_coeff
                            };
                            route.env_state = coeff * route.env_state + (1.0 - coeff) * det;
                            let env_db = 20.0 * route.env_state.max(1e-6).log10();
                            let gr_db = if env_db > route.threshold_db {
                                (route.threshold_db + (env_db - route.threshold_db) / ratio)
                                    - env_db
                            } else {
                                0.0
                            };
                            route.current_gr_db = gr_db;
                            if gr_db < -1e-4 {
                                let g = 10.0f32.powf(gr_db / 20.0);
                                self.scratch_l[i] *= g;
                                self.scratch_r[i] *= g;
                            }
                        }
                    }
                }

                // Apply Mid/Side stereo width adjustment (identity when stereo_width == 1.0)
                if (meta.stereo_width - 1.0).abs() > 1e-4 {
                    let w = meta.stereo_width.clamp(0.0, 2.0);
                    for i in 0..block_size {
                        let mid = (self.scratch_l[i] + self.scratch_r[i]) * 0.5;
                        let side = (self.scratch_l[i] - self.scratch_r[i]) * 0.5 * w;
                        self.scratch_l[i] = mid + side;
                        self.scratch_r[i] = mid - side;
                    }
                }

                // If Reference A/B mode is active on this track, route directly to Master output at unity
                if ref_ab_idx == Some(track_idx) {
                    let num_out = out_buffers.len();
                    if num_out >= 2 {
                        for i in 0..block_size {
                            out_buffers[0][i] += self.scratch_l[i];
                            out_buffers[1][i] += self.scratch_r[i];
                        }
                    } else if num_out == 1 {
                        for i in 0..block_size {
                            out_buffers[0][i] += self.scratch_l[i];
                        }
                    }
                    continue;
                }

                // If PFL Solo is engaged anywhere, output PFL-soloed tracks directly pre-fader
                if any_pfl {
                    if track.soloed && meta.solo_mode == summoner_project::schema::SoloMode::Pfl {
                        let num_out = out_buffers.len();
                        if num_out >= 2 {
                            for i in 0..block_size {
                                out_buffers[0][i] += self.scratch_l[i];
                                out_buffers[1][i] += self.scratch_r[i];
                            }
                        } else if num_out == 1 {
                            for i in 0..block_size {
                                out_buffers[0][i] += self.scratch_l[i];
                            }
                        }
                    }
                    continue;
                }

                let mut track_gain = track.gain;
                let mut track_pan = track.pan;
                let mut send0_override: Option<f32> = None;
                let mut legacy_send_level = meta.legacy_send_level;
                if meta.automation_enabled {
                    if let Some(mixer_lanes) = self.track_mixer_lanes.get(track_idx) {
                        for lane in mixer_lanes {
                            if let Some(val) =
                                eval_sorted_events_at_frame(&lane.events, ctx.frame_position)
                            {
                                if lane.param_id.eq_ignore_ascii_case("track.gain") {
                                    track_gain = val.clamp(0.0, 4.0);
                                } else if lane.param_id.eq_ignore_ascii_case("track.pan") {
                                    track_pan = val.clamp(-1.0, 1.0);
                                } else if lane.param_id.eq_ignore_ascii_case("send.0")
                                    || lane.param_id.eq_ignore_ascii_case("track.send")
                                {
                                    let clamped = val.clamp(0.0, 2.0);
                                    send0_override = Some(clamped);
                                    legacy_send_level = clamped;
                                }
                            }
                        }
                    }
                }

                let strip_db = track.input_gain_db + track.output_gain_db;
                let vca_mult = if track_idx < MAX_FAST_MIX_TRACKS {
                    vca_gains[track_idx]
                } else {
                    1.0
                };
                let strip_gain = 10.0f32.powf(strip_db / 20.0)
                    * if track.phase_flip { -1.0 } else { 1.0 }
                    * master_trim;
                let effective_gain = track_gain * strip_gain * vca_mult;

                let pan = track_pan.clamp(-1.0, 1.0);
                let (pan_l, pan_r) = meta.pan_law.gains(pan);
                let left_gain = effective_gain * pan_l;
                let right_gain = effective_gain * pan_r;

                // Per-track post-fader channel-strip telemetry (MIX-5) & single-pass stem capture
                let pf_buf = self.track_post_fader_buffers.get_mut(track_idx);
                let mut max_l = 0.0f32;
                let mut max_r = 0.0f32;
                let mut sum_sq_l = 0.0f32;
                let mut sum_sq_r = 0.0f32;
                if let Some(pf) = pf_buf {
                    for i in 0..block_size {
                        let sl = self.scratch_l[i] * left_gain;
                        let sr = if track.channels <= 1 {
                            self.scratch_l[i] * right_gain
                        } else {
                            self.scratch_r[i] * right_gain
                        };
                        pf[0][i] = sl;
                        pf[1][i] = sr;
                        max_l = max_l.max(sl.abs());
                        max_r = max_r.max(sr.abs());
                        sum_sq_l += sl * sl;
                        sum_sq_r += sr * sr;
                    }
                }
                if let Some(tm) = self.track_telemetry.get_mut(track_idx) {
                    let inv_n = 1.0 / (block_size.max(1) as f32);
                    let rms_l = (sum_sq_l * inv_n).sqrt();
                    let rms_r = (sum_sq_r * inv_n).sqrt();
                    tm[0] = ChannelMeter {
                        peak: max_l,
                        peak_db: if max_l > 1e-6 {
                            20.0 * max_l.log10()
                        } else {
                            -120.0
                        },
                        rms: rms_l,
                        rms_db: if rms_l > 1e-6 {
                            20.0 * rms_l.log10()
                        } else {
                            -120.0
                        },
                    };
                    tm[1] = ChannelMeter {
                        peak: max_r,
                        peak_db: if max_r > 1e-6 {
                            20.0 * max_r.log10()
                        } else {
                            -120.0
                        },
                        rms: rms_r,
                        rms_db: if rms_r > 1e-6 {
                            20.0 * rms_r.log10()
                        } else {
                            -120.0
                        },
                    };
                }

                // Aux Sends routing
                for (send_idx, send) in meta.sends.iter().enumerate() {
                    let send_amount = if send_idx == 0 {
                        send0_override.unwrap_or(send.amount)
                    } else {
                        send.amount
                    };
                    if send.muted || send_amount <= 0.0 {
                        continue;
                    }
                    if let Some(target_idx) = self
                        .track_meta
                        .iter()
                        .position(|m| m.id == send.target_track_id)
                    {
                        let (send_l_gain, send_r_gain) = if send.is_pre_fader {
                            (send_amount, send_amount)
                        } else {
                            (left_gain * send_amount, right_gain * send_amount)
                        };
                        for i in 0..block_size {
                            self.track_in_buffers[target_idx][0][i] +=
                                self.scratch_l[i] * send_l_gain;
                            self.track_in_buffers[target_idx][1][i] +=
                                self.scratch_r[i] * send_r_gain;
                        }
                    }
                }

                // Legacy send_level routing to return track if present
                if legacy_send_level > 0.0 {
                    if let Some(target_idx) = self.track_meta.iter().position(|m| m.is_return_track)
                    {
                        let s_l = left_gain * legacy_send_level;
                        let s_r = right_gain * legacy_send_level;
                        for i in 0..block_size {
                            self.track_in_buffers[target_idx][0][i] += self.scratch_l[i] * s_l;
                            self.track_in_buffers[target_idx][1][i] += self.scratch_r[i] * s_r;
                        }
                    }
                }

                // Subgroup Bus routing, Folder routing, or direct Master mix
                let mut routed_to_bus = false;
                if let Some(ref bus_name) = meta.bus_target {
                    if let Some(target_idx) = self.track_meta.iter().position(|m| {
                        m.id != meta.id
                            && (m.name == *bus_name || bus_name.parse::<u64>().ok() == Some(m.id))
                    }) {
                        for i in 0..block_size {
                            self.track_in_buffers[target_idx][0][i] +=
                                self.scratch_l[i] * left_gain;
                            self.track_in_buffers[target_idx][1][i] +=
                                self.scratch_r[i] * right_gain;
                        }
                        routed_to_bus = true;
                    }
                }
                if !routed_to_bus {
                    if let Some(fid) = meta.parent_folder_id {
                        if let Some(folder_idx) = self
                            .track_meta
                            .iter()
                            .position(|m| m.id == fid && m.id != meta.id)
                        {
                            for i in 0..block_size {
                                self.track_in_buffers[folder_idx][0][i] +=
                                    self.scratch_l[i] * left_gain;
                                self.track_in_buffers[folder_idx][1][i] +=
                                    self.scratch_r[i] * right_gain;
                            }
                            routed_to_bus = true;
                        }
                    }
                }

                if !routed_to_bus && meta.send_to_master {
                    let (out_ch_l, out_ch_r) = meta.hardware_output_channels.unwrap_or((0, 1));
                    let num_out = out_buffers.len();
                    if out_ch_l < num_out && out_ch_r < num_out && out_ch_l != out_ch_r {
                        let scratch_r = if track.channels <= 1 {
                            &self.scratch_l[..block_size]
                        } else {
                            &self.scratch_r[..block_size]
                        };
                        for i in 0..block_size {
                            out_buffers[out_ch_l][i] += self.scratch_l[i] * left_gain;
                            out_buffers[out_ch_r][i] += scratch_r[i] * right_gain;
                        }
                    } else if out_ch_l < num_out {
                        for i in 0..block_size {
                            out_buffers[out_ch_l][i] += self.scratch_l[i] * effective_gain;
                        }
                    }
                }
            }
        }

        // Master Output Telemetry & Analysis
        let num_out = out_buffers.len().min(2);
        if num_out > 0 {
            let mut max_l = 0.0f32;
            let mut max_r = 0.0f32;
            let mut sum_sq_l = 0.0f32;
            let mut sum_sq_r = 0.0f32;
            let mut sum_lr = 0.0f32;

            for i in 0..block_size {
                let l = out_buffers[0][i];
                let r = if num_out > 1 { out_buffers[1][i] } else { l };
                let abs_l = l.abs();
                let abs_r = r.abs();
                if abs_l > max_l {
                    max_l = abs_l;
                }
                if abs_r > max_r {
                    max_r = abs_r;
                }
                sum_sq_l += l * l;
                sum_sq_r += r * r;
                sum_lr += l * r;
            }

            let rms_l = (sum_sq_l / block_size as f32).sqrt();
            let rms_r = (sum_sq_r / block_size as f32).sqrt();
            let peak_l_db = if max_l > 1e-6 {
                20.0 * max_l.log10()
            } else {
                -120.0
            };
            let peak_r_db = if max_r > 1e-6 {
                20.0 * max_r.log10()
            } else {
                -120.0
            };
            let rms_l_db = if rms_l > 1e-6 {
                20.0 * rms_l.log10()
            } else {
                -120.0
            };
            let rms_r_db = if rms_r > 1e-6 {
                20.0 * rms_r.log10()
            } else {
                -120.0
            };

            let denom = (sum_sq_l * sum_sq_r).sqrt();
            let phase_corr = if denom > 1e-9 {
                (sum_lr / denom).clamp(-1.0, 1.0)
            } else {
                1.0
            };

            self.true_peak_meter
                .process_block(&out_buffers[0][..block_size]);
            if num_out > 1 {
                self.true_peak_meter
                    .process_block(&out_buffers[1][..block_size]);
            }

            self.lufs_meter.process_block(&out_buffers[0][..block_size]);

            self.telemetry = MasterMeterTelemetry {
                channels: [
                    ChannelMeter {
                        peak: max_l,
                        peak_db: peak_l_db,
                        rms: rms_l,
                        rms_db: rms_l_db,
                    },
                    ChannelMeter {
                        peak: max_r,
                        peak_db: peak_r_db,
                        rms: rms_r,
                        rms_db: rms_r_db,
                    },
                ],
                true_peak_db: self.true_peak_meter.max_true_peak_db,
                momentary_lufs: self.lufs_meter.momentary_lufs,
                short_term_lufs: self.lufs_meter.short_term_lufs,
                integrated_lufs: self.lufs_meter.integrated_lufs,
                phase_correlation: phase_corr,
            };
        }
    }
}

struct StageMixFlags<'a> {
    ref_ab_idx: Option<usize>,
    any_soloed: bool,
    muted_groups: &'a [bool; 32],
    folder_muted: &'a [bool],
    vca_muted: &'a [bool],
    implicit_solo_safe: &'a [bool],
}

#[inline]
fn track_is_audible_in_stage(
    track_idx: usize,
    track_muted: bool,
    track_soloed: bool,
    meta: &TrackMeta,
    flags: &StageMixFlags<'_>,
) -> bool {
    if let Some(r_idx) = flags.ref_ab_idx {
        return track_idx == r_idx;
    }
    let is_mute_grouped = meta
        .mute_group
        .is_some_and(|g| flags.muted_groups[(g as usize) % 32]);
    let is_folder_muted = flags.folder_muted.get(track_idx).copied().unwrap_or(false);
    let is_vca_muted = flags.vca_muted.get(track_idx).copied().unwrap_or(false);
    let is_muted = track_muted || is_mute_grouped || is_folder_muted || is_vca_muted;

    let is_solo_safe_propagated = flags
        .implicit_solo_safe
        .get(track_idx)
        .copied()
        .unwrap_or(false);
    if flags.any_soloed && !track_soloed && !meta.solo_safe && !is_solo_safe_propagated {
        return false;
    }
    !is_muted
}

#[allow(clippy::too_many_arguments, clippy::needless_range_loop)]
fn process_single_track_dsp(
    block_size: usize,
    out_channels_cap: usize,
    ctx: &summoner_core::node::ProcessContext,
    in_buffers: Option<&[&[summoner_core::audio::Sample]]>,
    track: &mut Track,
    meta: &TrackMeta,
    clips: &[CompiledAudioClip],
    frozen: Option<&[f32]>,
    filters: &mut TrackFilters,
    pdc_buffer: &mut PdcDelayBuffer,
    track_in: &mut [Box<[f32; MAX_RUNNER_BLOCK_SIZE]>; 2],
    track_out: &mut [Box<[f32; MAX_RUNNER_BLOCK_SIZE]>; 2],
) {
    track_out[0][..block_size].fill(0.0);
    track_out[1][..block_size].fill(0.0);

    if let Some(frozen_data) = frozen {
        if ctx.is_playing {
            let total_frozen_frames = frozen_data.len() / 2;
            let start_frame = ctx.frame_position as usize;
            for i in 0..block_size {
                let f = start_frame + i;
                if f < total_frozen_frames {
                    track_out[0][i] = frozen_data[f * 2];
                    track_out[1][i] = frozen_data[f * 2 + 1];
                }
            }
        }
    } else {
        let mut local_ctx = ctx.clone();
        if let Some(edo) = track.tuning_edo {
            local_ctx.tuning_edo_divisions = edo;
        }
        if let Some(root_hz) = track.tuning_root_hz {
            local_ctx.tuning_root_hz = root_hz;
        }

        if track.input_monitoring {
            if let Some(ins) = in_buffers {
                if !ins.is_empty() {
                    let (ch_l, ch_r) = meta.hardware_input_channels.unwrap_or((0, 1));
                    if let Some(in_l) = ins.get(ch_l) {
                        let len = block_size.min(in_l.len());
                        for i in 0..len {
                            track_in[0][i] += in_l[i];
                        }
                    }
                    if let Some(in_r) = ins.get(ch_r).or_else(|| ins.get(ch_l)) {
                        let len = block_size.min(in_r.len());
                        for i in 0..len {
                            track_in[1][i] += in_r[i];
                        }
                    }
                }
            }
        }

        if ctx.is_playing && ctx.sample_rate > 0 && ctx.bpm > 0.0 {
            let frames_per_beat = (ctx.sample_rate as f64 * 60.0) / ctx.bpm.max(1.0);
            for clip in clips {
                if clip.config.muted || clip.samples_l.is_empty() {
                    continue;
                }
                let total_len = clip.samples_l.len().min(clip.samples_r.len());
                let offset = if clip.pre_warped {
                    0
                } else {
                    clip.config.offset_frames as usize
                };
                let avail = total_len.saturating_sub(offset);
                if avail == 0 {
                    continue;
                }
                let stretch = if clip.pre_warped {
                    1.0
                } else if clip.config.time_stretch_ratio > 1e-3 {
                    clip.config.time_stretch_ratio
                } else {
                    1.0
                };
                let region_len = if clip.pre_warped {
                    avail.max(1)
                } else {
                    clip.config
                        .duration_frames
                        .map(|d| (d as usize).min(avail))
                        .unwrap_or_else(|| {
                            (((clip.config.duration_beats / stretch) * frames_per_beat).round()
                                as usize)
                                .min(avail)
                        })
                        .max(1)
                };
                let pan = clip.config.pan.clamp(-1.0, 1.0);
                let pan_l = (1.0 - pan).min(1.0);
                let pan_r = (1.0 + pan).min(1.0);

                for i in 0..block_size {
                    let frame = ctx.frame_position + i as u64;
                    let beat = frame as f64 / frames_per_beat;
                    if !clip.config.contains_beat(beat) {
                        continue;
                    }
                    let gain = clip.config.gain_at_beat(beat);
                    if gain <= 0.0 {
                        continue;
                    }
                    let mut rel_beats = (beat - clip.config.start_beat).max(0.0);
                    if clip.config.loop_enabled && clip.config.loop_length_beats > 1e-6 {
                        rel_beats %= clip.config.loop_length_beats;
                    }
                    let rel_frame = ((rel_beats / stretch) * frames_per_beat).round() as usize;
                    let src_frame = if clip.config.is_reversed {
                        let rev_local = region_len.saturating_sub(1 + (rel_frame % region_len));
                        offset + rev_local
                    } else if clip.config.loop_enabled {
                        offset + (rel_frame % region_len)
                    } else {
                        offset + rel_frame
                    };
                    if src_frame < total_len {
                        track_in[0][i] += clip.samples_l[src_frame] * gain * pan_l;
                        track_in[1][i] += clip.samples_r[src_frame] * gain * pan_r;
                    }
                }
            }
        }

        for i in 0..block_size {
            track_out[0][i] += track_in[0][i];
            track_out[1][i] += track_in[1][i];
        }

        {
            let (out_left_arr, out_right_arr) = track_out.split_at_mut(1);
            let mut track_out_slices: [&mut [f32]; 2] = [
                &mut out_left_arr[0][..block_size],
                &mut out_right_arr[0][..block_size],
            ];
            let in_l = &track_in[0][..block_size];
            let in_r = &track_in[1][..block_size];
            let input_slices: [&[f32]; 2] = [in_l, in_r];
            let ins_param = if in_l.iter().any(|&s| s != 0.0) || in_r.iter().any(|&s| s != 0.0) {
                Some(&input_slices[..])
            } else {
                None
            };

            track.process_with_input(
                block_size,
                &local_ctx,
                ins_param,
                &mut track_out_slices[..out_channels_cap],
            );
        }

        if let Some(ref mut dcf) = filters.dc_block {
            for i in 0..block_size {
                track_out[0][i] = dcf[0].process_sample(track_out[0][i]);
                track_out[1][i] = dcf[1].process_sample(track_out[1][i]);
            }
        }
        if let Some(ref mut lcf) = filters.low_cut {
            for i in 0..block_size {
                track_out[0][i] = lcf[0].process_sample(track_out[0][i], ctx.sample_rate);
                track_out[1][i] = lcf[1].process_sample(track_out[1][i], ctx.sample_rate);
            }
        }
        if let Some(ref mut hcf) = filters.high_cut {
            for i in 0..block_size {
                track_out[0][i] = hcf[0].process_sample(track_out[0][i], ctx.sample_rate);
                track_out[1][i] = hcf[1].process_sample(track_out[1][i], ctx.sample_rate);
            }
        }
    }

    let (pdc_left, pdc_right) = track_out.split_at_mut(1);
    pdc_buffer.process_block(
        &mut pdc_left[0][..block_size],
        &mut pdc_right[0][..block_size],
    );
}

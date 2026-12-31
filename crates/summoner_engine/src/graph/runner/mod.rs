// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use super::pdc::{
    compute_topological_pdc, ChannelMeter, MasterMeterTelemetry, PdcDelayBuffer, SoakTestReport,
    WorkStealingGraphScheduler,
};
use super::schedule::{
    eval_sorted_events_at_frame, CompiledAudioClip, CompiledSidechainRoute, TrackMeta,
};
use super::worker_pool::{RtWorkerPool, SyncSliceMut};
use summoner_core::track::Track;
use summoner_dsp::filters::{DcBlockFilter, HighCutFilter, LowCutFilter};

pub(crate) const MAX_RUNNER_BLOCK_SIZE: usize = 8192;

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
    pub(super) worker_pool: Option<RtWorkerPool>,
    pub track_audio_clips: Vec<Vec<CompiledAudioClip>>,
    pub frozen_buffers: Vec<Option<Vec<f32>>>,
    pub track_mixer_lanes: Vec<Vec<summoner_project::schema::AutomationLaneConfig>>,
    pub sidechain_routes: Vec<CompiledSidechainRoute>,
    pub modulation_links: Vec<super::schedule::CompiledModulationLink>,
    pub track_telemetry: Vec<[ChannelMeter; 2]>,
    pub reference_track_idx: Option<usize>,
    pub reference_ab_active: bool,
    pub master_trim_db: f32,
    pub master_gain_lane: Option<summoner_project::schema::AutomationLaneConfig>,
    pub master_nodes: Vec<Box<dyn summoner_core::node::AudioNode>>,
    pub master_node_lanes: Vec<super::schedule::CompiledMasterAutomationLane>,
    pub telemetry: MasterMeterTelemetry,
    pub true_peak_meter: summoner_dsp::TruePeakMeter,
    pub lufs_meter: summoner_dsp::EbuR128LoudnessMeter,
    pub(super) scratch_l: Box<[f32; MAX_RUNNER_BLOCK_SIZE]>,
    pub(super) scratch_r: Box<[f32; MAX_RUNNER_BLOCK_SIZE]>,
    pub(super) track_buffers: Vec<[Box<[f32; MAX_RUNNER_BLOCK_SIZE]>; 2]>,
    pub(super) track_in_buffers: Vec<[Box<[f32; MAX_RUNNER_BLOCK_SIZE]>; 2]>,
    pub(super) track_post_fader_buffers: Vec<[Box<[f32; MAX_RUNNER_BLOCK_SIZE]>; 2]>,
}

mod build;
mod track_dsp;
use track_dsp::{process_single_track_dsp, track_is_audible_in_stage, StageMixFlags};

impl GraphRunner {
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
        let mut post_fader_ready = [false; MAX_FAST_MIX_TRACKS];

        for stage in 0..4 {
            let stage_len = self.scheduler.stage_slice(stage).len();
            if stage_len == 0 {
                continue;
            }
            self.scheduler.reset_stage();
            self.scheduler.tasks_dispatched += stage_len as u64;

            // Inject audio-rate sidechain routes targeting this stage's aux input (e.g. Vocoder carrier)
            // before spawning Phase A workers, keeping per-track buffers strictly disjoint.
            // `track_in_buffers` is cleared at the start of every block, so summing here avoids stale
            // aux audio across blocks without clobbering stereo R-channel audio routed from earlier stages.
            {
                let stage_tracks = self.scheduler.stage_slice(stage);
                for route in &self.sidechain_routes {
                    if !route.route_to_aux_input
                        || route.source_idx >= self.track_buffers.len()
                        || route.dest_idx >= self.track_in_buffers.len()
                        || !stage_tracks.contains(&route.dest_idx)
                    {
                        continue;
                    }
                    let gain = route.send_gain;
                    for i in 0..block_size {
                        let mono = (self.track_buffers[route.source_idx][0][i]
                            + self.track_buffers[route.source_idx][1][i])
                            * 0.5
                            * gain;
                        self.track_in_buffers[route.dest_idx][1][i] += mono;
                    }
                }
            }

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
                let sidechain_routes = &self.sidechain_routes;
                let worker_pool = &self.worker_pool;

                let phase_a_work = || {
                    while let Some(track_idx) = scheduler.claim_next(stage) {
                        let meta = &track_meta[track_idx];
                        // Safety: `WorkStealingGraphScheduler::claim_next` assigns each `track_idx`
                        // in `stage` exclusively to a single thread; `tracks`, `track_filters`,
                        // `pdc_buffers`, `track_in_buffers`, and `track_buffers` are indexed solely
                        // at `track_idx` with no cross-track aliasing.
                        let track = unsafe { tracks_view.get_mut_disjoint(track_idx) };
                        let is_pre_fader_sc_source = ref_ab_idx.is_none()
                            && sidechain_routes.iter().any(|r| {
                                !r.route_to_aux_input && r.is_pre_fader && r.source_idx == track_idx
                            });
                        if !track_is_audible_in_stage(
                            track_idx,
                            track.muted,
                            track.soloed,
                            meta,
                            &mix_flags,
                        ) && !is_pre_fader_sc_source
                        {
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

                        let saved_muted = track.muted;
                        if is_pre_fader_sc_source && saved_muted {
                            track.muted = false;
                        }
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
                        track.muted = saved_muted;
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
                    if !route.route_to_aux_input
                        && route.dest_idx == track_idx
                        && route.source_idx < self.track_buffers.len()
                    {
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
                        let (src_l, src_r, src_gain_l, src_gain_r, src_is_mono) = if route
                            .is_pre_fader
                        {
                            (
                                &self.track_buffers[route.source_idx][0],
                                &self.track_buffers[route.source_idx][1],
                                1.0f32,
                                1.0f32,
                                false,
                            )
                        } else if route.source_idx < MAX_FAST_MIX_TRACKS
                            && post_fader_ready[route.source_idx]
                            && route.source_idx < self.track_post_fader_buffers.len()
                        {
                            (
                                &self.track_post_fader_buffers[route.source_idx][0],
                                &self.track_post_fader_buffers[route.source_idx][1],
                                1.0f32,
                                1.0f32,
                                false,
                            )
                        } else {
                            let src_track = &self.tracks[route.source_idx];
                            let src_meta = &self.track_meta[route.source_idx];
                            if !track_is_audible_in_stage(
                                route.source_idx,
                                src_track.muted,
                                src_track.soloed,
                                src_meta,
                                &mix_flags,
                            ) {
                                (
                                    &self.track_buffers[route.source_idx][0],
                                    &self.track_buffers[route.source_idx][1],
                                    0.0f32,
                                    0.0f32,
                                    false,
                                )
                            } else {
                                let mut src_gain = src_track.gain;
                                let mut src_pan = src_track.pan;
                                if src_meta.automation_enabled {
                                    if let Some(lanes) =
                                        self.track_mixer_lanes.get(route.source_idx)
                                    {
                                        for lane in lanes {
                                            if let Some(val) = eval_sorted_events_at_frame(
                                                &lane.events,
                                                ctx.frame_position,
                                            ) {
                                                if lane.param_id.eq_ignore_ascii_case("track.gain")
                                                {
                                                    src_gain = val.clamp(0.0, 4.0);
                                                } else if lane
                                                    .param_id
                                                    .eq_ignore_ascii_case("track.pan")
                                                {
                                                    src_pan = val.clamp(-1.0, 1.0);
                                                }
                                            }
                                        }
                                    }
                                }
                                let src_strip_db =
                                    src_track.input_gain_db + src_track.output_gain_db;
                                let src_vca = if route.source_idx < MAX_FAST_MIX_TRACKS {
                                    vca_gains[route.source_idx]
                                } else {
                                    1.0
                                };
                                let src_strip = 10.0f32.powf(src_strip_db / 20.0)
                                    * if src_track.phase_flip { -1.0 } else { 1.0 }
                                    * master_trim;
                                let src_eff = src_gain * src_strip * src_vca;
                                let (pl, pr) = src_meta.pan_law.gains(src_pan.clamp(-1.0, 1.0));
                                (
                                    &self.track_buffers[route.source_idx][0],
                                    &self.track_buffers[route.source_idx][1],
                                    src_eff * pl,
                                    src_eff * pr,
                                    src_track.channels <= 1,
                                )
                            }
                        };
                        for i in 0..block_size {
                            let sl = src_l[i] * src_gain_l;
                            let sr = if src_is_mono { src_l[i] } else { src_r[i] } * src_gain_r;
                            let raw = (sl + sr) * 0.5 * route.send_gain;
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
                    if track_idx < MAX_FAST_MIX_TRACKS {
                        post_fader_ready[track_idx] = true;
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

        // Cross-Track Control-Rate Modulation Matrix (zero-alloc, updates dest node params for next block)
        if !self.modulation_links.is_empty() && block_size > 0 {
            let sr = ctx.sample_rate.max(1) as f32;
            let block_s = block_size as f32 / sr;
            for link in &mut self.modulation_links {
                if link.source_idx >= self.track_buffers.len() || link.dest_idx >= self.tracks.len()
                {
                    continue;
                }
                let src_l = &self.track_buffers[link.source_idx][0][..block_size];
                let src_r = &self.track_buffers[link.source_idx][1][..block_size];
                let norm = match link.mode {
                    summoner_project::schema::ModulationLinkMode::EnvelopeFollower => {
                        let mut sq = 0.0f32;
                        for i in 0..block_size {
                            let mono = (src_l[i] + src_r[i]) * 0.5;
                            sq += mono * mono;
                        }
                        let rms = (sq / block_size as f32).sqrt();
                        let tau_s = if rms > link.env_state {
                            (link.attack_ms * 0.001).max(0.0005)
                        } else {
                            (link.release_ms * 0.001).max(0.001)
                        };
                        let alpha = 1.0 - (-block_s / tau_s).exp();
                        link.env_state += alpha * (rms - link.env_state);
                        (link.env_state * link.depth).clamp(0.0, 1.0)
                    }
                    summoner_project::schema::ModulationLinkMode::BipolarAudio => {
                        let mut sum = 0.0f32;
                        for i in 0..block_size {
                            sum += (src_l[i] + src_r[i]) * 0.5;
                        }
                        let avg = (sum / block_size as f32) * link.depth;
                        ((avg + 1.0) * 0.5).clamp(0.0, 1.0)
                    }
                    summoner_project::schema::ModulationLinkMode::UnipolarPositive => {
                        let mut sum = 0.0f32;
                        for i in 0..block_size {
                            sum += ((src_l[i] + src_r[i]) * 0.5).max(0.0);
                        }
                        ((sum / block_size as f32) * link.depth).clamp(0.0, 1.0)
                    }
                };
                let t = if link.inverted { 1.0 - norm } else { norm };
                let value = link.min + t * (link.max - link.min);
                if !value.is_finite() {
                    continue;
                }
                link.last_value = value;
                let ev = summoner_core::node::NodeEvent::SetParam {
                    id: link.param_id,
                    value,
                };
                let dest_track = &mut self.tracks[link.dest_idx];
                if let Some(node_idx) = link.dest_node_idx {
                    if let Some(node) = dest_track.nodes.get_mut(node_idx) {
                        node.handle_event(&ev, ctx);
                    }
                } else {
                    for node in &mut dest_track.nodes {
                        node.handle_event(&ev, ctx);
                    }
                }
            }
        }

        // Master Bus Insert Chain (zero-alloc via pre-allocated scratch buffers)
        if !self.master_nodes.is_empty() && !out_buffers.is_empty() {
            for ml in &self.master_node_lanes {
                if let Some(value) = eval_sorted_events_at_frame(&ml.events, ctx.frame_position) {
                    if value.is_finite() {
                        if let Some(node) = self.master_nodes.get_mut(ml.node_idx) {
                            let ev = summoner_core::node::NodeEvent::SetParam {
                                id: ml.param_id,
                                value,
                            };
                            node.handle_event(&ev, ctx);
                        }
                    }
                }
            }
            let n_ch = out_buffers.len().min(2);
            for node in &mut self.master_nodes {
                self.scratch_l[..block_size].copy_from_slice(&out_buffers[0][..block_size]);
                if n_ch > 1 {
                    self.scratch_r[..block_size].copy_from_slice(&out_buffers[1][..block_size]);
                    let (out0, rest) = out_buffers.split_at_mut(1);
                    let inputs: [&[f32]; 2] =
                        [&self.scratch_l[..block_size], &self.scratch_r[..block_size]];
                    let mut outputs: [&mut [f32]; 2] =
                        [&mut out0[0][..block_size], &mut rest[0][..block_size]];
                    node.process(&inputs, &mut outputs, ctx);
                } else {
                    let inputs: [&[f32]; 1] = [&self.scratch_l[..block_size]];
                    let mut outputs: [&mut [f32]; 1] = [&mut out_buffers[0][..block_size]];
                    node.process(&inputs, &mut outputs, ctx);
                }
            }
        }

        // Master Bus Volume Automation (`master.gain`, zero-alloc, zipper-free linear ramp per block)
        if let Some(ref lane) = self.master_gain_lane {
            if !out_buffers.is_empty() && block_size > 0 {
                let g0 = eval_sorted_events_at_frame(&lane.events, ctx.frame_position);
                let end_frame = ctx.frame_position + block_size.saturating_sub(1) as u64;
                let g1 = eval_sorted_events_at_frame(&lane.events, end_frame);
                if let (Some(a), Some(b)) = (g0, g1) {
                    let a = a.clamp(0.0, 4.0);
                    let b = b.clamp(0.0, 4.0);
                    let inv = if block_size > 1 {
                        1.0 / (block_size - 1) as f32
                    } else {
                        0.0
                    };
                    let n_ch = out_buffers.len().min(2);
                    for i in 0..block_size {
                        let g = a + (b - a) * (i as f32 * inv);
                        for out_ch in out_buffers.iter_mut().take(n_ch) {
                            out_ch[i] *= g;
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

    /// Trigger or release a live audition note directly on `track_idx` (and split/layer targets)
    /// without heap allocation.
    pub fn send_live_note(
        &mut self,
        track_idx: usize,
        note: u8,
        velocity: f32,
        on: bool,
        ctx: &summoner_core::node::ProcessContext,
    ) {
        let Some(meta) = self.track_meta.get(track_idx) else {
            return;
        };
        let split_key = meta.split_key;
        let layer_targets = meta.layer_target_indices;
        let layer_len = meta.layer_target_len.min(4);
        let send_to_source = !on || split_key.is_none_or(|sk| note < sk);
        let send_to_layers = !on || split_key.is_none_or(|sk| note >= sk);

        let ev = if on {
            summoner_core::node::NodeEvent::NoteOn {
                note,
                velocity: velocity.clamp(0.0, 1.0),
            }
        } else {
            summoner_core::node::NodeEvent::NoteOff { note }
        };

        let dispatch = |tracks: &mut [summoner_core::track::Track], idx: usize| {
            let Some(track) = tracks.get_mut(idx) else {
                return;
            };
            let mut track_ctx = ctx.clone();
            track_ctx.tuning_edo_divisions =
                track.tuning_edo.unwrap_or(ctx.tuning_edo_divisions).max(1);
            let base_hz = track.tuning_root_hz.unwrap_or(ctx.tuning_root_hz);
            track_ctx.tuning_root_hz = if track.fine_tune_cents.abs() > 1e-4 {
                base_hz * 2.0f32.powf(track.fine_tune_cents / 1200.0)
            } else {
                base_hz
            };
            for node in &mut track.nodes {
                node.handle_event(&ev, &track_ctx);
            }
        };

        if send_to_source {
            dispatch(&mut self.tracks, track_idx);
        }
        if send_to_layers {
            for &t_idx in &layer_targets[..layer_len] {
                if t_idx != track_idx {
                    dispatch(&mut self.tracks, t_idx);
                }
            }
        }
    }
}

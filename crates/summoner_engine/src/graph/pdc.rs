// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use super::schedule::TrackMeta;
use summoner_core::track::Track;

pub const MAX_PDC_DELAY_SAMPLES: usize = 8192;

/// Circular buffer for real-time sample-accurate Plugin Delay Compensation (PDC).
#[derive(Clone)]
pub struct PdcDelayBuffer {
    buffer_l: [f32; MAX_PDC_DELAY_SAMPLES],
    buffer_r: [f32; MAX_PDC_DELAY_SAMPLES],
    write_pos: usize,
    delay_samples: usize,
}

impl Default for PdcDelayBuffer {
    fn default() -> Self {
        Self::new(0)
    }
}

impl PdcDelayBuffer {
    pub fn new(delay_samples: usize) -> Self {
        Self {
            buffer_l: [0.0; MAX_PDC_DELAY_SAMPLES],
            buffer_r: [0.0; MAX_PDC_DELAY_SAMPLES],
            write_pos: 0,
            delay_samples: delay_samples.min(MAX_PDC_DELAY_SAMPLES - 1),
        }
    }

    pub fn set_delay(&mut self, delay: usize) {
        self.delay_samples = delay.min(MAX_PDC_DELAY_SAMPLES - 1);
    }

    pub fn delay_samples(&self) -> usize {
        self.delay_samples
    }

    #[inline]
    pub fn process_block(&mut self, left: &mut [f32], right: &mut [f32]) {
        if self.delay_samples == 0 {
            return;
        }
        let len = left.len().min(right.len());
        for i in 0..len {
            let in_l = left[i];
            let in_r = right[i];
            let read_pos = (self.write_pos + MAX_PDC_DELAY_SAMPLES - self.delay_samples)
                % MAX_PDC_DELAY_SAMPLES;
            left[i] = self.buffer_l[read_pos];
            right[i] = self.buffer_r[read_pos];
            self.buffer_l[self.write_pos] = in_l;
            self.buffer_r[self.write_pos] = in_r;
            self.write_pos = (self.write_pos + 1) % MAX_PDC_DELAY_SAMPLES;
        }
    }
}

/// Channel audio telemetry (Peak and RMS).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChannelMeter {
    pub peak: f32,
    pub peak_db: f32,
    pub rms: f32,
    pub rms_db: f32,
}

impl Default for ChannelMeter {
    fn default() -> Self {
        Self {
            peak: 0.0,
            peak_db: -120.0,
            rms: 0.0,
            rms_db: -120.0,
        }
    }
}

/// Comprehensive real-time master output telemetry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MasterMeterTelemetry {
    pub channels: [ChannelMeter; 2],
    pub true_peak_db: f32,
    pub momentary_lufs: f32,
    pub short_term_lufs: f32,
    pub integrated_lufs: f32,
    pub phase_correlation: f32,
}

impl Default for MasterMeterTelemetry {
    fn default() -> Self {
        Self {
            channels: [ChannelMeter::default(), ChannelMeter::default()],
            true_peak_db: -120.0,
            momentary_lufs: -70.0,
            short_term_lufs: -70.0,
            integrated_lufs: -70.0,
            phase_correlation: 1.0,
        }
    }
}

/// Lock-free topological work-stealing stage scheduler for multi-core DAW graphs (M2.1 / REL-2).
///
/// Pre-bins track indices into topological dependency stages (`0: Regular`, `1: Folder`,
/// `2: Return`, `3: Subgroup Bus`) at graph compile time so audio callback execution never
/// allocates or blocks on locks while claiming independent tasks atomically.
pub struct WorkStealingGraphScheduler {
    stage_tracks: [Vec<usize>; 4],
    cursor: std::sync::atomic::AtomicUsize,
    pub worker_count: usize,
    pub tasks_dispatched: u64,
}

impl WorkStealingGraphScheduler {
    pub fn new(track_meta: &[TrackMeta], worker_count: usize) -> Self {
        let mut stage_tracks: [Vec<usize>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
        for (idx, meta) in track_meta.iter().enumerate() {
            if meta.is_vca {
                continue;
            }
            let stage = if meta.is_folder_track {
                1
            } else if meta.is_return_track {
                2
            } else if meta.is_bus_track {
                3
            } else {
                0
            };
            stage_tracks[stage].push(idx);
        }
        Self {
            stage_tracks,
            cursor: std::sync::atomic::AtomicUsize::new(0),
            worker_count: worker_count.max(1),
            tasks_dispatched: 0,
        }
    }

    #[inline]
    pub fn reset_stage(&self) {
        self.cursor.store(0, std::sync::atomic::Ordering::Release);
    }

    #[inline]
    pub fn claim_next(&self, stage: usize) -> Option<usize> {
        let list = self.stage_tracks.get(stage)?;
        let idx = self
            .cursor
            .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        list.get(idx).copied()
    }

    pub fn stage_slice(&self, stage: usize) -> &[usize] {
        self.stage_tracks
            .get(stage)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
}

/// Summary of headless 200+ track zero-alloc soak & fuzz stability execution (M2.3 / REL-3).
#[derive(Debug, Clone, PartialEq)]
pub struct SoakTestReport {
    pub num_tracks: usize,
    pub blocks_rendered: usize,
    pub frames_rendered: u64,
    pub nan_or_inf_detected: bool,
    pub peak_abs_sample: f32,
    pub tasks_dispatched: u64,
    pub deterministic_parity: bool,
}

fn resolve_bus_target_idx(track_meta: &[TrackMeta], src_idx: usize) -> Option<usize> {
    let meta = &track_meta[src_idx];
    let bus_name = meta.bus_target.as_deref()?;
    track_meta.iter().position(|m| {
        m.id != meta.id && (m.name == bus_name || bus_name.parse::<u64>().ok() == Some(m.id))
    })
}

fn resolve_folder_parent_idx(track_meta: &[TrackMeta], src_idx: usize) -> Option<usize> {
    let meta = &track_meta[src_idx];
    let fid = meta.parent_folder_id?;
    track_meta
        .iter()
        .position(|m| m.id == fid && m.id != meta.id)
}

/// Compute per-track PDC compensation delays across Regular -> Folder -> Return -> Bus stages (M2.2).
pub fn compute_topological_pdc(tracks: &[Track], track_meta: &[TrackMeta]) -> (Vec<usize>, usize) {
    let n = tracks.len();
    if n == 0 {
        return (Vec::new(), 0);
    }
    let own_lat: Vec<usize> = tracks.iter().map(|t| t.total_latency_samples()).collect();
    let mut rem_lat = vec![0usize; n];

    // Stage 2 (Returns) & Stage 1 (Folders) can target a Stage 3 Subgroup Bus
    for i in 0..n {
        if track_meta[i].is_return_track || track_meta[i].is_folder_track {
            if let Some(b_idx) = resolve_bus_target_idx(track_meta, i) {
                rem_lat[i] = own_lat[b_idx];
            }
        }
    }

    // Stage 0 (Regular) worst-case downstream latency across primary path + active aux sends
    for i in 0..n {
        let meta = &track_meta[i];
        if meta.is_vca || meta.is_folder_track || meta.is_return_track || meta.is_bus_track {
            continue;
        }
        let prim = if let Some(b_idx) = resolve_bus_target_idx(track_meta, i) {
            own_lat[b_idx] + rem_lat[b_idx]
        } else if let Some(f_idx) = resolve_folder_parent_idx(track_meta, i) {
            own_lat[f_idx] + rem_lat[f_idx]
        } else {
            0
        };
        let mut send_max = 0usize;
        for send in &meta.sends {
            if !send.muted && send.amount > 0.0 {
                if let Some(r_idx) = track_meta.iter().position(|m| m.id == send.target_track_id) {
                    send_max = send_max.max(own_lat[r_idx] + rem_lat[r_idx]);
                }
            }
        }
        if meta.legacy_send_level > 0.0 {
            if let Some(r_idx) = track_meta.iter().position(|m| m.is_return_track) {
                send_max = send_max.max(own_lat[r_idx] + rem_lat[r_idx]);
            }
        }
        rem_lat[i] = prim.max(send_max);
    }

    let total_system_pdc = (0..n).map(|i| own_lat[i] + rem_lat[i]).max().unwrap_or(0);
    let mut pdc_delays = vec![0usize; n];
    let mut feeder_arrival = vec![0usize; n];
    let mut arrival = vec![0usize; n];

    // Forward Stage 0 -> Stage 1 -> Stage 2 -> Stage 3 sample-accurate alignment
    for i in 0..n {
        let meta = &track_meta[i];
        if meta.is_vca || meta.is_folder_track || meta.is_return_track || meta.is_bus_track {
            continue;
        }
        pdc_delays[i] = total_system_pdc.saturating_sub(own_lat[i] + rem_lat[i]);
        arrival[i] = own_lat[i] + pdc_delays[i];

        if let Some(b_idx) = resolve_bus_target_idx(track_meta, i) {
            feeder_arrival[b_idx] = feeder_arrival[b_idx].max(arrival[i]);
        } else if let Some(f_idx) = resolve_folder_parent_idx(track_meta, i) {
            feeder_arrival[f_idx] = feeder_arrival[f_idx].max(arrival[i]);
        }
        for send in &meta.sends {
            if !send.muted && send.amount > 0.0 {
                if let Some(r_idx) = track_meta.iter().position(|m| m.id == send.target_track_id) {
                    feeder_arrival[r_idx] = feeder_arrival[r_idx].max(arrival[i]);
                }
            }
        }
        if meta.legacy_send_level > 0.0 {
            if let Some(r_idx) = track_meta.iter().position(|m| m.is_return_track) {
                feeder_arrival[r_idx] = feeder_arrival[r_idx].max(arrival[i]);
            }
        }
    }

    for i in 0..n {
        let meta = &track_meta[i];
        if meta.is_folder_track && !meta.is_vca {
            pdc_delays[i] =
                total_system_pdc.saturating_sub(feeder_arrival[i] + own_lat[i] + rem_lat[i]);
            arrival[i] = feeder_arrival[i] + own_lat[i] + pdc_delays[i];
            if let Some(b_idx) = resolve_bus_target_idx(track_meta, i) {
                feeder_arrival[b_idx] = feeder_arrival[b_idx].max(arrival[i]);
            }
        }
    }

    for i in 0..n {
        let meta = &track_meta[i];
        if meta.is_return_track && !meta.is_vca {
            pdc_delays[i] =
                total_system_pdc.saturating_sub(feeder_arrival[i] + own_lat[i] + rem_lat[i]);
            arrival[i] = feeder_arrival[i] + own_lat[i] + pdc_delays[i];
            if let Some(b_idx) = resolve_bus_target_idx(track_meta, i) {
                feeder_arrival[b_idx] = feeder_arrival[b_idx].max(arrival[i]);
            }
        }
    }

    for i in 0..n {
        let meta = &track_meta[i];
        if meta.is_bus_track && !meta.is_vca {
            pdc_delays[i] = total_system_pdc.saturating_sub(feeder_arrival[i] + own_lat[i]);
            arrival[i] = feeder_arrival[i] + own_lat[i] + pdc_delays[i];
        }
    }

    (pdc_delays, total_system_pdc)
}

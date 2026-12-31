// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use super::super::pdc::PdcDelayBuffer;
use super::super::schedule::{CompiledAudioClip, TrackMeta};
use super::{TrackFilters, MAX_RUNNER_BLOCK_SIZE};
use summoner_core::track::Track;

pub(super) struct StageMixFlags<'a> {
    pub(super) ref_ab_idx: Option<usize>,
    pub(super) any_soloed: bool,
    pub(super) muted_groups: &'a [bool; 32],
    pub(super) folder_muted: &'a [bool],
    pub(super) vca_muted: &'a [bool],
    pub(super) implicit_solo_safe: &'a [bool],
}

#[inline]
pub(super) fn track_is_audible_in_stage(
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
pub(super) fn process_single_track_dsp(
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
            local_ctx.tuning_edo_divisions = edo.max(1);
        }
        if track.tuning_root_hz.is_some() || track.fine_tune_cents.abs() > 1e-4 {
            let base_hz = track.tuning_root_hz.unwrap_or(ctx.tuning_root_hz);
            local_ctx.tuning_root_hz = base_hz * 2.0f32.powf(track.fine_tune_cents / 1200.0);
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

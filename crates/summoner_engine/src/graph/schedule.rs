// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use summoner_core::node::NodeEvent;
use summoner_core::track::ScheduledEvent;

/// Convert a track's sequence, clips, and automation lanes into frame-stamped events
/// using default 4/4 transport settings.
#[allow(dead_code)]
pub(super) fn build_schedule(
    tc: &summoner_project::schema::TrackConfig,
    automation_lanes: &[summoner_project::schema::AutomationLaneConfig],
    sample_rate: u32,
    bpm: f64,
) -> Vec<ScheduledEvent> {
    let transport = summoner_project::schema::TransportConfig {
        sample_rate,
        bpm,
        ..Default::default()
    };
    build_schedule_with_transport(tc, automation_lanes, &transport)
}

pub(super) fn is_mixer_automation_param(param_id: &str) -> bool {
    param_id.eq_ignore_ascii_case("track.gain")
        || param_id.eq_ignore_ascii_case("track.pan")
        || param_id.eq_ignore_ascii_case("send.0")
        || param_id.eq_ignore_ascii_case("track.send")
}

fn is_track_scale_automation_param(param_id: &str) -> bool {
    param_id.eq_ignore_ascii_case("track.root_note")
        || param_id.eq_ignore_ascii_case("track.scale")
        || param_id.eq_ignore_ascii_case("track.tuning_edo")
        || param_id.eq_ignore_ascii_case("track.tuning_root_hz")
}

pub(super) fn resolve_param_id(clean_param: &str) -> u32 {
    match clean_param.to_lowercase().as_str() {
        "0"
        | "freq"
        | "frequency"
        | "cutoff"
        | "gain"
        | "drive"
        | "rate"
        | "pitch"
        | "p1"
        | "threshold_db"
        | "base_freq_hz"
        | "rt60"
        | "master_output_gain_db"
        | "pos_x" => 0,
        "1" | "res" | "resonance" | "q" | "pw" | "pulse_width" | "depth" | "mix" | "feedback"
        | "grain_duration_ms" | "decay_t60_sec" | "ground_damping" | "p2" | "ceiling_db"
        | "master_dry_wet" | "pos_y" | "key_click" => 1,
        "2"
        | "attack"
        | "damping"
        | "room_size"
        | "env_mod"
        | "density"
        | "high_damping"
        | "duffing_nonlinearity"
        | "p3"
        | "tone"
        | "warmth"
        | "knee_db"
        | "resonance_q"
        | "horn_drum_balance_pct"
        | "pos_z"
        | "organ_crosstalk"
        | "leakage" => 2,
        "3"
        | "decay"
        | "scrub_position"
        | "dispersion_factor"
        | "boundary_tension"
        | "p4"
        | "saturation"
        | "sag_compression"
        | "transformer_iron"
        | "release_ms"
        | "sensitivity"
        | "drive_saturation_db"
        | "percussion_enabled" => 3,
        "4"
        | "sustain"
        | "accent"
        | "spray"
        | "wet_mix"
        | "p5"
        | "bias"
        | "asymmetry"
        | "crosstalk"
        | "isp_protection"
        | "sweep_range_octaves"
        | "mic_spread_deg"
        | "vibrato_mode" => 4,
        "5" | "release" | "waveform" | "dry_wet" | "stereo_width" | "p6" | "head_bump" => 5,
        "6" | "freeze" | "p7" | "wow_flutter" => 6,
        "7" | "cloud_feedback" | "p8" | "hysteresis" => 7,
        "8" | "reverse_probability" | "output_gain" => 8,
        "9" | "stereo_spread" => 9,
        "10" | "drawbar_1" => 10,
        "11" | "drawbar_2" => 11,
        "12" | "drawbar_3" => 12,
        "13" | "drawbar_4" => 13,
        "14" | "drawbar_5" => 14,
        "15" | "drawbar_6" => 15,
        "16" | "drawbar_7" => 16,
        "17" | "drawbar_8" => 17,
        "18" | "drawbar_9" => 18,
        other => other.parse::<u32>().unwrap_or(0),
    }
}

/// Resolve a parameter name for a concrete node kind, returning `None` if no kind-specific mapping exists.
pub(super) use super::schedule_params::{
    resolve_kind_specific_param_id, resolve_param_id_for_kind,
};

fn scale_name_from_automation_value(val: f32) -> &'static str {
    match val.round() as i32 {
        0 => "Major",
        1 => "Minor",
        2 => "Dorian",
        3 => "Phrygian",
        4 => "Lydian",
        5 => "Mixolydian",
        6 => "HarmonicMinor",
        7 => "MelodicMinor",
        8 => "PentatonicMajor",
        9 => "PentatonicMinor",
        10 => "WholeTone",
        _ => "Chromatic",
    }
}

#[inline]
pub(super) fn eval_sorted_events_at_frame(
    events: &[summoner_project::schema::AutomationEventConfig],
    frame: u64,
) -> Option<f32> {
    summoner_project::schema::evaluate_automation_events_at_frame(events, frame)
}

/// Resolve track-level Scala (`.scl`) tuning from `"preset:<id>"`, preset name, or `.scl` file path.
fn resolve_track_scl_tuning(
    tc: &summoner_project::schema::TrackConfig,
) -> Option<summoner_harmony::SclTuning> {
    let raw = tc.tuning_scl_path.as_deref()?.trim();
    if raw.is_empty() {
        return None;
    }
    if let Some(preset_id) = raw.strip_prefix("preset:") {
        let info = summoner_harmony::find_tuning_preset(preset_id)?;
        return summoner_harmony::SclTuning::parse(info.scl_source).ok();
    }
    if let Some(info) = summoner_harmony::find_tuning_preset(raw) {
        return summoner_harmony::SclTuning::parse(info.scl_source).ok();
    }
    let contents = std::fs::read_to_string(raw).ok()?;
    summoner_harmony::SclTuning::parse(&contents).ok()
}

#[inline]
fn beat_to_frame_with_tempo_map(
    beat: f64,
    sample_rate: u32,
    bpm: f64,
    tempo_map: Option<&summoner_core::TempoMap>,
) -> u64 {
    if let Some(map) = tempo_map {
        map.beat_to_frame(beat.max(0.0))
    } else {
        let frames_per_beat = sample_rate as f64 * 60.0 / bpm.max(1.0);
        (beat * frames_per_beat).round().max(0.0) as u64
    }
}

/// Parse an optional `"master.node.<idx>.<param>"` or `"master.<idx>.<param>"` prefix (case-insensitive).
pub(super) fn parse_master_node_param(param_id: &str) -> Option<(usize, &str)> {
    let rest = if param_id.len() > 12 && param_id[..12].eq_ignore_ascii_case("master.node.") {
        &param_id[12..]
    } else if param_id.len() > 7 && param_id[..7].eq_ignore_ascii_case("master.") {
        &param_id[7..]
    } else {
        return None;
    };
    let (idx_str, param) = rest.split_once('.')?;
    if param.is_empty() {
        return None;
    }
    let idx = idx_str.parse::<usize>().ok()?;
    Some((idx, param))
}

pub(super) fn resolve_lane_events_with_transport(
    lane: &summoner_project::schema::AutomationLaneConfig,
    transport: &summoner_project::schema::TransportConfig,
    tempo_map: Option<&summoner_core::TempoMap>,
) -> Vec<summoner_project::schema::AutomationEventConfig> {
    let mut sorted_events = lane.resolved_sorted_events(transport.sample_rate, transport.bpm);
    if let Some(map) = tempo_map {
        for ev in &mut sorted_events {
            if let Some(b) = ev.beat {
                ev.frame = map.beat_to_frame(b.max(0.0));
            }
        }
        sorted_events.sort_by_key(|ev| ev.frame);
    }
    sorted_events
}

/// Convert a track's sequence, clips, and automation lanes into frame-stamped events,
/// applying dynamic tempo map integration, harmonic scale/chord lock, and smooth 64-frame node automation interpolation.
pub(super) fn build_schedule_with_transport(
    tc: &summoner_project::schema::TrackConfig,
    automation_lanes: &[summoner_project::schema::AutomationLaneConfig],
    transport: &summoner_project::schema::TransportConfig,
) -> Vec<ScheduledEvent> {
    build_schedule_with_transport_and_offset(tc, automation_lanes, transport, 0)
}

/// Convert a track's sequence, clips, and automation lanes into frame-stamped events,
/// shifting schema `tc.nodes[i]` targets by `node_offset` when a leading node (e.g.
/// `instrument_preset`) occupies runtime slot `0`.
pub(super) fn build_schedule_with_transport_and_offset(
    tc: &summoner_project::schema::TrackConfig,
    automation_lanes: &[summoner_project::schema::AutomationLaneConfig],
    transport: &summoner_project::schema::TransportConfig,
    node_offset: usize,
) -> Vec<ScheduledEvent> {
    let sample_rate = transport.sample_rate;
    let bpm = transport.bpm;
    let tempo_map = (!transport.tempo_points.is_empty()).then(|| transport.to_tempo_map());
    let mut events = vec![ScheduledEvent::broadcast(0, NodeEvent::NoteOff { note: 0 })];
    let mut track_root_lane: Option<Vec<summoner_project::schema::AutomationEventConfig>> = None;
    let mut track_scale_lane: Option<Vec<summoner_project::schema::AutomationEventConfig>> = None;
    let mut track_edo_lane: Option<Vec<summoner_project::schema::AutomationEventConfig>> = None;
    let mut track_root_hz_lane: Option<Vec<summoner_project::schema::AutomationEventConfig>> = None;
    if tc.automation_mode != summoner_project::schema::AutomationMode::Off {
        for lane in automation_lanes.iter().filter(|l| l.track_id == tc.id) {
            let (target_node, clean_param) = lane.resolved_target();
            if target_node.is_some() {
                continue;
            }
            if clean_param.eq_ignore_ascii_case("track.root_note") && !lane.events.is_empty() {
                track_root_lane = Some(resolve_lane_events_with_transport(
                    lane,
                    transport,
                    tempo_map.as_ref(),
                ));
            } else if clean_param.eq_ignore_ascii_case("track.scale") && !lane.events.is_empty() {
                track_scale_lane = Some(resolve_lane_events_with_transport(
                    lane,
                    transport,
                    tempo_map.as_ref(),
                ));
            } else if clean_param.eq_ignore_ascii_case("track.tuning_edo")
                && !lane.events.is_empty()
            {
                track_edo_lane = Some(resolve_lane_events_with_transport(
                    lane,
                    transport,
                    tempo_map.as_ref(),
                ));
            } else if clean_param.eq_ignore_ascii_case("track.tuning_root_hz")
                && !lane.events.is_empty()
            {
                track_root_hz_lane = Some(resolve_lane_events_with_transport(
                    lane,
                    transport,
                    tempo_map.as_ref(),
                ));
            }
        }
    }
    struct PendingNote {
        on: u64,
        off: u64,
        note: u8,
        vel: f32,
        hz: f64,
        pitch_events: Vec<ScheduledEvent>,
        lock_events: Vec<ScheduledEvent>,
    }

    let sampler_node_indices: Vec<usize> = tc
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.kind.to_ascii_lowercase().contains("sampler"))
        .map(|(idx, _)| idx)
        .collect();
    let mut pending_notes: Vec<PendingNote> = Vec::new();
    let mut has_notes = false;
    let mut prev_note_hz: Option<f64> = None;
    let track_scl = resolve_track_scl_tuning(tc);
    for seq in tc.sequence.iter().chain(tc.clips.iter()) {
        let stretch = if seq.time_stretch > 0.0 {
            seq.time_stretch
        } else {
            1.0
        };
        let effective_step_division = seq.step_division * stretch;
        let total_seq_beats = seq.steps.len() as f64 * effective_step_division;

        for (i, _step) in seq.steps.iter().enumerate() {
            let logical_step_idx = if seq.is_reversed {
                seq.steps.len().saturating_sub(1 + i)
            } else {
                i
            };
            let actual_step = &seq.steps[logical_step_idx];

            if !actual_step.active || actual_step.muted || actual_step.probability <= 0.0 {
                continue;
            }

            let rel_step_beat = i as f64 * effective_step_division;
            if rel_step_beat < seq.trim_start {
                continue;
            }
            if seq.trim_end > seq.trim_start && rel_step_beat >= seq.trim_end {
                continue;
            }

            has_notes = true;
            let raw_base_note = actual_step.note
                + seq.pitch_offset
                + actual_step.pitch_offset as f64
                + tc.midi_transpose as f64;

            let swing_beats = if i % 2 == 1 {
                (actual_step.swing as f64).clamp(-0.5, 0.5) * effective_step_division
            } else {
                0.0
            };
            let micro_beats = (actual_step.micro_shift as f64 / 100.0) * effective_step_division;
            let base_beat = seq.start_beat + rel_step_beat + swing_beats + micro_beats;
            let ratchet_count = actual_step.ratchet.max(1);
            let sub_step_beats = effective_step_division / ratchet_count as f64;

            // Fade-in / Fade-out multiplier
            let mut fade_mult = 1.0f32;
            if seq.fade_in > 0.0 && rel_step_beat < seq.fade_in {
                fade_mult *= (rel_step_beat / seq.fade_in) as f32;
            }
            if seq.fade_out > 0.0 && total_seq_beats > 0.0 {
                let dist_from_end = total_seq_beats - rel_step_beat;
                if dist_from_end < seq.fade_out {
                    fade_mult *= (dist_from_end / seq.fade_out).max(0.0) as f32;
                }
            }

            let vol_mult = actual_step
                .param_locks
                .get("fx.vol")
                .copied()
                .map(|v| v.clamp(0.0, 2.0))
                .unwrap_or(1.0);
            let vel =
                (actual_step.velocity * seq.gain as f32 * fade_mult * vol_mult).clamp(0.0, 1.0);
            for r in 0..ratchet_count {
                let beat = base_beat + r as f64 * sub_step_beats;
                let on = beat_to_frame_with_tempo_map(beat, sample_rate, bpm, tempo_map.as_ref());
                let mut pitched = raw_base_note;
                if tc.follow_chord_track {
                    pitched += transport.active_chord_offset_at_beat(beat) as f64;
                }
                let active_edo = track_edo_lane
                    .as_ref()
                    .and_then(|evs| eval_sorted_events_at_frame(evs, on))
                    .map(|v| v.round().clamp(1.0, u16::MAX as f32) as u16)
                    .unwrap_or_else(|| {
                        tc.tuning_edo.unwrap_or(12).clamp(1, u16::MAX as u32) as u16
                    });
                let active_root_hz = track_root_hz_lane
                    .as_ref()
                    .and_then(|evs| eval_sorted_events_at_frame(evs, on))
                    .map(|v| v.clamp(16.0, 4000.0) as f64)
                    .unwrap_or_else(|| tc.tuning_root_hz.unwrap_or(440.0) as f64);
                let has_tuning_auto = track_edo_lane.is_some() || track_root_hz_lane.is_some();
                let has_scale_auto = track_root_lane.is_some() || track_scale_lane.is_some();
                if tc.scale_lock || has_scale_auto {
                    let (mut key_root, mut scale_name) = if !transport.key_points.is_empty() {
                        transport.active_key_at_beat(beat)
                    } else {
                        (tc.root_note, tc.scale_type.as_str())
                    };
                    if let Some(ref evs) = track_root_lane {
                        if let Some(val) = eval_sorted_events_at_frame(evs, on) {
                            key_root = (val.round() as i32).rem_euclid(12) as u8;
                        }
                    }
                    if let Some(ref evs) = track_scale_lane {
                        if let Some(val) = eval_sorted_events_at_frame(evs, on) {
                            scale_name = scale_name_from_automation_value(val);
                        }
                    }
                    let scale = summoner_harmony::Scale::get_scale_by_name(scale_name);
                    let tuning = summoner_harmony::EdoTuning::new(active_edo, active_root_hz, 69.0);
                    pitched = scale.snap_note(pitched, key_root as u16, &tuning);
                }
                let note = pitched.round().clamp(0.0, 127.0) as u8;
                let off = beat_to_frame_with_tempo_map(
                    beat + (actual_step.gate as f64).clamp(0.01, 2.0) * sub_step_beats,
                    sample_rate,
                    bpm,
                    tempo_map.as_ref(),
                );
                let mut pitch_events = Vec::new();
                let mut lock_events = Vec::new();
                let mut base_hz = if let Some(ref scl) = track_scl {
                    summoner_harmony::note_to_freq_scl(
                        scl,
                        pitched.round() as i32,
                        69,
                        active_root_hz,
                    )
                } else {
                    let mpe_tuning =
                        summoner_harmony::EdoTuning::new(active_edo, active_root_hz, 69.0);
                    mpe_tuning.note_to_freq(pitched)
                };
                let has_master_tune = transport.master_tune_cents.abs() > 1e-6;
                if has_master_tune {
                    base_hz *= 2.0f64.powf(transport.master_tune_cents as f64 / 1200.0);
                }
                if !actual_step.mpe_pitch_curve.is_empty()
                    || track_scl.is_some()
                    || has_tuning_auto
                    || has_master_tune
                {
                    if !actual_step.mpe_pitch_curve.is_empty() {
                        let gate_end = off.max(on + 1);
                        let gate_frames = gate_end.saturating_sub(on).max(1);
                        const MPE_STEP_FRAMES: u64 = 64;
                        let mut offset = 0u64;
                        loop {
                            let t_norm = (offset as f32 / gate_frames as f32).clamp(0.0, 1.0);
                            let bend_st = summoner_project::harmony_lane::evaluate_mpe_pitch_curve(
                                &actual_step.mpe_pitch_curve,
                                t_norm,
                            ) as f64;
                            let bent_hz = (base_hz * 2.0f64.powf(bend_st / 12.0))
                                .clamp(16.0, 20_000.0)
                                as f32;
                            pitch_events.push(ScheduledEvent::broadcast(
                                on + offset,
                                NodeEvent::SetParam {
                                    id: 0,
                                    value: bent_hz,
                                },
                            ));
                            if offset >= gate_frames {
                                break;
                            }
                            offset = (offset + MPE_STEP_FRAMES).min(gate_frames);
                        }
                    } else {
                        pitch_events.push(ScheduledEvent::broadcast(
                            on,
                            NodeEvent::SetParam {
                                id: 0,
                                value: base_hz.clamp(16.0, 20_000.0) as f32,
                            },
                        ));
                    }
                }
                // Classic tracker portamento glide (`fx.glide` = duration in ms) from previous note
                if let (Some(&glide_ms), Some(start_hz)) =
                    (actual_step.param_locks.get("fx.glide"), prev_note_hz)
                {
                    if glide_ms > 0.5 && (start_hz - base_hz).abs() > 0.01 {
                        let gate_end = off.max(on + 1);
                        let last_active_offset = gate_end.saturating_sub(on).saturating_sub(1);
                        let glide_frames = ((glide_ms as f64 * 0.001) * sample_rate as f64)
                            .round()
                            .max(1.0) as u64;
                        let max_frames = last_active_offset.min(glide_frames);
                        if max_frames == 0 {
                            pitch_events.push(ScheduledEvent::broadcast(
                                on,
                                NodeEvent::SetParam {
                                    id: 0,
                                    value: base_hz.clamp(16.0, 20_000.0) as f32,
                                },
                            ));
                        } else {
                            const GLIDE_STEP: u64 = 64;
                            let mut offset = 0u64;
                            loop {
                                let t = (offset as f64 / max_frames as f64).clamp(0.0, 1.0);
                                let hz = (start_hz * (base_hz / start_hz).powf(t))
                                    .clamp(16.0, 20_000.0)
                                    as f32;
                                pitch_events.push(ScheduledEvent::broadcast(
                                    on + offset,
                                    NodeEvent::SetParam { id: 0, value: hz },
                                ));
                                if offset >= max_frames {
                                    break;
                                }
                                offset = (offset + GLIDE_STEP).min(max_frames);
                            }
                        }
                    }
                }
                // Classic tracker chip arpeggio (`fx.arp` = x*16 + y, e.g. 0x37 = 55.0 -> [0, 3, 7] steps)
                if let Some(&arp_code) = actual_step.param_locks.get("fx.arp") {
                    let code = arp_code.round().clamp(0.0, 255.0) as u32;
                    let x = ((code >> 4) & 0x0F) as f64;
                    let y = (code & 0x0F) as f64;
                    if x > 0.0 || y > 0.0 {
                        let tick_frames = ((sample_rate as f64 / 50.0).round() as u64).max(64);
                        let offsets = [0.0, x, y];
                        let mut offset = 0u64;
                        let mut idx = 0usize;
                        let gate_end = off.max(on + 1);
                        while on + offset < gate_end {
                            let semi = offsets[idx % 3];
                            let arp_hz = (base_hz * 2.0f64.powf(semi / active_edo as f64))
                                .clamp(16.0, 20_000.0)
                                as f32;
                            pitch_events.push(ScheduledEvent::broadcast(
                                on + offset,
                                NodeEvent::SetParam {
                                    id: 0,
                                    value: arp_hz,
                                },
                            ));
                            offset += tick_frames;
                            idx += 1;
                        }
                    }
                }
                // Classic tracker sample-start offset (`fx.offset` = 0.0..=0.999), targeted only to sampler nodes.
                if let Some(&start_offset) = actual_step.param_locks.get("fx.offset") {
                    let clamped = start_offset.clamp(0.0, 0.999);
                    for &node_idx in &sampler_node_indices {
                        lock_events.push(ScheduledEvent::for_node(
                            on,
                            node_idx + node_offset,
                            NodeEvent::SetParam {
                                id: 1,
                                value: clamped,
                            },
                        ));
                    }
                }
                // Emit per-step parameter locks after NoteOn/tuning so explicit locks take precedence.
                for (param_name, &param_val) in &actual_step.param_locks {
                    if param_name.starts_with("fx.") {
                        continue;
                    }
                    let (target_node, clean_param) =
                        summoner_project::schema::AutomationLaneConfig::parse_node_param_prefix(
                            param_name,
                        );
                    if let Some(node_idx) = target_node {
                        let target_kind = tc.nodes.get(node_idx).map(|n| n.kind.as_str());
                        lock_events.push(ScheduledEvent::for_node(
                            on,
                            node_idx + node_offset,
                            NodeEvent::SetParam {
                                id: resolve_param_id_for_kind(target_kind, clean_param),
                                value: param_val,
                            },
                        ));
                    } else {
                        let mut matched_kind_node = false;
                        for (node_idx, node) in tc.nodes.iter().enumerate() {
                            if let Some(id) =
                                resolve_kind_specific_param_id(&node.kind, clean_param)
                            {
                                lock_events.push(ScheduledEvent::for_node(
                                    on,
                                    node_idx + node_offset,
                                    NodeEvent::SetParam {
                                        id,
                                        value: param_val,
                                    },
                                ));
                                matched_kind_node = true;
                            }
                        }
                        if !matched_kind_node {
                            lock_events.push(ScheduledEvent::broadcast(
                                on,
                                NodeEvent::SetParam {
                                    id: resolve_param_id(clean_param),
                                    value: param_val,
                                },
                            ));
                        }
                    }
                }
                prev_note_hz = Some(base_hz);
                pending_notes.push(PendingNote {
                    on,
                    off: off.max(on + 1),
                    note,
                    vel,
                    hz: base_hz,
                    pitch_events,
                    lock_events,
                });
            }
        }
    }
    if has_notes {
        use summoner_project::schema::VoiceMode;
        pending_notes.sort_by_key(|n| n.on);
        match tc.voice_mode {
            VoiceMode::Poly => {
                for pn in pending_notes {
                    events.push(ScheduledEvent::broadcast(
                        pn.on,
                        NodeEvent::NoteOn {
                            note: pn.note,
                            velocity: pn.vel,
                        },
                    ));
                    events.extend(pn.pitch_events);
                    events.extend(pn.lock_events);
                    events.push(ScheduledEvent::broadcast(
                        pn.off,
                        NodeEvent::NoteOff { note: pn.note },
                    ));
                }
            }
            VoiceMode::Mono => {
                let len = pending_notes.len();
                for i in 0..len {
                    let next_on = pending_notes.get(i + 1).map(|n| n.on);
                    let pn = &pending_notes[i];
                    let off = next_on.map_or(pn.off, |nxt| pn.off.min(nxt.max(pn.on)));
                    events.push(ScheduledEvent::broadcast(
                        pn.on,
                        NodeEvent::NoteOn {
                            note: pn.note,
                            velocity: pn.vel,
                        },
                    ));
                    events.extend(pn.pitch_events.iter().copied().filter(|e| e.frame <= off));
                    events.extend(pn.lock_events.iter().copied());
                    events.push(ScheduledEvent::broadcast(
                        off,
                        NodeEvent::NoteOff { note: pn.note },
                    ));
                }
            }
            VoiceMode::Legato => {
                let len = pending_notes.len();
                let mut active: Option<(u8, u64)> = None;
                for i in 0..len {
                    let next_on = pending_notes.get(i + 1).map(|n| n.on);
                    let pn = &pending_notes[i];
                    let pitch_end = next_on.map_or(pn.off, |nxt| pn.off.min(nxt.max(pn.on)));
                    let filtered_pitch = pn.pitch_events.iter().copied().filter(|e| {
                        if let Some(nxt) = next_on {
                            if nxt > pn.on {
                                e.frame < nxt
                            } else {
                                e.frame <= pitch_end
                            }
                        } else {
                            e.frame <= pitch_end
                        }
                    });
                    if let Some((active_note, active_end)) = active {
                        if pn.on < active_end {
                            // Overlapping legato note: retune without retriggering NoteOn/NoteOff.
                            let has_onset_pitch = pn.pitch_events.iter().any(|e| {
                                e.frame == pn.on
                                    && matches!(e.event, NodeEvent::SetParam { id: 0, .. })
                            });
                            if !has_onset_pitch {
                                events.push(ScheduledEvent::broadcast(
                                    pn.on,
                                    NodeEvent::SetParam {
                                        id: 0,
                                        value: pn.hz.clamp(16.0, 20_000.0) as f32,
                                    },
                                ));
                            }
                            events.extend(filtered_pitch);
                            events.extend(pn.lock_events.iter().copied());
                            active = Some((active_note, active_end.max(pn.off)));
                            continue;
                        }
                        events.push(ScheduledEvent::broadcast(
                            active_end,
                            NodeEvent::NoteOff { note: active_note },
                        ));
                    }
                    events.push(ScheduledEvent::broadcast(
                        pn.on,
                        NodeEvent::NoteOn {
                            note: pn.note,
                            velocity: pn.vel,
                        },
                    ));
                    events.extend(filtered_pitch);
                    events.extend(pn.lock_events.iter().copied());
                    active = Some((pn.note, pn.off));
                }
                if let Some((active_note, active_end)) = active {
                    events.push(ScheduledEvent::broadcast(
                        active_end,
                        NodeEvent::NoteOff { note: active_note },
                    ));
                }
            }
        }
    } else {
        events.clear();
    }
    if tc.automation_mode != summoner_project::schema::AutomationMode::Off {
        for lane in automation_lanes.iter().filter(|l| l.track_id == tc.id) {
            if parse_master_node_param(&lane.param_id).is_some() {
                continue;
            }
            let (target_node, clean_param) = lane.resolved_target();
            if target_node.is_none()
                && (is_mixer_automation_param(clean_param)
                    || is_track_scale_automation_param(clean_param)
                    || clean_param.eq_ignore_ascii_case("master.gain")
                    || (clean_param.len() > 6 && clean_param[..6].eq_ignore_ascii_case("macro.")))
            {
                continue;
            }
            let target_kind = target_node
                .and_then(|idx| tc.nodes.get(idx))
                .map(|n| n.kind.as_str());
            let param_id = resolve_param_id_for_kind(target_kind, clean_param);
            let runtime_target_node = target_node.map(|idx| idx + node_offset);
            let sorted_events =
                resolve_lane_events_with_transport(lane, transport, tempo_map.as_ref());
            const INTERP_STEP_FRAMES: u64 = 64;
            for idx in 0..sorted_events.len() {
                let ev0 = &sorted_events[idx];
                events.push(ScheduledEvent {
                    frame: ev0.frame,
                    event: NodeEvent::SetParam {
                        id: param_id,
                        value: ev0.value,
                    },
                    target_node: runtime_target_node,
                });
                if ev0.curve == summoner_project::schema::AutomationCurve::Hold {
                    continue;
                }
                if let Some(ev1) = sorted_events.get(idx + 1) {
                    if ev1.frame > ev0.frame + INTERP_STEP_FRAMES {
                        let span = (ev1.frame - ev0.frame) as f32;
                        let mut f = ev0.frame + INTERP_STEP_FRAMES;
                        while f < ev1.frame {
                            let t = (f - ev0.frame) as f32 / span;
                            let val = summoner_project::schema::interpolate_automation_segment(
                                ev0, ev1, t,
                            );
                            events.push(ScheduledEvent {
                                frame: f,
                                event: NodeEvent::SetParam {
                                    id: param_id,
                                    value: val,
                                },
                                target_node: runtime_target_node,
                            });
                            f += INTERP_STEP_FRAMES;
                        }
                    }
                }
            }
        }
    }
    events.sort_by_key(|e| e.frame);
    events
}

pub(super) fn parse_node_port(spec: &str) -> Option<(usize, usize)> {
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

/// Cached track routing and metadata for the mixer execution graph.
#[derive(Debug, Clone)]
pub struct TrackMeta {
    pub id: u64,
    pub name: String,
    pub is_return_track: bool,
    pub is_bus_track: bool,
    pub is_vca: bool,
    pub vca_target_ids: Vec<u64>,
    pub vca_group: Option<u32>,
    pub mute_group: Option<u32>,
    pub solo_safe: bool,
    pub send_to_master: bool,
    pub bus_target: Option<String>,
    pub sidechain_source_track_id: Option<u64>,
    pub sidechain_audition: bool,
    pub sends: Vec<summoner_project::schema::TrackSendConfig>,
    pub legacy_send_level: f32,
    pub hardware_input_channels: Option<(usize, usize)>,
    pub hardware_output_channels: Option<(usize, usize)>,
    pub automation_enabled: bool,
    pub is_folder_track: bool,
    pub parent_folder_id: Option<u64>,
    pub pan_law: summoner_core::panner::PanLaw,
    pub stereo_width: f32,
    pub solo_mode: summoner_project::schema::SoloMode,
}

/// Pre-resolved sidechain dynamic ducking route for zero-allocation RT evaluation (`MIX-2`).
#[derive(Debug, Clone)]
pub struct CompiledSidechainRoute {
    pub source_idx: usize,
    pub dest_idx: usize,
    pub dest_node_idx: Option<usize>,
    pub send_gain: f32,
    pub is_pre_fader: bool,
    pub hpf_hz: f32,
    pub lpf_hz: f32,
    pub threshold_db: f32,
    pub ratio: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub route_to_aux_input: bool,
    pub env_state: f32,
    pub hpf_state: f32,
    pub lpf_state: f32,
    pub current_gr_db: f32,
}

/// Pre-compiled control-rate cross-track modulation link ready for zero-allocation RT evaluation.
#[derive(Debug, Clone)]
pub struct CompiledModulationLink {
    pub source_idx: usize,
    pub dest_idx: usize,
    pub dest_node_idx: Option<usize>,
    pub param_id: u32,
    pub min: f32,
    pub max: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub depth: f32,
    pub inverted: bool,
    pub mode: summoner_project::schema::ModulationLinkMode,
    pub env_state: f32,
    pub last_value: f32,
}

/// Pre-compiled master bus insert node automation lane for zero-allocation RT evaluation.
#[derive(Debug, Clone)]
pub struct CompiledMasterAutomationLane {
    pub node_idx: usize,
    pub param_id: u32,
    pub events: Vec<summoner_project::schema::AutomationEventConfig>,
}

/// Pre-decoded, sample-rate-aligned audio clip ready for zero-allocation RT playback.
#[derive(Clone)]
pub struct CompiledAudioClip {
    pub config: summoner_project::audio_clip::AudioClipConfig,
    pub samples_l: std::sync::Arc<Vec<f32>>,
    pub samples_r: std::sync::Arc<Vec<f32>>,
    pub pre_warped: bool,
}

pub(super) fn decode_wav_stereo_at_rate(
    path: &std::path::Path,
    target_sample_rate: u32,
) -> Option<(Vec<f32>, Vec<f32>)> {
    if let Ok(mut reader) = hound::WavReader::open(path) {
        let spec = reader.spec();
        let chs = spec.channels.max(1) as usize;

        let interleaved: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Float => reader.samples::<f32>().filter_map(|s| s.ok()).collect(),
            hound::SampleFormat::Int => {
                let max_val = (1i64 << (spec.bits_per_sample.clamp(1, 32) - 1)) as f32;
                reader
                    .samples::<i32>()
                    .filter_map(|s| s.ok().map(|v| v as f32 / max_val))
                    .collect()
            }
        };

        let frames = interleaved.len() / chs;
        if frames > 0 {
            let mut samples_l = Vec::with_capacity(frames);
            let mut samples_r = Vec::with_capacity(frames);
            for f in 0..frames {
                let l = interleaved[f * chs];
                let r = if chs > 1 { interleaved[f * chs + 1] } else { l };
                samples_l.push(l);
                samples_r.push(r);
            }

            if spec.sample_rate > 0
                && target_sample_rate > 0
                && spec.sample_rate != target_sample_rate
            {
                return Some(summoner_core::resample::resample_stereo(
                    &samples_l,
                    &samples_r,
                    spec.sample_rate,
                    target_sample_rate,
                ));
            }

            return Some((samples_l, samples_r));
        }
    }

    let (interleaved, src_sr, channels) = summoner_project::export::read_audio_file(path).ok()?;
    let chs = channels.max(1) as usize;
    let frames = interleaved.len() / chs;
    if frames == 0 {
        return None;
    }
    let mut samples_l = Vec::with_capacity(frames);
    let mut samples_r = Vec::with_capacity(frames);
    for f in 0..frames {
        let l = interleaved[f * chs];
        let r = if chs > 1 { interleaved[f * chs + 1] } else { l };
        samples_l.push(l);
        samples_r.push(r);
    }
    if src_sr > 0 && target_sample_rate > 0 && src_sr != target_sample_rate {
        return Some(summoner_core::resample::resample_stereo(
            &samples_l,
            &samples_r,
            src_sr,
            target_sample_rate,
        ));
    }
    Some((samples_l, samples_r))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_param_id_for_kind_fx_and_aliases() {
        assert_eq!(
            resolve_param_id_for_kind(Some("EffectReverb"), "room_size"),
            0
        );
        assert_eq!(resolve_param_id_for_kind(Some("ReverbNode"), "damping"), 1);
        assert_eq!(resolve_param_id_for_kind(Some("EffectReverb"), "mix"), 2);

        assert_eq!(
            resolve_param_id_for_kind(Some("DelayNode"), "delay_time"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("EffectDelay"), "feedback"),
            1
        );
        assert_eq!(resolve_param_id_for_kind(Some("EffectDelay"), "damp"), 2);
        assert_eq!(resolve_param_id_for_kind(Some("EffectDelay"), "mix"), 3);

        assert_eq!(resolve_param_id_for_kind(Some("EffectChorus"), "mix"), 2);
        assert_eq!(
            resolve_param_id_for_kind(Some("EffectFlanger"), "feedback"),
            2
        );
        assert_eq!(resolve_param_id_for_kind(Some("EffectFlanger"), "mix"), 3);
        assert_eq!(resolve_param_id_for_kind(Some("EffectPhaser"), "stages"), 3);
        assert_eq!(resolve_param_id_for_kind(Some("EffectPhaser"), "mix"), 4);
        assert_eq!(
            resolve_param_id_for_kind(Some("ConvolutionReverb"), "mix"),
            0
        );

        assert_eq!(
            resolve_param_id_for_kind(Some("MultibandCompressor"), "high_threshold"),
            4
        );
        assert_eq!(resolve_param_id_for_kind(Some("Deesser"), "release"), 4);
        assert_eq!(
            resolve_param_id_for_kind(Some("HarmonicExciter"), "blend"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("ParametricEqNode"), "band_3_freq"),
            13
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("ParametricEqNode"), "band_2_gain"),
            2
        );
        // Numeric IDs pass straight through and unknown kinds fall back globally
        assert_eq!(resolve_param_id_for_kind(Some("EffectReverb"), "2"), 2);
        assert_eq!(resolve_param_id_for_kind(None, "cutoff"), 0);

        // V30.2: neural_dsp and ai_mixing canonicals
        assert_eq!(resolve_param_id_for_kind(Some("NamAmpNode"), "drive"), 0);
        assert_eq!(resolve_param_id_for_kind(Some("NamAmp"), "output_gain"), 1);
        assert_eq!(
            resolve_param_id_for_kind(Some("NamAmpNode"), "gate_threshold"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("RnnoiseNode"), "suppression_db"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("AiAutoGainNode"), "target_lufs"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("DdspTimbreTransferNode"), "noise_level"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("SpectralNeuralResynthesizerNode"), "morph_amount"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("VocalPitchFormantCorrectorNode"), "formant_shift"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("NeuralAudioRepairNode"), "click_threshold"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("NeuralHarmonicExciterNode"), "mix"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("AutomatedDynamicEqNode"), "sidechain_threshold"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("NeuralTransientShaperNode"), "sustain_gain"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("NeuralBassGeneratorNode"), "sub_octave_mix"),
            0
        );

        assert_eq!(resolve_param_id_for_kind(Some("FilterSVF"), "resonance"), 1);
        assert_eq!(
            resolve_param_id_for_kind(Some("FilterLadder"), "resonance"),
            1
        );
        assert_eq!(resolve_param_id_for_kind(Some("BitcrusherNode"), "bits"), 0);
        assert_eq!(
            resolve_param_id_for_kind(Some("BitcrusherNode"), "downsample"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("CompressorNode"), "threshold"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("CompressorNode"), "ratio"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("CompressorNode"), "attack"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("CompressorNode"), "release"),
            3
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("LimiterNode"), "threshold"),
            0
        );
        assert_eq!(resolve_param_id_for_kind(Some("LimiterNode"), "ceiling"), 0);
        assert_eq!(resolve_param_id_for_kind(Some("LimiterNode"), "release"), 1);

        assert_eq!(
            resolve_param_id_for_kind(Some("TapeSaturationNode"), "drive"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TapeSaturationNode"), "mix"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TapeSaturationNode"), "dry_wet"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TapeSaturationNode"), "tone"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TapeSaturationNode"), "saturation"),
            3
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TapeSaturationNode"), "warmth"),
            3
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TapeSaturationNode"), "output_gain"),
            8
        );

        assert_eq!(
            resolve_param_id_for_kind(Some("TubeSaturationNode"), "drive"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TubeSaturationNode"), "mix"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TubeSaturationNode"), "dry_wet"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TubeSaturationNode"), "warmth"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TubeSaturationNode"), "sag_compression"),
            3
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TubeSaturationNode"), "asymmetry"),
            4
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TubeSaturationNode"), "output_gain"),
            5
        );

        assert_eq!(
            resolve_param_id_for_kind(Some("FormantMorphFilterNode"), "vowel_morph"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("FormantMorphFilterNode"), "formant_shift"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("FormantMorphFilter"), "resonance"),
            2
        );
        assert_eq!(resolve_param_id_for_kind(Some("FormantMorph"), "mix"), 3);

        assert_eq!(
            resolve_param_id_for_kind(Some("SpectralFreezeNode"), "freeze"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("SpectralFreeze"), "shimmer_semitones"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("SpectralFreezeNode"), "blur"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("SpectralFreezeNode"), "mix"),
            3
        );

        assert_eq!(
            resolve_param_id_for_kind(Some("RotarySpeakerNode"), "speed"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("RotarySpeaker"), "wet_mix"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("RotarySpeakerModel"), "horn_drum_balance"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("RotarySpeakerNode"), "drive"),
            3
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("RotarySpeakerNode"), "mic_spread_deg"),
            4
        );

        assert_eq!(
            resolve_param_id_for_kind(Some("TonewheelOrganNode"), "gain"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TonewheelOrgan"), "key_click"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TonewheelOrganModel"), "crosstalk"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TonewheelOrganNode"), "percussion_enabled"),
            3
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TonewheelOrganNode"), "vibrato_mode"),
            4
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TonewheelOrganNode"), "drawbar_1"),
            10
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("TonewheelOrganNode"), "drawbar_9"),
            18
        );

        assert_eq!(resolve_param_id_for_kind(Some("SitarNode"), "meend"), 0);
        assert_eq!(resolve_param_id_for_kind(Some("Sitar"), "gain"), 1);

        // Sprint 5A kind-specific param mappings
        assert_eq!(
            resolve_param_id_for_kind(Some("MultibandCompressor8Node"), "drive_db"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("Multiband8"), "ceiling_db"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("MultibandCompressor8Node"), "limiter_release_ms"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("MultibandCompressor8Node"), "maximizer_enabled"),
            3
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("MultibandCompressor8Node"), "mix"),
            4
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("MultibandCompressor8Node"), "output_gain_db"),
            5
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("MultibandCompressor8Node"), "band_2_ratio"),
            23
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("MultibandCompressor8Node"), "crossover_3_hz"),
            103
        );

        assert_eq!(
            resolve_param_id_for_kind(Some("ConsoleEmulationNode"), "drive"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("ConsoleEmulation"), "dry_wet"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("ConsoleEmulationNode"), "warmth"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("ConsoleEmulationNode"), "transformer_iron"),
            3
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("ConsoleEmulationNode"), "crosstalk"),
            4
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("ConsoleEmulationNode"), "output_gain"),
            5
        );

        assert_eq!(
            resolve_param_id_for_kind(Some("ElectricPianoNode"), "gain"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("ElectricPiano"), "hardness"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("ElectricPianoNode"), "air_gap"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("ElectricPianoNode"), "bark"),
            3
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("ElectricPianoNode"), "tonebar"),
            4
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("ElectricPianoNode"), "damper_clunk"),
            5
        );

        assert_eq!(
            resolve_param_id_for_kind(Some("GlitchAetherMachine"), "cutoff"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("GlitchAetherMachine"), "resonance"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("GlitchAetherMachine"), "rate"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("GlitchAetherMachine"), "chopper_rate"),
            2
        );

        assert_eq!(
            resolve_param_id_for_kind(Some("PlateTank"), "decay_t60_sec"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("PlateTankNode"), "high_damping"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("PlateTank"), "dispersion_factor"),
            3
        );
        assert_eq!(resolve_param_id_for_kind(Some("PlateTank"), "wet_mix"), 4);
        assert_eq!(
            resolve_param_id_for_kind(Some("PlateTank"), "stereo_width"),
            5
        );

        assert_eq!(resolve_param_id_for_kind(Some("SpringLattice"), "freq"), 0);
        assert_eq!(
            resolve_param_id_for_kind(Some("SpringLatticeNode"), "ground_damping"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("SpringLattice"), "duffing_nonlinearity"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("SpringLattice"), "boundary_tension"),
            3
        );

        assert_eq!(
            resolve_param_id_for_kind(Some("DrumMachineDevice"), "gain"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("DrumMachine"), "master_gain"),
            0
        );

        assert_eq!(
            resolve_param_id_for_kind(Some("GlitchPercussionSynth"), "freq"),
            0
        );
    }

    #[test]
    fn test_quick_instruments_param_id_resolution() {
        assert_eq!(resolve_param_id_for_kind(Some("AetherSynth"), "osc_mix"), 0);
        assert_eq!(resolve_param_id_for_kind(Some("AetherSynth"), "cutoff"), 1);
        assert_eq!(
            resolve_param_id_for_kind(Some("AetherSynth"), "resonance"),
            2
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("AetherSynth"), "lfo_freq"),
            3
        );

        assert_eq!(resolve_param_id_for_kind(Some("PluckSynth"), "freq"), 0);
        assert_eq!(resolve_param_id_for_kind(Some("PluckSynth"), "feedback"), 1);
        assert_eq!(resolve_param_id_for_kind(Some("PluckSynth"), "cutoff"), 2);

        assert_eq!(
            resolve_param_id_for_kind(Some("CyberpunkSubSynth"), "cutoff"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("CyberpunkSubSynth"), "lfo_freq"),
            1
        );

        assert_eq!(
            resolve_param_id_for_kind(Some("AtmosphericPadSynth"), "cutoff"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("AtmosphericPadSynth"), "rate"),
            1
        );

        assert_eq!(resolve_param_id_for_kind(Some("FmOperatorPair"), "freq"), 0);
        assert_eq!(
            resolve_param_id_for_kind(Some("FmOperatorPair"), "ratio"),
            1
        );

        assert_eq!(
            resolve_param_id_for_kind(Some("GranularSynthNode"), "grain_size_ms"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("GranularSynthNode"), "density"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("GranularSynthNode"), "spray"),
            2
        );

        assert_eq!(
            resolve_param_id_for_kind(Some("BowedString"), "bow_force"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("BowedStringNode"), "bow_position"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("BowedString"), "vibrato_depth"),
            2
        );

        assert_eq!(resolve_param_id_for_kind(Some("Koto"), "oshi_ite"), 0);
        assert_eq!(resolve_param_id_for_kind(Some("KotoNode"), "hiki_iro"), 1);
        assert_eq!(resolve_param_id_for_kind(Some("Koto"), "bridge_offset"), 2);

        assert_eq!(
            resolve_param_id_for_kind(Some("ConcertGrandPiano"), "sustain_pedal"),
            0
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("ConcertGrandPianoNode"), "una_corda_pedal"),
            1
        );
        assert_eq!(
            resolve_param_id_for_kind(Some("GrandPiano"), "sostenuto_pedal"),
            2
        );
    }
}

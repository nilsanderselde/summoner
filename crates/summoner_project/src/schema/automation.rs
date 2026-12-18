// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.

//! Parameter automation schema, per-node targeting, beat/frame resolution,
//! and zero-allocation curve segment evaluation.

use serde::{Deserialize, Serialize};

/// Interpolation curve shape for the segment starting at an `AutomationEventConfig`
/// and ending at the next breakpoint in the lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AutomationCurve {
    /// Straight line between consecutive breakpoints (default).
    #[default]
    Linear,
    /// Step / sample-and-hold (holds this event's value until the next breakpoint).
    #[serde(alias = "step")]
    Hold,
    /// Smoothstep S-curve (`3t^2 - 2t^3`).
    Smooth,
    /// Exponential sweep (true multiplicative ratio `v0 * (v1/v0)^t` when both
    /// endpoints are positive and `tension` is unset, or tension-warped power curve).
    #[serde(alias = "exp")]
    Exponential,
    /// Logarithmic sweep (`sqrt(t)` easing, or tension-warped power curve).
    #[serde(alias = "log")]
    Logarithmic,
    /// Cubic Bézier curve controlled by `bezier: Some([c1, c2])` in value space
    /// (falls back to Smoothstep when `bezier` is omitted).
    Bezier,
}

impl AutomationCurve {
    /// Returns `true` when this curve is the default `Linear` variant.
    pub fn is_linear(&self) -> bool {
        matches!(self, Self::Linear)
    }
}

/// Single breakpoint on a project automation lane.
///
/// Backwards-compatible with legacy `{ frame, value }` entries while supporting
/// tempo-locked `beat` timestamps and per-segment curve / Bézier metadata.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct AutomationEventConfig {
    /// Sample-frame position (legacy / exact timing). Used when `beat` is `None`.
    #[serde(default)]
    pub frame: u64,
    /// Optional musical timestamp in beats. When `Some(b)`, frame position is
    /// derived from `transport.bpm` and `transport.sample_rate`, keeping the
    /// lane tempo-locked across BPM or sample-rate changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beat: Option<f64>,
    /// Target parameter value at this breakpoint.
    pub value: f32,
    /// Interpolation curve for the segment from this breakpoint to the next.
    #[serde(default, skip_serializing_if = "AutomationCurve::is_linear")]
    pub curve: AutomationCurve,
    /// Optional curve tension in `-1.0..=1.0` (warps `exponential`, `logarithmic`,
    /// or `linear` segments; `None` uses the curve's canonical shape).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tension: Option<f32>,
    /// Optional cubic Bézier control values `[c1, c2]` in value space
    /// (used when `curve = "bezier"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bezier: Option<[f32; 2]>,
}

impl Default for AutomationEventConfig {
    fn default() -> Self {
        Self {
            frame: 0,
            beat: None,
            value: 0.0,
            curve: AutomationCurve::Linear,
            tension: None,
            bezier: None,
        }
    }
}

impl AutomationEventConfig {
    /// Construct a linear breakpoint at a sample-frame position.
    pub fn at_frame(frame: u64, value: f32) -> Self {
        Self {
            frame,
            beat: None,
            value,
            curve: AutomationCurve::Linear,
            tension: None,
            bezier: None,
        }
    }

    /// Construct a linear breakpoint at a beat position.
    pub fn at_beat(beat: f64, value: f32) -> Self {
        Self {
            frame: 0,
            beat: Some(beat.max(0.0)),
            value,
            curve: AutomationCurve::Linear,
            tension: None,
            bezier: None,
        }
    }

    /// Set the outgoing segment curve shape.
    pub fn with_curve(mut self, curve: AutomationCurve) -> Self {
        self.curve = curve;
        self
    }

    /// Set the optional curve tension (`-1.0..=1.0`).
    pub fn with_tension(mut self, tension: f32) -> Self {
        self.tension = Some(tension.clamp(-1.0, 1.0));
        self
    }

    /// Set `curve = AutomationCurve::Bezier` with cubic Bézier control values `[c1, c2]`.
    pub fn with_bezier(mut self, c1: f32, c2: f32) -> Self {
        self.curve = AutomationCurve::Bezier;
        self.bezier = Some([c1, c2]);
        self
    }

    /// Resolve this breakpoint's effective sample frame for `(sample_rate, bpm)`.
    #[inline]
    pub fn resolved_frame(&self, sample_rate: u32, bpm: f64) -> u64 {
        if let Some(b) = self.beat {
            let frames_per_beat = sample_rate as f64 * 60.0 / bpm.max(1.0);
            (b.max(0.0) * frames_per_beat).round() as u64
        } else {
            self.frame
        }
    }

    /// Resolve this breakpoint's effective beat position for `(sample_rate, bpm)`.
    #[inline]
    pub fn resolved_beat(&self, sample_rate: u32, bpm: f64) -> f64 {
        if let Some(b) = self.beat {
            b.max(0.0)
        } else {
            let frames_per_beat = sample_rate as f64 * 60.0 / bpm.max(1.0);
            if frames_per_beat > 0.0 {
                self.frame as f64 / frames_per_beat
            } else {
                0.0
            }
        }
    }

    /// Returns `true` when this breakpoint uses plain linear interpolation with no curve metadata.
    #[inline]
    pub fn is_plain_linear(&self) -> bool {
        self.curve == AutomationCurve::Linear && self.tension.is_none() && self.bezier.is_none()
    }
}

/// Declarative automation lane targeting a track parameter or a specific DSP node parameter.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AutomationLaneConfig {
    pub param_id: String,
    pub track_id: u64,
    /// Optional 0-based index into `TrackConfig::nodes` targeting a specific DSP node
    /// on the track. When `None`, `param_id` may still carry a `"node.<idx>.<param>"`
    /// prefix; if neither is set, DSP parameter events broadcast to all nodes on the
    /// track (legacy behavior).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub node_idx: Option<usize>,
    pub events: Vec<AutomationEventConfig>,
}

impl AutomationLaneConfig {
    /// Parse an optional `"node.<idx>.<param>"` prefix (case-insensitive) from `param_id`.
    pub fn parse_node_param_prefix(param_id: &str) -> (Option<usize>, &str) {
        if param_id.len() > 5 && param_id[..5].eq_ignore_ascii_case("node.") {
            let rest = &param_id[5..];
            if let Some((idx_str, param)) = rest.split_once('.') {
                if !param.is_empty() {
                    if let Ok(idx) = idx_str.parse::<usize>() {
                        return (Some(idx), param);
                    }
                }
            }
        }
        (None, param_id)
    }

    /// Resolve effective `(target_node_idx, clean_param_id)` for this lane.
    /// Explicit `self.node_idx` takes precedence over a `"node.<idx>.<param>"` prefix.
    pub fn resolved_target(&self) -> (Option<usize>, &str) {
        let (parsed_idx, clean_param) = Self::parse_node_param_prefix(&self.param_id);
        (self.node_idx.or(parsed_idx), clean_param)
    }

    /// Return `true` if this lane targets the same `(track_id, node_idx, param_id)`.
    pub fn matches_target(&self, track_id: u64, node_idx: Option<usize>, param_id: &str) -> bool {
        if self.track_id != track_id {
            return false;
        }
        let (self_node, self_param) = self.resolved_target();
        let (parsed_node, clean_param) = Self::parse_node_param_prefix(param_id);
        let target_node = node_idx.or(parsed_node);
        self_node == target_node && self_param.eq_ignore_ascii_case(clean_param)
    }

    /// Clone events with every `beat` timestamp resolved to `frame` for `(sample_rate, bpm)`,
    /// sorted stably by resolved frame.
    pub fn resolved_sorted_events(&self, sample_rate: u32, bpm: f64) -> Vec<AutomationEventConfig> {
        let mut resolved = Vec::with_capacity(self.events.len());
        for ev in &self.events {
            let mut copy = *ev;
            copy.frame = ev.resolved_frame(sample_rate, bpm);
            resolved.push(copy);
        }
        resolved.sort_by_key(|e| e.frame);
        resolved
    }
}

/// Evaluate the interpolated value along the segment `[a, b]` at normalized progress `t` in `0.0..=1.0`.
/// Zero-allocation and safe for the real-time audio thread.
#[inline]
pub fn interpolate_automation_segment(
    a: &AutomationEventConfig,
    b: &AutomationEventConfig,
    t: f32,
) -> f32 {
    let t = t.clamp(0.0, 1.0);
    match a.curve {
        AutomationCurve::Hold => {
            if t < 1.0 {
                a.value
            } else {
                b.value
            }
        }
        AutomationCurve::Linear => {
            if let Some(tension) = a.tension {
                if tension.abs() > 1e-6 {
                    let exp = 2.0f32.powf(tension.clamp(-1.0, 1.0) * 3.0);
                    return a.value + (b.value - a.value) * t.powf(exp);
                }
            }
            a.value + (b.value - a.value) * t
        }
        AutomationCurve::Smooth => {
            let s = t * t * (3.0 - 2.0 * t);
            a.value + (b.value - a.value) * s
        }
        AutomationCurve::Exponential => {
            if let Some(tension) = a.tension {
                let k = tension.clamp(-1.0, 1.0);
                let exponent = 1.0 + k.abs() * 4.0;
                let shaped_t = if k >= 0.0 {
                    t.powf(exponent)
                } else {
                    1.0 - (1.0 - t).powf(exponent)
                };
                a.value + (b.value - a.value) * shaped_t
            } else if a.value > 0.0 && b.value > 0.0 {
                // Perceptually linear exponential sweep (e.g. filter cutoff in Hz).
                a.value * (b.value / a.value).powf(t)
            } else {
                a.value + (b.value - a.value) * (t * t)
            }
        }
        AutomationCurve::Logarithmic => {
            if let Some(tension) = a.tension {
                let k = tension.clamp(-1.0, 1.0);
                let exp = 1.0 / (1.0 + k.abs() * 3.0);
                a.value + (b.value - a.value) * t.powf(exp)
            } else {
                a.value + (b.value - a.value) * t.sqrt()
            }
        }
        AutomationCurve::Bezier => {
            if let Some([c1, c2]) = a.bezier {
                let u = 1.0 - t;
                let u2 = u * u;
                let t2 = t * t;
                u2 * u * a.value + 3.0 * u2 * t * c1 + 3.0 * u * t2 * c2 + t2 * t * b.value
            } else {
                let s = t * t * (3.0 - 2.0 * t);
                a.value + (b.value - a.value) * s
            }
        }
    }
}

/// Evaluate a slice of frame-resolved, frame-sorted automation events at `frame`.
/// Zero-allocation and safe for the real-time audio thread.
#[inline]
pub fn evaluate_automation_events_at_frame(
    events: &[AutomationEventConfig],
    frame: u64,
) -> Option<f32> {
    if events.is_empty() {
        return None;
    }
    if frame <= events[0].frame {
        return Some(events[0].value);
    }
    let last = events.last()?;
    if frame >= last.frame {
        return Some(last.value);
    }
    let idx = events.partition_point(|e| e.frame <= frame);
    let a = &events[idx - 1];
    let b = &events[idx];
    if b.frame <= a.frame {
        return Some(b.value);
    }
    let t = (frame - a.frame) as f32 / (b.frame - a.frame) as f32;
    Some(interpolate_automation_segment(a, b, t))
}

/// Evaluate an `AutomationLaneConfig` (resolving beat timestamps against transport) at `frame`.
pub fn evaluate_automation_lane_at_frame_with_transport(
    lane: &AutomationLaneConfig,
    frame: u64,
    sample_rate: u32,
    bpm: f64,
) -> Option<f32> {
    let resolved = lane.resolved_sorted_events(sample_rate, bpm);
    evaluate_automation_events_at_frame(&resolved, frame)
}

pub(crate) fn rdp_mark_kept(
    events: &[AutomationEventConfig],
    start: usize,
    end: usize,
    epsilon: f64,
    keep: &mut [bool],
) {
    if end <= start + 1 {
        return;
    }
    // Never thin away non-linear curve endpoints: keep them and recurse on sub-ranges.
    for i in (start + 1)..end {
        if !events[i].is_plain_linear() || !events[i - 1].is_plain_linear() {
            keep[i] = true;
            rdp_mark_kept(events, start, i, epsilon, keep);
            rdp_mark_kept(events, i, end, epsilon, keep);
            return;
        }
    }
    let f0 = events[start].frame as f64;
    let v0 = events[start].value as f64;
    let f1 = events[end].frame as f64;
    let v1 = events[end].value as f64;
    let df = f1 - f0;

    let mut max_err = -1.0f64;
    let mut split_idx = start;
    for (i, ev) in events.iter().enumerate().take(end).skip(start + 1) {
        let interp = if df > 0.0 {
            let t = (ev.frame as f64 - f0) / df;
            v0 + (v1 - v0) * t
        } else {
            v0
        };
        let err = (ev.value as f64 - interp).abs();
        if err > max_err {
            max_err = err;
            split_idx = i;
        }
    }

    if max_err > epsilon && split_idx > start && split_idx < end {
        keep[split_idx] = true;
        rdp_mark_kept(events, start, split_idx, epsilon, keep);
        rdp_mark_kept(events, split_idx, end, epsilon, keep);
    }
}

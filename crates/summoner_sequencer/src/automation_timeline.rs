use crate::automation::AutomationRegistry;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Interpolation {
    Linear,
    Exponential,
    Logarithmic,
    Step,
    Smooth,
    Bezier(f32, f32), // Control points
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct AutomationPoint {
    pub beat: f64,
    pub value: f32,
    pub interp: Interpolation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationCurve {
    pub points: Vec<AutomationPoint>,
}

impl AutomationCurve {
    pub fn new(mut points: Vec<AutomationPoint>) -> Self {
        points.sort_by(|a, b| a.beat.partial_cmp(&b.beat).unwrap());
        Self { points }
    }

    pub fn evaluate_at_beat(&self, beat: f64) -> f32 {
        if self.points.is_empty() {
            return 0.0;
        }
        if beat <= self.points.first().unwrap().beat {
            return self.points.first().unwrap().value;
        }
        if beat >= self.points.last().unwrap().beat {
            return self.points.last().unwrap().value;
        }

        let mut p0 = &self.points[0];
        let mut p1 = &self.points[0];
        for i in 0..self.points.len() - 1 {
            if beat >= self.points[i].beat && beat < self.points[i + 1].beat {
                p0 = &self.points[i];
                p1 = &self.points[i + 1];
                break;
            }
        }

        let t = ((beat - p0.beat) / (p1.beat - p0.beat)) as f32;

        match p0.interp {
            Interpolation::Linear => p0.value + t * (p1.value - p0.value),
            Interpolation::Exponential => {
                let v0 = p0.value.max(0.0001);
                let v1 = p1.value.max(0.0001);
                v0 * (v1 / v0).powf(t)
            }
            Interpolation::Logarithmic => p0.value + t.sqrt() * (p1.value - p0.value),
            Interpolation::Step => {
                if t < 1.0 {
                    p0.value
                } else {
                    p1.value
                }
            }
            Interpolation::Smooth => {
                let s = t * t * (3.0 - 2.0 * t);
                p0.value + s * (p1.value - p0.value)
            }
            Interpolation::Bezier(c1, c2) => {
                let u = 1.0 - t;
                let t2 = t * t;
                let u2 = u * u;
                let u3 = u2 * u;
                let t3 = t2 * t;
                u3 * p0.value + 3.0 * u2 * t * c1 + 3.0 * u * t2 * c2 + t3 * p1.value
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationLane {
    pub param_id: String,
    pub curve: AutomationCurve,
}

impl AutomationLane {
    pub fn scale_values(&mut self, factor: f32) {
        for pt in &mut self.curve.points {
            pt.value = (pt.value * factor).clamp(0.0, 1.0);
        }
    }

    pub fn invert_values(&mut self) {
        for pt in &mut self.curve.points {
            pt.value = (1.0 - pt.value).clamp(0.0, 1.0);
        }
    }

    pub fn smooth_values(&mut self, window_size: usize) {
        if self.curve.points.len() < 3 || window_size < 2 {
            return;
        }
        let vals: Vec<f32> = self.curve.points.iter().map(|p| p.value).collect();
        let half = window_size / 2;
        for (i, pt) in self.curve.points.iter_mut().enumerate().take(vals.len()) {
            let start = i.saturating_sub(half);
            let end = (i + half + 1).min(vals.len());
            let slice = &vals[start..end];
            let avg: f32 = slice.iter().sum::<f32>() / slice.len() as f32;
            pt.value = avg.clamp(0.0, 1.0);
        }
    }

    pub fn snap_all_to_grid(&mut self, grid_division: f64) {
        let snap = grid_division.max(0.001);
        for pt in &mut self.curve.points {
            pt.beat = (pt.beat / snap).round() * snap;
        }
        self.curve
            .points
            .sort_by(|a, b| a.beat.partial_cmp(&b.beat).unwrap());
    }

    pub fn add_line_segment(
        &mut self,
        mut start_beat: f64,
        start_val: f32,
        mut end_beat: f64,
        end_val: f32,
        snap_grid: Option<f64>,
    ) {
        if let Some(snap) = snap_grid {
            let s = snap.max(0.001);
            start_beat = (start_beat / s).round() * s;
            end_beat = (end_beat / s).round() * s;
        }
        let p1 = AutomationPoint {
            beat: start_beat,
            value: start_val.clamp(0.0, 1.0),
            interp: Interpolation::Linear,
        };
        let p2 = AutomationPoint {
            beat: end_beat,
            value: end_val.clamp(0.0, 1.0),
            interp: Interpolation::Linear,
        };

        self.curve
            .points
            .retain(|p| p.beat < start_beat || p.beat > end_beat);
        self.curve.points.push(p1);
        self.curve.points.push(p2);
        self.curve
            .points
            .sort_by(|a, b| a.beat.partial_cmp(&b.beat).unwrap());
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_curve_segment(
        &mut self,
        mut start_beat: f64,
        start_val: f32,
        mut mid_beat: f64,
        mid_val: f32,
        mut end_beat: f64,
        end_val: f32,
        snap_grid: Option<f64>,
    ) {
        if let Some(snap) = snap_grid {
            let s = snap.max(0.001);
            start_beat = (start_beat / s).round() * s;
            mid_beat = (mid_beat / s).round() * s;
            end_beat = (end_beat / s).round() * s;
        }
        let p1 = AutomationPoint {
            beat: start_beat,
            value: start_val.clamp(0.0, 1.0),
            interp: Interpolation::Smooth,
        };
        let p2 = AutomationPoint {
            beat: mid_beat,
            value: mid_val.clamp(0.0, 1.0),
            interp: Interpolation::Smooth,
        };
        let p3 = AutomationPoint {
            beat: end_beat,
            value: end_val.clamp(0.0, 1.0),
            interp: Interpolation::Smooth,
        };

        self.curve
            .points
            .retain(|p| p.beat < start_beat || p.beat > end_beat);
        self.curve.points.push(p1);
        self.curve.points.push(p2);
        self.curve.points.push(p3);
        self.curve
            .points
            .sort_by(|a, b| a.beat.partial_cmp(&b.beat).unwrap());
    }

    /// Freehand pencil draw mode: insert or update an individual point.
    pub fn pencil_draw_point(&mut self, mut beat: f64, val: f32, snap_grid: Option<f64>) {
        if let Some(snap) = snap_grid {
            let s = snap.max(0.001);
            beat = (beat / s).round() * s;
        }
        let pt = AutomationPoint {
            beat,
            value: val.clamp(0.0, 1.0),
            interp: Interpolation::Linear,
        };
        match self
            .curve
            .points
            .binary_search_by(|p| p.beat.partial_cmp(&beat).unwrap())
        {
            Ok(idx) => self.curve.points[idx] = pt,
            Err(idx) => self.curve.points.insert(idx, pt),
        }
    }

    /// Add a parabolic curve segment. Curvature > 0 bulges upward, < 0 downward.
    #[allow(clippy::too_many_arguments)]
    pub fn add_parabola_segment(
        &mut self,
        mut start_beat: f64,
        start_val: f32,
        mut end_beat: f64,
        end_val: f32,
        curvature: f32,
        steps: usize,
        snap_grid: Option<f64>,
    ) {
        if let Some(snap) = snap_grid {
            let s = snap.max(0.001);
            start_beat = (start_beat / s).round() * s;
            end_beat = (end_beat / s).round() * s;
        }
        if start_beat >= end_beat {
            return;
        }
        let steps = steps.clamp(4, 64);
        self.curve
            .points
            .retain(|p| p.beat < start_beat || p.beat > end_beat);

        for step in 0..=steps {
            let t = step as f64 / steps as f64;
            let beat = start_beat + t * (end_beat - start_beat);
            let linear = start_val as f64 + t * (end_val as f64 - start_val as f64);
            let arch = 4.0 * curvature as f64 * t * (1.0 - t);
            let val = (linear + arch).clamp(0.0, 1.0) as f32;
            self.curve.points.push(AutomationPoint {
                beat,
                value: val,
                interp: Interpolation::Linear,
            });
        }
        self.curve
            .points
            .sort_by(|a, b| a.beat.partial_cmp(&b.beat).unwrap());
    }

    /// Add an S-curve (cubic hermite smoothstep) segment between two points.
    #[allow(clippy::too_many_arguments)]
    pub fn add_s_curve_segment(
        &mut self,
        mut start_beat: f64,
        start_val: f32,
        mut end_beat: f64,
        end_val: f32,
        steps: usize,
        snap_grid: Option<f64>,
    ) {
        if let Some(snap) = snap_grid {
            let s = snap.max(0.001);
            start_beat = (start_beat / s).round() * s;
            end_beat = (end_beat / s).round() * s;
        }
        if start_beat >= end_beat {
            return;
        }
        let steps = steps.clamp(4, 64);
        self.curve
            .points
            .retain(|p| p.beat < start_beat || p.beat > end_beat);

        for step in 0..=steps {
            let t = step as f64 / steps as f64;
            let beat = start_beat + t * (end_beat - start_beat);
            let s = t * t * (3.0 - 2.0 * t);
            let val =
                (start_val as f64 + s * (end_val as f64 - start_val as f64)).clamp(0.0, 1.0) as f32;
            self.curve.points.push(AutomationPoint {
                beat,
                value: val,
                interp: Interpolation::Smooth,
            });
        }
        self.curve
            .points
            .sort_by(|a, b| a.beat.partial_cmp(&b.beat).unwrap());
    }

    /// Thin dense automation curve points using the Ramer-Douglas-Peucker algorithm.
    pub fn thin_ramer_douglas_peucker(&mut self, epsilon: f32) {
        if self.curve.points.len() <= 2 {
            return;
        }
        let mut thinned = Vec::with_capacity(self.curve.points.len());
        rdp_recursive(&self.curve.points, epsilon.max(1e-5), &mut thinned);
        thinned.sort_by(|a, b| a.beat.partial_cmp(&b.beat).unwrap());
        thinned.dedup_by(|a, b| (a.beat - b.beat).abs() < 1e-6);
        self.curve.points = thinned;
    }
}

fn perpendicular_distance(
    p: &AutomationPoint,
    line_start: &AutomationPoint,
    line_end: &AutomationPoint,
) -> f32 {
    let dx = (line_end.beat - line_start.beat) as f32;
    let dy = line_end.value - line_start.value;
    let mag = (dx * dx + dy * dy).sqrt();
    if mag < 1e-6 {
        let px = (p.beat - line_start.beat) as f32;
        let py = p.value - line_start.value;
        return (px * px + py * py).sqrt();
    }
    let num = ((line_end.beat - line_start.beat) as f32 * (line_start.value - p.value)
        - (line_start.beat - p.beat) as f32 * (line_end.value - line_start.value))
        .abs();
    num / mag
}

#[allow(clippy::needless_range_loop)]
fn rdp_recursive(points: &[AutomationPoint], epsilon: f32, out: &mut Vec<AutomationPoint>) {
    if points.len() <= 2 {
        if let Some(&first) = points.first() {
            if out.is_empty() || (out.last().unwrap().beat - first.beat).abs() > 1e-6 {
                out.push(first);
            }
        }
        if let Some(&last) = points.last() {
            if points.len() > 1 {
                out.push(last);
            }
        }
        return;
    }

    let first = &points[0];
    let last = &points[points.len() - 1];
    let mut max_dist = 0.0f32;
    let mut index = 0;

    for i in 1..points.len() - 1 {
        let dist = perpendicular_distance(&points[i], first, last);
        if dist > max_dist {
            max_dist = dist;
            index = i;
        }
    }

    if max_dist > epsilon {
        rdp_recursive(&points[..=index], epsilon, out);
        rdp_recursive(&points[index..], epsilon, out);
    } else {
        if out.is_empty() || (out.last().unwrap().beat - first.beat).abs() > 1e-6 {
            out.push(*first);
        }
        out.push(*last);
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct AutomationTimeline {
    pub lanes: HashMap<String, AutomationLane>,
}

impl AutomationTimeline {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_lane(&mut self, lane: AutomationLane) {
        self.lanes.insert(lane.param_id.clone(), lane);
    }

    pub fn copy_lane(&self, param_id: &str) -> Option<AutomationLane> {
        self.lanes.get(param_id).cloned()
    }

    pub fn paste_lane(&mut self, target_param_id: &str, lane: &AutomationLane) {
        let mut pasted = lane.clone();
        pasted.param_id = target_param_id.to_string();
        self.lanes.insert(target_param_id.to_string(), pasted);
    }

    pub fn evaluate(&self, param_id: &str, beat: f64) -> Option<f32> {
        self.lanes
            .get(param_id)
            .map(|lane| lane.curve.evaluate_at_beat(beat))
    }

    /// Evaluates all automation lanes at the specified beat position and updates registered parameters.
    ///
    /// # Examples
    ///
    /// ```
    /// use summoner_sequencer::automation_timeline::{AutomationTimeline, AutomationLane, AutomationCurve, AutomationPoint, Interpolation};
    /// use summoner_sequencer::automation::AutomationRegistry;
    ///
    /// let registry = AutomationRegistry::new();
    /// let curve = AutomationCurve::new(vec![
    ///     AutomationPoint { beat: 0.0, value: 0.0, interp: Interpolation::Linear },
    ///     AutomationPoint { beat: 4.0, value: 1.0, interp: Interpolation::Linear },
    /// ]);
    /// let mut timeline = AutomationTimeline::new();
    /// timeline.add_lane(AutomationLane { param_id: "cutoff".to_string(), curve });
    /// timeline.apply_beat(&registry, 2.0);
    /// ```
    pub fn apply_beat(&self, registry: &AutomationRegistry, beat: f64) {
        for (param_id, lane) in &self.lanes {
            if let Some(param) = registry.get_param(param_id) {
                let val = lane.curve.evaluate_at_beat(beat);
                param.set(val);
            }
        }
    }

    pub fn record_beat(&mut self, registry: &mut AutomationRegistry, beat: f64) {
        use crate::automation::AutomationMode;
        if registry.mode() == AutomationMode::Read && !registry.is_recording_all() {
            return;
        }
        let dirty = registry.snapshot_dirty_params(0);
        for (param_id, value) in dirty {
            let should_record = match registry.mode() {
                AutomationMode::Write => true,
                AutomationMode::Latch => true,
                AutomationMode::Touch => registry.is_param_touched(&param_id),
                AutomationMode::Read => registry.is_recording_all(),
            };
            if !should_record {
                continue;
            }

            let lane = self
                .lanes
                .entry(param_id.clone())
                .or_insert_with(|| AutomationLane {
                    param_id: param_id.clone(),
                    curve: AutomationCurve { points: Vec::new() },
                });

            let point = AutomationPoint {
                beat,
                value,
                interp: Interpolation::Linear,
            };

            match lane
                .curve
                .points
                .binary_search_by(|p| p.beat.partial_cmp(&beat).unwrap())
            {
                Ok(idx) => lane.curve.points[idx] = point,
                Err(idx) => lane.curve.points.insert(idx, point),
            }
        }
    }

    /// Thin all automation lanes using Ramer-Douglas-Peucker reduction.
    pub fn thin_all_lanes(&mut self, epsilon: f32) {
        for lane in self.lanes.values_mut() {
            lane.thin_ramer_douglas_peucker(epsilon);
        }
    }

    pub fn to_configs(
        &self,
        track_id: u64,
        sample_rate: u32,
        bpm: f64,
    ) -> Vec<summoner_project::schema::AutomationLaneConfig> {
        let sec_per_beat = 60.0 / bpm.max(1.0);
        self.lanes
            .values()
            .map(|lane| {
                let events = lane
                    .curve
                    .points
                    .iter()
                    .map(|p| {
                        let frame = (p.beat * sec_per_beat * sample_rate as f64).round() as u64;
                        let (curve, bezier) = match p.interp {
                            Interpolation::Linear => {
                                (summoner_project::schema::AutomationCurve::Linear, None)
                            }
                            Interpolation::Exponential => {
                                (summoner_project::schema::AutomationCurve::Exponential, None)
                            }
                            Interpolation::Logarithmic => {
                                (summoner_project::schema::AutomationCurve::Logarithmic, None)
                            }
                            Interpolation::Step => {
                                (summoner_project::schema::AutomationCurve::Hold, None)
                            }
                            Interpolation::Smooth => {
                                (summoner_project::schema::AutomationCurve::Smooth, None)
                            }
                            Interpolation::Bezier(c1, c2) => (
                                summoner_project::schema::AutomationCurve::Bezier,
                                Some([c1, c2]),
                            ),
                        };
                        summoner_project::schema::AutomationEventConfig {
                            frame,
                            beat: Some(p.beat),
                            value: p.value,
                            curve,
                            tension: None,
                            bezier,
                        }
                    })
                    .collect();

                let (node_idx, clean_param) =
                    summoner_project::schema::AutomationLaneConfig::parse_node_param_prefix(
                        &lane.param_id,
                    );
                summoner_project::schema::AutomationLaneConfig {
                    param_id: clean_param.to_string(),
                    track_id,
                    node_idx,
                    events,
                }
            })
            .collect()
    }

    pub fn from_configs(
        configs: &[summoner_project::schema::AutomationLaneConfig],
        sample_rate: u32,
        bpm: f64,
    ) -> Self {
        let mut timeline = Self::new();
        for config in configs {
            let points = config
                .events
                .iter()
                .map(|evt| {
                    let beat = evt.resolved_beat(sample_rate, bpm);
                    let interp = match evt.curve {
                        summoner_project::schema::AutomationCurve::Linear => Interpolation::Linear,
                        summoner_project::schema::AutomationCurve::Exponential => {
                            Interpolation::Exponential
                        }
                        summoner_project::schema::AutomationCurve::Logarithmic => {
                            Interpolation::Logarithmic
                        }
                        summoner_project::schema::AutomationCurve::Hold => Interpolation::Step,
                        summoner_project::schema::AutomationCurve::Smooth => Interpolation::Smooth,
                        summoner_project::schema::AutomationCurve::Bezier => {
                            if let Some([c1, c2]) = evt.bezier {
                                Interpolation::Bezier(c1, c2)
                            } else {
                                Interpolation::Smooth
                            }
                        }
                    };
                    AutomationPoint {
                        beat,
                        value: evt.value,
                        interp,
                    }
                })
                .collect();

            let param_id = match config.resolved_target() {
                (Some(idx), clean) => format!("node.{}.{}", idx, clean),
                (None, clean) => clean.to_string(),
            };
            timeline.add_lane(AutomationLane {
                param_id,
                curve: AutomationCurve::new(points),
            });
        }
        timeline
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_automation_timeline_evaluate_and_apply() {
        let registry = AutomationRegistry::new();
        let curve = AutomationCurve::new(vec![
            AutomationPoint {
                beat: 0.0,
                value: 0.0,
                interp: Interpolation::Linear,
            },
            AutomationPoint {
                beat: 4.0,
                value: 1.0,
                interp: Interpolation::Linear,
            },
        ]);
        let mut timeline = AutomationTimeline::new();
        timeline.add_lane(AutomationLane {
            param_id: "cutoff".to_string(),
            curve,
        });

        let val_mid = timeline.evaluate("cutoff", 2.0).unwrap();
        assert!((val_mid - 0.5).abs() < 1e-4);

        timeline.apply_beat(&registry, 2.0);
    }

    #[test]
    fn test_automation_record_all() {
        let mut registry = AutomationRegistry::new();
        let param = registry.register_param("cutoff", 0.0);

        let mut timeline = AutomationTimeline::new();

        registry.start_record_all();

        // Simulating parameter sweeping 0 -> 1 over 100 frames (let's say 4 beats)
        for i in 0..=100 {
            let beat = (i as f64 / 100.0) * 4.0;
            let value = i as f32 / 100.0;
            param.set(value);
            timeline.record_beat(&mut registry, beat);
        }

        registry.stop_record_all();

        let val_mid = timeline.evaluate("cutoff", 2.0).unwrap();
        assert!((val_mid - 0.5).abs() < 1e-4);
    }

    #[test]
    fn test_automation_timeline_to_from_configs() {
        let curve = AutomationCurve::new(vec![
            AutomationPoint {
                beat: 0.0,
                value: 0.0,
                interp: Interpolation::Linear,
            },
            AutomationPoint {
                beat: 4.0,
                value: 1.0,
                interp: Interpolation::Linear,
            },
        ]);
        let mut timeline = AutomationTimeline::new();
        timeline.add_lane(AutomationLane {
            param_id: "cutoff".to_string(),
            curve,
        });

        let configs = timeline.to_configs(1, 44100, 120.0);
        assert_eq!(configs.len(), 1);
        assert_eq!(configs[0].events.len(), 2);

        let restored = AutomationTimeline::from_configs(&configs, 44100, 120.0);
        let val_mid = restored.evaluate("cutoff", 2.0).unwrap();
        assert!((val_mid - 0.5).abs() < 1e-3);
    }

    #[test]
    fn test_automation_toml_round_trip() {
        let curve = AutomationCurve::new(vec![
            AutomationPoint {
                beat: 0.0,
                value: 0.1,
                interp: Interpolation::Linear,
            },
            AutomationPoint {
                beat: 1.0,
                value: 0.3,
                interp: Interpolation::Linear,
            },
            AutomationPoint {
                beat: 2.0,
                value: 0.5,
                interp: Interpolation::Linear,
            },
            AutomationPoint {
                beat: 3.0,
                value: 0.7,
                interp: Interpolation::Linear,
            },
            AutomationPoint {
                beat: 4.0,
                value: 0.9,
                interp: Interpolation::Linear,
            },
        ]);
        let mut timeline = AutomationTimeline::new();
        timeline.add_lane(AutomationLane {
            param_id: "res".to_string(),
            curve,
        });

        let configs = timeline.to_configs(0, 44100, 120.0);
        let restored = AutomationTimeline::from_configs(&configs, 44100, 120.0);

        for beat in [0.0, 1.0, 2.0, 3.0, 4.0] {
            let orig = timeline.evaluate("res", beat).unwrap();
            let rest = restored.evaluate("res", beat).unwrap();
            assert!(
                (orig - rest).abs() < 1e-4,
                "Mismatch at beat {}: orig={}, rest={}",
                beat,
                orig,
                rest
            );
        }
    }

    #[test]
    fn test_automation_beat_frame_conversion_120bpm() {
        let curve = AutomationCurve::new(vec![AutomationPoint {
            beat: 1.0,
            value: 1.0,
            interp: Interpolation::Linear,
        }]);
        let mut timeline = AutomationTimeline::new();
        timeline.add_lane(AutomationLane {
            param_id: "gain".to_string(),
            curve,
        });

        let configs = timeline.to_configs(0, 44100, 120.0);
        assert_eq!(configs[0].events[0].frame, 22050);

        let restored = AutomationTimeline::from_configs(&configs, 44100, 120.0);
        let point_beat = restored.lanes.get("gain").unwrap().curve.points[0].beat;
        assert!((point_beat - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_automation_curve_shapes() {
        // Step interpolation test
        let step_curve = AutomationCurve::new(vec![
            AutomationPoint {
                beat: 0.0,
                value: 0.0,
                interp: Interpolation::Step,
            },
            AutomationPoint {
                beat: 4.0,
                value: 1.0,
                interp: Interpolation::Step,
            },
        ]);
        assert_eq!(step_curve.evaluate_at_beat(2.0), 0.0);

        // Smooth interpolation test
        let smooth_curve = AutomationCurve::new(vec![
            AutomationPoint {
                beat: 0.0,
                value: 0.0,
                interp: Interpolation::Smooth,
            },
            AutomationPoint {
                beat: 4.0,
                value: 1.0,
                interp: Interpolation::Smooth,
            },
        ]);
        let smooth_mid = smooth_curve.evaluate_at_beat(2.0); // t=0.5 => 0.5 * 0.5 * 2.0 = 0.5
        assert!((smooth_mid - 0.5).abs() < 1e-4);

        // Logarithmic interpolation test
        let log_curve = AutomationCurve::new(vec![
            AutomationPoint {
                beat: 0.0,
                value: 0.0,
                interp: Interpolation::Logarithmic,
            },
            AutomationPoint {
                beat: 4.0,
                value: 1.0,
                interp: Interpolation::Logarithmic,
            },
        ]);
        let log_mid = log_curve.evaluate_at_beat(2.0); // sqrt(0.5) approx 0.7071
        assert!((log_mid - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-3);
    }

    #[test]
    fn test_automation_lane_editing_tools() {
        let curve = AutomationCurve::new(vec![
            AutomationPoint {
                beat: 0.0,
                value: 0.2,
                interp: Interpolation::Linear,
            },
            AutomationPoint {
                beat: 2.0,
                value: 0.8,
                interp: Interpolation::Linear,
            },
        ]);
        let mut lane = AutomationLane {
            param_id: "cutoff".to_string(),
            curve,
        };

        // Scale by 0.5
        lane.scale_values(0.5);
        assert!((lane.curve.points[0].value - 0.1).abs() < 1e-5);
        assert!((lane.curve.points[1].value - 0.4).abs() < 1e-5);

        // Invert
        lane.invert_values();
        assert!((lane.curve.points[0].value - 0.9).abs() < 1e-5);
        assert!((lane.curve.points[1].value - 0.6).abs() < 1e-5);
    }

    #[test]
    fn test_automation_lane_copy_paste() {
        let curve = AutomationCurve::new(vec![AutomationPoint {
            beat: 0.0,
            value: 0.5,
            interp: Interpolation::Linear,
        }]);
        let mut timeline = AutomationTimeline::new();
        timeline.add_lane(AutomationLane {
            param_id: "res".to_string(),
            curve,
        });

        let copied = timeline.copy_lane("res").expect("Lane exists");
        timeline.paste_lane("filter_res", &copied);

        assert!(timeline.lanes.contains_key("filter_res"));
        assert_eq!(timeline.evaluate("filter_res", 0.0), Some(0.5));
    }

    #[test]
    fn test_pencil_parabola_s_curve_and_rdp_thinning() {
        let mut lane = AutomationLane {
            param_id: "freq".to_string(),
            curve: AutomationCurve::new(Vec::new()),
        };

        // 1. Pencil draw
        lane.pencil_draw_point(0.0, 0.1, None);
        lane.pencil_draw_point(1.0, 0.9, None);
        assert_eq!(lane.curve.points.len(), 2);

        // 2. Parabola
        lane.add_parabola_segment(2.0, 0.0, 6.0, 0.0, 0.8, 16, None);
        // Middle of parabola should be elevated by curvature
        let mid_val = lane.curve.evaluate_at_beat(4.0);
        assert!(
            mid_val > 0.5,
            "Parabola midpoint should be elevated: {}",
            mid_val
        );

        // 3. S-curve
        lane.add_s_curve_segment(8.0, 0.0, 12.0, 1.0, 16, None);
        let s_mid = lane.curve.evaluate_at_beat(10.0);
        assert!(
            (s_mid - 0.5).abs() < 0.05,
            "S-curve midpoint should be ~0.5: {}",
            s_mid
        );

        // 4. Ramer-Douglas-Peucker Thinning
        let dense_count = lane.curve.points.len();
        lane.thin_ramer_douglas_peucker(0.05);
        let thinned_count = lane.curve.points.len();
        assert!(
            thinned_count < dense_count,
            "RDP should thin redundant collinear points"
        );
        assert!(thinned_count >= 4, "Key shape anchors must be retained");
    }

    #[test]
    fn test_touch_latch_write_recording_modes() {
        use crate::automation::AutomationMode;
        let mut registry = AutomationRegistry::new();
        let param = registry.register_param("cutoff", 0.1);

        let mut timeline = AutomationTimeline::new();

        // Mode 1: Touch mode when NOT touching => should NOT record
        registry.set_mode(AutomationMode::Touch);
        param.set(0.5);
        timeline.record_beat(&mut registry, 1.0);
        assert!(
            !timeline.lanes.contains_key("cutoff"),
            "Untouched param should not record in Touch mode"
        );

        // Touch the param
        registry.touch_param("cutoff", true);
        param.set(0.75);
        timeline.record_beat(&mut registry, 2.0);
        assert!(
            timeline.lanes.contains_key("cutoff"),
            "Touched param should record in Touch mode"
        );
        assert_eq!(timeline.evaluate("cutoff", 2.0), Some(0.75));

        // Mode 2: Latch mode => records and latches
        registry.set_mode(AutomationMode::Latch);
        param.set(0.9);
        timeline.record_beat(&mut registry, 3.0);
        assert_eq!(timeline.evaluate("cutoff", 3.0), Some(0.9));
    }

    #[test]
    fn test_configs_roundtrip_preserves_beats_curves_and_node_prefix() {
        let mut timeline = AutomationTimeline::new();
        timeline.add_lane(AutomationLane {
            param_id: "node.1.cutoff".to_string(),
            curve: AutomationCurve::new(vec![
                AutomationPoint {
                    beat: 0.0,
                    value: 0.1,
                    interp: Interpolation::Exponential,
                },
                AutomationPoint {
                    beat: 2.5,
                    value: 0.8,
                    interp: Interpolation::Bezier(0.9, 0.3),
                },
                AutomationPoint {
                    beat: 4.0,
                    value: 0.2,
                    interp: Interpolation::Step,
                },
                AutomationPoint {
                    beat: 6.0,
                    value: 0.6,
                    interp: Interpolation::Smooth,
                },
            ]),
        });

        let configs = timeline.to_configs(1, 48000, 120.0);
        assert_eq!(configs.len(), 1);
        assert_eq!(configs[0].node_idx, Some(1));
        assert_eq!(configs[0].param_id, "cutoff");
        assert_eq!(configs[0].events[1].beat, Some(2.5));
        assert_eq!(
            configs[0].events[1].curve,
            summoner_project::schema::AutomationCurve::Bezier
        );
        assert_eq!(configs[0].events[1].bezier, Some([0.9, 0.3]));

        let restored = AutomationTimeline::from_configs(&configs, 48000, 120.0);
        let lane = restored
            .lanes
            .get("node.1.cutoff")
            .expect("node-prefixed lane restored");
        assert_eq!(lane.curve.points.len(), 4);
        assert!((lane.curve.points[1].beat - 2.5).abs() < 1e-9);
        assert_eq!(lane.curve.points[0].interp, Interpolation::Exponential);
        assert_eq!(lane.curve.points[1].interp, Interpolation::Bezier(0.9, 0.3));
        assert_eq!(lane.curve.points[2].interp, Interpolation::Step);
        assert_eq!(lane.curve.points[3].interp, Interpolation::Smooth);
    }
}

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

//! 8-Band Parametric Equalizer processor node with magnitude response curve computation.

use crate::biquad::{FilterBiquad, FilterType};
use crate::traits::SignalProcessor;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

/// Individual EQ Band Configuration.
#[derive(Debug, Clone, Copy)]
pub struct EqBand {
    pub filter_type: FilterType,
    pub freq: f32,
    pub gain_db: f32,
    pub q: f32,
    pub enabled: bool,
}

impl Default for EqBand {
    fn default() -> Self {
        Self {
            filter_type: FilterType::Peaking,
            freq: 1000.0,
            gain_db: 0.0,
            q: 1.0,
            enabled: true,
        }
    }
}

/// 8-Band Parametric Equalizer DSP node.
#[derive(Debug)]
pub struct ParametricEqNode {
    pub bands: [EqBand; 8],
    biquads: [FilterBiquad; 8],
}

impl ParametricEqNode {
    pub fn new() -> Self {
        let default_freqs = [60.0, 150.0, 400.0, 1000.0, 2500.0, 6000.0, 12000.0, 16000.0];
        let bands = [EqBand::default(); 8];
        let biquads = std::array::from_fn(|_i| FilterBiquad::new(FilterType::Peaking, 44100.0));

        let mut eq = Self { bands, biquads };
        for (i, band) in eq.bands.iter_mut().enumerate() {
            band.freq = default_freqs[i];
            if i == 0 {
                band.filter_type = FilterType::LowShelf;
            } else if i == 7 {
                band.filter_type = FilterType::HighShelf;
            }
            eq.biquads[i].filter_type = band.filter_type;
            eq.biquads[i].freq = band.freq;
            eq.biquads[i].calculate_coeffs();
        }

        eq
    }

    pub fn set_band(
        &mut self,
        idx: usize,
        filter_type: FilterType,
        freq: f32,
        gain_db: f32,
        q: f32,
        enabled: bool,
    ) {
        if idx < 8 {
            let c_freq = freq.clamp(20.0, 20000.0);
            let c_q = q.max(0.1);
            self.bands[idx] = EqBand {
                filter_type,
                freq: c_freq,
                gain_db: gain_db.clamp(-24.0, 24.0),
                q: c_q,
                enabled,
            };
            self.biquads[idx].filter_type = filter_type;
            self.biquads[idx].freq = c_freq;
            self.biquads[idx].gain_db = gain_db.clamp(-24.0, 24.0);
            self.biquads[idx].q = c_q;
            self.biquads[idx].calculate_coeffs();
        }
    }

    /// Calculate combined magnitude response in dB for a slice of frequencies at given sample rate.
    pub fn response_curve(&self, freqs: &[f32], sample_rate: u32) -> Vec<f32> {
        let sr = sample_rate as f32;
        freqs
            .iter()
            .map(|&f| {
                let mut total_db = 0.0;
                for band in &self.bands {
                    if !band.enabled || band.gain_db == 0.0 {
                        continue;
                    }
                    let ratio = f / band.freq.max(1.0);
                    match band.filter_type {
                        FilterType::Peaking => {
                            let bell = 1.0 / (1.0 + (ratio - 1.0 / ratio).powi(2) * band.q.powi(2));
                            total_db += band.gain_db * bell;
                        }
                        FilterType::LowShelf => {
                            if f < band.freq {
                                total_db += band.gain_db;
                            } else if f < band.freq * 2.0 {
                                let factor = 1.0 - (f - band.freq) / band.freq;
                                total_db += band.gain_db * factor.max(0.0);
                            }
                        }
                        FilterType::HighShelf => {
                            if f > band.freq {
                                total_db += band.gain_db;
                            } else if f > band.freq * 0.5 {
                                let factor = (f - band.freq * 0.5) / (band.freq * 0.5);
                                total_db += band.gain_db * factor.max(0.0);
                            }
                        }
                        FilterType::Notch => {
                            if (f - band.freq).abs() < band.freq * 0.1 {
                                total_db -= 24.0;
                            }
                        }
                        _ => {
                            let _ = sr;
                        }
                    }
                }
                total_db
            })
            .collect()
    }
}

impl Default for ParametricEqNode {
    fn default() -> Self {
        Self::new()
    }
}

impl SignalProcessor for ParametricEqNode {
    fn name(&self) -> &str {
        "ParametricEqNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            if id < 8 {
                let idx = id as usize;
                let g = value.clamp(-24.0, 24.0);
                self.bands[idx].gain_db = g;
                self.biquads[idx].gain_db = g;
                self.biquads[idx].calculate_coeffs();
            } else if (10..18).contains(&id) {
                let idx = (id - 10) as usize;
                let f = value.clamp(20.0, (self.biquads[idx].sample_rate * 0.49).max(20.0));
                self.bands[idx].freq = f;
                self.biquads[idx].freq = f;
                self.biquads[idx].calculate_coeffs();
            }
        }
    }

    fn process_block(
        &mut self,
        inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if inputs.is_empty() || outputs.is_empty() {
            return;
        }

        let num_samples = outputs[0].len();
        let sr = if ctx.sample_rate > 0 {
            ctx.sample_rate as f32
        } else {
            44100.0
        };

        for b in self.biquads.iter_mut() {
            if b.sample_rate != sr {
                b.sample_rate = sr;
                b.calculate_coeffs();
            }
        }

        for i in 0..num_samples {
            let mut sample_l = if !inputs[0].is_empty() && i < inputs[0].len() {
                inputs[0][i]
            } else {
                0.0
            };
            let mut sample_r = if inputs.len() > 1 && !inputs[1].is_empty() && i < inputs[1].len() {
                inputs[1][i]
            } else {
                sample_l
            };

            for (b_idx, band) in self.bands.iter().enumerate() {
                if band.enabled {
                    sample_l = self.biquads[b_idx].process_sample(sample_l);
                    sample_r = self.biquads[b_idx].process_sample_r(sample_r);
                }
            }

            if i < outputs[0].len() {
                outputs[0][i] = sample_l;
            }
            if outputs.len() > 1 && i < outputs[1].len() {
                outputs[1][i] = sample_r;
            }
            for out_ch in outputs.iter_mut().skip(2) {
                if i < out_ch.len() {
                    out_ch[i] = sample_l;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parametric_eq_response_curve() {
        let mut eq = ParametricEqNode::new();
        eq.set_band(3, FilterType::Peaking, 1000.0, 6.0, 1.0, true);

        let freqs = vec![100.0, 1000.0, 10000.0];
        let curve = eq.response_curve(&freqs, 44100);

        assert_eq!(curve.len(), 3);
        assert!(
            (curve[1] - 6.0).abs() < 0.1,
            "1000Hz response should match peak gain"
        );
    }

    #[test]
    fn test_parametric_eq_stereo_and_set_param() {
        use std::f32::consts::TAU;
        use summoner_core::node::NodeEvent;
        let ctx = ProcessContext::new(48000, 120.0, 0);
        let mut eq = ParametricEqNode::new();
        eq.handle_event(
            &NodeEvent::SetParam {
                id: 3,
                value: f32::NAN,
            },
            &ctx,
        );
        assert!((eq.bands[3].gain_db).abs() < 1e-6);
        eq.handle_event(&NodeEvent::SetParam { id: 3, value: 6.0 }, &ctx);
        let in_l: Vec<f32> = (0..1024)
            .map(|i| (TAU * 1000.0 * i as f32 / 48000.0).sin() * 0.25)
            .collect();
        let in_r = vec![0.0f32; 1024];
        let mut out_l = vec![0.0f32; 1024];
        let mut out_r = vec![0.0f32; 1024];
        eq.process_block(&[&in_l, &in_r], &mut [&mut out_l, &mut out_r], &ctx);
        assert!(out_l.iter().any(|v| v.abs() > 0.35));
        assert!(out_r.iter().all(|v| v.abs() < 1e-6));
    }
}

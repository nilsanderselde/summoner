// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! Multiband compressor DSP node splitting audio into low/mid/high bands.

use crate::compressor::CompressorNode;
use crate::filters::FilterSVF;
use crate::traits::SignalProcessor;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

/// True-stereo 3-band compressor processing Low, Mid, and High ranges with linked detectors.
#[derive(Debug)]
pub struct MultibandCompressorNode {
    pub low_mid_freq: f32,
    pub mid_high_freq: f32,
    pub low_comp: CompressorNode,
    pub mid_comp: CompressorNode,
    pub high_comp: CompressorNode,
    filter_low: FilterSVF,
    filter_mid_low: FilterSVF,
    filter_mid_high: FilterSVF,
    filter_high: FilterSVF,
    filter_low_r: FilterSVF,
    filter_mid_low_r: FilterSVF,
    filter_mid_high_r: FilterSVF,
    filter_high_r: FilterSVF,
}

impl MultibandCompressorNode {
    pub fn new() -> Self {
        let low_mid_freq = 200.0;
        let mid_high_freq = 2000.0;
        Self {
            low_mid_freq,
            mid_high_freq,
            low_comp: CompressorNode::with_params(-18.0, 3.0, 10.0, 100.0, 0.0),
            mid_comp: CompressorNode::with_params(-16.0, 2.5, 15.0, 120.0, 0.0),
            high_comp: CompressorNode::with_params(-14.0, 2.0, 5.0, 80.0, 0.0),
            filter_low: FilterSVF::new(low_mid_freq, 0.707),
            filter_mid_low: FilterSVF::new(low_mid_freq, 0.707),
            filter_mid_high: FilterSVF::new(mid_high_freq, 0.707),
            filter_high: FilterSVF::new(mid_high_freq, 0.707),
            filter_low_r: FilterSVF::new(low_mid_freq, 0.707),
            filter_mid_low_r: FilterSVF::new(low_mid_freq, 0.707),
            filter_mid_high_r: FilterSVF::new(mid_high_freq, 0.707),
            filter_high_r: FilterSVF::new(mid_high_freq, 0.707),
        }
    }

    pub fn sync_crossovers(&mut self) {
        self.filter_low.cutoff = self.low_mid_freq;
        self.filter_mid_low.cutoff = self.low_mid_freq;
        self.filter_low_r.cutoff = self.low_mid_freq;
        self.filter_mid_low_r.cutoff = self.low_mid_freq;
        self.filter_mid_high.cutoff = self.mid_high_freq;
        self.filter_high.cutoff = self.mid_high_freq;
        self.filter_mid_high_r.cutoff = self.mid_high_freq;
        self.filter_high_r.cutoff = self.mid_high_freq;
    }
}

impl Default for MultibandCompressorNode {
    fn default() -> Self {
        Self::new()
    }
}

impl SignalProcessor for MultibandCompressorNode {
    fn name(&self) -> &str {
        "MultibandCompressorNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => {
                    self.low_mid_freq = value.clamp(40.0, 1000.0);
                    self.sync_crossovers();
                }
                1 => {
                    self.mid_high_freq = value.clamp(500.0, 12000.0);
                    self.sync_crossovers();
                }
                2 => self.low_comp.threshold = value.clamp(-60.0, 0.0),
                3 => self.mid_comp.threshold = value.clamp(-60.0, 0.0),
                4 => self.high_comp.threshold = value.clamp(-60.0, 0.0),
                _ => {}
            }
        }
    }

    fn process_block(
        &mut self,
        input: &[&[Sample]],
        output: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if input.is_empty() || output.is_empty() {
            return;
        }

        let num_samples = input[0].len().min(output[0].len());
        let sr = if ctx.sample_rate > 0 {
            ctx.sample_rate
        } else {
            44100
        };

        const CHUNK: usize = 256;
        let mut low_in_l = [0.0f32; CHUNK];
        let mut mid_in_l = [0.0f32; CHUNK];
        let mut high_in_l = [0.0f32; CHUNK];
        let mut low_in_r = [0.0f32; CHUNK];
        let mut mid_in_r = [0.0f32; CHUNK];
        let mut high_in_r = [0.0f32; CHUNK];

        let mut low_out_l = [0.0f32; CHUNK];
        let mut mid_out_l = [0.0f32; CHUNK];
        let mut high_out_l = [0.0f32; CHUNK];
        let mut low_out_r = [0.0f32; CHUNK];
        let mut mid_out_r = [0.0f32; CHUNK];
        let mut high_out_r = [0.0f32; CHUNK];

        let mut offset = 0usize;
        while offset < num_samples {
            let chunk_len = (num_samples - offset).min(CHUNK);

            // Split L and R into Low, Mid, High bands using SVF crossovers
            for (i, dst_idx) in (offset..offset + chunk_len).enumerate() {
                let sample_l = input[0][dst_idx];
                let sample_r = if input.len() > 1 && dst_idx < input[1].len() {
                    input[1][dst_idx]
                } else {
                    sample_l
                };

                let (low_l, _, _) = self.filter_low.process_sample(sample_l, sr);
                let (_, _, mid_raw_l) = self.filter_mid_low.process_sample(sample_l, sr);
                let (mid_l, _, _) = self.filter_mid_high.process_sample(mid_raw_l, sr);
                let (_, _, high_l) = self.filter_high.process_sample(sample_l, sr);
                low_in_l[i] = low_l;
                mid_in_l[i] = mid_l;
                high_in_l[i] = high_l;

                let (low_r, _, _) = self.filter_low_r.process_sample(sample_r, sr);
                let (_, _, mid_raw_r) = self.filter_mid_low_r.process_sample(sample_r, sr);
                let (mid_r, _, _) = self.filter_mid_high_r.process_sample(mid_raw_r, sr);
                let (_, _, high_r) = self.filter_high_r.process_sample(sample_r, sr);
                low_in_r[i] = low_r;
                mid_in_r[i] = mid_r;
                high_in_r[i] = high_r;
            }

            // Compress each band with stereo-linked detector on stack slices
            self.low_comp.process_stereo_linked_block(
                &low_in_l[..chunk_len],
                &low_in_r[..chunk_len],
                &mut low_out_l[..chunk_len],
                &mut low_out_r[..chunk_len],
                ctx,
            );
            self.mid_comp.process_stereo_linked_block(
                &mid_in_l[..chunk_len],
                &mid_in_r[..chunk_len],
                &mut mid_out_l[..chunk_len],
                &mut mid_out_r[..chunk_len],
                ctx,
            );
            self.high_comp.process_stereo_linked_block(
                &high_in_l[..chunk_len],
                &high_in_r[..chunk_len],
                &mut high_out_l[..chunk_len],
                &mut high_out_r[..chunk_len],
                ctx,
            );

            // Sum bands back into stereo outputs
            for i in 0..chunk_len {
                let sum_l = low_out_l[i] + mid_out_l[i] + high_out_l[i];
                let sum_r = low_out_r[i] + mid_out_r[i] + high_out_r[i];
                let dst_idx = offset + i;
                output[0][dst_idx] = sum_l;
                if output.len() > 1 && dst_idx < output[1].len() {
                    output[1][dst_idx] = sum_r;
                }
                for out_ch in output.iter_mut().skip(2) {
                    if dst_idx < out_ch.len() {
                        out_ch[dst_idx] = sum_l;
                    }
                }
            }

            offset += chunk_len;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiband_compressor_processing() {
        let mut mb_comp = MultibandCompressorNode::new();
        let ctx = ProcessContext::new(44100, 120.0, 0);

        let input_sig = vec![0.8f32; 256];
        let mut out_sig = vec![0.0f32; 256];

        mb_comp.process_block(&[&input_sig[..]], &mut [&mut out_sig[..]], &ctx);

        assert!(
            out_sig.iter().all(|s| s.is_finite()),
            "Multiband output must be finite"
        );
        assert!(
            out_sig.iter().any(|s| *s != 0.0),
            "Multiband output should produce non-zero signal"
        );
    }

    #[test]
    fn test_multiband_compressor_stereo_and_set_param() {
        use summoner_core::node::NodeEvent;

        let mut mb_comp = MultibandCompressorNode::new();
        let ctx = ProcessContext::new(48000, 120.0, 0);

        // Verify NaN/Inf SetParam values are safely ignored
        let orig_low_mid = mb_comp.low_mid_freq;
        let orig_mid_high = mb_comp.mid_high_freq;
        mb_comp.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: f32::NAN,
            },
            &ctx,
        );
        mb_comp.handle_event(
            &NodeEvent::SetParam {
                id: 1,
                value: f32::INFINITY,
            },
            &ctx,
        );
        assert_eq!(mb_comp.low_mid_freq, orig_low_mid);
        assert_eq!(mb_comp.mid_high_freq, orig_mid_high);

        // Apply valid crossover and threshold params
        mb_comp.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: 320.0,
            },
            &ctx,
        );
        mb_comp.handle_event(
            &NodeEvent::SetParam {
                id: 1,
                value: 4200.0,
            },
            &ctx,
        );
        mb_comp.handle_event(
            &NodeEvent::SetParam {
                id: 2,
                value: -30.0,
            },
            &ctx,
        );
        mb_comp.handle_event(
            &NodeEvent::SetParam {
                id: 3,
                value: -18.0,
            },
            &ctx,
        );
        mb_comp.handle_event(
            &NodeEvent::SetParam {
                id: 4,
                value: -24.0,
            },
            &ctx,
        );
        assert!((mb_comp.low_mid_freq - 320.0).abs() < 1e-4);
        assert!((mb_comp.mid_high_freq - 4200.0).abs() < 1e-4);
        assert!((mb_comp.low_comp.threshold + 30.0).abs() < 1e-4);
        assert!((mb_comp.mid_comp.threshold + 18.0).abs() < 1e-4);
        assert!((mb_comp.high_comp.threshold + 24.0).abs() < 1e-4);

        // L has signal, R is silent -> R must stay silent while L outputs finite audio
        let in_l = vec![0.7f32; 512];
        let in_r = vec![0.0f32; 512];
        let mut out_l = vec![0.0f32; 512];
        let mut out_r = vec![0.0f32; 512];

        mb_comp.process_block(
            &[&in_l[..], &in_r[..]],
            &mut [&mut out_l[..], &mut out_r[..]],
            &ctx,
        );

        assert!(out_l.iter().all(|s| s.is_finite()));
        assert!(out_r.iter().all(|s| s.is_finite()));
        assert!(out_l.iter().any(|s| s.abs() > 1e-4));
        assert!(
            out_r.iter().all(|s| s.abs() < 1e-7),
            "Silent right channel must remain silent under stereo-linked multiband compression"
        );
    }
}

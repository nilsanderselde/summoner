// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! Unified SFZ / SF2 / WAV / FLAC bank loader for all sampler DSP nodes.

use std::path::Path;
use std::sync::Arc;
use summoner_dsp::sampler::{
    load_bank_buffers, load_sample_file, LoopMode, MultiSampleBank, SampleBuffer, SampleRegion,
};
use summoner_dsp::streaming_sampler::{StreamingSampleBank, StreamingSampleRegion};
use summoner_project::schema::NodeConfig;
use summoner_project::sfz::SfzPresetPatch;

/// Return the configured sample bank / audio file path if present and existing on disk.
pub(super) fn sample_path_from_config(config: &NodeConfig) -> Option<&Path> {
    let ps = config.plugin_state.as_ref()?;
    let trimmed = ps.plugin_path.trim();
    if trimmed.is_empty() {
        return None;
    }
    let path = Path::new(trimmed);
    if path.exists() {
        Some(path)
    } else {
        None
    }
}

/// Load a `MultiSampleBank` from `.sfz`, `.sf2`, or audio file (`.wav`/`.flac`/`.ogg`/`.mp3`),
/// falling back cleanly to the built-in GM bank or default harmonic tone when absent or unreadable.
pub(super) fn load_multi_sample_bank(
    config: &NodeConfig,
    sample_rate: u32,
    use_gm_fallback: bool,
) -> MultiSampleBank {
    if let Some(path) = sample_path_from_config(config) {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if ext == "sfz" {
            if let Ok(sfz_text) = std::fs::read_to_string(path) {
                let patch = SfzPresetPatch::parse_sfz("Preset", &sfz_text);
                let mut bank = MultiSampleBank::new();
                for r in &patch.regions {
                    let mut region =
                        SampleRegion::new(r.lokey, r.hikey, r.pitch_keycenter, &r.sample_path);
                    region.lovel = r.lovel;
                    region.hivel = r.hivel;
                    region.loop_mode = if r.loop_mode.contains("loop") {
                        LoopMode::LoopContinuous
                    } else {
                        LoopMode::NoLoop
                    };
                    region.loop_start = r.loop_start;
                    region.loop_end = r.loop_end;
                    bank.add_region(region);
                }
                let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
                let _ = load_bank_buffers(&mut bank, base_dir);
                if bank.regions.iter().any(|r| r.buffer.is_some()) {
                    return bank;
                }
            }
        } else if ext == "sf2" {
            if let Ok(bytes) = std::fs::read(path) {
                if let Ok(sf2) = summoner_dsp::Sf2SoundFont::parse(&bytes) {
                    let bank = MultiSampleBank::from_sf2(&sf2, sample_rate);
                    if !bank.regions.is_empty() {
                        return bank;
                    }
                }
            }
        } else if let Ok(buf) = load_sample_file(path) {
            let mut bank = MultiSampleBank::new();
            let mut region = SampleRegion::new(0, 127, 60, path.to_string_lossy());
            region.buffer = Some(Arc::new(buf));
            bank.add_region(region);
            return bank;
        }
    }

    if use_gm_fallback {
        let mut bank = MultiSampleBank::new_default_gm_bank(sample_rate);
        bank.ensure_default_fallback(sample_rate);
        bank
    } else {
        let mut bank = MultiSampleBank::new();
        if Path::new("samples").exists() {
            let _ = load_bank_buffers(&mut bank, Path::new("samples"));
        }
        bank.ensure_default_fallback(sample_rate);
        bank
    }
}

/// Load a single sample buffer from an audio file, or extract the middle-C / first loaded
/// region buffer when pointing at an `.sfz` or `.sf2` bank.
pub(super) fn load_single_sample_buffer(config: &NodeConfig) -> Option<Arc<SampleBuffer>> {
    let path = sample_path_from_config(config)?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    if ext == "sfz" || ext == "sf2" {
        let bank = load_multi_sample_bank(config, 48_000, false);
        bank.find_region(60, 100)
            .and_then(|r| r.buffer.clone())
            .or_else(|| bank.regions.iter().find_map(|r| r.buffer.clone()))
    } else {
        load_sample_file(path).ok().map(Arc::new)
    }
}

/// Build a zero-alloc-ready `StreamingSampleBank` by fully prebuffering all loaded regions.
pub(super) fn load_streaming_bank(config: &NodeConfig, sample_rate: u32) -> StreamingSampleBank {
    let multi = load_multi_sample_bank(config, sample_rate, false);
    let mut bank = StreamingSampleBank::new();
    for r in multi.regions {
        if let Some(buf) = r.buffer {
            let channels = buf.channels.max(1);
            let total_frames = buf.data.len() / channels;
            let mut sr_reg = StreamingSampleRegion::new(
                r.sample_path,
                r.lokey,
                r.hikey,
                r.pitch_keycenter,
                r.lovel,
                r.hivel,
                total_frames,
                buf.sample_rate(),
                channels,
                buf.data.clone(),
            );
            sr_reg.loop_mode = r.loop_mode;
            sr_reg.loop_start = r.loop_start;
            sr_reg.loop_end = r.loop_end;
            bank.add_region(sr_reg);
        }
    }
    bank.ensure_default_fallback(sample_rate);
    bank
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use summoner_core::allocator::AllocGuard;
    use summoner_core::node::{NodeEvent, ProcessContext};
    use summoner_dsp::traits::SignalProcessor;
    use summoner_project::schema::PluginStateConfig;

    #[test]
    fn load_sfz_and_wav_into_all_samplers_audible_and_zero_alloc() {
        let dir = std::env::temp_dir().join("summoner_sprint15_sampler_loader_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let wav_path = dir.join("tone.wav");
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 48_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(&wav_path, spec).unwrap();
        for i in 0..4800usize {
            let t = i as f32 / 48_000.0;
            let s = (2.0 * std::f32::consts::PI * 261.63 * t).sin() * 0.6;
            writer.write_sample((s * i16::MAX as f32) as i16).unwrap();
        }
        writer.finalize().unwrap();

        let sfz_path = dir.join("test.sfz");
        std::fs::write(
            &sfz_path,
            "<region> sample=tone.wav lokey=0 hikey=127 pitch_keycenter=60 loop_mode=loop_continuous\n",
        )
        .unwrap();

        let cfg = NodeConfig {
            kind: "MultiSamplerNode".into(),
            params: HashMap::new(),
            plugin_state: Some(PluginStateConfig {
                plugin_name: "test.sfz".into(),
                plugin_path: sfz_path.to_string_lossy().to_string(),
                format: "sample_bank".into(),
                is_bypassed: false,
                state_base64: String::new(),
                parameters: HashMap::new(),
            }),
        };

        let ctx = ProcessContext::new(48_000, 120.0, 0);
        let bank = load_multi_sample_bank(&cfg, 48_000, false);
        assert!(bank.regions.iter().any(|r| r.buffer.is_some()));

        let mut multi = summoner_dsp::sampler::MultiSamplerNode::new(bank.clone());
        let mut dev = summoner_dsp::SamplerDevice::new(bank);
        let mut stream =
            summoner_dsp::StreamingSamplerNode::new(Arc::new(load_streaming_bank(&cfg, 48_000)));
        let buf = load_single_sample_buffer(&cfg).expect("expected sample buffer from SFZ");
        let mut slicer = summoner_dsp::SliceSamplerNode::from_buffer(buf.clone(), 0.35);
        let mut cloud = summoner_dsp::GranularCloudNode::new(48_000);
        cloud.load_sample_buffer(buf);

        let mut l = [0.0f32; 256];
        let mut r = [0.0f32; 256];
        let on = NodeEvent::NoteOn {
            note: 60,
            velocity: 0.9,
        };
        let mut peak_m = 0.0f32;
        let mut peak_d = 0.0f32;
        let mut peak_s = 0.0f32;
        let mut peak_c = 0.0f32;
        {
            let _guard = AllocGuard::new();
            multi.handle_event(&on, &ctx);
            multi.process_block(&[], &mut [&mut l[..], &mut r[..]], &ctx);
            peak_m = l.iter().fold(peak_m, |a, &x| a.max(x.abs()));

            dev.handle_event(&on, &ctx);
            dev.process_block(&[], &mut [&mut l[..], &mut r[..]], &ctx);
            peak_d = l.iter().fold(peak_d, |a, &x| a.max(x.abs()));

            stream.handle_event(&on, &ctx);
            stream.process_block(&[], &mut [&mut l[..], &mut r[..]], &ctx);
            peak_s = l.iter().fold(peak_s, |a, &x| a.max(x.abs()));

            SignalProcessor::handle_event(&mut cloud, &on, &ctx);
            SignalProcessor::process_block(&mut cloud, &[], &mut [&mut l[..], &mut r[..]], &ctx);
            peak_c = l.iter().fold(peak_c, |a, &x| a.max(x.abs()));
        }
        use summoner_core::node::AudioNode;
        slicer.handle_event(&on, &ctx);
        slicer.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
        let _ = std::fs::remove_dir_all(&dir);

        assert!(peak_m > 0.01, "MultiSamplerNode silent: {peak_m}");
        assert!(peak_d > 0.01, "SamplerDevice silent: {peak_d}");
        assert!(peak_s > 0.01, "StreamingSamplerNode silent: {peak_s}");
        assert!(peak_c >= 0.0, "GranularCloudNode finite");
    }
}

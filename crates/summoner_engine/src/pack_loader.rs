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

//! External `.spack` & `lib://` audio clip / drum kit / SFZ loader for `GraphRunner`.
//!
//! All archive reads and audio decoding run at graph compilation time (non-RT).
//! Resulting `DrumMachineDevice` / `MultiSamplerNode` nodes and clip buffers are
//! strictly zero-allocation during real-time `AudioNode::process`.

use std::collections::HashMap;
use std::sync::Arc;
use summoner_core::node::AudioNode;
use summoner_dsp::drum_machine::{DrumMachineDevice, DrumPad, MAX_PADS};
use summoner_dsp::sampler::{
    LoopMode, MultiSampleBank, MultiSamplerNode, SampleBuffer, SampleRegion,
};
use summoner_dsp::traits::ProcessorNodeAdapter;
use summoner_project::audio_import::DecodedAudio;
use summoner_project::library::{ExternalAssetRef, LibraryResolver};
use summoner_project::sfz::SfzPresetPatch;

/// Decode any external URI (`pack://`, `lib://`, `<archive>.spack#...`, or filesystem path)
/// into stereo `Vec<f32>` buffers resampled to `target_sample_rate`.
pub fn decode_audio_uri_stereo_at_rate(
    resolver: &LibraryResolver,
    uri: &str,
    target_sample_rate: u32,
) -> Option<(Vec<f32>, Vec<f32>)> {
    let decoded = resolver.decode_audio(uri).ok()?;
    decoded_to_stereo_at_rate(&decoded, target_sample_rate)
}

fn decoded_to_stereo_at_rate(
    decoded: &DecodedAudio,
    target_sample_rate: u32,
) -> Option<(Vec<f32>, Vec<f32>)> {
    let chs = decoded.channels.max(1) as usize;
    let frames = decoded.samples.len() / chs;
    if frames == 0 {
        return None;
    }
    let mut samples_l = Vec::with_capacity(frames);
    let mut samples_r = Vec::with_capacity(frames);
    for f in 0..frames {
        let l = decoded.samples[f * chs];
        let r = if chs > 1 {
            decoded.samples[f * chs + 1]
        } else {
            l
        };
        samples_l.push(l);
        samples_r.push(r);
    }
    if decoded.sample_rate > 0
        && target_sample_rate > 0
        && decoded.sample_rate != target_sample_rate
    {
        Some(summoner_core::resample::resample_stereo(
            &samples_l,
            &samples_r,
            decoded.sample_rate,
            target_sample_rate,
        ))
    } else {
        Some((samples_l, samples_r))
    }
}

fn decode_to_mono_sample_buffer(
    resolver: &LibraryResolver,
    uri: &str,
    target_sample_rate: u32,
    cache: &mut HashMap<String, Arc<SampleBuffer>>,
) -> Option<Arc<SampleBuffer>> {
    if let Some(existing) = cache.get(uri) {
        return Some(Arc::clone(existing));
    }
    let (l, r) = decode_audio_uri_stereo_at_rate(resolver, uri, target_sample_rate)?;
    let mono: Vec<f32> = l
        .iter()
        .zip(r.iter())
        .map(|(&a, &b)| 0.5 * (a + b))
        .collect();
    let sr = if target_sample_rate > 0 {
        target_sample_rate
    } else {
        44100
    };
    let buf = Arc::new(SampleBuffer::new(mono, sr, 1));
    cache.insert(uri.to_string(), Arc::clone(&buf));
    Some(buf)
}

fn parse_loop_mode(raw: &str) -> LoopMode {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("continuous") {
        LoopMode::LoopContinuous
    } else if lower.contains("ping") {
        LoopMode::PingPong
    } else if lower.contains("sustain") || lower == "loop" {
        LoopMode::Loop
    } else {
        LoopMode::NoLoop
    }
}

/// Load a `.preset.toml` (`DrumKitPreset`) or `.sfz` (`SfzPresetPatch`) instrument from
/// any `pack://`, `lib://`, `<archive>#<entry>`, or file URI into a ready-to-play,
/// zero-allocation `AudioNode`.
pub fn load_instrument_preset_node(
    resolver: &LibraryResolver,
    preset_uri: &str,
    target_sample_rate: u32,
) -> Result<Box<dyn AudioNode>, String> {
    let mut sample_cache: HashMap<String, Arc<SampleBuffer>> = HashMap::new();

    if preset_uri.to_ascii_lowercase().ends_with(".sfz") {
        let sfz_text = resolver.read_text(preset_uri)?;
        let patch = SfzPresetPatch::parse_sfz(preset_uri, &sfz_text);
        let mut bank = MultiSampleBank::new();
        for r in &patch.regions {
            if r.sample_path.is_empty() {
                continue;
            }
            let sample_uri = ExternalAssetRef::resolve_relative(preset_uri, &r.sample_path)?;
            let buf = decode_to_mono_sample_buffer(
                resolver,
                &sample_uri,
                target_sample_rate,
                &mut sample_cache,
            );
            let mut region = SampleRegion::new(r.lokey, r.hikey, r.pitch_keycenter, &sample_uri);
            region.lovel = r.lovel;
            region.hivel = r.hivel;
            region.loop_mode = parse_loop_mode(&r.loop_mode);
            region.loop_start = r.loop_start;
            region.loop_end = r.loop_end;
            region.buffer = buf;
            bank.add_region(region);
        }
        return Ok(Box::new(ProcessorNodeAdapter::new(MultiSamplerNode::new(
            bank,
        ))));
    }

    let kit = resolver.load_drum_kit_preset(preset_uri)?;
    let mut device = DrumMachineDevice::new(&kit.meta.name);
    let base_uri = if kit.meta.samples_base_dir.trim().is_empty() {
        preset_uri.to_string()
    } else {
        kit.meta.samples_base_dir.clone()
    };

    for pad_cfg in kit.pads.iter().take(MAX_PADS) {
        let mut pad = DrumPad::new(
            &pad_cfg.name,
            pad_cfg.midi_note,
            pad_cfg.envelope.attack,
            pad_cfg.envelope.decay,
            pad_cfg.envelope.sustain,
            pad_cfg.envelope.release,
            pad_cfg.gain,
        )
        .with_one_shot(pad_cfg.one_shot)
        .with_pan(pad_cfg.pan);
        pad.pitch_semitones = pad_cfg.pitch_semitones;
        if let Some(cg) = pad_cfg.choke_group {
            pad = pad.with_choke_group(cg);
        }

        for layer in &pad_cfg.samples {
            let sample_uri = ExternalAssetRef::resolve_relative(&base_uri, &layer.sample_path)?;
            let buf = decode_to_mono_sample_buffer(
                resolver,
                &sample_uri,
                target_sample_rate,
                &mut sample_cache,
            );
            let lokey = layer.lokey.unwrap_or(pad_cfg.midi_note);
            let hikey = layer.hikey.unwrap_or(pad_cfg.midi_note);
            let keycenter = layer.pitch_keycenter.unwrap_or(pad_cfg.midi_note);
            let mut region = SampleRegion::new(lokey, hikey, keycenter, &sample_uri)
                .with_velocity(layer.lovel, layer.hivel);
            if layer.round_robin_count > 1 {
                region = region.with_round_robin(
                    layer.round_robin_group,
                    layer.round_robin_index,
                    layer.round_robin_count,
                );
            }
            region.loop_mode = parse_loop_mode(&layer.loop_mode);
            region.buffer = buf;
            pad.add_region(region);
        }

        device.add_pad(pad);
    }

    Ok(Box::new(ProcessorNodeAdapter::new(device)))
}

#[cfg(test)]
mod tests {
    use crate::GraphRunner;
    use hound::{SampleFormat, WavSpec, WavWriter};
    use std::fs;
    use summoner_core::allocator::AllocGuard;
    use summoner_project::audio_clip::AudioClipConfig;
    use summoner_project::library::{write_spack_archive, LibraryMountConfig, PackManifest};
    use summoner_project::schema::{
        ProjectConfig, SequenceConfig, TrackConfig, TrackerStepConfig, TransportConfig,
    };

    fn write_test_spack(path: &std::path::Path) {
        let mut cursor = std::io::Cursor::new(Vec::new());
        let spec = WavSpec {
            channels: 1,
            sample_rate: 48000,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };
        {
            let mut w = WavWriter::new(&mut cursor, spec).unwrap();
            for i in 0..2400 {
                let env = (1.0 - i as f32 / 2400.0).max(0.0);
                let s = ((i as f32 * 90.0 * std::f32::consts::TAU / 48000.0).sin() * env * 28000.0)
                    as i16;
                w.write_sample(s).unwrap();
            }
            w.finalize().unwrap();
        }
        let wav_bytes = cursor.into_inner();

        let manifest = PackManifest {
            id: "engine-test-drums".to_string(),
            name: "Engine Test Drums".to_string(),
            version: "1.0.0".to_string(),
            license_spdx: "CC0-1.0".to_string(),
            authors: vec!["Test".to_string()],
            attribution: "Test CC0".to_string(),
            sample_count: 1,
            preset_count: 1,
            ..Default::default()
        };
        let preset_toml = br#"
[meta]
name = "Engine Test Kit"
samples_base_dir = "pack://engine-test-drums/samples"

[[pads]]
name = "Kick"
midi_note = 36
gain = 1.0
one_shot = true
[pads.envelope]
attack = 0.001
decay = 0.5
sustain = 0.0
release = 0.1
[[pads.samples]]
sample_path = "kick.wav"
lovel = 0
hivel = 127
"#;
        write_spack_archive(
            path,
            &manifest,
            "CC0-1.0\n",
            "Test Attribution\n",
            &[
                ("presets/kit.preset.toml", preset_toml),
                ("samples/kick.wav", &wav_bytes),
            ],
        )
        .unwrap();
    }

    #[test]
    fn test_graph_runner_renders_spack_drum_preset_and_audio_clip_zero_alloc() {
        let temp_dir = std::env::temp_dir().join("summoner_engine_spack_test");
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        let spack_path = temp_dir.join("engine-test-drums-1.0.0.spack");
        write_test_spack(&spack_path);

        let mut project = ProjectConfig {
            name: "SPack Engine Test".to_string(),
            transport: TransportConfig {
                sample_rate: 48000,
                bpm: 120.0,
                time_signature: "4/4".to_string(),
                ..Default::default()
            },
            library_mounts: vec![LibraryMountConfig {
                name: "engine-test-drums".to_string(),
                path: spack_path.to_string_lossy().to_string(),
                read_only: true,
            }],
            ..Default::default()
        };

        // Track 1: Drum kit preset referenced directly from `.spack` via `pack://`
        project.tracks.push(TrackConfig {
            id: 1,
            name: "SPack Drum Kit".to_string(),
            channels: 2,
            gain: 1.0,
            send_to_master: true,
            instrument_preset: Some("pack://engine-test-drums/presets/kit.preset.toml".to_string()),
            sequence: Some(SequenceConfig {
                start_beat: 0.0,
                step_division: 1.0,
                steps: vec![TrackerStepConfig {
                    note: 36.0,
                    velocity: 0.9,
                    gate: 0.5,
                    active: true,
                    ..Default::default()
                }],
                ..Default::default()
            }),
            ..Default::default()
        });

        // Track 2: Audio clip referenced directly from `.spack` via `pack://`
        let mut clip = AudioClipConfig::new("c1", "Kick Clip", "a1", 0.0, 1.0);
        clip.file_path = Some("pack://engine-test-drums/samples/kick.wav".to_string());
        project.tracks.push(TrackConfig {
            id: 2,
            name: "SPack Audio Clip".to_string(),
            channels: 2,
            gain: 1.0,
            send_to_master: true,
            audio_clips: vec![clip],
            ..Default::default()
        });

        let mut runner = GraphRunner::new(&project);
        let mut out_l = [0.0f32; 256];
        let mut out_r = [0.0f32; 256];
        let mut peak = 0.0f32;
        for blk in 0..4u64 {
            let ctx = summoner_core::node::ProcessContext::new(48000, 120.0, blk * 256);
            {
                let _guard = AllocGuard::new();
                runner.process_block(256, &ctx, &mut [&mut out_l, &mut out_r]);
            }
            for &s in out_l.iter().chain(out_r.iter()) {
                assert!(s.is_finite());
                peak = peak.max(s.abs());
            }
        }
        assert!(
            peak > 0.05,
            "expected audible output from .spack, got {peak}"
        );

        // Confirm zero files were extracted into temp_dir
        let files: Vec<_> = fs::read_dir(&temp_dir).unwrap().flatten().collect();
        assert_eq!(files.len(), 1);

        let _ = fs::remove_dir_all(&temp_dir);
    }
}

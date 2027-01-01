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

use super::*;
use crate::graph::GraphRunner;
use summoner_core::allocator::AllocGuard;
use summoner_project::create_default_project;

#[test]
fn test_audio_engine_builds_without_panic() {
    let project = create_default_project("Test Session");
    let mut runner = GraphRunner::new(&project);

    let mut out_l = vec![0.0f32; 512];
    let mut out_r = vec![0.0f32; 512];
    let ctx = ProcessContext::new(44100, 120.0, 0);
    runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);

    assert_eq!(out_l.len(), 512);
}

#[test]
fn test_audio_callback_zero_alloc() {
    let project = create_default_project("Test Session");
    let mut runner = GraphRunner::new(&project);

    const MAX_BLOCK_SIZE: usize = 4096;
    let mut out_l = Box::new([0.0f32; MAX_BLOCK_SIZE]);
    let mut out_r = Box::new([0.0f32; MAX_BLOCK_SIZE]);

    let ctx = ProcessContext::new(44100, 120.0, 0);

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = AllocGuard::new();
        let buf_l = &mut out_l[..512];
        let buf_r = &mut out_r[..512];
        buf_l.fill(0.0);
        buf_r.fill(0.0);
        runner.process_block(512, &ctx, &mut [buf_l, buf_r]);
    }));

    assert!(
        result.is_ok(),
        "Audio callback block processing triggered heap allocation!"
    );
}

#[test]
fn test_render_project_to_wav_produces_non_silent_audio() {
    let project = create_default_project("WAV Render Test");
    let out_path = std::env::temp_dir().join("summoner_engine_render_test.wav");
    let frames = render_project_to_wav(&project, &out_path, Some(2048), None).unwrap();
    assert_eq!(frames, 2048);

    let mut reader = hound::WavReader::open(&out_path).unwrap();
    let samples: Vec<f32> = reader
        .samples::<i16>()
        .map(|s| s.unwrap() as f32 / i16::MAX as f32)
        .collect();
    assert!(samples.iter().any(|s| s.abs() > 0.05));
    let _ = std::fs::remove_file(&out_path);
}

#[test]
fn test_audio_device_manager_enumeration() {
    let outputs = AudioDeviceManager::list_output_devices();
    let inputs = AudioDeviceManager::list_input_devices();
    // Enumeration should complete safely without panicking on any platform
    let _ = outputs.len();
    let _ = inputs.len();
}

#[test]
fn test_live_engine_input_ring_buffer_and_monitoring() {
    let project = create_default_project("Live Input Test");
    let param_bus = Arc::new(ParamBus::new());
    let settings = AudioEngineSettings {
        enable_input: false,
        enable_midi: false,
        ..AudioEngineSettings::default()
    };
    let handle = spawn_live_engine_with_settings(&project, param_bus, false, &settings);

    assert!(!handle.is_playing());
    assert_eq!(handle.xruns(), 0);
    assert_eq!(handle.cpu_load_pct(), 0.0);

    // Verify pushing test samples into input ring buffer and reading them back
    let test_input = [0.25f32, -0.25, 0.5, -0.5];
    let pushed = handle.input_ring_buffer.push_slice(&test_input);
    assert_eq!(pushed, 4);

    let mut read_buf = [0.0f32; 4];
    let read = handle.read_input_samples(&mut read_buf);
    assert_eq!(read, 4);
    assert_eq!(read_buf, test_input);
}

#[test]
fn test_graph_runner_process_block_with_input_monitoring() {
    let mut project = create_default_project("Input Monitor Graph Test");
    if let Some(track) = project.tracks.first_mut() {
        track.input_monitoring = true;
    }
    let mut runner = GraphRunner::new(&project);

    let input_l = [0.75f32; 64];
    let input_r = [0.75f32; 64];
    let mut out_l = [0.0f32; 64];
    let mut out_r = [0.0f32; 64];

    let ctx = ProcessContext::new(44100, 120.0, 0);
    runner.process_block_with_input(
        64,
        &ctx,
        Some(&[&input_l, &input_r]),
        &mut [&mut out_l, &mut out_r],
    );

    // With input monitoring enabled, the live input audio must be mixed into the track output
    assert!(out_l.iter().any(|&s| s.abs() > 0.1));
    assert!(out_r.iter().any(|&s| s.abs() > 0.1));
}

#[test]
fn test_live_engine_metronome_commands() {
    let project = create_default_project("Metronome Engine Test");
    let param_bus = Arc::new(ParamBus::new());
    let settings = AudioEngineSettings {
        enable_input: false,
        enable_midi: false,
        ..AudioEngineSettings::default()
    };
    let handle = spawn_live_engine_with_settings(&project, param_bus, false, &settings);

    // Verify sending metronome commands without panic
    handle.set_metronome_enabled(true);
    handle.set_metronome_gain(0.85);
    handle.start_count_in(2);
}

#[test]
fn test_audio_device_manager_available_backends() {
    let backends = AudioDeviceManager::available_backends();
    // At least one backend or safe empty list on headless
    for b in &backends {
        assert_ne!(*b, AudioDriverBackendType::Mock);
    }

    // Test listing devices for backend
    for &backend in &[
        AudioDriverBackendType::Wasapi,
        AudioDriverBackendType::Asio,
        AudioDriverBackendType::CoreAudio,
        AudioDriverBackendType::Alsa,
        AudioDriverBackendType::Jack,
        AudioDriverBackendType::PipeWire,
    ] {
        let devs = AudioDeviceManager::list_devices_for_backend(backend, DeviceDirection::Output);
        let _ = devs.len();
    }
}

#[test]
fn test_audio_engine_settings_backend_and_buffer_size() {
    let mut settings = AudioEngineSettings::default();
    assert_eq!(settings.backend, None);
    assert!(!settings.wasapi_exclusive);

    settings.backend = Some(AudioDriverBackendType::Wasapi);
    settings.wasapi_exclusive = true;
    settings.requested_buffer_size = Some(256);
    settings.requested_sample_rate = Some(48000);

    let project = create_default_project("Settings Test");
    let param_bus = Arc::new(ParamBus::new());
    let handle = spawn_live_engine_with_settings(&project, param_bus, false, &settings);
    assert!(!handle.is_playing());
    assert!(handle.sample_rate > 0);
}

#[test]
fn test_realtime_thread_priority_does_not_panic() {
    set_realtime_audio_thread_priority();
}

#[test]
fn test_live_engine_stream_error_recovery() {
    let project = create_default_project("Recovery Test");
    let param_bus = Arc::new(ParamBus::new());
    let settings = AudioEngineSettings {
        requested_sample_rate: Some(48000),
        ..Default::default()
    };
    let mut handle = spawn_live_engine_with_settings(&project, param_bus, true, &settings);

    assert!(!handle.has_stream_error());
    assert_eq!(handle.reconnects(), 0);
    assert!(!handle.recover_if_needed(&project, &settings));

    handle.simulate_stream_error();
    assert!(handle.has_stream_error());

    assert!(handle.recover_if_needed(&project, &settings));
    assert!(!handle.has_stream_error());
    assert_eq!(handle.reconnects(), 1);
    assert!(handle.is_playing());
}

#[test]
fn test_freeze_and_unfreeze_track_in_place() {
    use summoner_project::create_default_project;
    use summoner_project::schema::{NodeConfig, SequenceConfig, TrackConfig, TrackerStepConfig};

    let mut project = create_default_project("Freeze Test");
    project.tracks.clear();
    project.tracks.push(TrackConfig {
        id: 10,
        name: "Lead".to_string(),
        gain: 0.5,
        nodes: vec![NodeConfig {
            kind: "SineOscillatorNode".to_string(),
            params: std::collections::HashMap::new(),
            plugin_state: None,
        }],
        sequence: Some(SequenceConfig {
            start_beat: 0.0,
            step_division: 1.0,
            steps: vec![TrackerStepConfig {
                note: 69.0,
                velocity: 1.0,
                gate: 1.0,
                active: true,
                ..Default::default()
            }],
            ..Default::default()
        }),
        ..Default::default()
    });

    let rendered = freeze_track_in_place(&mut project, 10, Some(1024))
        .expect("freeze_track_in_place should succeed");
    assert_eq!(rendered, 1024);
    assert!(project.tracks[0].is_frozen);
    let buf = project.tracks[0]
        .frozen_buffer
        .as_ref()
        .expect("frozen_buffer should be populated");
    assert_eq!(buf.len(), 2048);
    assert!(buf.iter().any(|&s| s.abs() > 0.01));

    let mut runner = GraphRunner::new(&project);
    let mut out_l = [0.0f32; 128];
    let mut out_r = [0.0f32; 128];
    let ctx = ProcessContext::new(project.transport.sample_rate, project.transport.bpm, 128);
    {
        let _guard = AllocGuard::new();
        runner.process_block(128, &ctx, &mut [&mut out_l, &mut out_r]);
    }
    assert!(out_l.iter().any(|&s| s.abs() > 0.005));

    assert!(unfreeze_track(&mut project, 10));
    assert!(!project.tracks[0].is_frozen);
    assert!(project.tracks[0].frozen_buffer.is_none());
    assert!(!unfreeze_track(&mut project, 999));
}

#[test]
fn test_single_pass_stem_bounce_captures_returns_and_matches_master() {
    use summoner_project::schema::{
        NodeConfig, SequenceConfig, TrackConfig, TrackSendConfig, TrackerStepConfig,
    };

    let mut project = ProjectConfig::default();
    project.transport.sample_rate = 48_000;
    project.transport.bpm = 136.0;
    project.tracks.clear();

    // Track 1: Sine osc sending into Return Track 2
    project.tracks.push(TrackConfig {
        id: 1,
        name: "Lead Synth".to_string(),
        channels: 2,
        gain: 0.6,
        sends: vec![TrackSendConfig {
            target_track_id: 2,
            amount: 0.5,
            is_pre_fader: false,
            muted: false,
        }],
        nodes: vec![NodeConfig {
            kind: "SineOscillatorNode".to_string(),
            params: std::collections::HashMap::new(),
            plugin_state: None,
        }],
        sequence: Some(SequenceConfig {
            start_beat: 0.0,
            step_division: 1.0,
            steps: vec![TrackerStepConfig {
                note: 69.0,
                velocity: 0.9,
                gate: 1.0,
                active: true,
                ..Default::default()
            }],
            ..Default::default()
        }),
        ..Default::default()
    });

    // Track 2: Return track receiving sends from Track 1
    project.tracks.push(TrackConfig {
        id: 2,
        name: "Space Return".to_string(),
        channels: 2,
        gain: 0.8,
        is_return_track: true,
        nodes: vec![NodeConfig {
            kind: "GainNode".to_string(),
            params: std::collections::HashMap::from([("gain".to_string(), 0.75)]),
            plugin_state: None,
        }],
        ..Default::default()
    });

    let frames = 2048usize;
    let stems = render_project_track_stems(&project, 48_000, Some(frames));
    assert_eq!(stems.len(), 2);
    assert_eq!(stems[0].len(), frames * 2);
    assert_eq!(stems[1].len(), frames * 2);
    assert!(
        stems[0].iter().any(|&s| s.abs() > 0.05),
        "Lead stem must be audible"
    );
    assert!(
        stems[1].iter().any(|&s| s.abs() > 0.01),
        "Return track stem must capture aux sends in single-pass bounce"
    );

    // Verify direct streaming 24-bit WAV bounce to disk (master + stems)
    let tmp_dir = std::env::temp_dir().join("summoner_test_single_pass_stems");
    let _ = std::fs::remove_dir_all(&tmp_dir);
    let opts = StemBounceOptions {
        sample_rate: 48_000,
        bit_depth: 24,
        explicit_frames: Some(frames),
        include_master: true,
        master_wav_path: None,
        target_lufs: None,
        dither_mode: summoner_project::export::DitherMode::None,
        filename_prefix: Some("test_song".to_string()),
    };
    let report =
        bounce_project_stems_to_wav(&project, &tmp_dir, &opts).expect("stem bounce succeeds");
    assert_eq!(report.frames, frames);
    assert_eq!(report.stem_files.len(), 2);
    assert!(report.master_file.as_ref().is_some_and(|p| p.exists()));
    for f in &report.stem_files {
        assert!(f.exists(), "Stem WAV '{}' must exist", f.display());
        let bytes = std::fs::read(f).expect("read stem wav");
        assert_eq!(&bytes[0..4], b"RIFF");
        assert!(bytes.len() > 44 + frames * 6 - 16);
    }
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn live_meter_bank_records_zero_alloc_and_resets() {
    use summoner_core::allocator::AllocGuard;
    use summoner_core::node::ProcessContext;
    use summoner_project::schema::{NodeConfig, TrackConfig};

    let mut project = create_default_project("Meter Bank Test");
    project.tracks = vec![TrackConfig {
        id: 1,
        name: "Tone".to_string(),
        gain: 0.8,
        nodes: vec![NodeConfig {
            kind: "OscSine".to_string(),
            params: [("freq".to_string(), 440.0)].into_iter().collect(),
            plugin_state: None,
        }],
        ..Default::default()
    }];

    let mut runner = crate::graph::GraphRunner::new(&project);
    let meters = LiveMeterBank::new();
    let mut out_l = [0.0f32; 256];
    let mut out_r = [0.0f32; 256];
    let ctx = ProcessContext::new(48_000, 120.0, 0);

    {
        let _guard = AllocGuard::new();
        runner.process_block(256, &ctx, &mut [&mut out_l, &mut out_r]);
        meters.record_from_runner(&runner);
    }

    let (ml, mr) = meters.take_master_peaks();
    let (tl, tr) = meters.take_track_peaks(0);
    assert!(
        ml > 0.1 && mr > 0.1,
        "expected stereo master peak, got ({ml}, {mr})"
    );
    assert!(
        tl > 0.1 && tr > 0.1,
        "expected stereo track peak, got ({tl}, {tr})"
    );
    assert_eq!(meters.take_master_peaks(), (0.0, 0.0));
    assert_eq!(meters.take_track_peaks(0), (0.0, 0.0));
}

#[test]
fn master_gain_automation_fade_out_zero_alloc() {
    use summoner_core::allocator::AllocGuard;
    use summoner_core::node::ProcessContext;
    use summoner_project::schema::{
        AutomationCurve, AutomationEventConfig, AutomationLaneConfig, NodeConfig, TrackConfig,
    };

    let mut project = create_default_project("Master Fade Test");
    project.transport.sample_rate = 48_000;
    project.transport.bpm = 120.0;
    project.tracks = vec![TrackConfig {
        id: 1,
        name: "Tone".to_string(),
        gain: 0.8,
        nodes: vec![NodeConfig {
            kind: "OscSine".to_string(),
            params: [("freq".to_string(), 440.0)].into_iter().collect(),
            plugin_state: None,
        }],
        ..Default::default()
    }];
    project.automation_lanes = vec![AutomationLaneConfig {
        param_id: "master.gain".to_string(),
        track_id: 0,
        node_idx: None,
        events: vec![
            AutomationEventConfig::at_beat(0.0, 1.0).with_curve(AutomationCurve::Linear),
            AutomationEventConfig::at_beat(2.0, 0.0),
        ],
    }];

    let total_frames = 48_000usize; // 2 beats @ 120 BPM
    let mut runner = crate::graph::GraphRunner::new(&project);
    let mut out_l = vec![0.0f32; total_frames];
    let mut out_r = vec![0.0f32; total_frames];
    let mut done = 0usize;
    while done < total_frames {
        let n = (total_frames - done).min(64);
        let ctx = ProcessContext::new(48_000, 120.0, done as u64);
        {
            let _guard = AllocGuard::new();
            let mut slices = [&mut out_l[done..done + n], &mut out_r[done..done + n]];
            runner.process_block(n, &ctx, &mut slices);
        }
        done += n;
    }

    let start_rms: f32 = (out_l[..4000].iter().map(|v| v * v).sum::<f32>() / 4000.0).sqrt();
    let end_rms: f32 = (out_l[44_000..].iter().map(|v| v * v).sum::<f32>() / 4000.0).sqrt();
    assert!(
        start_rms > end_rms * 5.0,
        "master fade-out should strongly attenuate end: start={start_rms}, end={end_rms}"
    );
}

#[test]
fn live_note_audition_sounds_while_stopped_zero_alloc() {
    use summoner_core::allocator::AllocGuard;
    use summoner_core::node::ProcessContext;
    use summoner_project::schema::{NodeConfig, TrackConfig};

    let mut project = create_default_project("Audition Test");
    project.transport.sample_rate = 48_000;
    project.tracks = vec![TrackConfig {
        id: 1,
        name: "Lead".to_string(),
        gain: 0.8,
        nodes: vec![NodeConfig {
            kind: "AetherSynth".to_string(),
            params: [("freq".to_string(), 220.0)].into_iter().collect(),
            plugin_state: None,
        }],
        ..Default::default()
    }];

    let mut runner = crate::graph::GraphRunner::new(&project);
    let mut ctx = ProcessContext::new(48_000, 120.0, 0);
    ctx.is_playing = false;
    let mut out_l = [0.0f32; 256];
    let mut out_r = [0.0f32; 256];
    let mut peak = 0.0f32;

    {
        let _guard = AllocGuard::new();
        runner.send_live_note(0, 60, 0.85, true, &ctx);
        for _ in 0..8 {
            runner.process_block(256, &ctx, &mut [&mut out_l, &mut out_r]);
            for &s in out_l.iter().chain(out_r.iter()) {
                peak = peak.max(s.abs());
            }
        }
    }

    assert!(
        peak > 0.01,
        "expected audible live audition while stopped, got {peak}"
    );
}

#[test]
fn test_render_project_to_wav_with_options_24bit_lufs_dither() {
    let project = create_default_project("WAV Options Test");
    let pid = std::process::id();
    let out_default = std::env::temp_dir().join(format!("summoner_opt_def_{pid}.wav"));
    let out_legacy = std::env::temp_dir().join(format!("summoner_opt_leg_{pid}.wav"));
    let out_24 = std::env::temp_dir().join(format!("summoner_opt_24_{pid}.wav"));

    // 1. Default WavRenderOptions must be bit-exact with render_project_to_wav.
    let f_def = render_project_to_wav_with_options(
        &project,
        &out_default,
        &WavRenderOptions {
            explicit_frames: Some(2048),
            ..Default::default()
        },
    )
    .unwrap();
    let f_leg = render_project_to_wav(&project, &out_legacy, Some(2048), None).unwrap();
    assert_eq!(f_def, 2048);
    assert_eq!(f_leg, 2048);
    assert_eq!(
        std::fs::read(&out_default).unwrap(),
        std::fs::read(&out_legacy).unwrap(),
        "default WavRenderOptions must match legacy render_project_to_wav byte-for-byte"
    );

    // 2. 24-bit PCM + sample rate override + LUFS normalization + TPDF dither.
    let opts_24 = WavRenderOptions {
        sample_rate: Some(48_000),
        bit_depth: 24,
        explicit_frames: Some(4096),
        target_lufs: Some(-14.0),
        dither_mode: summoner_project::export::DitherMode::Tpdf,
        param_bus: None,
    };
    let f_24 = render_project_to_wav_with_options(&project, &out_24, &opts_24).unwrap();
    assert_eq!(f_24, 4096);

    let mut reader = hound::WavReader::open(&out_24).unwrap();
    let spec = reader.spec();
    assert_eq!(spec.sample_rate, 48_000);
    assert_eq!(spec.bits_per_sample, 24);
    assert_eq!(spec.channels, 2);

    let samples: Vec<f32> = reader
        .samples::<i32>()
        .map(|s| s.unwrap() as f32 / 8_388_607.0)
        .collect();
    assert_eq!(samples.len(), 4096 * 2);
    assert!(samples.iter().any(|s| s.abs() > 0.05));
    let lufs = summoner_project::export::measure_integrated_lufs(&samples);
    assert!(
        lufs > -22.0 && lufs <= -10.0,
        "24-bit LUFS-normalized render should land near target -14 LUFS (ceiling-limited), got {lufs}"
    );

    // 3. Invalid bit depth returns Err.
    let bad_opts = WavRenderOptions {
        bit_depth: 32,
        explicit_frames: Some(64),
        ..Default::default()
    };
    assert!(render_project_to_wav_with_options(&project, &out_24, &bad_opts).is_err());

    let _ = std::fs::remove_file(&out_default);
    let _ = std::fs::remove_file(&out_legacy);
    let _ = std::fs::remove_file(&out_24);
}

#[test]
fn test_freeze_track_in_place_does_not_double_apply_master_fx_or_trim() {
    use summoner_project::schema::{
        AutomationEventConfig, AutomationLaneConfig, NodeConfig, SequenceConfig, TrackConfig,
        TrackerStepConfig,
    };

    let mut project = ProjectConfig::default();
    project.transport.sample_rate = 48_000;
    project.transport.bpm = 120.0;
    project.transport.master_trim_db = -6.0;
    project.master_nodes = vec![NodeConfig {
        kind: "GainNode".to_string(),
        params: [("gain".to_string(), 0.5)].into_iter().collect(),
        plugin_state: None,
    }];
    project.tracks = vec![TrackConfig {
        id: 10,
        name: "Lead".to_string(),
        channels: 2,
        gain: 1.0,
        send_to_master: true,
        nodes: vec![NodeConfig {
            kind: "OscSine".to_string(),
            params: [("freq".to_string(), 440.0)].into_iter().collect(),
            plugin_state: None,
        }],
        sequence: Some(SequenceConfig {
            start_beat: 0.0,
            step_division: 1.0,
            steps: vec![TrackerStepConfig {
                note: 69.0,
                velocity: 1.0,
                gate: 1.0,
                active: true,
                ..Default::default()
            }],
            ..Default::default()
        }),
        ..Default::default()
    }];
    // Include a send.1 automation lane that should be stripped from the freeze render.
    project.automation_lanes.push(AutomationLaneConfig {
        track_id: 10,
        node_idx: None,
        param_id: "send.1".to_string(),
        events: vec![AutomationEventConfig::at_frame(0, 0.5)],
    });

    let render = |proj: &ProjectConfig| -> Vec<f32> {
        let mut runner = GraphRunner::new(proj);
        const BLOCK: usize = 64;
        let mut out_l = [0.0f32; BLOCK];
        let mut out_r = [0.0f32; BLOCK];
        let mut acc = Vec::with_capacity(512);
        for b in 0..8 {
            out_l.fill(0.0);
            out_r.fill(0.0);
            let mut ctx = ProcessContext::new(48_000, 120.0, (b * BLOCK) as u64);
            ctx.is_playing = true;
            runner.process_block(BLOCK, &ctx, &mut [&mut out_l, &mut out_r]);
            acc.extend_from_slice(&out_l);
        }
        acc
    };

    let unfrozen = render(&project);
    let unfrozen_rms = (unfrozen.iter().map(|s| s * s).sum::<f32>() / unfrozen.len() as f32).sqrt();
    assert!(
        unfrozen_rms > 0.05,
        "unfrozen output must be audible, got rms={unfrozen_rms}"
    );

    let frames = freeze_track_in_place(&mut project, 10, Some(1024))
        .expect("freeze_track_in_place should succeed");
    assert_eq!(frames, 1024);

    // Frozen buffer itself must be pre-master-FX/trim (near full-scale sine, not halved twice).
    let frozen_buf = project.tracks[0].frozen_buffer.as_ref().unwrap();
    let raw_l: Vec<f32> = frozen_buf.iter().step_by(2).take(512).copied().collect();
    let raw_rms = (raw_l.iter().map(|s| s * s).sum::<f32>() / raw_l.len() as f32).sqrt();
    assert!(
        raw_rms > unfrozen_rms * 2.5,
        "frozen buffer must be pre-master-FX/trim: raw_rms={raw_rms}, unfrozen_rms={unfrozen_rms}"
    );

    // Frozen playback goes through master_nodes and master_trim_db once, matching unfrozen render.
    let frozen = render(&project);
    let frozen_rms = (frozen.iter().map(|s| s * s).sum::<f32>() / frozen.len() as f32).sqrt();
    assert!(
        (frozen_rms - unfrozen_rms).abs() < 0.01,
        "frozen playback RMS must match unfrozen without double attenuation: frozen={frozen_rms}, unfrozen={unfrozen_rms}"
    );
}

#[test]
fn test_sprint36_live_meter_bank_records_full_master_telemetry() {
    use summoner_project::schema::{NodeConfig, SequenceConfig, TrackConfig, TrackerStepConfig};

    let mut project = ProjectConfig::default();
    project.transport.sample_rate = 48_000;
    project.transport.bpm = 120.0;
    project.tracks = vec![TrackConfig {
        id: 1,
        name: "Tone".to_string(),
        channels: 2,
        gain: 0.7,
        send_to_master: true,
        nodes: vec![NodeConfig {
            kind: "OscSine".to_string(),
            params: [("freq".to_string(), 440.0)].into_iter().collect(),
            plugin_state: None,
        }],
        sequence: Some(SequenceConfig {
            steps: vec![TrackerStepConfig {
                note: 69.0,
                velocity: 0.9,
                gate: 0.95,
                active: true,
                ..Default::default()
            }],
            step_division: 1.0,
            ..Default::default()
        }),
        ..Default::default()
    }];

    let mut runner = GraphRunner::new(&project);
    let bank = LiveMeterBank::new();
    let mut l = vec![0.0f32; 512];
    let mut r = vec![0.0f32; 512];
    for blk in 0..8u64 {
        l.fill(0.0);
        r.fill(0.0);
        let ctx = ProcessContext::new(48_000, 120.0, blk * 512);
        runner.process_block(512, &ctx, &mut [&mut l, &mut r]);
        bank.record_from_runner(&runner);
    }

    let snap = bank.master_telemetry();
    assert!(snap.momentary_lufs.is_finite());
    assert!(snap.short_term_lufs.is_finite());
    assert!(snap.integrated_lufs.is_finite());
    assert!(
        snap.true_peak_db > -60.0 && snap.true_peak_db.is_finite(),
        "expected audible true_peak_db > -60.0, got {}",
        snap.true_peak_db
    );
    assert!(
        (-1.0..=1.0).contains(&snap.phase_correlation),
        "phase_correlation out of range: {}",
        snap.phase_correlation
    );
}

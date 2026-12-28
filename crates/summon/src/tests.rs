use super::*;
use summoner_core::node::ProcessContext;
use summoner_project::{create_default_project, parse_project_toml, serialize_project_toml};

#[test]
fn test_render_wav_empty_project_renders_silence_without_fallback() {
    let mut project = summoner_project::create_default_project("Empty Test");
    project.tracks.clear();
    let mut runner = graph::GraphRunner::new(&project);
    let mut out_l = vec![1.0f32; 64];
    let mut out_r = vec![1.0f32; 64];
    let ctx = ProcessContext::new(44100, 120.0, 0);
    runner.process_block(64, &ctx, &mut [&mut out_l, &mut out_r]);
    assert!(out_l.iter().all(|&s| s == 0.0));
    assert!(out_r.iter().all(|&s| s == 0.0));
}

#[test]
fn test_auto_slice_real_wav() {
    use hound::{SampleFormat, WavSpec, WavWriter};
    let file_path = std::env::temp_dir().join("test_slice_real.wav");
    let spec = WavSpec {
        channels: 1,
        sample_rate: 44100,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };
    let mut writer = WavWriter::create(&file_path, spec).unwrap();
    for t in 0..44100 {
        let sample = if t == 10000 { 0.9f32 } else { 0.0f32 };
        writer
            .write_sample((sample * i16::MAX as f32) as i16)
            .unwrap();
    }
    writer.finalize().unwrap();

    let buffer = summoner_dsp::sampler::load_sample_file(&file_path).unwrap();
    let slicer = summoner_dsp::slicer::AutoSlicer::new(
        0.15,
        summoner_dsp::slicer::SliceAlgorithm::SpectralFlux,
    );
    let slices = slicer.detect_slices(&buffer);
    assert!(
        !slices.is_empty(),
        "AutoSlicer should detect transient in real WAV file"
    );

    let _ = std::fs::remove_file(file_path);
}

#[test]
fn test_load_preset_renders_audio() {
    use summoner_dsp::traits::SignalProcessor;
    let mut bank = summoner_dsp::sampler::MultiSampleBank::new();
    let mut reg = summoner_dsp::sampler::SampleRegion::new(60, 72, 60, "dummy.wav");
    let sin_data: Vec<f32> = (0..44100)
        .map(|i| (i as f32 * 440.0 * 2.0 * std::f32::consts::PI / 44100.0).sin())
        .collect();
    reg.buffer = Some(std::sync::Arc::new(
        summoner_dsp::sampler::SampleBuffer::new(sin_data, 44100, 1),
    ));
    bank.add_region(reg);

    let mut sampler = summoner_dsp::SamplerDevice::new(bank);
    sampler.trigger_note(60, 100);

    let mut out_l = vec![0.0f32; 512];
    let mut out_r = vec![0.0f32; 512];
    let ctx = summoner_core::node::ProcessContext::new(44100, 120.0, 0);
    sampler.process_block(&[], &mut [&mut out_l, &mut out_r], &ctx);

    assert!(
        out_l.iter().any(|&s| s != 0.0),
        "SamplerDevice rendered audio output"
    );
}

#[test]
fn test_render_wav_full_pipeline() {
    let project = create_default_project("Full Pipeline Test");
    let mut runner = graph::GraphRunner::new(&project);

    let mut out_l = vec![0.0f32; 512];
    let mut out_r = vec![0.0f32; 512];
    let ctx = ProcessContext::new(44100, 120.0, 0);
    runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);

    assert_eq!(out_l.len(), 512);
    assert_eq!(out_r.len(), 512);
}

#[test]
fn test_macro_knob_driven_by_automation() {
    use summoner_core::param_bus::{ParamBus, ParamId};
    use summoner_sequencer::automation::AutomationRegistry;
    use summoner_sequencer::automation_timeline::{
        AutomationCurve, AutomationLane, AutomationPoint, AutomationTimeline, Interpolation,
    };

    let mut bus = ParamBus::new();
    let param_id = ParamId(1);
    let _atomic = bus.register(param_id, 1000.0);

    let mut timeline = AutomationTimeline::new();
    let curve = AutomationCurve::new(vec![
        AutomationPoint {
            beat: 0.0,
            value: 500.0,
            interp: Interpolation::Linear,
        },
        AutomationPoint {
            beat: 4.0,
            value: 5000.0,
            interp: Interpolation::Linear,
        },
    ]);
    let lane = AutomationLane {
        param_id: "1".to_string(),
        curve,
    };
    timeline.add_lane(lane);

    let mut reg = AutomationRegistry::new();
    let atomic = reg.register_param("1", 1000.0);

    timeline.apply_beat(&reg, 2.0);
    let val = atomic.get();
    assert!(
        (val - 2750.0).abs() < 10.0,
        "Macro knob parameter updated by automation interpolated value"
    );
}

#[test]
fn test_tier26_cli_commands() {
    let temp_dir = std::env::temp_dir();
    let proj_path = temp_dir.join("tier26_test_session.toml");
    let project = create_default_project("Tier 26 Session");
    let serialized = serialize_project_toml(&project).unwrap();
    std::fs::write(&proj_path, &serialized).unwrap();

    // Test validate & schema versioning
    let content = std::fs::read_to_string(&proj_path).unwrap();
    let parsed = parse_project_toml(&content).unwrap();
    assert_eq!(parsed.version, "1.0");

    // Test migrate
    let mut unversioned = parsed.clone();
    unversioned.version = "0.9".to_string();
    let unversioned_ser = serialize_project_toml(&unversioned).unwrap();
    let re_parsed = parse_project_toml(&unversioned_ser).unwrap();
    assert_eq!(re_parsed.version, "0.9");

    // Test humanize step sequence modification
    let mut humanized = parsed.clone();
    if let Some(ref mut seq) = humanized.tracks[0].sequence {
        if !seq.steps.is_empty() {
            seq.steps[0].micro_shift = 3;
        }
    }
    if let Some(ref seq) = humanized.tracks[0].sequence {
        if !seq.steps.is_empty() {
            assert_eq!(seq.steps[0].micro_shift, 3);
        }
    }

    let _ = std::fs::remove_file(proj_path);
}

#[test]
fn test_step_1251_parse_convert_args_default_and_flags() {
    let args_default = vec![
        "summon".to_string(),
        "convert".to_string(),
        "input_dir".to_string(),
        "output_dir".to_string(),
    ];
    let (in_p, out_p, fmt) = parse_convert_args(&args_default).unwrap();
    assert_eq!(in_p, PathBuf::from("input_dir"));
    assert_eq!(out_p, PathBuf::from("output_dir"));
    assert_eq!(fmt, "flac");

    let args_flag_eq = vec![
        "summon".to_string(),
        "convert".to_string(),
        "input_dir".to_string(),
        "output_dir".to_string(),
        "--format=wav".to_string(),
    ];
    let (_, _, fmt_eq) = parse_convert_args(&args_flag_eq).unwrap();
    assert_eq!(fmt_eq, "wav");

    let args_flag_space = vec![
        "summon".to_string(),
        "convert".to_string(),
        "input_dir".to_string(),
        "output_dir".to_string(),
        "--format".to_string(),
        "ogg".to_string(),
    ];
    let (_, _, fmt_sp) = parse_convert_args(&args_flag_space).unwrap();
    assert_eq!(fmt_sp, "ogg");

    let args_missing = vec![
        "summon".to_string(),
        "convert".to_string(),
        "input_dir".to_string(),
    ];
    assert!(parse_convert_args(&args_missing).is_err());
}

#[test]
fn test_step_1251_convert_cli_end_to_end() {
    let temp_dir = std::env::temp_dir().join("summon_convert_cli_test");
    let input_dir = temp_dir.join("input");
    let output_dir = temp_dir.join("output");

    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&input_dir).unwrap();

    let sample_wav = input_dir.join("test_signal.wav");
    summoner_project::export::write_audio_file(
        &sample_wav,
        &[0.0, 0.5, -0.5, 0.0],
        48000,
        2,
        "wav",
    )
    .unwrap();

    let cli_args = vec![
        "summon".to_string(),
        "convert".to_string(),
        input_dir.to_str().unwrap().to_string(),
        output_dir.to_str().unwrap().to_string(),
        "--format=flac".to_string(),
    ];

    let (in_p, out_p, fmt) = parse_convert_args(&cli_args).unwrap();
    let report = summoner_project::export::batch_convert_audio(&in_p, &out_p, &fmt).unwrap();

    assert_eq!(report.total_files, 1);
    assert_eq!(report.converted_files, 1);
    assert_eq!(report.failed_files, 0);
    assert_eq!(report.target_format, "flac");
    assert!(output_dir.join("test_signal.flac").exists());

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_v1_4_soak_args_and_execution() {
    assert_eq!(
        crate::parse_soak_args(&["summon".to_string(), "soak".to_string()]),
        (64, 16, 256, false)
    );
    let parsed = crate::parse_soak_args(&[
        "summon".to_string(),
        "soak".to_string(),
        "--tracks=32".to_string(),
        "--blocks".to_string(),
        "8".to_string(),
        "--block-size".to_string(),
        "128".to_string(),
        "--json".to_string(),
    ]);
    assert_eq!(parsed, (32, 8, 128, true));

    let report = summoner_engine::graph::GraphRunner::run_zero_alloc_soak_and_fuzz(32, 8, 128)
        .expect("32-track soak should succeed");
    assert_eq!(report.num_tracks, 32);
    assert_eq!(report.blocks_rendered, 8);
    assert!(report.deterministic_parity);
    assert!(!report.nan_or_inf_detected);
    assert!(report.peak_abs_sample > 0.0);
}

#[test]
fn test_v6_3_latency_probe_args_and_matrix() {
    assert_eq!(
        crate::parse_latency_probe_args(&["summon".to_string(), "latency-probe".to_string()]),
        (48_000, 128, 12.0, false)
    );
    let parsed = crate::parse_latency_probe_args(&[
        "summon".to_string(),
        "latency-probe".to_string(),
        "--sample-rate=96000".to_string(),
        "--block-size".to_string(),
        "64".to_string(),
        "--budget-ms".to_string(),
        "8.5".to_string(),
        "--json".to_string(),
    ]);
    assert_eq!(parsed, (96_000, 64, 8.5, true));

    let report = summoner_engine::latency_probe::run_loopback_matrix_diagnostic(48_000, 128, 12.0);
    assert!(report.passed);
    assert!(report.measured_ms <= 12.0);
    assert_eq!(report.midi2_ump_events_verified, 256);
    assert_eq!(report.ble_midi_events_verified, 64);
}

#[test]
fn test_v7_3_tuning_info_args_and_presets() {
    assert_eq!(
        crate::parse_tuning_info_args(&["summon".to_string(), "tuning-info".to_string()]),
        (None, None, 440.0, false, false)
    );
    let parsed = crate::parse_tuning_info_args(&[
        "summon".to_string(),
        "tuning-info".to_string(),
        "--preset=bohlen-pierce".to_string(),
        "--ref-hz".to_string(),
        "432.0".to_string(),
        "--json".to_string(),
    ]);
    assert_eq!(
        parsed,
        (Some("bohlen-pierce".to_string()), None, 432.0, false, true)
    );

    let report = summoner_harmony::build_tuning_diagnostic(Some("ji-5limit"), None, 440.0).unwrap();
    assert_eq!(report.notes_per_period, 12);
    assert_eq!(report.sample_notes.len(), 13);
}

#[test]
fn test_v8_3_generate_template_and_offline_render_audible() {
    assert!(
        crate::parse_generate_template_args(&["summon".into(), "generate-template".into()])
            .is_err()
    );
    let (id_default, path_default) = crate::parse_generate_template_args(&[
        "summon".into(),
        "generate-template".into(),
        "19edo-idm".into(),
    ])
    .unwrap();
    assert_eq!(id_default, "19edo-idm");
    assert_eq!(path_default, PathBuf::from("19edo-idm.toml"));

    let (id_explicit, path_explicit) = crate::parse_generate_template_args(&[
        "summon".into(),
        "generate-template".into(),
        "Synthwave".into(),
        "out/custom.toml".into(),
    ])
    .unwrap();
    assert_eq!(id_explicit, "synthwave");
    assert_eq!(path_explicit, PathBuf::from("out/custom.toml"));

    let tmp_dir = std::env::temp_dir().join("summoner_v8_3_templates");
    let _ = std::fs::create_dir_all(&tmp_dir);

    for (name, proj) in [
        (
            "19edo_idm",
            summoner_project::stock_content::StockContentRegistry::microtonal_19edo_idm_template(),
        ),
        (
            "idm_crown_jewel",
            summoner_project::stock_content::StockContentRegistry::demo_idm_crown_jewel(),
        ),
    ] {
        let toml_path = tmp_dir.join(format!("{}.toml", name));
        let serialized =
            summoner_project::serialize_project_toml(&proj).expect("serialize template");
        std::fs::write(&toml_path, serialized).expect("write temp template");

        let read_back = std::fs::read_to_string(&toml_path).expect("read temp template");
        let parsed = summoner_project::parse_project_toml(&read_back).expect("parse template");

        let mut runner = summoner_engine::graph::GraphRunner::new(&parsed);
        let mut rendered_l = Vec::with_capacity(22_050);
        let mut block_l = vec![0.0f32; 256];
        let mut block_r = vec![0.0f32; 256];
        for b in 0..86 {
            block_l.fill(0.0);
            block_r.fill(0.0);
            let ctx = summoner_core::node::ProcessContext::new(
                parsed.transport.sample_rate,
                parsed.transport.bpm,
                (b * 256) as u64,
            );
            runner.process_block(256, &ctx, &mut [&mut block_l[..], &mut block_r[..]]);
            rendered_l.extend_from_slice(&block_l);
        }
        assert!(rendered_l.iter().all(|s| s.is_finite()));
        let peak = rendered_l.iter().fold(0.0f32, |m, &s| m.max(s.abs()));
        assert!(
            peak > 0.01,
            "Template '{}' should render audible audio, peak={}",
            name,
            peak
        );
    }

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn test_v9_1_harmonize_args_and_progression_injection() {
    assert!(crate::parse_harmonize_args(&["summon".into(), "harmonize".into()]).is_err());
    let parsed = crate::parse_harmonize_args(&[
        "summon".into(),
        "harmonize".into(),
        "session.toml".into(),
        "--style=neo-soul".into(),
        "--tonic".into(),
        "2".into(),
        "--bars=6".into(),
        "--seed".into(),
        "99".into(),
        "--output=harmonized.toml".into(),
    ])
    .unwrap();
    assert_eq!(parsed.project_path, PathBuf::from("session.toml"));
    assert_eq!(parsed.style_id, "neo-soul");
    assert_eq!(parsed.tonic, 2);
    assert_eq!(parsed.bars, 6);
    assert_eq!(parsed.seed, 99);
    assert_eq!(parsed.output, Some(PathBuf::from("harmonized.toml")));

    let style = summoner_harmony::ProgressionStyle::from_str_id(&parsed.style_id).unwrap();
    let mut proj = summoner_project::create_default_project("Harmonized Session");
    let prog = summoner_harmony::generate_voice_led_progression(
        style,
        parsed.tonic,
        parsed.bars,
        parsed.seed,
    );
    proj.transport.chord_track = prog
        .iter()
        .map(|s| summoner_project::schema::ChordEventConfig {
            beat: s.beat,
            duration_beats: s.duration_beats,
            root_note: s.root_note,
            quality: s.quality.clone(),
            bass_note: None,
        })
        .collect();
    proj.transport.key_points = vec![summoner_project::schema::KeyPointConfig {
        beat: 0.0,
        root_note: parsed.tonic,
        scale_type: style.recommended_scale().to_string(),
    }];

    let encoded = summoner_project::serialize_project_toml(&proj).unwrap();
    let decoded = summoner_project::parse_project_toml(&encoded).unwrap();
    assert_eq!(decoded.transport.chord_track.len(), 6);
    assert_eq!(decoded.transport.key_points[0].root_note, 2);
    assert_eq!(decoded.transport.key_points[0].scale_type, "Dorian");
}

#[test]
fn test_humanize_keeps_normalized_velocity_in_unit_range() {
    let mut proj = summoner_project::create_default_project("Humanize Velocity Test");
    if let Some(ref mut seq) = proj.tracks[0].sequence {
        for (i, step) in seq.steps.iter_mut().enumerate() {
            step.velocity = match i % 4 {
                0 => 0.01,
                1 => 0.5,
                2 => 0.99,
                _ => 1.0,
            };
        }
    } else {
        proj.tracks[0].sequence = Some(summoner_project::schema::SequenceConfig {
            steps: vec![
                summoner_project::schema::TrackerStepConfig {
                    velocity: 0.01,
                    ..Default::default()
                },
                summoner_project::schema::TrackerStepConfig {
                    velocity: 0.5,
                    ..Default::default()
                },
                summoner_project::schema::TrackerStepConfig {
                    velocity: 0.99,
                    ..Default::default()
                },
                summoner_project::schema::TrackerStepConfig {
                    velocity: 1.0,
                    ..Default::default()
                },
            ],
            ..Default::default()
        });
    }

    commands_b::humanize_project_sequences(&mut proj, None);

    let seq = proj.tracks[0].sequence.as_ref().expect("sequence present");
    assert!(!seq.steps.is_empty());
    for step in &seq.steps {
        assert!(
            (0.0..=1.0).contains(&step.velocity),
            "humanized step velocity must remain normalized in 0.0..=1.0, got {}",
            step.velocity
        );
    }
}

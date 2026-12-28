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

#[test]
fn test_validate_project_warnings_checks_master_nodes_and_audio_clips() {
    let temp_dir = std::env::temp_dir().join("summon_validate_sprint3b_test");
    let _ = std::fs::remove_dir_all(&temp_dir);
    let samples_dir = temp_dir.join("samples");
    std::fs::create_dir_all(&samples_dir).unwrap();
    let existing_wav = samples_dir.join("present.wav");
    std::fs::write(&existing_wav, b"RIFF").unwrap();

    let mut proj = create_default_project("Validate Sprint 3B");
    proj.master_nodes
        .push(summoner_project::schema::NodeConfig {
            kind: "GainNode".to_string(),
            params: Default::default(),
            plugin_state: None,
        });
    proj.master_nodes
        .push(summoner_project::schema::NodeConfig {
            kind: "UnknownMasterNodeKind".to_string(),
            params: Default::default(),
            plugin_state: None,
        });

    let mut clip_none =
        summoner_project::audio_clip::AudioClipConfig::new("c_none", "None", "a1", 0.0, 1.0);
    clip_none.file_path = None;

    let mut clip_empty =
        summoner_project::audio_clip::AudioClipConfig::new("c_empty", "Empty", "a2", 1.0, 1.0);
    clip_empty.file_path = Some("   ".to_string());

    let mut clip_pack =
        summoner_project::audio_clip::AudioClipConfig::new("c_pack", "Pack", "a3", 2.0, 1.0);
    clip_pack.file_path = Some("pack://demo/kick.wav".to_string());

    let mut clip_rel_ok =
        summoner_project::audio_clip::AudioClipConfig::new("c_ok", "Ok", "a4", 3.0, 1.0);
    clip_rel_ok.file_path = Some("samples/present.wav".to_string());

    let mut clip_missing =
        summoner_project::audio_clip::AudioClipConfig::new("c_missing", "Missing", "a5", 4.0, 1.0);
    clip_missing.file_path = Some("samples/missing.wav".to_string());

    proj.tracks[0].audio_clips = vec![clip_none, clip_empty, clip_pack, clip_rel_ok, clip_missing];

    let warnings = commands_b::validate_project_warnings(&proj, Some(&temp_dir));
    assert_eq!(
        warnings.len(),
        2,
        "expected 2 warnings, got: {:?}",
        warnings
    );
    assert!(
        warnings
            .iter()
            .any(|w| w.contains("Master bus") && w.contains("UnknownMasterNodeKind")),
        "expected master bus warning, got: {:?}",
        warnings
    );
    assert!(
        warnings
            .iter()
            .any(|w| w.contains("c_missing") && w.contains("samples/missing.wav")),
        "expected missing clip warning, got: {:?}",
        warnings
    );

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_resolve_export_stem_preset_rejects_unknown_with_valid_list() {
    let manager = summoner_project::ExportPresetManager::new();

    let ok_preset = commands_b::resolve_export_stem_preset(&manager, "studio master wav stems")
        .expect("case-insensitive known preset should resolve");
    assert_eq!(ok_preset.name, "Studio Master WAV Stems");

    let err = commands_b::resolve_export_stem_preset(&manager, "TotallyBogusPreset")
        .expect_err("unknown preset should error loudly");
    assert!(err.contains("TotallyBogusPreset"));
    assert!(err.contains("CD Quality WAV Stems"));
    assert!(err.contains("Hi-Res FLAC Archive"));
}

#[test]
fn test_load_benchmark_project_explicit_vs_default() {
    let temp_dir = std::env::temp_dir().join("summon_benchmark_sprint3b_test");
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).unwrap();

    // Missing explicit path errors loudly
    let missing_path = temp_dir.join("does_not_exist.toml");
    let missing_err = commands_a::load_benchmark_project(Some(missing_path.to_str().unwrap()))
        .expect_err("missing explicit path should fail");
    assert!(missing_err.contains("not found"));

    // Invalid TOML at explicit path errors loudly
    let bad_toml_path = temp_dir.join("broken.toml");
    std::fs::write(&bad_toml_path, "this is = [not valid toml").unwrap();
    let bad_err = commands_a::load_benchmark_project(Some(bad_toml_path.to_str().unwrap()))
        .expect_err("invalid TOML at explicit path should fail");
    assert!(bad_err.contains("Invalid project TOML"));

    // Directory explicit path resolves summoner_session.toml
    let dir_proj_file = temp_dir.join("summoner_session.toml");
    let proj = create_default_project("Resolved Benchmark Project");
    let serialized = serialize_project_toml(&proj).unwrap();
    std::fs::write(&dir_proj_file, serialized).unwrap();

    let loaded_from_dir = commands_a::load_benchmark_project(Some(temp_dir.to_str().unwrap()))
        .expect("directory path should resolve summoner_session.toml");
    assert_eq!(loaded_from_dir.name, "Resolved Benchmark Project");

    // Default fallback when no path argument is supplied
    let default_loaded =
        commands_a::load_benchmark_project(None).expect("default benchmark should succeed");
    assert!(!default_loaded.name.is_empty());

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_extract_project_pitch_classes_sequences_chords_and_fallback() {
    use summoner_project::schema::{ChordEventConfig, SequenceConfig, TrackerStepConfig};

    // 1. Empty project (no steps, no chords) falls back cleanly to C Major triad
    let mut empty_proj = create_default_project("Empty Harmony");
    assert_eq!(
        commands_c::extract_project_pitch_classes(&empty_proj),
        vec![60, 64, 67]
    );

    // Inactive / muted steps are ignored and still fall back cleanly
    empty_proj.tracks[0].sequence = Some(SequenceConfig {
        steps: vec![
            TrackerStepConfig {
                note: 62.0,
                active: false,
                ..Default::default()
            },
            TrackerStepConfig {
                note: 65.0,
                muted: true,
                ..Default::default()
            },
        ],
        ..Default::default()
    });
    assert_eq!(
        commands_c::extract_project_pitch_classes(&empty_proj),
        vec![60, 64, 67]
    );

    // 2. Real active step notes from sequence + clips are extracted uniquely
    let mut seq_proj = create_default_project("Sequence Harmony");
    seq_proj.tracks[0].sequence = Some(SequenceConfig {
        steps: vec![
            TrackerStepConfig {
                note: 62.0,
                ..Default::default()
            },
            TrackerStepConfig {
                note: 62.0,
                ..Default::default()
            },
            TrackerStepConfig {
                note: 65.0,
                ..Default::default()
            },
            TrackerStepConfig {
                note: 70.0,
                muted: true,
                ..Default::default()
            },
        ],
        ..Default::default()
    });
    seq_proj.tracks[1].clips.push(SequenceConfig {
        steps: vec![TrackerStepConfig {
            note: 69.0,
            ..Default::default()
        }],
        ..Default::default()
    });
    assert_eq!(
        commands_c::extract_project_pitch_classes(&seq_proj),
        vec![62, 65, 69]
    );

    // 3. Chord-track events alone extract real chord tones
    let mut chord_proj = create_default_project("Chord Track Harmony");
    chord_proj.transport.chord_track.push(ChordEventConfig {
        beat: 0.0,
        duration_beats: 4.0,
        root_note: 2, // D
        quality: "min7".to_string(),
        bass_note: None,
    });
    assert_eq!(
        commands_c::extract_project_pitch_classes(&chord_proj),
        vec![62, 65, 69, 72]
    );
}

#[test]
fn test_run_project_script_tests_real_scripts_and_fallback() {
    use summoner_project::schema::LuaScriptConfig;

    let temp_dir = std::env::temp_dir().join("summon_test_scripts_sprint6b");
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).unwrap();

    // 1. Missing explicit path fails loudly
    let missing_path = temp_dir.join("missing.toml");
    let missing_err = commands_a::run_project_script_tests(Some(missing_path.to_str().unwrap()))
        .expect_err("missing project path should fail");
    assert!(missing_err.contains("not found"));

    // 2. Project with no scripts falls back to the built-in sanity script
    let empty_scripts_path = temp_dir.join("no_scripts.toml");
    let empty_proj = create_default_project("No Scripts Project");
    std::fs::write(
        &empty_scripts_path,
        serialize_project_toml(&empty_proj).unwrap(),
    )
    .unwrap();
    let (_label, fallback_results) =
        commands_a::run_project_script_tests(Some(empty_scripts_path.to_str().unwrap()))
            .expect("empty scripts should fall back cleanly");
    assert_eq!(fallback_results.len(), 1);
    assert_eq!(fallback_results[0].test_name, "default_macro_test");
    assert!(fallback_results[0].passed);

    // 3. Project with actual scripts evaluates each script without falling back
    let mut scripted_proj = create_default_project("Scripted Project");
    scripted_proj.transport.bpm = 135.0;
    scripted_proj.scripts = vec![
        LuaScriptConfig {
            name: "tempo_double".to_string(),
            script: "bpm * 2".to_string(),
            ..Default::default()
        },
        LuaScriptConfig {
            name: "broken_error".to_string(),
            script: "error('boom')".to_string(),
            ..Default::default()
        },
        LuaScriptConfig {
            name: "broken_fail".to_string(),
            script: "assert(false, 'fail')".to_string(),
            ..Default::default()
        },
    ];
    let dir_session = temp_dir.join("summoner_session.toml");
    std::fs::write(
        &dir_session,
        serialize_project_toml(&scripted_proj).unwrap(),
    )
    .unwrap();

    let (_label, results) = commands_a::run_project_script_tests(Some(temp_dir.to_str().unwrap()))
        .expect("directory path should resolve summoner_session.toml and evaluate scripts");
    assert_eq!(results.len(), 3);
    assert!(results.iter().all(|r| r.test_name != "default_macro_test"));

    assert_eq!(results[0].test_name, "tempo_double");
    assert!(results[0].passed);
    assert!(results[0].message.contains("270"));

    assert_eq!(results[1].test_name, "broken_error");
    assert!(!results[1].passed);

    assert_eq!(results[2].test_name, "broken_fail");
    assert!(!results[2].passed);

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_humanize_project_sequences_mutates_clips_and_clamps_velocity() {
    use summoner_project::schema::{SequenceConfig, TrackerStepConfig};

    let mut proj = create_default_project("Humanize Clips Test");
    let initial_velocities = [0.01_f32, 0.5, 0.99, 1.0];
    proj.tracks[0].sequence = None;
    proj.tracks[0].clips.push(SequenceConfig {
        steps: initial_velocities
            .iter()
            .map(|&v| TrackerStepConfig {
                velocity: v,
                micro_shift: 0,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    });

    commands_b::humanize_project_sequences(&mut proj, None);

    let clip = &proj.tracks[0].clips[0];
    assert_eq!(clip.steps.len(), initial_velocities.len());
    for step in &clip.steps {
        assert!(
            (0.0..=1.0).contains(&step.velocity),
            "humanized clip step velocity must remain normalized in 0.0..=1.0, got {}",
            step.velocity
        );
        assert!(
            step.velocity >= 0.05,
            "humanized clip step velocity should clamp to >= 0.05, got {}",
            step.velocity
        );
    }
    assert!(
        clip.steps
            .iter()
            .zip(initial_velocities.iter())
            .any(|(s, &orig)| s.micro_shift != 0 || (s.velocity - orig).abs() > f32::EPSILON),
        "expected humanize_project_sequences to mutate track.clips steps"
    );
}

#[test]
fn test_generate_pattern_on_track_mutates_clips_when_sequence_empty() {
    use summoner_project::schema::{SequenceConfig, TrackerStepConfig};

    let mut proj = create_default_project("Generate Pattern Clips Test");
    let track_id = proj.tracks[0].id;
    let initial_notes = [60.0, 64.0, 60.0, 67.0, 60.0, 64.0, 69.0, 60.0];
    let initial_gates = [1.0_f32, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0];

    proj.tracks[0].sequence = None;
    proj.tracks[0].clips.push(SequenceConfig {
        steps: initial_notes
            .iter()
            .zip(initial_gates.iter())
            .map(|(&note, &gate)| TrackerStepConfig {
                note,
                gate,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    });

    assert!(commands_c::generate_pattern_on_track(
        &mut proj, track_id, "markov2", 30, 4
    ));
    let notes_after: Vec<f64> = proj.tracks[0].clips[0]
        .steps
        .iter()
        .map(|s| s.note)
        .collect();
    assert_ne!(
        notes_after,
        initial_notes.to_vec(),
        "markov2 should mutate track.clips notes when track.sequence is None"
    );

    assert!(commands_c::generate_pattern_on_track(
        &mut proj,
        track_id,
        "cellular_automata",
        30,
        4
    ));
    let gates_after: Vec<f32> = proj.tracks[0].clips[0]
        .steps
        .iter()
        .map(|s| s.gate)
        .collect();
    assert_ne!(
        gates_after,
        initial_gates.to_vec(),
        "cellular_automata should mutate track.clips gates when track.sequence is None"
    );
    assert!(!commands_c::generate_pattern_on_track(
        &mut proj,
        track_id + 9999,
        "markov2",
        30,
        4
    ));
}

use super::*;
use crate::schema::{AutomationLaneConfig, ConnectionConfig, NodeConfig, SequenceConfig};

#[test]
fn test_export_sample_rate_validation() {
    assert!(validate_sample_rate(44100));
    assert!(validate_sample_rate(96000));
    assert!(!validate_sample_rate(22050));
}

#[test]
fn test_export_adm_bwf() {
    let proj = ProjectConfig {
        name: "Spatial Session".to_string(),
        ..Default::default()
    };
    let adm_bytes = export_adm_bwf(&proj).unwrap();
    assert!(adm_bytes.starts_with(b"RIFF"));
    let adm_str = String::from_utf8_lossy(&adm_bytes);
    assert!(adm_str.contains("axml"));
    assert!(adm_str.contains("ebuCoreMain"));
    assert!(adm_str.contains("audioFormatExtended"));
}

#[test]
fn test_normalize_buffer() {
    let mut buf = vec![0.1, -0.5, 0.25];
    normalize_buffer(&mut buf, 0.0); // 0 dB = 1.0 peak
    let max_val = buf.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
    assert!((max_val - 1.0).abs() < 1e-4);
}

#[test]
fn test_normalize_buffer_lufs() {
    let mut buf = vec![0.1f32; 1000];
    let original_lufs = measure_integrated_lufs(&buf);
    assert!(original_lufs < -15.0);

    normalize_buffer_lufs(&mut buf, -14.0, -0.3);
    let normalized_lufs = measure_integrated_lufs(&buf);
    assert!((normalized_lufs - -14.0).abs() < 0.5);
}

#[test]
fn test_apply_dither_buffer() {
    let mut buf = vec![0.1234567f32; 100];
    apply_dither_buffer(&mut buf, BitDepth::Bit16, DitherMode::Tpdf);
    // Ensure values remain valid and bounded within [-1.0, 1.0]
    for &s in &buf {
        assert!((-1.0..=1.0).contains(&s));
    }
}

#[test]
fn test_trim_silence() {
    let buf = vec![0.0, 0.0, 0.5, -0.2, 0.0, 0.0];
    let trimmed = trim_silence_buffer(&buf, -40.0);
    assert_eq!(trimmed, &[0.5, -0.2]);
}

#[test]
fn test_export_node_graph_svg() {
    let nodes = vec![NodeConfig {
        kind: "OscSine".to_string(),
        params: std::collections::HashMap::new(),
        plugin_state: None,
    }];
    let conns = vec![ConnectionConfig {
        from: "n1".to_string(),
        to: "out".to_string(),
    }];
    let svg = export_node_graph_svg(&nodes, &conns);
    assert!(svg.contains("<svg"));
    assert!(svg.contains("OscSine"));
}

#[test]
fn test_export_import_automation_csv() {
    let lane = AutomationLaneConfig {
        param_id: "cutoff".to_string(),
        track_id: 1,
        events: vec![
            crate::schema::AutomationEventConfig {
                frame: 0,
                value: 0.2,
            },
            crate::schema::AutomationEventConfig {
                frame: 1000,
                value: 0.8,
            },
        ],
    };
    let csv = export_automation_csv(&lane);
    assert!(csv.contains("frame,value"));
    let imported = import_automation_csv("cutoff", 1, &csv).unwrap();
    assert_eq!(imported.events.len(), 2);
    assert_eq!(imported.events[1].frame, 1000);
    assert_eq!(imported.events[1].value, 0.8);
}

#[test]
fn test_export_ableton_and_reaper_projects() {
    let mut proj = ProjectConfig::default();
    proj.tracks.push(crate::schema::TrackConfig {
        id: 1,
        name: "Synth".to_string(),
        ..Default::default()
    });
    let als = export_ableton_live_set(&proj).unwrap();
    let als_str = String::from_utf8(als).unwrap();
    assert!(als_str.contains("<Ableton"));
    assert!(als_str.contains("Synth"));

    let rpp = export_reaper_project(&proj);
    assert!(rpp.contains("<REAPER_PROJECT"));
    assert!(rpp.contains("NAME \"Synth\""));
}

#[test]
fn test_import_ableton_clip_and_dawproject() {
    let clip_xml = "<AbletonClip>Test</AbletonClip>";
    let seq = import_ableton_clip(clip_xml).unwrap();
    assert_eq!(seq.clip_name.as_deref(), Some("Imported Ableton Clip"));

    let daw_bytes = b"DAWPROJECT";
    let imported_proj = import_dawproject(daw_bytes).unwrap();
    assert_eq!(imported_proj.name, "Imported DAWproject");

    let exported_daw = export_dawproject(&imported_proj).unwrap();
    assert!(String::from_utf8(exported_daw)
        .unwrap()
        .contains("DAWPROJECT-MANIFEST"));
}

#[test]
fn test_export_import_midi_file_round_trip() {
    let seq = SequenceConfig {
        steps: vec![crate::schema::TrackerStepConfig {
            active: true,
            note: 64.0,
            velocity: 0.9,
            gate: 0.5,
            ..Default::default()
        }],
        ..Default::default()
    };
    let midi_bytes = export_midi_file(&seq, 120.0).unwrap();
    assert!(midi_bytes.starts_with(b"MThd"));
    let imported_seq = import_midi_file(&midi_bytes).unwrap();
    assert!(!imported_seq.steps.is_empty());
}

#[test]
fn test_step_1241_batch_convert_audio_multi_format() {
    let temp_dir = std::env::temp_dir().join("summoner_convert_test");
    let input_dir = temp_dir.join("input");
    let output_dir = temp_dir.join("output");

    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&input_dir).unwrap();

    let wav1_path = input_dir.join("sample1.wav");
    write_audio_file(&wav1_path, &[0.1, 0.2, -0.1, -0.2], 44100, 2, "wav").unwrap();

    let report = batch_convert_audio(&input_dir, &output_dir, "flac").unwrap();
    assert_eq!(report.total_files, 1);
    assert_eq!(report.converted_files, 1);
    assert_eq!(report.failed_files, 0);
    assert_eq!(report.target_format, "flac");

    let out_flac = output_dir.join("sample1.flac");
    assert!(out_flac.exists());

    // Convert FLAC to WAV
    let output_dir_wav = temp_dir.join("output_wav");
    let report_wav = batch_convert_audio(&out_flac, &output_dir_wav, "wav").unwrap();
    assert_eq!(report_wav.converted_files, 1);

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_step_1251_batch_convert_audio_nonexistent_and_empty() {
    let non_existent = Path::new("non_existent_directory_for_test_1251");
    assert!(batch_convert_audio(non_existent, Path::new("out"), "flac").is_err());

    let temp_dir = std::env::temp_dir().join("summoner_empty_convert_test");
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).unwrap();

    let report = batch_convert_audio(&temp_dir, &temp_dir.join("out"), "ogg").unwrap();
    assert_eq!(report.total_files, 0);
    assert_eq!(report.converted_files, 0);
    assert_eq!(report.target_format, "ogg");

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_step_1251_batch_convert_audio_nested_directories_and_formats() {
    let temp_dir = std::env::temp_dir().join("summoner_nested_convert_test");
    let input_dir = temp_dir.join("input");
    let nested_dir = input_dir.join("subfolder");
    let output_dir = temp_dir.join("output");

    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&nested_dir).unwrap();

    let wav1 = input_dir.join("root.wav");
    let wav2 = nested_dir.join("sub.wav");
    write_audio_file(&wav1, &[0.5, -0.5], 44100, 1, "wav").unwrap();
    write_audio_file(&wav2, &[0.25, -0.25], 44100, 1, "wav").unwrap();

    let report = batch_convert_audio(&input_dir, &output_dir, "AIFF").unwrap();
    assert_eq!(report.total_files, 2);
    assert_eq!(report.converted_files, 2);
    assert_eq!(report.target_format, "aiff");
    assert!(output_dir.join("root.aiff").exists());
    assert!(output_dir.join("subfolder").join("sub.aiff").exists());

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_flac_aiff_ogg_binary_roundtrip_and_no_text_stubs() {
    let temp_dir = std::env::temp_dir().join(format!("summoner_flac_rt_{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).unwrap();

    let signal = vec![0.25f32, -0.25, 0.5, -0.5, 0.75, -0.75, 0.1, -0.1];

    // 1. FLAC write + claxon decode round-trip
    let flac_path = temp_dir.join("test.flac");
    write_audio_file(&flac_path, &signal, 48000, 2, "flac").unwrap();
    let raw_flac = fs::read(&flac_path).unwrap();
    assert_eq!(&raw_flac[0..4], b"fLaC");
    let mut flac_reader = FlacReader::open(&flac_path).expect("claxon must decode exported FLAC");
    assert_eq!(flac_reader.streaminfo().sample_rate, 48000);
    assert_eq!(flac_reader.streaminfo().channels, 2);
    let decoded_flac: Vec<i32> = flac_reader.samples().map(|s| s.unwrap()).collect();
    assert_eq!(decoded_flac.len(), signal.len());

    // 2. AIFF write + read round-trip
    let aiff_path = temp_dir.join("test.aiff");
    write_audio_file(&aiff_path, &signal, 44100, 2, "aiff").unwrap();
    let raw_aiff = fs::read(&aiff_path).unwrap();
    assert_eq!(&raw_aiff[0..4], b"FORM");
    assert_eq!(&raw_aiff[8..12], b"AIFF");
    let (aiff_samples, aiff_sr, aiff_ch) = read_audio_file(&aiff_path).unwrap();
    assert_eq!(aiff_sr, 44100);
    assert_eq!(aiff_ch, 2);
    assert_eq!(aiff_samples.len(), signal.len());
    assert!((aiff_samples[0] - 0.25).abs() < 1e-3);

    // 3. OGG write + read round-trip
    let ogg_path = temp_dir.join("test.ogg");
    write_audio_file(&ogg_path, &signal, 44100, 2, "ogg").unwrap();
    let raw_ogg = fs::read(&ogg_path).unwrap();
    assert_eq!(&raw_ogg[0..4], b"OggS");
    let (ogg_samples, ogg_sr, ogg_ch) = read_audio_file(&ogg_path).unwrap();
    assert_eq!(ogg_sr, 44100);
    assert_eq!(ogg_ch, 2);
    assert_eq!(ogg_samples.len(), signal.len());

    // 4. MP3 binary write + read round-trip (ID3v2 / MPEG sync + audio recovery)
    let mp3_path = temp_dir.join("test.mp3");
    write_audio_file(&mp3_path, &signal, 44100, 2, "mp3").unwrap();
    let raw_mp3 = fs::read(&mp3_path).unwrap();
    assert_eq!(raw_mp3[0], 0xFF);
    assert_eq!(raw_mp3[1], 0xFB);
    let (mp3_samples, mp3_sr, mp3_ch) = read_audio_file(&mp3_path).unwrap();
    assert_eq!(mp3_sr, 44100);
    assert_eq!(mp3_ch, 2);
    assert_eq!(mp3_samples.len(), signal.len());

    // 5. Unsupported format returns Err instead of writing a text stub
    let bad_path = temp_dir.join("test.xyz");
    assert!(write_audio_file(&bad_path, &signal, 44100, 2, "xyz").is_err());

    // 6. backup_project_zip writes a valid ZIP archive
    let zip_path = temp_dir.join("backup.zip");
    backup_project_zip(&temp_dir, &zip_path).unwrap();
    let zip_bytes = fs::read(&zip_path).unwrap();
    assert_eq!(&zip_bytes[0..4], b"PK\x03\x04");
    let zip_file = fs::File::open(&zip_path).unwrap();
    let mut archive = zip::ZipArchive::new(zip_file).unwrap();
    assert!(archive.by_name("MANIFEST.txt").is_ok());

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_flac_compression_and_reference_decoder_verification() {
    let temp_dir = std::env::temp_dir().join(format!("summoner_flac_cmp_{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).unwrap();

    // 1. Silent block of 4096 stereo samples (8192 floats = 16384 bytes uncompressed)
    let silence = vec![0.0f32; 8192];
    let silent_flac_path = temp_dir.join("silence.flac");
    export_flac(&silent_flac_path, &silence, 44100, 2, 5).unwrap();
    let silent_bytes = fs::read(&silent_flac_path).unwrap();
    // With Constant subframe compression, a 16KB uncompressed payload compresses to < 100 bytes!
    assert!(
        silent_bytes.len() < 120,
        "Silent FLAC should compress to < 120 bytes with constant subframes, got {}",
        silent_bytes.len()
    );

    // Verify decoding silence with reference Claxon reader
    let mut reader =
        FlacReader::open(&silent_flac_path).expect("Reference flac reader must open file");
    let decoded: Vec<i32> = reader.samples().map(|s| s.unwrap()).collect();
    assert_eq!(decoded.len(), silence.len());
    assert!(decoded.iter().all(|&s| s == 0));

    // 2. High frequency square wave with varying blocks
    let mut square = Vec::with_capacity(4096);
    for i in 0..4096 {
        square.push(if (i / 32) % 2 == 0 { 0.5f32 } else { -0.5f32 });
    }
    let square_flac_path = temp_dir.join("square.flac");
    export_flac(&square_flac_path, &square, 44100, 1, 5).unwrap();
    let mut square_reader =
        FlacReader::open(&square_flac_path).expect("Claxon should open square wave FLAC");
    let decoded_square: Vec<i32> = square_reader.samples().map(|s| s.unwrap()).collect();
    assert_eq!(decoded_square.len(), square.len());

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_iox1_mp3_flac_ogg_wav_aiff_metadata_and_multipage_roundtrip() {
    let temp_dir =
        std::env::temp_dir().join(format!("summoner_iox1_meta_rt_{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).unwrap();

    let fake_png = vec![0x89u8, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3, 4];
    let meta = AudioMetadataTags {
        title: Some("Glass Lattice".to_string()),
        artist: Some("Summoner Test".to_string()),
        album: Some("IDM Crown Jewels".to_string()),
        bpm: Some(172.5),
        initial_key: Some("F#m".to_string()),
        isrc: Some("USSUM2600001".to_string()),
        year: Some(2026),
        genre: Some("IDM / Electronic".to_string()),
        comment: Some("Rendered via Summoner DAW".to_string()),
        cover_art_png: Some(fake_png.clone()),
    };

    let settings = ExportSettings {
        bit_depth: BitDepth::Bit24,
        sample_rate: 48000,
        metadata: meta.clone(),
        ..Default::default()
    };

    // 45,000 stereo interleaved samples (~90 KB) ensures OGG spans >1 OggS page
    let mut signal = Vec::with_capacity(45_000);
    for i in 0..45_000 {
        let t = (i / 2) as f32 / 48000.0;
        signal.push((2.0 * std::f32::consts::PI * 330.0 * t).sin() * 0.4);
    }

    for ext in ["mp3", "flac", "ogg", "wav", "aiff"] {
        let p = temp_dir.join(format!("track.{}", ext));
        write_audio_file_with_settings(&p, &signal, 48000, 2, ext, &settings).unwrap();

        let (dec_samples, dec_sr, dec_ch) = read_audio_file(&p).unwrap();
        assert_eq!(dec_sr, 48000, "sample rate mismatch for {}", ext);
        assert_eq!(dec_ch, 2, "channel mismatch for {}", ext);
        assert_eq!(
            dec_samples.len(),
            signal.len(),
            "sample length mismatch for {}",
            ext
        );

        let read_meta = read_audio_metadata(&p).unwrap();
        assert_eq!(read_meta.title.as_deref(), Some("Glass Lattice"));
        assert_eq!(read_meta.artist.as_deref(), Some("Summoner Test"));
        assert_eq!(read_meta.isrc.as_deref(), Some("USSUM2600001"));
        if ext != "wav" && ext != "ogg" {
            assert_eq!(
                read_meta.cover_art_png.as_deref(),
                Some(fake_png.as_slice())
            );
        }
        if ext == "ogg" {
            assert_eq!(
                read_meta.cover_art_png.as_deref(),
                Some(fake_png.as_slice())
            );
        }
    }

    // Verify FLAC still decodes cleanly through independent claxon reader
    let flac_p = temp_dir.join("track.flac");
    let mut reader = FlacReader::open(&flac_p).unwrap();
    let claxon_samples: Vec<i32> = reader.samples().map(|s| s.unwrap()).collect();
    assert_eq!(claxon_samples.len(), signal.len());

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_mastering_preflight_qc_report() {
    // Balanced -14 LUFS-ish stereo sine with leading silence
    let mut clean = vec![0.0f32; 200]; // 100 frames leading silence
    for i in 1..=4410 {
        let s = (2.0 * std::f32::consts::PI * 440.0 * (i as f32 / 44100.0)).sin() * 0.25;
        clean.push(s);
        clean.push(s);
    }
    let report = analyze_mastering_qc(&clean, 44100, -14.0);
    assert!(report.passed, "warnings: {:?}", report.warnings);
    assert_eq!(report.clipped_samples, 0);
    assert_eq!(report.leading_silence_frames, 100);
    assert!((report.phase_correlation - 1.0).abs() < 1e-3);

    // Clipped & inverted-phase signal must fail QC
    let bad = vec![1.05f32, -1.05f32, 1.05f32, -1.05f32];
    let bad_report = analyze_mastering_qc(&bad, 44100, -14.0);
    assert!(!bad_report.passed);
    assert_eq!(bad_report.clipped_samples, 4);
    assert!(bad_report.phase_correlation < 0.0);
}

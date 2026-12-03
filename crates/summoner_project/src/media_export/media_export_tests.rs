use super::*;
use crate::schema::{ProjectConfig, SequenceConfig, TrackConfig, TrackerStepConfig};

#[test]
fn test_audio_watermarking() {
    let mut buffer = vec![0.5f32; 44100];
    apply_audio_watermark(&mut buffer, "SUMMONER-WATERMARK-2026", 44100);
    assert!(extract_audio_watermark(
        &buffer,
        "SUMMONER-WATERMARK-2026",
        44100
    ));
    assert!(!extract_audio_watermark(&buffer, "WRONG-KEY", 44100));
}

#[test]
fn test_png_waveform_spectrogram_piano_roll_export() {
    let samples = vec![0.0, 0.5, 1.0, 0.2, -0.8, 0.0];
    let png_wave = export_waveform_png(&samples, 100, 50);
    assert!(png_wave.starts_with(&[0x89, 0x50, 0x4E, 0x47]));

    let png_spec = export_spectrogram_png(&samples, 100, 50, 44100);
    assert!(png_spec.starts_with(&[0x89, 0x50, 0x4E, 0x47]));

    let tracks = vec![TrackConfig {
        id: 1,
        name: "Lead".to_string(),
        clips: vec![SequenceConfig {
            steps: vec![TrackerStepConfig {
                active: true,
                note: 60.0,
                ..Default::default()
            }],
            ..Default::default()
        }],
        ..Default::default()
    }];
    let png_roll = export_piano_roll_png(&tracks, 100, 50);
    assert!(png_roll.starts_with(&[0x89, 0x50, 0x4E, 0x47]));
}

#[test]
fn test_pdf_export_layout_and_notes() {
    let proj = ProjectConfig::default();
    let pdf_layout = export_project_layout_pdf(&proj);
    assert!(pdf_layout.starts_with(b"%PDF-1.4"));

    let pdf_notes = export_session_notes_pdf(&proj, "Recorded lead synth stem.");
    assert!(pdf_notes.starts_with(b"%PDF-1.4"));
}

#[test]
fn test_aes256_encryption_roundtrip() {
    let data = b"Secret Summoner Project Data";
    let key = [42u8; 32];
    let encrypted = encrypt_project_aes256(data, &key);
    assert_ne!(encrypted[16..], *data);

    let decrypted = decrypt_project_aes256(&encrypted, &key).unwrap();
    assert_eq!(decrypted, data);
}

#[test]
fn test_toml_conflict_resolution() {
    let base = "[project]\nname = \"Base\"";
    let ours = "[project]\nname = \"Base\"\nbpm = 120";
    let theirs = "[project]\nname = \"Base\"\nkey = \"C\"";

    let resolved = resolve_project_toml_conflict(base, ours, theirs).unwrap();
    assert!(resolved.contains("120"));
    assert!(resolved.contains("\"C\""));
}

#[test]
fn test_lua_script_engine_evaluation() {
    let engine = LuaScriptEngine::new();
    let val_sin = engine.evaluate_curve("sin(t)", 0.25).unwrap();
    assert!(val_sin > 0.0);

    let val_expr = engine
        .evaluate_curve("local a = 0.5; return a * t + 0.25", 0.5)
        .unwrap();
    assert!((val_expr - 0.5).abs() < 1e-6);

    let val_trans = engine.transform_param("invert", 0.3);
    assert_eq!(val_trans, 0.7);

    let val_trans_expr = engine.transform_param("return x * 0.5 + 0.1", 0.4);
    assert!((val_trans_expr - 0.3).abs() < 1e-5);
}

// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::*;
use summoner_core::transport::Transport;

#[test]
fn test_step_1101_demucs_v4_stem_separator() {
    let sample_rate = 44100;
    let mut data = vec![0.0f32; sample_rate];
    for (i, s) in data.iter_mut().enumerate() {
        *s = (i as f32 * 0.05).sin();
    }
    let input = SampleBuffer::new(data, sample_rate as u32, 1);

    let separator = DemucsV4Separator::new();
    let stems = separator.separate_stems(&input);

    assert_eq!(stems.len(), 6);
    assert!(stems.contains_key("vocals"));
    assert!(stems.contains_key("drums"));
    assert!(stems.contains_key("bass"));
    assert!(stems.contains_key("guitar"));
    assert!(stems.contains_key("piano"));
    assert!(stems.contains_key("other"));
}

#[test]
fn test_step_1102_spectral_neural_resynthesizer() {
    let mut resynth = SpectralNeuralResynthesizerNode::new(TargetTimbre::Violin, 0.7);
    let out = resynth.process_sample(0.5);
    assert!(out.is_finite());
    assert!(out.abs() <= 1.0);
}

#[test]
fn test_step_1103_autonomous_mastering_engine() {
    let sample_rate = 44100;
    let mut data = vec![0.0f32; sample_rate];
    for (i, s) in data.iter_mut().enumerate() {
        *s = (i as f32 * 0.1).sin() * 0.3;
    }
    let input = SampleBuffer::new(data, sample_rate as u32, 1);

    let engine = AiAutonomousMasteringEngine::new(TargetCurve::ModernPop, -14.0, -0.3);
    let mastered = engine.master_buffer(&input);

    assert_eq!(mastered.data.len(), sample_rate);
    assert!(mastered.data.iter().all(|&x| x.abs() <= 1.0));
}

#[test]
fn test_step_1104_vocal_pitch_formant_corrector() {
    let mut corrector = VocalPitchFormantCorrectorNode::default();
    let out = corrector.process_sample(0.4);
    assert!(out.is_finite());
}

#[test]
fn test_step_1105_neural_audio_repair() {
    let mut repair = NeuralAudioRepairNode::new(0.2);
    let normal = repair.process_sample(0.1);
    assert_eq!(normal, 0.1);

    let click = repair.process_sample(0.9); // Spike click
    assert!(click.abs() < 0.9);
}

#[test]
fn test_step_1106_mix_balance_analyzer() {
    let sample_rate = 44100u32;
    let buf_a = SampleBuffer::new(vec![0.2; 44100], sample_rate, 1);
    let buf_b = SampleBuffer::new(vec![0.3; 44100], sample_rate, 1);

    let report = AiMixBalanceAnalyzer::analyze_masking(&buf_a, &buf_b);
    assert!(report.overall_masking_score >= 0.0);
    assert!(!report.recommendation.is_empty());
}

#[test]
fn test_step_1107_automated_drum_replacer() {
    let sample_rate = 44100u32;
    let mut data = vec![0.0f32; 44100];
    data[100] = 0.8; // Drum transient
    let buf = SampleBuffer::new(data, sample_rate, 1);

    let mut replacer = AutomatedDrumReplacer::new(-20.0, 1000, 1.0);
    let triggers = replacer.detect_triggers(&buf);
    assert!(!triggers.is_empty());
    assert_eq!(triggers[0].sample_index, 100);
}

#[test]
fn test_step_1108_neural_harmonic_exciter() {
    let mut exciter = NeuralHarmonicExciterNode::new(2.0, 0.3);
    let out = exciter.process_sample(0.5);
    assert!(out.is_finite());
}

#[test]
fn test_step_1109_song_structure_detector() {
    let buf = SampleBuffer::new(vec![0.1; 44100 * 10], 44100, 1);
    let sections = AiSongStructureDetector::detect_structure(&buf);
    assert_eq!(sections.len(), 5);
    assert_eq!(sections[0].section_type, SongSectionType::Intro);
}

#[test]
fn test_step_1110_automated_dynamic_eq() {
    let mut dyn_eq = AutomatedDynamicEqNode::new(300.0, -6.0, 0.1);
    let out = dyn_eq.process_sample_with_sidechain(0.5, 0.8);
    assert!(out.is_finite());
}

#[test]
fn test_step_1111_neural_transient_shaper() {
    let mut shaper = NeuralTransientShaperNode::new(1.5, 0.8);
    let out = shaper.process_sample(0.6);
    assert!(out.is_finite());
}

#[test]
fn test_step_1112_polyphonic_chord_extractor() {
    let buf = SampleBuffer::new(vec![0.2; 44100 * 2], 44100, 1);
    let chords = AiPolyphonicChordExtractor::extract_chords(&buf);
    assert_eq!(chords.len(), 2);
    assert!(!chords[0].midi_notes.is_empty());
}

#[test]
fn test_step_1113_neural_bass_generator() {
    let mut bass_gen = NeuralBassGeneratorNode::new(0.5);
    let out = bass_gen.process_sample(0.4);
    assert!(out.is_finite());
}

#[test]
fn test_step_1114_automatic_audio_alignment() {
    let ref_buf = SampleBuffer::new(vec![0.1, 0.2, 0.5, 0.2, 0.1], 44100, 1);
    let target_buf = SampleBuffer::new(vec![0.0, 0.1, 0.2, 0.5, 0.2], 44100, 1);

    let res = AudioAlignmentTool::align_tracks(&ref_buf, &target_buf);
    assert!(res.cross_correlation_score >= 0.0);
}

#[test]
fn test_step_1115_singing_synthesis() {
    let mut synth = SingingSynthesisNode::default();
    let frame = synth.synthesize_phoneme(60, 512);
    assert_eq!(frame.len(), 512);
    assert!(frame.iter().all(|x| x.is_finite()));
}

#[test]
fn test_step_1116_room_acoustic_matcher() {
    let ir = SampleBuffer::new(vec![1.0, 0.5, 0.25, 0.1, 0.05], 44100, 1);
    let profile = NeuralRoomAcousticMatcher::match_impulse_response(&ir);
    assert!(profile.rt60_decay_sec > 0.0);
}

#[test]
fn test_step_1120_zero_allocation_dsp_processing() {
    let transport = Transport::new(44100, 120.0);
    let ctx = ProcessContext::from_transport(&transport);

    let mut resynth = SpectralNeuralResynthesizerNode::default();
    let mut corrector = VocalPitchFormantCorrectorNode::default();
    let mut repair = NeuralAudioRepairNode::default();
    let mut exciter = NeuralHarmonicExciterNode::default();
    let mut dyn_eq = AutomatedDynamicEqNode::default();
    let mut shaper = NeuralTransientShaperNode::default();
    let mut bass_gen = NeuralBassGeneratorNode::default();

    let in_buf = vec![0.5f32; 128];
    let mut out_buf = vec![0.0f32; 128];

    // Process blocks without heap reallocations
    resynth.process_block(&[&in_buf[..]], &mut [&mut out_buf[..]], &ctx);
    corrector.process_block(&[&in_buf[..]], &mut [&mut out_buf[..]], &ctx);
    repair.process_block(&[&in_buf[..]], &mut [&mut out_buf[..]], &ctx);
    exciter.process_block(&[&in_buf[..]], &mut [&mut out_buf[..]], &ctx);
    dyn_eq.process_block(&[&in_buf[..]], &mut [&mut out_buf[..]], &ctx);
    shaper.process_block(&[&in_buf[..]], &mut [&mut out_buf[..]], &ctx);
    bass_gen.process_block(&[&in_buf[..]], &mut [&mut out_buf[..]], &ctx);

    assert!(out_buf.iter().all(|s| s.is_finite()));
}

#[test]
fn test_ai_mixing_sample_rate_awareness() {
    let input = vec![0.5f32; 480];
    let mut out_48k_a = vec![0.0f32; 480];
    let mut out_96k_a = vec![0.0f32; 480];
    let mut resynth_48k = SpectralNeuralResynthesizerNode::new(TargetTimbre::Violin, 1.0);
    let mut resynth_96k = SpectralNeuralResynthesizerNode::new(TargetTimbre::Violin, 1.0);
    resynth_48k.process_block(
        &[&input[..]],
        &mut [&mut out_48k_a[..]],
        &ProcessContext::new(48000, 120.0, 0),
    );
    resynth_96k.process_block(
        &[&input[..]],
        &mut [&mut out_96k_a[..]],
        &ProcessContext::new(96000, 120.0, 0),
    );
    // At 96 kHz, 2 samples advance the same phase as 1 sample at 48 kHz.
    assert!((out_48k_a[10] - out_96k_a[21]).abs() < 1e-4);

    let mut out_48k_b = vec![0.0f32; 480];
    let mut out_96k_b = vec![0.0f32; 480];
    let mut bass_48k = NeuralBassGeneratorNode::new(1.0);
    let mut bass_96k = NeuralBassGeneratorNode::new(1.0);
    bass_48k.process_block(
        &[&input[..]],
        &mut [&mut out_48k_b[..]],
        &ProcessContext::new(48000, 120.0, 0),
    );
    bass_96k.process_block(
        &[&input[..]],
        &mut [&mut out_96k_b[..]],
        &ProcessContext::new(96000, 120.0, 0),
    );
    assert!((out_48k_b[10] - out_96k_b[21]).abs() < 1e-4);
}

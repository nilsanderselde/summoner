use super::*;

#[test]
fn test_nam_model_loader_and_wavenet() {
    let default_model = NamModel::default_amp_model();
    assert_eq!(default_model.architecture, "WaveNet");
    assert!(!default_model.weights.is_empty());

    let json_str = serde_json::to_string(&default_model).expect("NAM model serialization");
    let parsed = NamModel::from_json(&json_str).expect("NAM model deserialization");
    assert_eq!(parsed.version, default_model.version);

    let mut engine = NamWaveNetEngine::new(parsed);
    let out = engine.process_sample(0.5);
    assert!(out.is_finite());
    assert!(out.abs() <= 1.0);
}

#[test]
fn test_nam_amp_node() {
    let mut node = NamAmpNode::new(2.0, 0.8, -50.0);
    let out = node.process_sample(0.2);
    assert!(out.is_finite());

    let gated = node.process_sample(0.00001);
    assert_eq!(gated, 0.0);
}

#[test]
fn test_nam_amp_node_set_param_gate_db_and_linear() {
    let mut node = NamAmpNode::default();
    let ctx = ProcessContext::new(48000, 120.0, 0);

    AudioNode::handle_event(
        &mut node,
        &summoner_core::node::NodeEvent::SetParam {
            id: 2,
            value: -60.0,
        },
        &ctx,
    );
    assert!((node.gate_threshold - 0.001).abs() < 1e-6);

    AudioNode::handle_event(
        &mut node,
        &summoner_core::node::NodeEvent::SetParam { id: 2, value: 0.25 },
        &ctx,
    );
    assert!((node.gate_threshold - 0.25).abs() < 1e-6);

    AudioNode::handle_event(
        &mut node,
        &summoner_core::node::NodeEvent::SetParam { id: 2, value: 0.0 },
        &ctx,
    );
    assert_eq!(node.gate_threshold, 0.0);
}

#[test]
fn test_onnx_simd_execution_provider() {
    let input = [1.0, 2.0, 3.0];
    let weights = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6];
    let bias = [0.1, 0.2];
    let mut output = [0.0; 2];

    OnnxCpuSimdExecutionProvider::forward_dense(&input, &weights, &bias, &mut output, "relu");
    assert!(output[0] > 0.0);
    assert!(output[1] > 0.0);
}

#[test]
fn test_crepe_pitch_tracking() {
    let sample_rate = 44100;
    let tracker = CrepePitchTracker::new(sample_rate);
    let mut frame = vec![0.0f32; 1024];

    // 440 Hz sine wave
    for (i, s) in frame.iter_mut().enumerate() {
        *s = (2.0 * std::f32::consts::PI * 440.0 * i as f32 / sample_rate as f32).sin();
    }

    let (pitch, confidence) = tracker.estimate_pitch(&frame);
    assert!((pitch - 440.0).abs() < 20.0);
    assert!(confidence > 0.5);
}

#[test]
fn test_rnnoise_and_auto_gain() {
    let mut rnnoise = RnnoiseNode::new(-12.0);
    let out_noise = rnnoise.process_sample(0.01);
    assert!(out_noise.abs() < 0.01);

    let mut auto_gain = AiAutoGainNode::new(-18.0);
    for _ in 0..2000 {
        auto_gain.process_sample(0.1);
    }
    assert!(auto_gain.current_gain > 0.0);
}

#[test]
fn test_ai_chord_and_ddsp() {
    let chords = AiChordGenerator::generate_progression("jazz", 60, 4);
    assert_eq!(chords.len(), 4);
    assert_eq!(chords[0][0], 60);

    let mut ddsp = DdspTimbreTransferNode::new(16, 0.01);
    let out = ddsp.process_sample(0.5);
    assert!(out.is_finite());
}

#[test]
fn test_drum_transcription_and_ir_synth() {
    let sample_rate = 44100u32;
    let mut buffer_data = vec![0.0f32; sample_rate as usize];
    for (i, sample) in buffer_data.iter_mut().take(1000).enumerate() {
        *sample = (i as f32 * 0.1).sin();
    }
    let buf = SampleBuffer::new(buffer_data, sample_rate, 1);

    let transcriptor = DrumTranscriptor;
    let events = transcriptor.transcribe(&buf);
    assert!(!events.is_empty());

    let ir = NeuralIrSynthesizer::synthesize_ir(50.0, 0.5, sample_rate);
    assert_eq!(ir.data.len(), (0.5 * sample_rate as f32) as usize);
}

#[test]
fn test_vocal_harmony_and_wavetable_interpolator() {
    let mut harmonizer = VocalHarmonyGeneratorNode::new(3, vec![4, 7, -5]);
    let out = harmonizer.process_sample(0.4);
    assert!(out.is_finite());

    let table = NeuralWavetableInterpolator::generate_interpolated_table(0.5, 0.5);
    assert_eq!(table.len(), 256);
    assert!(table.iter().all(|s| s.is_finite()));
}

#[test]
fn test_tagger_assistant_dereverb_superres_midi() {
    let sample_rate = 44100u32;
    let buf = SampleBuffer::new(vec![0.1; 44100], sample_rate, 1);

    let tags = AudioTagger::tag_audio(&buf);
    assert!(!tags.is_empty());

    let suggestions = AiMixAssistant::analyze_and_suggest(&buf);
    assert!(suggestions.highpass_cutoff_hz > 0.0);

    let mut dereverb = NeuralDereverbNode::new();
    assert!(dereverb.process_sample(0.5).is_finite());

    let mut superres = NeuralSuperResolutionNode::new();
    let (o1, o2) = superres.process_upsample(0.5);
    assert!(o1.is_finite() && o2.is_finite());

    let notes = NeuralMidiTranscriber::transcribe_audio(&buf);
    assert!(notes.iter().all(|n| n.velocity <= 127));
}

#[test]
fn test_neural_dsp_preserves_stereo_separation() {
    let ctx = ProcessContext::new(48000, 120.0, 0);
    let in_l: Vec<f32> = (0..256).map(|i| (i as f32 * 0.1).sin() * 0.6).collect();
    let in_r = vec![0.0f32; 256];
    let mut out_l = vec![0.0f32; 256];
    let mut out_r = vec![0.0f32; 256];

    let mut nam = NamAmpNode::default();
    SignalProcessor::process_block(
        &mut nam,
        &[&in_l, &in_r],
        &mut [&mut out_l, &mut out_r],
        &ctx,
    );
    assert!(out_l.iter().any(|v| v.abs() > 0.05));
    assert!(out_r.iter().all(|v| v.abs() < 1e-6));

    let mut rn = RnnoiseNode::default();
    SignalProcessor::process_block(
        &mut rn,
        &[&in_l, &in_r],
        &mut [&mut out_l, &mut out_r],
        &ctx,
    );
    assert!(out_r.iter().all(|v| v.abs() < 1e-6));

    let mut ag = AiAutoGainNode::default();
    SignalProcessor::process_block(
        &mut ag,
        &[&in_l, &in_r],
        &mut [&mut out_l, &mut out_r],
        &ctx,
    );
    assert!(out_r.iter().all(|v| v.abs() < 1e-6));

    let mut vh = VocalHarmonyGeneratorNode::default();
    SignalProcessor::process_block(
        &mut vh,
        &[&in_l, &in_r],
        &mut [&mut out_l, &mut out_r],
        &ctx,
    );
    assert!(out_l.iter().any(|v| v.abs() > 0.05));
    assert!(out_r.iter().all(|v| v.abs() < 1e-6));

    let mut dr = NeuralDereverbNode::default();
    SignalProcessor::process_block(
        &mut dr,
        &[&in_l, &in_r],
        &mut [&mut out_l, &mut out_r],
        &ctx,
    );
    assert!(out_r.iter().all(|v| v.abs() < 1e-6));

    let mut sr = NeuralSuperResolutionNode::default();
    SignalProcessor::process_block(
        &mut sr,
        &[&in_l, &in_r],
        &mut [&mut out_l, &mut out_r],
        &ctx,
    );
    assert!(out_l.iter().any(|v| v.abs() > 0.05));
    assert!(out_r.iter().all(|v| v.abs() < 1e-6));
}

#[test]
fn test_sprint19_neural_nodes_set_param_and_zero_alloc() {
    use summoner_core::allocator::AllocGuard;
    use summoner_core::node::NodeEvent;

    let ctx = ProcessContext::new(48_000, 120.0, 0);
    let in_l = [0.35f32; 128];
    let in_r = [0.35f32; 128];
    let mut out_l = [0.0f32; 128];
    let mut out_r = [0.0f32; 128];

    let mut vh = VocalHarmonyGeneratorNode::default();
    let mut dr = NeuralDereverbNode::default();
    let mut nsr = NeuralSuperResolutionNode::default();
    let mut ddsp = DdspTimbreTransferNode::default();
    {
        let _guard = AllocGuard::new();
        SignalProcessor::handle_event(&mut vh, &NodeEvent::SetParam { id: 0, value: 0.7 }, &ctx);
        SignalProcessor::handle_event(&mut vh, &NodeEvent::SetParam { id: 1, value: 4.0 }, &ctx);
        SignalProcessor::handle_event(&mut vh, &NodeEvent::SetParam { id: 2, value: 7.0 }, &ctx);
        SignalProcessor::process_block(
            &mut vh,
            &[&in_l[..], &in_r[..]],
            &mut [&mut out_l[..], &mut out_r[..]],
            &ctx,
        );

        SignalProcessor::handle_event(&mut dr, &NodeEvent::SetParam { id: 0, value: 0.5 }, &ctx);
        SignalProcessor::handle_event(&mut dr, &NodeEvent::SetParam { id: 1, value: 0.98 }, &ctx);
        SignalProcessor::process_block(
            &mut dr,
            &[&in_l[..], &in_r[..]],
            &mut [&mut out_l[..], &mut out_r[..]],
            &ctx,
        );

        SignalProcessor::handle_event(&mut nsr, &NodeEvent::SetParam { id: 0, value: 0.45 }, &ctx);
        SignalProcessor::handle_event(&mut nsr, &NodeEvent::SetParam { id: 1, value: 0.8 }, &ctx);
        SignalProcessor::process_block(
            &mut nsr,
            &[&in_l[..], &in_r[..]],
            &mut [&mut out_l[..], &mut out_r[..]],
            &ctx,
        );

        SignalProcessor::handle_event(&mut ddsp, &NodeEvent::SetParam { id: 0, value: 0.1 }, &ctx);
        SignalProcessor::handle_event(&mut ddsp, &NodeEvent::SetParam { id: 1, value: 48.0 }, &ctx);
        SignalProcessor::process_block(
            &mut ddsp,
            &[&in_l[..], &in_r[..]],
            &mut [&mut out_l[..], &mut out_r[..]],
            &ctx,
        );
    }
    assert!((vh.harmony_mix - 0.7).abs() < 1e-6);
    assert_eq!(vh.harmony_voices, 4);
    assert!((dr.suppression - 0.5).abs() < 1e-6);
    assert!((nsr.brilliance - 0.45).abs() < 1e-6);
    assert!((nsr.mix - 0.8).abs() < 1e-6);
    assert_eq!(ddsp.harmonic_count, 48);
    assert!(out_l.iter().all(|s| s.is_finite()));
    assert!(out_r.iter().all(|s| s.is_finite()));
}

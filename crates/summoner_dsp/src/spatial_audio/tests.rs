use super::*;
use summoner_core::allocator::AllocGuard;

#[test]
fn test_step_1077_3d_spatial_panner_coordinate_math_and_hrtf() {
    let mut panner = BinauralSpatialPannerNode::new(44100);
    panner.set_position(Position3D::new(1.0, 1.0, 0.0));

    let input = vec![0.5f32; 128];
    let mut out_l = vec![0.0f32; 128];
    let mut out_r = vec![0.0f32; 128];

    panner.process_block(&input, &mut out_l, &mut out_r);

    assert!(out_l.iter().any(|&s| s != 0.0));
    assert!(out_r.iter().any(|&s| s != 0.0));
    // Sound on right side -> Right channel louder than left channel
    let rms_l: f32 = (out_l.iter().map(|s| s * s).sum::<f32>() / 128.0).sqrt();
    let rms_r: f32 = (out_r.iter().map(|s| s * s).sum::<f32>() / 128.0).sqrt();
    assert!(rms_r > rms_l);
}

#[test]
fn test_step_1078_ambisonics_encoding_decoding_matrix() {
    let enc = AmbisonicsEncoder3D {
        position: Position3D::new(0.0, 1.0, 0.0),
    };
    let weights = enc.encoding_weights();
    assert_eq!(weights.len(), 16);
    assert_eq!(weights[0], 1.0); // W channel is omni 1.0

    let dec = AmbisonicsDecoder3D::new(ChannelLayout::Surround7_1_4);
    let b_format = vec![vec![0.5f32; 64]; 16];
    let mut output = MultichannelAudioBuffer::new(ChannelLayout::Surround7_1_4);
    output.set_active_frames(64);

    dec.decode(&b_format, &mut output);
    assert_eq!(output.num_channels(), 12);
    assert!(output.channel(0).iter().any(|&s| s.abs() > 0.0));
}

#[test]
fn test_step_1080_binaural_render_output_rms_7_1_4_downmix() {
    let mut buf = MultichannelAudioBuffer::new(ChannelLayout::Surround7_1_4);
    buf.set_active_frames(256);
    for ch in 0..12 {
        for (i, s) in buf.channel_mut(ch).iter_mut().enumerate() {
            *s = ((i + ch) as f32 * 0.1).sin();
        }
    }

    let mut st_l = vec![0.0f32; 256];
    let mut st_r = vec![0.0f32; 256];
    buf.downmix_to_stereo(&mut st_l, &mut st_r);

    let rms_l: f32 = (st_l.iter().map(|s| s * s).sum::<f32>() / 256.0).sqrt();
    let rms_r: f32 = (st_r.iter().map(|s| s * s).sum::<f32>() / 256.0).sqrt();

    assert!(rms_l > 0.0);
    assert!(rms_r > 0.0);
}

#[test]
fn test_step_1244_procedural_spatial_impulse_response_generator() {
    // 1. Rectangular room model
    let rect_config = SpatialIrConfig {
        model: RoomAcousticModel::Rectangular {
            width: 12.0,
            length: 18.0,
            height: 5.0,
        },
        source_pos: Position3D::new(2.0, 4.0, 1.5),
        listener_pos: Position3D::new(-2.0, 10.0, 1.5),
        material: AcousticMaterial::WoodPaneling,
        air_damping: 0.002,
        sample_rate: 44100,
        duration_sec: 0.5,
    };

    let gen_rect = ProceduralSpatialIrGenerator::new(rect_config);
    let rt60_rect = gen_rect.calculate_sabine_rt60();
    assert!(rt60_rect > 0.1 && rt60_rect < 5.0);

    let ir_rect = gen_rect.generate();
    assert!(!ir_rect.is_empty());
    assert_eq!(ir_rect.sample_rate, 44100);
    assert!(ir_rect.direct_delay_ms > 0.0);
    assert!(ir_rect.left.iter().any(|&s| s != 0.0));
    assert!(ir_rect.right.iter().any(|&s| s != 0.0));

    let mc_buf = ir_rect.to_multichannel_buffer();
    assert_eq!(mc_buf.num_channels(), 2);

    // 2. Spherical room model
    let sphere_config = SpatialIrConfig {
        model: RoomAcousticModel::Spherical { radius: 10.0 },
        source_pos: Position3D::new(1.0, 1.0, 0.0),
        listener_pos: Position3D::new(0.0, 5.0, 0.0),
        material: AcousticMaterial::Concrete,
        air_damping: 0.001,
        sample_rate: 44100,
        duration_sec: 0.4,
    };
    let gen_sphere = ProceduralSpatialIrGenerator::new(sphere_config);
    let rt60_sphere = gen_sphere.calculate_sabine_rt60();
    assert!(rt60_sphere > 0.1);
    let ir_sphere = gen_sphere.generate();
    assert!(!ir_sphere.is_empty());

    // 3. Custom mesh room model
    let custom_config = SpatialIrConfig {
        model: RoomAcousticModel::CustomMesh {
            volume_m3: 500.0,
            surface_area_m2: 400.0,
            avg_absorption: 0.3,
            scattering: 0.5,
        },
        source_pos: Position3D::new(0.0, 2.0, 0.0),
        listener_pos: Position3D::new(0.0, 6.0, 0.0),
        material: AcousticMaterial::HeavyCurtains,
        air_damping: 0.003,
        sample_rate: 44100,
        duration_sec: 0.3,
    };
    let gen_custom = ProceduralSpatialIrGenerator::new(custom_config);
    let rt60_custom = gen_custom.calculate_sabine_rt60();
    assert!(rt60_custom > 0.05);
    let ir_custom = gen_custom.generate();
    assert!(!ir_custom.is_empty());
}

#[test]
fn test_partitioned_binaural_hrtf_convolver_zero_alloc() {
    let left_ir = vec![1.0, 0.5, 0.25, 0.125, 0.0625, 0.0];
    let right_ir = vec![0.5, 1.0, 0.25, 0.125, 0.0625, 0.0];
    let mut conv = PartitionedBinauralHrtfConvolver::from_stereo_ir(&left_ir, &right_ir, 4);

    let input = [1.0f32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let mut out_l = [0.0f32; 8];
    let mut out_r = [0.0f32; 8];

    {
        let _guard = AllocGuard::new();
        conv.process_block(&input, &mut out_l, &mut out_r);
    }

    assert_eq!(out_l[0], 1.0);
    assert_eq!(out_r[0], 0.5);
    assert_eq!(out_l[1], 0.5);
    assert_eq!(out_r[1], 1.0);
}

#[test]
fn test_ambisonics_binaural_convolver_3d_zero_alloc() {
    let mut amb_conv = AmbisonicsBinauralConvolver3D::new(44100, 32);
    let input = [0.5f32; 64];
    let mut out_l = [0.0f32; 64];
    let mut out_r = [0.0f32; 64];

    {
        let _guard = AllocGuard::new();
        amb_conv.process_source(
            &input,
            Position3D::new(2.0, 1.0, 0.5),
            &mut out_l,
            &mut out_r,
        );
    }

    assert!(out_l.iter().any(|&s| s.abs() > 0.0));
    assert!(out_r.iter().any(|&s| s.abs() > 0.0));
    assert!(out_l.iter().all(|s| s.is_finite()));
    assert!(out_r.iter().all(|s| s.is_finite()));
}

#[test]
fn test_continuous_spatial_panner_doppler_3d_360_degree_panning() {
    let mut panner = ContinuousSpatialPannerDoppler3D::new(44100);
    panner.position = Position3D::new(5.0, 0.0, 0.0);
    panner.set_target_position(Position3D::new(-5.0, 0.0, 0.0));

    let input = [0.8f32; 128];
    let mut out_l = [0.0f32; 128];
    let mut out_r = [0.0f32; 128];
    let mut interleaved = [0.0f32; 256];

    {
        let _guard = AllocGuard::new();
        panner.process_block(&input, &mut out_l, &mut out_r);
        ContinuousSpatialPannerDoppler3D::interleave_stereo(&out_l, &out_r, &mut interleaved);
    }

    assert!(out_l.iter().all(|&s| (-1.0..=1.0).contains(&s)));
    assert!(out_r.iter().all(|&s| (-1.0..=1.0).contains(&s)));
    assert!(interleaved.iter().all(|&s| (-1.0..=1.0).contains(&s)));
    assert!(interleaved.iter().any(|&s| s.abs() > 0.0));
}

#[test]
fn test_binaural_spatial_panner_itd_ild_and_stereo_input_zero_alloc() {
    use summoner_core::node::NodeEvent;

    let mut panner = BinauralSpatialPannerNode::new(48_000);
    let ctx = ProcessContext::new(48_000, 120.0, 0);
    let zeros = [0.0f32; 128];
    let right_only = [0.6f32; 128];
    let mut out_l = [0.0f32; 128];
    let mut out_r = [0.0f32; 128];
    let mut out_l_left = [0.0f32; 128];
    let mut out_r_left = [0.0f32; 128];

    {
        let _guard = AllocGuard::new();
        // Pan hard right: x = 3.0, y = 1.0, z = 0.0
        panner.handle_event(&NodeEvent::SetParam { id: 0, value: 3.0 }, &ctx);
        panner.handle_event(&NodeEvent::SetParam { id: 1, value: 1.0 }, &ctx);
        panner.handle_event(&NodeEvent::SetParam { id: 2, value: 0.0 }, &ctx);
        // Feed R-only stereo input to verify stereo summing works.
        panner.process(
            &[&zeros[..], &right_only[..]],
            &mut [&mut out_l[..], &mut out_r[..]],
            &ctx,
        );

        // Pan hard left: x = -3.0
        panner.handle_event(&NodeEvent::SetParam { id: 0, value: -3.0 }, &ctx);
        panner.process(
            &[&zeros[..], &right_only[..]],
            &mut [&mut out_l_left[..], &mut out_r_left[..]],
            &ctx,
        );
    }

    let rms_r_pos_l: f32 = (out_l.iter().map(|s| s * s).sum::<f32>() / 128.0).sqrt();
    let rms_r_pos_r: f32 = (out_r.iter().map(|s| s * s).sum::<f32>() / 128.0).sqrt();
    assert!(rms_r_pos_r > rms_r_pos_l && rms_r_pos_r > 0.05);

    let rms_l_pos_l: f32 = (out_l_left.iter().map(|s| s * s).sum::<f32>() / 128.0).sqrt();
    let rms_l_pos_r: f32 = (out_r_left.iter().map(|s| s * s).sum::<f32>() / 128.0).sqrt();
    assert!(rms_l_pos_l > rms_l_pos_r && rms_l_pos_l > 0.05);
}

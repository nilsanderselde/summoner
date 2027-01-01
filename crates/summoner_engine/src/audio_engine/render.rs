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

use crate::graph::GraphRunner;
use std::path::Path;
use std::sync::Arc;
use summoner_core::allocator::AllocGuard;
use summoner_core::audio::FixedAudioBuffer;
use summoner_core::node::ProcessContext;
use summoner_core::param_bus::ParamBus;
use summoner_core::transport::Transport;
use summoner_core::wav::WavWriter;
use summoner_project::schema::ProjectConfig;

/// Compute the default number of frames to render for a project based on its clips/sequences and loop length.
pub fn default_render_frames(project: &ProjectConfig) -> usize {
    let mut max_beat = project.loop_end_beat.max(0.0);
    for tc in &project.tracks {
        for seq in tc.all_sequences() {
            let seq_end = seq.start_beat + (seq.steps.len() as f64) * seq.step_division;
            if seq_end > max_beat {
                max_beat = seq_end;
            }
        }
        for clip in &tc.audio_clips {
            if clip.end_beat() > max_beat {
                max_beat = clip.end_beat();
            }
        }
    }
    if max_beat <= 0.0 {
        max_beat = 4.0;
    }
    if !project.transport.tempo_points.is_empty() {
        return project.transport.to_tempo_map().beat_to_frame(max_beat) as usize;
    }
    let frames_per_beat =
        project.transport.sample_rate as f64 * 60.0 / project.transport.bpm.max(1.0);
    (max_beat * frames_per_beat).round().max(1.0) as usize
}

/// Apply optional LUFS loudness normalization and quantization dithering to an interleaved buffer.
fn apply_lufs_and_dither(
    buf: &mut [f32],
    bit_depth: u16,
    target_lufs: Option<f32>,
    dither_mode: summoner_project::export::DitherMode,
) {
    if let Some(lufs) = target_lufs {
        let has_signal = buf.iter().any(|s| s.abs() > 1e-6);
        if has_signal {
            let _ = summoner_project::export::normalize_buffer_lufs(buf, lufs, -0.3);
        }
    }
    if dither_mode != summoner_project::export::DitherMode::None {
        let target_depth = if bit_depth == 24 {
            summoner_project::export::BitDepth::Bit24
        } else {
            summoner_project::export::BitDepth::Bit16
        };
        summoner_project::export::apply_dither_buffer(buf, target_depth, dither_mode);
    }
}

/// Configuration for rendering a `ProjectConfig` master mix to WAV.
#[derive(Debug, Clone)]
pub struct WavRenderOptions {
    pub sample_rate: Option<u32>,
    pub bit_depth: u16,
    pub explicit_frames: Option<usize>,
    pub target_lufs: Option<f32>,
    pub dither_mode: summoner_project::export::DitherMode,
    pub param_bus: Option<Arc<ParamBus>>,
}

impl Default for WavRenderOptions {
    fn default() -> Self {
        Self {
            sample_rate: None,
            bit_depth: 16,
            explicit_frames: None,
            target_lufs: None,
            dither_mode: summoner_project::export::DitherMode::None,
            param_bus: None,
        }
    }
}

/// Deterministically render a `ProjectConfig` to a WAV file on disk using `GraphRunner`
/// with configurable sample rate, PCM bit depth (16 or 24), LUFS normalization, and dithering.
pub fn render_project_to_wav_with_options<P: AsRef<Path>>(
    project: &ProjectConfig,
    out_wav_path: P,
    options: &WavRenderOptions,
) -> Result<usize, String> {
    if options.bit_depth != 16 && options.bit_depth != 24 {
        return Err(format!(
            "Unsupported bit depth {}: expected 16 or 24",
            options.bit_depth
        ));
    }

    let overridden_project = options.sample_rate.map(|sr| {
        let mut p = project.clone();
        p.transport.sample_rate = sr.max(8_000);
        p
    });
    let active_project = overridden_project.as_ref().unwrap_or(project);

    let sample_rate = active_project.transport.sample_rate;
    let num_frames = options
        .explicit_frames
        .unwrap_or_else(|| default_render_frames(active_project));
    let mut transport = Transport::new(sample_rate, active_project.transport.bpm);
    transport.play();

    let mut runner = GraphRunner::new(active_project);

    const CHANNELS: usize = 2;
    const BLOCK_SIZE: usize = 64;
    let mut out_buffer = FixedAudioBuffer::<CHANNELS, BLOCK_SIZE>::new();

    let need_buffer = options.target_lufs.is_some()
        || options.dither_mode != summoner_project::export::DitherMode::None;

    if !need_buffer {
        let mut wav_writer = WavWriter::create_with_bit_depth(
            out_wav_path.as_ref(),
            sample_rate,
            CHANNELS as u16,
            options.bit_depth,
        )
        .map_err(|e| format!("Failed to create WAV writer: {}", e))?;

        let mut frames_processed: usize = 0;
        let mut interleaved = [0.0f32; BLOCK_SIZE * CHANNELS];

        while frames_processed < num_frames {
            let block_frames = (num_frames - frames_processed).min(BLOCK_SIZE);
            out_buffer.set_active_frames(block_frames);
            out_buffer.clear();

            let mut ctx = ProcessContext::from_transport(&transport);
            ctx.param_bus = options.param_bus.clone();

            {
                let _guard = AllocGuard::new();
                let mut out_slices = out_buffer.channels_mut_2();
                runner.process_block(block_frames, &ctx, &mut out_slices);
            }

            let ch0 = out_buffer.channel(0);
            let ch1 = out_buffer.channel(1);
            for f in 0..block_frames {
                interleaved[f * 2] = ch0[f];
                interleaved[f * 2 + 1] = ch1[f];
            }

            wav_writer
                .write_interleaved_samples(&interleaved[..block_frames * CHANNELS])
                .map_err(|e| format!("Failed to write WAV samples: {}", e))?;

            transport.advance_frames(block_frames as u64);
            frames_processed += block_frames;
        }

        wav_writer
            .finalize()
            .map_err(|e| format!("Failed to finalize WAV header: {}", e))?;

        return Ok(frames_processed);
    }

    let mut interleaved_buf = Vec::with_capacity(num_frames * CHANNELS);
    let mut frames_processed: usize = 0;

    while frames_processed < num_frames {
        let block_frames = (num_frames - frames_processed).min(BLOCK_SIZE);
        out_buffer.set_active_frames(block_frames);
        out_buffer.clear();

        let mut ctx = ProcessContext::from_transport(&transport);
        ctx.param_bus = options.param_bus.clone();

        {
            let _guard = AllocGuard::new();
            let mut out_slices = out_buffer.channels_mut_2();
            runner.process_block(block_frames, &ctx, &mut out_slices);
        }

        let ch0 = out_buffer.channel(0);
        let ch1 = out_buffer.channel(1);
        for f in 0..block_frames {
            interleaved_buf.push(ch0[f]);
            interleaved_buf.push(ch1[f]);
        }

        transport.advance_frames(block_frames as u64);
        frames_processed += block_frames;
    }

    apply_lufs_and_dither(
        &mut interleaved_buf,
        options.bit_depth,
        options.target_lufs,
        options.dither_mode,
    );

    let mut wav_writer = WavWriter::create_with_bit_depth(
        out_wav_path.as_ref(),
        sample_rate,
        CHANNELS as u16,
        options.bit_depth,
    )
    .map_err(|e| format!("Failed to create WAV writer: {}", e))?;
    wav_writer
        .write_interleaved_samples(&interleaved_buf)
        .map_err(|e| format!("Failed to write WAV samples: {}", e))?;
    wav_writer
        .finalize()
        .map_err(|e| format!("Failed to finalize WAV header: {}", e))?;

    Ok(frames_processed)
}

/// Build `summoner_project::export::ExportSettings` carrying project metadata and requested options.
fn build_project_export_settings(
    project: &ProjectConfig,
    sample_rate: u32,
    bit_depth: u16,
    target_lufs: Option<f32>,
    dither: summoner_project::export::DitherMode,
) -> summoner_project::export::ExportSettings {
    let mut meta = summoner_project::export::AudioMetadataTags {
        title: (!project.name.trim().is_empty()).then(|| project.name.clone()),
        bpm: Some(project.transport.bpm),
        ..Default::default()
    };
    if let Some(ref pm) = project.meta {
        meta.genre = pm.genre.clone().filter(|s| !s.trim().is_empty());
        meta.initial_key = pm.key.clone().filter(|s| !s.trim().is_empty());
        meta.comment = pm.notes.clone().filter(|s| !s.trim().is_empty());
    }
    summoner_project::export::ExportSettings {
        bit_depth: if bit_depth == 24 {
            summoner_project::export::BitDepth::Bit24
        } else {
            summoner_project::export::BitDepth::Bit16
        },
        sample_rate,
        dither,
        target_lufs,
        metadata: meta,
        ..Default::default()
    }
}

/// Deterministically render a `ProjectConfig` into an interleaved stereo buffer `[L0, R0, ...]`
/// honoring sample rate, LUFS normalization, and dithering.
pub fn render_project_to_audio_buffer(
    project: &ProjectConfig,
    options: &WavRenderOptions,
) -> Result<(Vec<f32>, u32), String> {
    if options.bit_depth != 16 && options.bit_depth != 24 {
        return Err(format!(
            "Unsupported bit depth {}: expected 16 or 24",
            options.bit_depth
        ));
    }

    let overridden_project = options.sample_rate.map(|sr| {
        let mut p = project.clone();
        p.transport.sample_rate = sr.max(8_000);
        p
    });
    let active_project = overridden_project.as_ref().unwrap_or(project);

    let sample_rate = active_project.transport.sample_rate;
    let num_frames = options
        .explicit_frames
        .unwrap_or_else(|| default_render_frames(active_project));
    let mut transport = Transport::new(sample_rate, active_project.transport.bpm);
    transport.play();

    let mut runner = GraphRunner::new(active_project);

    const CHANNELS: usize = 2;
    const BLOCK_SIZE: usize = 64;
    let mut out_buffer = FixedAudioBuffer::<CHANNELS, BLOCK_SIZE>::new();
    let mut interleaved_buf = Vec::with_capacity(num_frames * CHANNELS);
    let mut frames_processed: usize = 0;

    while frames_processed < num_frames {
        let block_frames = (num_frames - frames_processed).min(BLOCK_SIZE);
        out_buffer.set_active_frames(block_frames);
        out_buffer.clear();

        let mut ctx = ProcessContext::from_transport(&transport);
        ctx.param_bus = options.param_bus.clone();

        {
            let _guard = AllocGuard::new();
            let mut out_slices = out_buffer.channels_mut_2();
            runner.process_block(block_frames, &ctx, &mut out_slices);
        }

        let ch0 = out_buffer.channel(0);
        let ch1 = out_buffer.channel(1);
        for f in 0..block_frames {
            interleaved_buf.push(ch0[f]);
            interleaved_buf.push(ch1[f]);
        }

        transport.advance_frames(block_frames as u64);
        frames_processed += block_frames;
    }

    apply_lufs_and_dither(
        &mut interleaved_buf,
        options.bit_depth,
        options.target_lufs,
        options.dither_mode,
    );

    Ok((interleaved_buf, sample_rate))
}

/// Render a `ProjectConfig` to disk in WAV, FLAC, OGG, MP3, or AIFF format.
/// Delegates `StemExportFormat::Wav` directly to [`render_project_to_wav_with_options`].
pub fn render_project_to_file_with_format<P: AsRef<Path>>(
    project: &ProjectConfig,
    out_path: P,
    format: summoner_project::export::StemExportFormat,
    options: &WavRenderOptions,
) -> Result<usize, String> {
    if format == summoner_project::export::StemExportFormat::Wav {
        return render_project_to_wav_with_options(project, out_path, options);
    }
    let (samples, sample_rate) = render_project_to_audio_buffer(project, options)?;
    let frames = samples.len() / 2;
    let settings = build_project_export_settings(
        project,
        sample_rate,
        options.bit_depth,
        options.target_lufs,
        options.dither_mode,
    );
    summoner_project::export::write_audio_file_with_settings(
        out_path.as_ref(),
        &samples,
        sample_rate,
        2,
        format.extension(),
        &settings,
    )?;
    Ok(frames)
}

/// Bounce every track (and optional master) in `project` to `out_dir` in WAV, FLAC, OGG, MP3,
/// or AIFF format in a single full-graph pass.
pub fn bounce_project_stems_with_format(
    project: &ProjectConfig,
    out_dir: &Path,
    options: &StemBounceOptions,
    format: summoner_project::export::StemExportFormat,
) -> Result<StemBounceReport, String> {
    if format == summoner_project::export::StemExportFormat::Wav {
        return bounce_project_stems_to_wav(project, out_dir, options);
    }
    if options.bit_depth != 16 && options.bit_depth != 24 {
        return Err(format!(
            "Unsupported bit depth {}: expected 16 or 24",
            options.bit_depth
        ));
    }
    std::fs::create_dir_all(out_dir).map_err(|e| {
        format!(
            "Failed to create stem output dir '{}': {}",
            out_dir.display(),
            e
        )
    })?;

    let mut proj_for_rate = project.clone();
    proj_for_rate.transport.sample_rate = options.sample_rate.max(8_000);
    for tc in &mut proj_for_rate.tracks {
        tc.soloed = false;
    }
    let sr = proj_for_rate.transport.sample_rate;
    let bpm_tag = proj_for_rate.transport.bpm.round() as u32;
    let num_frames = options
        .explicit_frames
        .unwrap_or_else(|| default_render_frames(&proj_for_rate));
    let num_tracks = proj_for_rate.tracks.len();
    let ext = format.extension();
    let prefix = options
        .filename_prefix
        .as_deref()
        .map(sanitize_stem_slug)
        .filter(|s| !s.is_empty());

    let make_name = |idx: usize, label: &str| -> String {
        let slug = sanitize_stem_slug(label);
        match &prefix {
            Some(p) => format!(
                "{}__{:02}_{}_{}bpm_{}bit_{}hz.{}",
                p, idx, slug, bpm_tag, options.bit_depth, sr, ext
            ),
            None => format!(
                "{:02}_{}_{}bpm_{}bit_{}hz.{}",
                idx, slug, bpm_tag, options.bit_depth, sr, ext
            ),
        }
    };

    let stem_files: Vec<std::path::PathBuf> = proj_for_rate
        .tracks
        .iter()
        .enumerate()
        .map(|(i, tc)| out_dir.join(make_name(i + 1, &tc.name)))
        .collect();

    let master_file = if let Some(ref mp) = options.master_wav_path {
        Some(mp.with_extension(ext))
    } else if options.include_master {
        Some(out_dir.join(make_name(0, "master")))
    } else {
        None
    };

    const BLOCK_SIZE: usize = 64;
    let mut runner = GraphRunner::new(&proj_for_rate);
    let mut transport = Transport::new(sr, proj_for_rate.transport.bpm);
    transport.play();

    let mut out_l = [0.0f32; BLOCK_SIZE];
    let mut out_r = [0.0f32; BLOCK_SIZE];
    let mut stem_bufs: Vec<Vec<f32>> = (0..num_tracks)
        .map(|_| Vec::with_capacity(num_frames * 2))
        .collect();
    let mut master_buf: Option<Vec<f32>> = master_file
        .as_ref()
        .map(|_| Vec::with_capacity(num_frames * 2));

    let mut frames_processed = 0usize;
    while frames_processed < num_frames {
        let block_frames = (num_frames - frames_processed).min(BLOCK_SIZE);
        out_l[..block_frames].fill(0.0);
        out_r[..block_frames].fill(0.0);
        let ctx = ProcessContext::from_transport(&transport);
        {
            let _guard = AllocGuard::new();
            runner.process_block(
                block_frames,
                &ctx,
                &mut [&mut out_l[..block_frames], &mut out_r[..block_frames]],
            );
        }
        for (t_idx, buf) in stem_bufs.iter_mut().enumerate() {
            if let Some((sl, sr_ch)) = runner.track_post_fader_block(t_idx, block_frames) {
                for f in 0..block_frames {
                    buf.push(sl[f]);
                    buf.push(sr_ch[f]);
                }
            } else {
                for _ in 0..block_frames {
                    buf.push(0.0);
                    buf.push(0.0);
                }
            }
        }
        if let Some(ref mut mb) = master_buf {
            for f in 0..block_frames {
                mb.push(out_l[f]);
                mb.push(out_r[f]);
            }
        }
        transport.advance_frames(block_frames as u64);
        frames_processed += block_frames;
    }

    let settings = build_project_export_settings(
        project,
        sr,
        options.bit_depth,
        options.target_lufs,
        options.dither_mode,
    );
    for (path, buf) in stem_files.iter().zip(stem_bufs.iter_mut()) {
        apply_lufs_and_dither(
            buf,
            options.bit_depth,
            options.target_lufs,
            options.dither_mode,
        );
        summoner_project::export::write_audio_file_with_settings(path, buf, sr, 2, ext, &settings)?;
    }
    if let (Some(mp), Some(mut mb)) = (master_file.as_ref(), master_buf) {
        apply_lufs_and_dither(
            &mut mb,
            options.bit_depth,
            options.target_lufs,
            options.dither_mode,
        );
        summoner_project::export::write_audio_file_with_settings(mp, &mb, sr, 2, ext, &settings)?;
    }

    Ok(StemBounceReport {
        stem_files,
        master_file,
        frames: num_frames,
        sample_rate: sr,
        bit_depth: options.bit_depth,
    })
}

/// Deterministically render a `ProjectConfig` to a WAV file on disk using `GraphRunner`.
pub fn render_project_to_wav<P: AsRef<Path>>(
    project: &ProjectConfig,
    out_wav_path: P,
    explicit_frames: Option<usize>,
    param_bus: Option<Arc<ParamBus>>,
) -> Result<usize, String> {
    let options = WavRenderOptions {
        explicit_frames,
        param_bus,
        ..Default::default()
    };
    render_project_to_wav_with_options(project, out_wav_path, &options)
}

/// Render each track in `project` to an interleaved stereo buffer `[L0, R0, L1, R1, ...]`
/// at `sample_rate` in a **single** full-graph pass (preserving return sends, subgroup buses,
/// folder routing, and sidechain ducking while running N× faster than isolated per-track passes).
pub fn render_project_track_stems(
    project: &ProjectConfig,
    sample_rate: u32,
    explicit_frames: Option<usize>,
) -> Vec<Vec<f32>> {
    let mut proj_for_rate = project.clone();
    proj_for_rate.transport.sample_rate = sample_rate;
    // Clear solo flags so all unmuted tracks render their full stem in one pass.
    for tc in &mut proj_for_rate.tracks {
        tc.soloed = false;
    }
    let num_frames = explicit_frames.unwrap_or_else(|| default_render_frames(&proj_for_rate));
    let num_tracks = proj_for_rate.tracks.len();

    const BLOCK_SIZE: usize = 64;
    let mut stems: Vec<Vec<f32>> = (0..num_tracks)
        .map(|_| Vec::with_capacity(num_frames * 2))
        .collect();

    if num_tracks == 0 || num_frames == 0 {
        return stems;
    }

    let mut runner = GraphRunner::new(&proj_for_rate);
    let mut transport = Transport::new(sample_rate, proj_for_rate.transport.bpm);
    transport.play();

    let mut out_l = [0.0f32; BLOCK_SIZE];
    let mut out_r = [0.0f32; BLOCK_SIZE];
    let mut frames_processed = 0usize;

    while frames_processed < num_frames {
        let block_frames = (num_frames - frames_processed).min(BLOCK_SIZE);
        out_l[..block_frames].fill(0.0);
        out_r[..block_frames].fill(0.0);
        let ctx = ProcessContext::from_transport(&transport);
        {
            let _guard = AllocGuard::new();
            runner.process_block(
                block_frames,
                &ctx,
                &mut [&mut out_l[..block_frames], &mut out_r[..block_frames]],
            );
        }
        for (t_idx, stem) in stems.iter_mut().enumerate() {
            if let Some((sl, sr)) = runner.track_post_fader_block(t_idx, block_frames) {
                for f in 0..block_frames {
                    stem.push(sl[f]);
                    stem.push(sr[f]);
                }
            } else {
                for _ in 0..block_frames {
                    stem.push(0.0);
                    stem.push(0.0);
                }
            }
        }
        transport.advance_frames(block_frames as u64);
        frames_processed += block_frames;
    }

    stems
}

/// Configuration for efficient single-pass multi-track stem bouncing to WAV.
#[derive(Debug, Clone)]
pub struct StemBounceOptions {
    pub sample_rate: u32,
    pub bit_depth: u16,
    pub explicit_frames: Option<usize>,
    pub include_master: bool,
    pub master_wav_path: Option<std::path::PathBuf>,
    pub target_lufs: Option<f32>,
    pub dither_mode: summoner_project::export::DitherMode,
    pub filename_prefix: Option<String>,
}

impl Default for StemBounceOptions {
    fn default() -> Self {
        Self {
            sample_rate: 48_000,
            bit_depth: 24,
            explicit_frames: None,
            include_master: false,
            master_wav_path: None,
            target_lufs: None,
            dither_mode: summoner_project::export::DitherMode::None,
            filename_prefix: None,
        }
    }
}

/// Summary returned by [`bounce_project_stems_to_wav`].
#[derive(Debug, Clone)]
pub struct StemBounceReport {
    pub stem_files: Vec<std::path::PathBuf>,
    pub master_file: Option<std::path::PathBuf>,
    pub frames: usize,
    pub sample_rate: u32,
    pub bit_depth: u16,
}

fn sanitize_stem_slug(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_sep = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_sep = false;
        } else if !prev_sep && !out.is_empty() {
            out.push('_');
            prev_sep = true;
        }
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        "track".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Bounce every track in `project` into its own stereo WAV file in `out_dir` in a **single**
/// full-graph pass. Streams directly to disk with O(N_tracks) constant RAM when no loudness
/// normalization or whole-buffer dithering is requested; otherwise normalizes/dithers per stem.
pub fn bounce_project_stems_to_wav(
    project: &ProjectConfig,
    out_dir: &Path,
    options: &StemBounceOptions,
) -> Result<StemBounceReport, String> {
    if options.bit_depth != 16 && options.bit_depth != 24 {
        return Err(format!(
            "Unsupported bit depth {}: expected 16 or 24",
            options.bit_depth
        ));
    }
    std::fs::create_dir_all(out_dir).map_err(|e| {
        format!(
            "Failed to create stem output dir '{}': {}",
            out_dir.display(),
            e
        )
    })?;

    let mut proj_for_rate = project.clone();
    proj_for_rate.transport.sample_rate = options.sample_rate.max(8_000);
    for tc in &mut proj_for_rate.tracks {
        tc.soloed = false;
    }
    let sr = proj_for_rate.transport.sample_rate;
    let bpm_tag = proj_for_rate.transport.bpm.round() as u32;
    let num_frames = options
        .explicit_frames
        .unwrap_or_else(|| default_render_frames(&proj_for_rate));
    let num_tracks = proj_for_rate.tracks.len();
    let prefix = options
        .filename_prefix
        .as_deref()
        .map(sanitize_stem_slug)
        .filter(|s| !s.is_empty());

    let make_name = |idx: usize, label: &str| -> String {
        let slug = sanitize_stem_slug(label);
        match &prefix {
            Some(p) => format!(
                "{}__{:02}_{}_{}bpm_{}bit_{}hz.wav",
                p, idx, slug, bpm_tag, options.bit_depth, sr
            ),
            None => format!(
                "{:02}_{}_{}bpm_{}bit_{}hz.wav",
                idx, slug, bpm_tag, options.bit_depth, sr
            ),
        }
    };

    let stem_files: Vec<std::path::PathBuf> = proj_for_rate
        .tracks
        .iter()
        .enumerate()
        .map(|(i, tc)| out_dir.join(make_name(i + 1, &tc.name)))
        .collect();

    let master_file = if let Some(ref mp) = options.master_wav_path {
        if let Some(parent) = mp.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create master output dir: {}", e))?;
            }
        }
        Some(mp.clone())
    } else if options.include_master {
        Some(out_dir.join(make_name(0, "master")))
    } else {
        None
    };

    const BLOCK_SIZE: usize = 64;
    let mut runner = GraphRunner::new(&proj_for_rate);
    let mut transport = Transport::new(sr, proj_for_rate.transport.bpm);
    transport.play();

    let mut out_l = [0.0f32; BLOCK_SIZE];
    let mut out_r = [0.0f32; BLOCK_SIZE];
    let need_buffer = options.target_lufs.is_some()
        || options.dither_mode != summoner_project::export::DitherMode::None;

    if !need_buffer {
        // Streaming zero-buffer path: constant O(N_tracks) RAM regardless of song length.
        let mut stem_writers: Vec<WavWriter> = Vec::with_capacity(num_tracks);
        for path in &stem_files {
            let w = WavWriter::create_with_bit_depth(path, sr, 2, options.bit_depth)
                .map_err(|e| format!("Failed to create stem WAV '{}': {}", path.display(), e))?;
            stem_writers.push(w);
        }
        let mut master_writer = match &master_file {
            Some(mp) => Some(
                WavWriter::create_with_bit_depth(mp, sr, 2, options.bit_depth).map_err(|e| {
                    format!("Failed to create master WAV '{}': {}", mp.display(), e)
                })?,
            ),
            None => None,
        };

        let mut interleaved_blk = [0.0f32; BLOCK_SIZE * 2];
        let mut frames_processed = 0usize;
        while frames_processed < num_frames {
            let block_frames = (num_frames - frames_processed).min(BLOCK_SIZE);
            out_l[..block_frames].fill(0.0);
            out_r[..block_frames].fill(0.0);
            let ctx = ProcessContext::from_transport(&transport);
            {
                let _guard = AllocGuard::new();
                runner.process_block(
                    block_frames,
                    &ctx,
                    &mut [&mut out_l[..block_frames], &mut out_r[..block_frames]],
                );
            }
            for (t_idx, writer) in stem_writers.iter_mut().enumerate() {
                if let Some((sl, sr_ch)) = runner.track_post_fader_block(t_idx, block_frames) {
                    for f in 0..block_frames {
                        interleaved_blk[f * 2] = sl[f];
                        interleaved_blk[f * 2 + 1] = sr_ch[f];
                    }
                } else {
                    interleaved_blk[..block_frames * 2].fill(0.0);
                }
                writer
                    .write_interleaved_samples(&interleaved_blk[..block_frames * 2])
                    .map_err(|e| format!("Failed to write stem block: {}", e))?;
            }
            if let Some(ref mut mw) = master_writer {
                for f in 0..block_frames {
                    interleaved_blk[f * 2] = out_l[f];
                    interleaved_blk[f * 2 + 1] = out_r[f];
                }
                mw.write_interleaved_samples(&interleaved_blk[..block_frames * 2])
                    .map_err(|e| format!("Failed to write master block: {}", e))?;
            }
            transport.advance_frames(block_frames as u64);
            frames_processed += block_frames;
        }
        for w in stem_writers {
            w.finalize()
                .map_err(|e| format!("Failed to finalize stem WAV: {}", e))?;
        }
        if let Some(mw) = master_writer {
            mw.finalize()
                .map_err(|e| format!("Failed to finalize master WAV: {}", e))?;
        }
    } else {
        // Single-pass buffered path for LUFS normalization and/or dithering.
        let mut stem_bufs: Vec<Vec<f32>> = (0..num_tracks)
            .map(|_| Vec::with_capacity(num_frames * 2))
            .collect();
        let mut master_buf: Option<Vec<f32>> = master_file
            .as_ref()
            .map(|_| Vec::with_capacity(num_frames * 2));

        let mut frames_processed = 0usize;
        while frames_processed < num_frames {
            let block_frames = (num_frames - frames_processed).min(BLOCK_SIZE);
            out_l[..block_frames].fill(0.0);
            out_r[..block_frames].fill(0.0);
            let ctx = ProcessContext::from_transport(&transport);
            {
                let _guard = AllocGuard::new();
                runner.process_block(
                    block_frames,
                    &ctx,
                    &mut [&mut out_l[..block_frames], &mut out_r[..block_frames]],
                );
            }
            for (t_idx, buf) in stem_bufs.iter_mut().enumerate() {
                if let Some((sl, sr_ch)) = runner.track_post_fader_block(t_idx, block_frames) {
                    for f in 0..block_frames {
                        buf.push(sl[f]);
                        buf.push(sr_ch[f]);
                    }
                } else {
                    for _ in 0..block_frames {
                        buf.push(0.0);
                        buf.push(0.0);
                    }
                }
            }
            if let Some(ref mut mb) = master_buf {
                for f in 0..block_frames {
                    mb.push(out_l[f]);
                    mb.push(out_r[f]);
                }
            }
            transport.advance_frames(block_frames as u64);
            frames_processed += block_frames;
        }

        let write_buf = |path: &Path, buf: &mut [f32]| -> Result<(), String> {
            apply_lufs_and_dither(
                buf,
                options.bit_depth,
                options.target_lufs,
                options.dither_mode,
            );
            let mut w = WavWriter::create_with_bit_depth(path, sr, 2, options.bit_depth)
                .map_err(|e| format!("Failed to create WAV '{}': {}", path.display(), e))?;
            w.write_interleaved_samples(buf)
                .map_err(|e| format!("Failed to write WAV '{}': {}", path.display(), e))?;
            w.finalize()
                .map_err(|e| format!("Failed to finalize WAV '{}': {}", path.display(), e))?;
            Ok(())
        };

        for (path, buf) in stem_files.iter().zip(stem_bufs.iter_mut()) {
            write_buf(path, buf)?;
        }
        if let (Some(mp), Some(mut mb)) = (master_file.as_ref(), master_buf) {
            write_buf(mp, &mut mb)?;
        }
    }

    Ok(StemBounceReport {
        stem_files,
        master_file,
        frames: num_frames,
        sample_rate: sr,
        bit_depth: options.bit_depth,
    })
}

/// Freeze a track by offline-rendering its synthesis, audio clips, and insert FX into an
/// interleaved stereo buffer on `track.frozen_buffer`, leaving channel-strip gain, pan, and
/// sends live while marking `track.is_frozen = true`.
pub fn freeze_track_in_place(
    project: &mut ProjectConfig,
    track_id: u64,
    explicit_frames: Option<usize>,
) -> Result<usize, String> {
    let orig_track = project
        .tracks
        .iter()
        .find(|t| t.id == track_id)
        .cloned()
        .ok_or_else(|| format!("Track {} not found for freeze", track_id))?;

    let mut single_proj = project.clone();
    let mut freeze_tc = orig_track;
    freeze_tc.muted = false;
    freeze_tc.soloed = false;
    freeze_tc.is_frozen = false;
    freeze_tc.frozen_buffer = None;
    freeze_tc.gain = 1.0;
    freeze_tc.pan = 0.0;
    freeze_tc.phase_flip = false;
    freeze_tc.input_gain_db = 0.0;
    freeze_tc.output_gain_db = 0.0;
    freeze_tc.send_to_master = true;
    freeze_tc.bus_target = None;
    freeze_tc.sends.clear();
    freeze_tc.send_level = 0.0;
    single_proj.tracks = vec![freeze_tc];
    single_proj.master_nodes.clear();
    single_proj.macro_bindings.clear();
    single_proj.sidechain_routes.clear();
    single_proj.modulation_links.clear();
    single_proj.transport.master_trim_db = 0.0;
    single_proj.automation_lanes.retain(|l| {
        let lower = l.param_id.to_ascii_lowercase();
        l.track_id == track_id
            && lower != "track.gain"
            && lower != "track.pan"
            && lower != "track.send"
            && !lower.starts_with("send.")
    });

    let num_frames = explicit_frames.unwrap_or_else(|| default_render_frames(&single_proj));
    let sample_rate = single_proj.transport.sample_rate;
    let bpm = single_proj.transport.bpm;
    let mut runner = GraphRunner::new(&single_proj);
    let mut transport = Transport::new(sample_rate, bpm);
    transport.play();

    const BLOCK_SIZE: usize = 64;
    let mut out_l = [0.0f32; BLOCK_SIZE];
    let mut out_r = [0.0f32; BLOCK_SIZE];
    let mut interleaved = Vec::with_capacity(num_frames * 2);

    let mut frames_processed = 0usize;
    while frames_processed < num_frames {
        let block_frames = (num_frames - frames_processed).min(BLOCK_SIZE);
        out_l[..block_frames].fill(0.0);
        out_r[..block_frames].fill(0.0);
        let ctx = ProcessContext::from_transport(&transport);
        {
            let _guard = AllocGuard::new();
            runner.process_block(
                block_frames,
                &ctx,
                &mut [&mut out_l[..block_frames], &mut out_r[..block_frames]],
            );
        }
        for f in 0..block_frames {
            interleaved.push(out_l[f]);
            interleaved.push(out_r[f]);
        }
        transport.advance_frames(block_frames as u64);
        frames_processed += block_frames;
    }

    if let Some(target_track) = project.tracks.iter_mut().find(|t| t.id == track_id) {
        target_track.frozen_buffer = Some(interleaved);
        target_track.is_frozen = true;
    }

    Ok(frames_processed)
}

/// Unfreeze a track and drop its pre-rendered freeze buffer so live synthesis/FX run again.
pub fn unfreeze_track(project: &mut ProjectConfig, track_id: u64) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    track.is_frozen = false;
    track.frozen_buffer = None;
    true
}

// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Offline audio clip manipulation helpers (`auto-slice` and `stem-split`) shared by CLI and GUI.

use std::path::{Path, PathBuf};
use summoner_dsp::sampler::{load_sample_file, SampleBuffer};
use summoner_dsp::slicer::{AutoSlicer, SliceAlgorithm};
use summoner_dsp::stem_separator::StemSeparator;
use summoner_project::audio_clip::{AudioClipConfig, ClipWarpMarker};
use summoner_project::schema::{ProjectConfig, TrackConfig};

/// Transient-detection algorithm exposed to `summoner_ui` without leaking `summoner_dsp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioSliceMode {
    EnergyDerivative,
    SpectralFlux,
    Onnx,
}

impl AudioSliceMode {
    fn to_dsp(self) -> SliceAlgorithm {
        match self {
            AudioSliceMode::EnergyDerivative => SliceAlgorithm::EnergyDerivative,
            AudioSliceMode::SpectralFlux => SliceAlgorithm::SpectralFlux,
            AudioSliceMode::Onnx => SliceAlgorithm::Onnx,
        }
    }
}

fn resolve_clip_audio_path<'a>(
    project: &'a ProjectConfig,
    clip: &'a AudioClipConfig,
) -> Option<&'a Path> {
    let raw = clip.file_path.as_deref().or_else(|| {
        project
            .assets
            .iter()
            .find(|a| a.id == clip.asset_id)
            .map(|a| a.path.as_str())
    })?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(Path::new(trimmed))
    }
}

fn downmix_to_mono_slice(
    buffer: &SampleBuffer,
    start_frame: usize,
    frame_count: usize,
) -> SampleBuffer {
    let ch = buffer.channels.max(1);
    let total_frames = buffer.data.len() / ch;
    let safe_start = start_frame.min(total_frames);
    let safe_end = safe_start.saturating_add(frame_count).min(total_frames);
    let len = safe_end.saturating_sub(safe_start);
    let mut mono = Vec::with_capacity(len);
    for f in safe_start..safe_end {
        let base = f * ch;
        let mut sum = 0.0f32;
        for c in 0..ch {
            sum += buffer.data[base + c];
        }
        mono.push(sum / ch as f32);
    }
    SampleBuffer::new(mono, buffer.sample_rate, 1)
}

fn sanitize_slug(raw: &str) -> String {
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
        "clip".to_string()
    } else {
        trimmed.to_string()
    }
}

fn write_sample_buffer_wav(path: &Path, buf: &SampleBuffer) -> Result<(), String> {
    let spec = hound::WavSpec {
        channels: buf.channels.max(1) as u16,
        sample_rate: buf.sample_rate.max(1),
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec)
        .map_err(|e| format!("Failed to create stem WAV '{}': {e}", path.display()))?;
    for &sample in &buf.data {
        let pcm = (sample.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
        writer
            .write_sample(pcm)
            .map_err(|e| format!("Failed to write stem sample: {e}"))?;
    }
    writer
        .finalize()
        .map_err(|e| format!("Failed to finalize stem WAV '{}': {e}", path.display()))
}

/// Detect transients in an audio clip via `AutoSlicer` and replace it with non-destructive
/// contiguous sliced `AudioClipConfig` regions sharing the same source audio file.
///
/// Returns the number of resulting slices (`>= 1`) or an error if the source file cannot be read
/// or no audio energy/transients are detected.
pub fn auto_slice_audio_clip(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    threshold: f32,
    mode: AudioSliceMode,
) -> Result<usize, String> {
    let (clip_snapshot, path_buf) = {
        let track = project
            .tracks
            .iter()
            .find(|t| t.id == track_id)
            .ok_or_else(|| format!("Track {track_id} not found"))?;
        let clip = track
            .audio_clips
            .get(clip_idx)
            .ok_or_else(|| format!("Audio clip {clip_idx} not found on track {track_id}"))?;
        let path = resolve_clip_audio_path(project, clip)
            .ok_or_else(|| format!("Audio clip '{}' has no source file path", clip.name))?;
        (clip.clone(), path.to_path_buf())
    };

    let buffer = load_sample_file(&path_buf)
        .map_err(|e| format!("Failed to load audio '{}': {e}", path_buf.display()))?;
    let ch = buffer.channels.max(1);
    let total_frames = buffer.data.len() / ch;
    if total_frames == 0 {
        return Err("Source audio file is empty".to_string());
    }

    let start_frame = (clip_snapshot.offset_frames as usize).min(total_frames);
    let region_frames = clip_snapshot
        .duration_frames
        .map(|d| (d as usize).min(total_frames.saturating_sub(start_frame)))
        .unwrap_or_else(|| total_frames.saturating_sub(start_frame));
    if region_frames == 0 {
        return Err("Clip region has zero audio frames".to_string());
    }

    // Downmix to mono so AutoSlicer indices are exact frame offsets.
    let mono = downmix_to_mono_slice(&buffer, start_frame, region_frames);
    let slicer = AutoSlicer::new(threshold.clamp(0.01, 0.95), mode.to_dsp());
    let mut slices = slicer.detect_slices(&mono);
    slices.retain(|s| s.end_sample > s.start_sample);
    if slices.is_empty() {
        return Err("No transient slices detected at current threshold".to_string());
    }

    // Partition cleanly if multiple slices were detected so each region covers its onset window.
    let denom = region_frames as f64;
    let clip_dur_beats = clip_snapshot.duration_beats.max(0.25);
    let mut new_clips = Vec::with_capacity(slices.len());

    if slices.len() == 1 {
        let mut updated = clip_snapshot.clone();
        let abs_frame = (start_frame + slices[0].start_sample) as u64;
        updated.warp_markers = vec![ClipWarpMarker {
            source_frame: abs_frame,
            target_beat: 0.0,
            transient_strength: 1.0,
            locked: false,
        }];
        new_clips.push(updated);
    } else {
        for (i, marker) in slices.iter().enumerate() {
            let local_start = marker.start_sample.min(region_frames);
            let local_end = if i + 1 < slices.len() {
                slices[i + 1].start_sample.max(local_start + 1)
            } else {
                marker.end_sample.max(local_start + 1)
            }
            .min(region_frames);
            let slice_frames = local_end.saturating_sub(local_start);
            if slice_frames == 0 {
                continue;
            }
            let rel_start_frac = local_start as f64 / denom;
            let rel_dur_frac = slice_frames as f64 / denom;
            let slice_start_beat = clip_snapshot.start_beat + rel_start_frac * clip_dur_beats;
            let slice_dur_beats = (rel_dur_frac * clip_dur_beats).max(0.0625);

            let mut sc = clip_snapshot.clone();
            sc.id = format!("{}_s{}", clip_snapshot.id, i + 1);
            sc.name = format!("{} [{}]", clip_snapshot.name, i + 1);
            sc.start_beat = slice_start_beat;
            sc.duration_beats = slice_dur_beats;
            sc.offset_frames = (start_frame + local_start) as u64;
            sc.duration_frames = Some(slice_frames as u64);
            sc.loop_enabled = false;
            sc.loop_length_beats = slice_dur_beats;
            sc.warp_markers = vec![ClipWarpMarker {
                source_frame: (start_frame + local_start) as u64,
                target_beat: 0.0,
                transient_strength: 1.0,
                locked: false,
            }];
            new_clips.push(sc);
        }
    }

    if new_clips.is_empty() {
        return Err("Auto-slice produced no valid clip segments".to_string());
    }
    let slice_count = new_clips.len();

    let track = project
        .tracks
        .iter_mut()
        .find(|t| t.id == track_id)
        .ok_or_else(|| format!("Track {track_id} disappeared"))?;
    if clip_idx >= track.audio_clips.len() {
        return Err("Audio clip index out of bounds".to_string());
    }
    track.audio_clips.splice(clip_idx..=clip_idx, new_clips);
    Ok(slice_count)
}

/// Separate an audio clip into 4 stem WAV files (`drums`, `bass`, `melody`, `other`) using
/// `StemSeparator`, mute the original clip, and append 4 stem tracks to `project`.
///
/// Returns the IDs of the 4 newly created tracks in `[drums, bass, melody, other]` order.
pub fn stem_split_audio_clip(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    output_dir: Option<&Path>,
) -> Result<Vec<u64>, String> {
    let (clip_snapshot, path_buf, parent_gain, parent_root, parent_scale) = {
        let track = project
            .tracks
            .iter()
            .find(|t| t.id == track_id)
            .ok_or_else(|| format!("Track {track_id} not found"))?;
        let clip = track
            .audio_clips
            .get(clip_idx)
            .ok_or_else(|| format!("Audio clip {clip_idx} not found on track {track_id}"))?;
        let path = resolve_clip_audio_path(project, clip)
            .ok_or_else(|| format!("Audio clip '{}' has no source file path", clip.name))?;
        (
            clip.clone(),
            path.to_path_buf(),
            track.gain,
            track.root_note,
            track.scale_type.clone(),
        )
    };

    let buffer = load_sample_file(&path_buf)
        .map_err(|e| format!("Failed to load audio '{}': {e}", path_buf.display()))?;
    let stems = StemSeparator::new().separate_stems(&buffer);

    let slug = sanitize_slug(&clip_snapshot.name);
    let out_dir: PathBuf = if let Some(explicit) = output_dir {
        explicit.to_path_buf()
    } else if let Some(parent) = path_buf.parent().filter(|p| !p.as_os_str().is_empty()) {
        let candidate = parent.join(format!("{slug}_stems"));
        if std::fs::create_dir_all(&candidate).is_ok() {
            candidate
        } else {
            std::env::temp_dir().join("summoner_stems").join(&slug)
        }
    } else {
        std::env::temp_dir().join("summoner_stems").join(&slug)
    };
    std::fs::create_dir_all(&out_dir)
        .map_err(|e| format!("Failed to create stem dir '{}': {e}", out_dir.display()))?;

    let order: [(&str, &str, [u8; 3]); 4] = [
        ("drums", "Drums", [235, 110, 82]),
        ("bass", "Bass", [92, 164, 240]),
        ("melody", "Melody", [158, 128, 246]),
        ("other", "Other", [96, 200, 148]),
    ];

    let mut written_paths: Vec<(&str, [u8; 3], PathBuf)> = Vec::with_capacity(4);
    for (stem_key, label, color) in order {
        if let Some(stem_buf) = stems.get(stem_key) {
            let file_path = out_dir.join(format!("{slug}_{stem_key}.wav"));
            write_sample_buffer_wav(&file_path, stem_buf)?;
            written_paths.push((label, color, file_path));
        }
    }
    if written_paths.is_empty() {
        return Err("Stem separation produced no output stems".to_string());
    }

    // Mute original clip so the 4 stems don't double against it.
    if let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) {
        if let Some(orig) = track.audio_clips.get_mut(clip_idx) {
            orig.muted = true;
        }
    }

    let mut created_ids = Vec::with_capacity(written_paths.len());
    for (label, color, file_path) in written_paths {
        let new_id = project.next_track_id();
        let mut sc = clip_snapshot.clone();
        sc.id = format!("{}_{}", clip_snapshot.id, label.to_ascii_lowercase());
        sc.name = format!("{} ({label})", clip_snapshot.name);
        sc.asset_id = sc.id.clone();
        sc.file_path = Some(file_path.to_string_lossy().into_owned());
        sc.muted = false;
        sc.color = Some(color);

        project.tracks.push(TrackConfig {
            id: new_id,
            name: format!("{} ({label})", clip_snapshot.name),
            gain: parent_gain,
            color: Some(color),
            root_note: parent_root,
            scale_type: parent_scale.clone(),
            audio_clips: vec![sc],
            ..Default::default()
        });
        created_ids.push(new_id);
    }

    Ok(created_ids)
}

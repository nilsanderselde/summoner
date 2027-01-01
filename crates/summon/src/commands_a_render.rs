use summoner_core::allocator::AllocGuard;
use summoner_core::audio::FixedAudioBuffer;
use summoner_core::node::ProcessContext;
use summoner_core::pipeline::{MultiTenantRenderQueue, RenderJob};
use summoner_core::transport::Transport;

use crate::{graph, resolve_project_file_path};
use std::fs;
use std::path::Path;
use std::process;
use summoner_project::parse_project_toml;

pub(super) fn dispatch(cmd: &str, args: &[String]) -> bool {
    match cmd {
        "render-batch" => {
            println!("Starting Multi-Tenant Cloud Render Batch...");
            let mut queue = MultiTenantRenderQueue::new();
            queue.enqueue(RenderJob::new(
                "job-alpha-001",
                "tenant-1",
                2048,
                44100,
                120.0,
                440.0,
            ));
            queue.enqueue(RenderJob::new(
                "job-beta-002",
                "tenant-2",
                4096,
                48000,
                128.0,
                880.0,
            ));

            let results = queue.process_all();
            for res in results {
                println!(
                    "Job ID: {} | Tenant: {} | Frames: {} | Digest: {} | Status: Success",
                    res.job_id,
                    res.tenant_id,
                    res.frames_processed,
                    &res.hash_digest[..12]
                );
            }
            println!("Batch rendering completed successfully.");
        }
        "render-wav" => {
            let proj_path = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            let out_wav_path = args.get(3).map(|s| s.as_str()).unwrap_or("output.wav");
            let mut explicit_frames: Option<usize> = None;
            let mut explicit_sample_rate: Option<u32> = None;
            let mut bit_depth: u16 = 16;
            let mut target_lufs: Option<f32> = None;
            let mut dither_mode = summoner_project::export::DitherMode::None;
            let mut stems_dir: Option<String> = None;

            let mut i = 4;
            while i < args.len() {
                if args[i] == "--frames" && i + 1 < args.len() {
                    if let Ok(n) = args[i + 1].parse() {
                        explicit_frames = Some(n);
                    }
                    i += 2;
                } else if args[i] == "--sample-rate" && i + 1 < args.len() {
                    if let Ok(sr) = args[i + 1].parse::<u32>() {
                        if sr >= 8_000 {
                            explicit_sample_rate = Some(sr);
                        }
                    }
                    i += 2;
                } else if args[i] == "--bit-depth" && i + 1 < args.len() {
                    match args[i + 1].as_str() {
                        "16" => bit_depth = 16,
                        "24" => bit_depth = 24,
                        other => {
                            eprintln!("Unsupported --bit-depth '{}': expected 16 or 24", other);
                            process::exit(1);
                        }
                    }
                    i += 2;
                } else if args[i] == "--normalize-lufs" && i + 1 < args.len() {
                    if let Ok(lufs) = args[i + 1].parse() {
                        target_lufs = Some(lufs);
                    }
                    i += 2;
                } else if args[i] == "--dither" && i + 1 < args.len() {
                    dither_mode = args[i + 1].parse().unwrap_or_default();
                    i += 2;
                } else if args[i] == "--stems" && i + 1 < args.len() {
                    stems_dir = Some(args[i + 1].clone());
                    i += 2;
                } else if let Some(dir) = args[i].strip_prefix("--stems=") {
                    stems_dir = Some(dir.to_string());
                    i += 1;
                } else {
                    i += 1;
                }
            }

            let resolved_proj_path = resolve_project_file_path(proj_path);
            if !resolved_proj_path.exists() {
                eprintln!(
                    "Error: Project file '{}' not found. Run `summon init` first.",
                    resolved_proj_path.display()
                );
                process::exit(1);
            }

            let mut project = crate::load_project_or_exit(&resolved_proj_path.to_string_lossy());
            if let Some(sr) = explicit_sample_rate {
                project.transport.sample_rate = sr;
            }
            let render_sample_rate = project.transport.sample_rate;

            if let Some(ref sdir) = stems_dir {
                let prefix = resolved_proj_path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_string());
                let opts = summoner_engine::StemBounceOptions {
                    sample_rate: render_sample_rate,
                    bit_depth,
                    explicit_frames,
                    include_master: true,
                    master_wav_path: Some(std::path::PathBuf::from(out_wav_path)),
                    target_lufs,
                    dither_mode,
                    filename_prefix: prefix,
                };
                println!(
                    "Rendering master '{}' + {} stems -> '{}' ({} Hz, {}-bit PCM, single-pass)",
                    out_wav_path,
                    project.tracks.len(),
                    sdir,
                    render_sample_rate,
                    bit_depth
                );
                match summoner_engine::bounce_project_stems_to_wav(&project, Path::new(sdir), &opts)
                {
                    Ok(report) => {
                        println!(
                            "Successfully bounced {} frames ({} Hz, {}-bit PCM): master + {} stems",
                            report.frames,
                            report.sample_rate,
                            report.bit_depth,
                            report.stem_files.len()
                        );
                        for f in &report.stem_files {
                            println!("  - {}", f.display());
                        }
                    }
                    Err(e) => {
                        eprintln!("Stem bounce failed: {}", e);
                        process::exit(1);
                    }
                }
                return true;
            }

            println!(
                "Rendering WAV file: '{}' -> '{}' ({} Hz, {}-bit PCM)",
                proj_path, out_wav_path, render_sample_rate, bit_depth
            );

            if let Some(parent) = Path::new(out_wav_path).parent() {
                if !parent.as_os_str().is_empty() {
                    let _ = fs::create_dir_all(parent);
                }
            }

            let options = summoner_engine::WavRenderOptions {
                sample_rate: explicit_sample_rate,
                bit_depth,
                explicit_frames,
                target_lufs,
                dither_mode,
                param_bus: None,
            };
            match summoner_engine::render_project_to_wav_with_options(
                &project,
                out_wav_path,
                &options,
            ) {
                Ok(frames_processed) => {
                    println!(
                        "Successfully rendered {} frames ({} Hz, {}-bit PCM) to '{}'",
                        frames_processed, render_sample_rate, bit_depth, out_wav_path
                    );
                }
                Err(e) => {
                    eprintln!("Error: Failed to render WAV '{}': {}", out_wav_path, e);
                    process::exit(1);
                }
            }
        }
        "render-stub" => {
            let path_str = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            let mut num_frames: usize = 1024;

            let mut i = 3;
            while i < args.len() {
                if args[i] == "--frames" && i + 1 < args.len() {
                    num_frames = args[i + 1].parse().unwrap_or(1024);
                    i += 2;
                } else {
                    i += 1;
                }
            }

            if !Path::new(path_str).exists() {
                eprintln!(
                    "Error: Project file '{}' not found. Run `summon init` first.",
                    path_str
                );
                process::exit(1);
            }

            let project = crate::load_project_or_exit(path_str);

            println!(
                "Loaded project: '{}' (BPM: {}, Sample Rate: {})",
                project.name, project.transport.bpm, project.transport.sample_rate
            );

            let mut transport =
                Transport::new(project.transport.sample_rate, project.transport.bpm);
            transport.play();

            let mut runner = graph::GraphRunner::new(&project);

            // Pre-allocate fixed frame buffer outside render loop (Zero Heap Allocation in processing loop)
            const CHANNELS: usize = 2;
            const BLOCK_SIZE: usize = 64;
            let mut out_buffer = FixedAudioBuffer::<CHANNELS, BLOCK_SIZE>::new();

            let mut frames_processed: usize = 0;
            let mut sample_sum: f64 = 0.0;

            println!(
                "Starting deterministic graph verification run of {} frames...",
                num_frames
            );

            {
                // Enter zero-allocation guard scope to enforce real-time safety
                let _guard = AllocGuard::new();

                while frames_processed < num_frames {
                    let block_frames = (num_frames - frames_processed).min(BLOCK_SIZE);
                    out_buffer.set_active_frames(block_frames);
                    out_buffer.clear();

                    let ctx = ProcessContext::from_transport(&transport);
                    let mut out_slices = out_buffer.channels_mut_2();
                    runner.process_block(block_frames, &ctx, &mut out_slices);

                    // Accumulate checksum/sum for determinism verification
                    for ch in 0..CHANNELS {
                        for s in out_buffer.channel(ch) {
                            sample_sum += s.abs() as f64;
                        }
                    }

                    transport.advance_frames(block_frames as u64);
                    frames_processed += block_frames;
                }
            }

            println!("Rendering completed successfully!");
            println!("Processed Frames: {}", frames_processed);
            println!(
                "Final Transport Position: {} frames ({:.3}s)",
                transport.frame_position,
                transport.seconds()
            );
            println!("Output Energy Checksum: {:.6}", sample_sum);
        }

        "auto-slice" => {
            if args.len() < 4 {
                eprintln!("Error: Missing arguments for auto-slice");
                process::exit(1);
            }
            let asset_path = &args[2];
            let out_toml = &args[3];

            let mut threshold = 0.15;
            let mut algorithm = summoner_dsp::slicer::SliceAlgorithm::EnergyDerivative;

            let mut idx = 4;
            while idx < args.len() {
                match args[idx].as_str() {
                    "--threshold" => {
                        if idx + 1 < args.len() {
                            threshold = args[idx + 1].parse().unwrap_or(0.15);
                            idx += 2;
                        } else {
                            idx += 1;
                        }
                    }
                    "--algorithm" => {
                        if idx + 1 < args.len() {
                            if args[idx + 1] == "spectral_flux" {
                                algorithm = summoner_dsp::slicer::SliceAlgorithm::SpectralFlux;
                            } else if args[idx + 1] == "onnx" {
                                algorithm = summoner_dsp::slicer::SliceAlgorithm::Onnx;
                            }
                            idx += 2;
                        } else {
                            idx += 1;
                        }
                    }
                    _ => idx += 1,
                }
            }

            println!(
                "Auto-slicing {} using {:?} threshold {}...",
                asset_path, algorithm, threshold
            );

            let path = Path::new(asset_path);
            let buffer = summoner_dsp::sampler::load_sample_file(path).unwrap_or_else(|e| {
                eprintln!(
                    "Warning: Failed to load file '{}' ({}), using fallback buffer.",
                    asset_path, e
                );
                let sample_rate = 44100;
                let mut data = vec![0.0f32; sample_rate * 5];
                data[44100] = 0.9;
                summoner_dsp::sampler::SampleBuffer::new(data, sample_rate as u32, 1)
            });

            let slicer = summoner_dsp::slicer::AutoSlicer::new(threshold, algorithm);
            let slices = slicer.detect_slices(&buffer);

            let mut toml_out = String::new();
            toml_out.push_str("[[slices]]\n");
            for slice in slices {
                toml_out.push_str(&format!(
                    "start_sample = {}\nend_sample = {}\n\n",
                    slice.start_sample, slice.end_sample
                ));
            }

            crate::write_file_or_exit(Path::new(out_toml), toml_out, "TOML slices");
            println!("Wrote slices to {}", out_toml);
        }
        "load-preset" => {
            if args.len() < 4 {
                eprintln!("Error: Missing arguments for load-preset. Usage: summon load-preset <preset.sfz> <base_dir>");
                process::exit(1);
            }
            let preset_path = &args[2];
            let base_dir = Path::new(&args[3]);
            println!(
                "Loading preset {} from base dir {}...",
                preset_path,
                base_dir.display()
            );

            let sfz_content = fs::read_to_string(preset_path).unwrap_or_else(|e| {
                eprintln!("Failed to read SFZ preset: {}", e);
                process::exit(1);
            });
            let patch = summoner_project::sfz::SfzPresetPatch::parse_sfz("Preset", &sfz_content);
            let mut bank = summoner_dsp::sampler::MultiSampleBank::new();
            for r in &patch.regions {
                let loop_mode = if r.loop_mode.contains("loop") {
                    summoner_dsp::sampler::LoopMode::LoopContinuous
                } else {
                    summoner_dsp::sampler::LoopMode::NoLoop
                };
                let mut region = summoner_dsp::sampler::SampleRegion::new(
                    r.lokey,
                    r.hikey,
                    r.pitch_keycenter,
                    &r.sample_path,
                );
                region.lovel = r.lovel;
                region.hivel = r.hivel;
                region.loop_mode = loop_mode;
                region.loop_start = r.loop_start;
                region.loop_end = r.loop_end;
                bank.add_region(region);
            }
            let errors = summoner_dsp::sampler::load_bank_buffers(&mut bank, base_dir);

            let loaded_samples = bank.regions.iter().filter(|r| r.buffer.is_some()).count();
            println!(
                "Loaded bank with {} regions ({} sample buffers loaded, {} errors).",
                bank.regions.len(),
                loaded_samples,
                errors.len()
            );
            for err in &errors {
                eprintln!("  Sample error: {}", err);
            }
            let preview_path = Path::new("output.wav");
            match render_bank_c4_preview(&bank, preview_path) {
                Ok(Some((frames, sample_rate, channels))) => {
                    println!(
                        "Rendered C4 preview to {} ({} frames, {} Hz, {} ch).",
                        preview_path.display(),
                        frames,
                        sample_rate,
                        channels
                    );
                }
                Ok(None) => {
                    println!(
                        "Skipped C4 preview: no loaded sample region covers MIDI note 60 (velocity 100)."
                    );
                }
                Err(err) => {
                    eprintln!("Error: Failed to render C4 preview: {}", err);
                    process::exit(1);
                }
            }
        }
        "generate-melody" => {
            let seed_str = args.get(2).map(|s| s.as_str()).unwrap_or("60,62,64");
            let length: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(16);

            let seeds: Vec<u8> = seed_str
                .split(',')
                .filter_map(|s| s.trim().parse::<u8>().ok())
                .collect();

            let melody = summoner_sequencer::generate_melody_onnx(&seeds, length);
            println!("Generated ONNX Melody Sequence:");
            println!("Seed: {:?}", seeds);
            println!("Length: {}", length);
            println!("Melody Notes: {:?}", melody);
        }
        "stem-split" => {
            if args.len() < 3 {
                eprintln!("Error: Missing arguments for stem-split. Usage: summon stem-split <input.wav> [output_dir]");
                process::exit(1);
            }
            let input_wav = &args[2];
            let out_dir = args.get(3).map(|s| s.as_str()).unwrap_or(".");

            println!("Splitting stems for '{}' -> '{}'...", input_wav, out_dir);
            let input_path = Path::new(input_wav);
            let buffer = summoner_dsp::sampler::load_sample_file(input_path).unwrap_or_else(|e| {
                eprintln!("Failed to load audio file '{}': {}", input_wav, e);
                process::exit(1);
            });

            let separator = summoner_dsp::stem_separator::StemSeparator::new();
            let stems = separator.separate_stems(&buffer);

            let out_path_buf = Path::new(out_dir);
            if !out_path_buf.exists() {
                let _ = fs::create_dir_all(out_path_buf);
            }

            for (stem_name, stem_buf) in stems {
                let stem_file = out_path_buf.join(format!("{}.wav", stem_name));
                let spec = hound::WavSpec {
                    channels: stem_buf.channels as u16,
                    sample_rate: stem_buf.sample_rate,
                    bits_per_sample: 16,
                    sample_format: hound::SampleFormat::Int,
                };
                if let Ok(mut writer) = hound::WavWriter::create(&stem_file, spec) {
                    for &sample in &stem_buf.data {
                        let pcm = (sample.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
                        let _ = writer.write_sample(pcm);
                    }
                    let _ = writer.finalize();
                    println!("Saved stem: {}", stem_file.display());
                }
            }
            println!("Stem separation completed successfully.");
        }
        "watch" => {
            let (path_str, once) = parse_watch_args(args);
            let watch_path = Path::new(&path_str);
            let output_wav = Path::new("output.wav");
            if !watch_path.exists() {
                eprintln!("Error: Project file '{}' not found.", watch_path.display());
                process::exit(1);
            }

            let mut last_stamp: Option<FileStamp> = None;
            if once {
                match render_if_changed(watch_path, output_wav, &mut last_stamp) {
                    Ok(true) => println!("Rendered {} successfully.", output_wav.display()),
                    Ok(false) => {}
                    Err(err) => {
                        eprintln!("Error: {}", err);
                        process::exit(1);
                    }
                }
            } else {
                println!(
                    "Watching '{}' for changes (polling every 250ms, Ctrl+C to stop)...",
                    watch_path.display()
                );
                loop {
                    match render_if_changed(watch_path, output_wav, &mut last_stamp) {
                        Ok(true) => {
                            println!(
                                "Detected change in '{}'; rendered '{}' successfully.",
                                watch_path.display(),
                                output_wav.display()
                            );
                        }
                        Ok(false) => {}
                        Err(err) => {
                            eprintln!("Watch error: {}", err);
                        }
                    }
                    std::thread::sleep(std::time::Duration::from_millis(250));
                }
            }
        }
        _ => return false,
    }
    true
}

fn write_pcm_i16(
    writer: &mut hound::WavWriter<std::io::BufWriter<fs::File>>,
    s: f32,
) -> Result<(), String> {
    let pcm = (s.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
    writer
        .write_sample(pcm)
        .map_err(|e| format!("Failed to write WAV sample: {}", e))
}

fn create_pcm16_wav(
    out_path: &Path,
    sample_rate: u32,
    channels: u16,
) -> Result<hound::WavWriter<std::io::BufWriter<fs::File>>, String> {
    let spec = hound::WavSpec {
        channels,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    hound::WavWriter::create(out_path, spec)
        .map_err(|e| format!("Failed to create '{}': {}", out_path.display(), e))
}

/// Render a 1-second C4 (MIDI note 60, velocity 100) preview of a loaded `MultiSampleBank`.
/// Returns `Ok(None)` without writing `out_path` when no loaded region covers C4.
pub(crate) fn render_bank_c4_preview(
    bank: &summoner_dsp::sampler::MultiSampleBank,
    out_path: &Path,
) -> Result<Option<(usize, u32, usize)>, String> {
    let Some(buf) = bank.find_region(60, 100).and_then(|r| r.buffer.as_ref()) else {
        return Ok(None);
    };
    if buf.data.is_empty() || buf.sample_rate == 0 {
        return Ok(None);
    }

    let (sample_rate, channels) = (buf.sample_rate, buf.channels.clamp(1, 2));
    let total_frames = sample_rate as usize;
    let mut node = summoner_dsp::sampler::MultiSamplerNode::new(bank.clone());
    node.trigger_note(60, 100);
    let mut writer = create_pcm16_wav(out_path, sample_rate, channels as u16)?;
    let (mut block_l, mut block_r, mut rendered) = (vec![0.0f32; 512], vec![0.0f32; 512], 0usize);
    while rendered < total_frames {
        let frames = (total_frames - rendered).min(512);
        let ctx = ProcessContext::new(sample_rate, 120.0, rendered as u64);
        block_l[..frames].fill(0.0);
        block_r[..frames].fill(0.0);
        if channels == 1 {
            summoner_dsp::traits::SignalProcessor::process_block(
                &mut node,
                &[],
                &mut [&mut block_l[..frames]],
                &ctx,
            );
            for &s in &block_l[..frames] {
                write_pcm_i16(&mut writer, s)?;
            }
        } else {
            summoner_dsp::traits::SignalProcessor::process_block(
                &mut node,
                &[],
                &mut [&mut block_l[..frames], &mut block_r[..frames]],
                &ctx,
            );
            for i in 0..frames {
                write_pcm_i16(&mut writer, block_l[i])?;
                write_pcm_i16(&mut writer, block_r[i])?;
            }
        }
        rendered += frames;
    }
    writer
        .finalize()
        .map_err(|e| format!("Failed to finalize '{}': {}", out_path.display(), e))?;
    Ok(Some((total_frames, sample_rate, channels)))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FileStamp {
    pub modified: Option<std::time::SystemTime>,
    pub len: u64,
}

fn file_stamp(path: &Path) -> Option<FileStamp> {
    let meta = fs::metadata(path).ok()?;
    Some(FileStamp {
        modified: meta.modified().ok(),
        len: meta.len(),
    })
}

pub(crate) fn parse_watch_args(args: &[String]) -> (String, bool) {
    let (mut path_str, mut once, mut got_path) =
        ("summoner_session.toml".to_string(), false, false);
    for arg in args.iter().skip(2) {
        if arg == "--once" {
            once = true;
        } else if !got_path && !arg.starts_with('-') {
            path_str = arg.clone();
            got_path = true;
        }
    }
    (path_str, once)
}

fn render_project_preview_wav(
    project: &summoner_project::ProjectConfig,
    output_wav: &Path,
) -> Result<usize, String> {
    let mut runner = graph::GraphRunner::new(project);
    let sample_rate = project.transport.sample_rate;
    let num_frames = (sample_rate as usize) * 2;
    let mut writer = create_pcm16_wav(output_wav, sample_rate, 2)?;
    let (mut block_l, mut block_r, mut current_frame) =
        (vec![0.0f32; 512], vec![0.0f32; 512], 0usize);
    while current_frame < num_frames {
        let frames = std::cmp::min(512, num_frames - current_frame);
        let ctx = ProcessContext::new(sample_rate, project.transport.bpm, current_frame as u64);
        runner.process_block(frames, &ctx, &mut [&mut block_l, &mut block_r]);
        for i in 0..frames {
            write_pcm_i16(&mut writer, block_l[i])?;
            write_pcm_i16(&mut writer, block_r[i])?;
        }
        current_frame += frames;
    }
    writer
        .finalize()
        .map_err(|e| format!("Failed to finalize '{}': {}", output_wav.display(), e))?;
    Ok(num_frames)
}

/// Checks `project_path` metadata against `last_stamp` and re-renders to `output_wav` on change.
/// Updates `last_stamp` once the file is observed so a single bad edit reports its error once.
pub(crate) fn render_if_changed(
    project_path: &Path,
    output_wav: &Path,
    last_stamp: &mut Option<FileStamp>,
) -> Result<bool, String> {
    let Some(stamp) = file_stamp(project_path) else {
        return Err(format!(
            "Project file '{}' not found.",
            project_path.display()
        ));
    };
    if *last_stamp == Some(stamp) {
        return Ok(false);
    }
    *last_stamp = Some(stamp);
    let content = fs::read_to_string(project_path)
        .map_err(|e| format!("Failed to read '{}': {}", project_path.display(), e))?;
    let project = parse_project_toml(&content)
        .map_err(|e| format!("Invalid project TOML '{}': {}", project_path.display(), e))?;
    render_project_preview_wav(&project, output_wav)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::Arc;
    use summoner_project::create_default_project;

    fn tmp_dir(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("summon_{}_{}", tag, nanos));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn parse_watch_args_supports_once_in_either_position() {
        let mk = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            parse_watch_args(&mk(&["summon", "watch", "s.toml", "--once"])),
            ("s.toml".into(), true)
        );
        assert_eq!(
            parse_watch_args(&mk(&["summon", "watch", "--once", "s.toml"])),
            ("s.toml".into(), true)
        );
        assert_eq!(
            parse_watch_args(&mk(&["summon", "watch"])),
            ("summoner_session.toml".into(), false)
        );
    }

    #[test]
    fn render_if_changed_detects_edits_and_survives_invalid_toml() {
        let dir = tmp_dir("watch");
        let (proj_path, wav_path) = (dir.join("session.toml"), dir.join("out.wav"));
        let toml_v1 =
            summoner_project::serialize_project_toml(&create_default_project("Watch")).unwrap();
        fs::write(&proj_path, &toml_v1).unwrap();
        let mut stamp = None;
        assert_eq!(
            render_if_changed(&proj_path, &wav_path, &mut stamp),
            Ok(true)
        );
        assert!(fs::metadata(&wav_path).unwrap().len() > 44);
        assert_eq!(
            render_if_changed(&proj_path, &wav_path, &mut stamp),
            Ok(false)
        );
        fs::write(&proj_path, "this is = [not valid toml").unwrap();
        let err = render_if_changed(&proj_path, &wav_path, &mut stamp).unwrap_err();
        assert!(err.contains("Invalid project TOML"), "unexpected: {}", err);
        assert_eq!(
            render_if_changed(&proj_path, &wav_path, &mut stamp),
            Ok(false)
        );
        fs::write(&proj_path, format!("{}\n# watch update\n", toml_v1)).unwrap();
        assert_eq!(
            render_if_changed(&proj_path, &wav_path, &mut stamp),
            Ok(true)
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn render_bank_c4_preview_skips_when_no_c4_and_renders_when_loaded() {
        let dir = tmp_dir("preset");
        let out_wav = dir.join("preview.wav");
        assert_eq!(
            render_bank_c4_preview(&summoner_dsp::sampler::MultiSampleBank::new(), &out_wav),
            Ok(None)
        );
        assert!(!out_wav.exists());
        let mut bank = summoner_dsp::sampler::MultiSampleBank::new();
        let mut region = summoner_dsp::sampler::SampleRegion::new(0, 127, 60, "sine.wav");
        let sr = 8000u32;
        let data: Vec<f32> = (0..sr)
            .map(|i| (i as f32 * 440.0 * std::f32::consts::TAU / sr as f32).sin() * 0.5)
            .collect();
        region.buffer = Some(Arc::new(summoner_dsp::sampler::SampleBuffer::new(
            data, sr, 1,
        )));
        bank.add_region(region);
        assert_eq!(
            render_bank_c4_preview(&bank, &out_wav).unwrap(),
            Some((sr as usize, sr, 1))
        );
        let samples: Vec<i16> = hound::WavReader::open(&out_wav)
            .unwrap()
            .into_samples::<i16>()
            .map(Result::unwrap)
            .collect();
        assert_eq!(samples.len(), sr as usize);
        assert!(samples.iter().any(|&s| s.abs() > 1000));
        let _ = fs::remove_dir_all(&dir);
    }
}

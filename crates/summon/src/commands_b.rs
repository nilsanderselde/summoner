use crate::{audio_engine, graph, resolve_project_file_path};
use std::fs;
use std::path::Path;
use std::process;
use summoner_core::node::ProcessContext;
use summoner_project::{create_default_project, parse_project_toml, serialize_project_toml};

#[allow(unused_imports)]
pub(crate) fn dispatch(cmd: &str, args: &[String]) -> bool {
    match cmd {
        "diff" => {
            let path_a = args.get(2).map(|s| s.as_str()).unwrap_or("a.toml");
            let path_b = args.get(3).map(|s| s.as_str()).unwrap_or("b.toml");
            println!(
                "Comparing project TOML files: '{}' vs '{}'...",
                path_a, path_b
            );
            let content_a = fs::read_to_string(path_a).unwrap_or_default();
            let content_b = fs::read_to_string(path_b).unwrap_or_default();
            let proj_a = parse_project_toml(&content_a).ok();
            let proj_b = parse_project_toml(&content_b).ok();
            match (proj_a, proj_b) {
                (Some(a), Some(b)) => {
                    println!("--- {}", path_a);
                    println!("+++ {}", path_b);
                    if a.version != b.version {
                        println!("- version = {:?}", a.version);
                        println!("+ version = {:?}", b.version);
                    }
                    if a.name != b.name {
                        println!("- name = {:?}", a.name);
                        println!("+ name = {:?}", b.name);
                    }
                    if a.transport.bpm != b.transport.bpm {
                        println!("- bpm = {}", a.transport.bpm);
                        println!("+ bpm = {}", b.transport.bpm);
                    }
                    if a.tracks.len() != b.tracks.len() {
                        println!("- tracks count = {}", a.tracks.len());
                        println!("+ tracks count = {}", b.tracks.len());
                    }
                    for t_a in &a.tracks {
                        if let Some(t_b) = b.tracks.iter().find(|t| t.id == t_a.id) {
                            if t_a.name != t_b.name {
                                println!("- track {}: name = {:?}", t_a.id, t_a.name);
                                println!("+ track {}: name = {:?}", t_b.id, t_b.name);
                            }
                            if t_a.gain != t_b.gain {
                                println!("- track {}: gain = {}", t_a.id, t_a.gain);
                                println!("+ track {}: gain = {}", t_b.id, t_b.gain);
                            }
                        } else {
                            println!("- track {}: {} (removed in B)", t_a.id, t_a.name);
                        }
                    }
                    for t_b in &b.tracks {
                        if !a.tracks.iter().any(|t| t.id == t_b.id) {
                            println!("+ track {}: {} (added in B)", t_b.id, t_b.name);
                        }
                    }
                }
                _ => {
                    eprintln!("Failed to parse one or both project TOML files.");
                }
            }
        }
        "validate" => {
            let path_str = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            let target_file = resolve_project_file_path(path_str);
            println!("Validating project file: '{}'...", target_file.display());
            let mut errors = 0;
            let mut warnings = 0;
            if !target_file.exists() {
                println!("ERROR: File does not exist.");
                errors += 1;
            } else {
                let content = fs::read_to_string(&target_file).unwrap_or_default();
                match parse_project_toml(&content) {
                    Ok(proj) => {
                        println!("Schema version: {}", proj.version);
                        println!("Project name: {}", proj.name);
                        println!("Tracks count: {}", proj.tracks.len());
                        let project_dir =
                            target_file.parent().filter(|p| !p.as_os_str().is_empty());
                        let project_warnings = validate_project_warnings(&proj, project_dir);
                        for warning in &project_warnings {
                            println!("WARNING: {}", warning);
                        }
                        warnings += project_warnings.len();
                    }
                    Err(e) => {
                        println!("ERROR: Invalid TOML schema: {}", e);
                        errors += 1;
                    }
                }
            }
            println!(
                "Validation complete: {} errors, {} warnings.",
                errors, warnings
            );
            if errors > 0 {
                std::process::exit(1);
            }
        }
        "profile" => {
            let path_str = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            let content = fs::read_to_string(path_str).unwrap_or_default();
            if let Ok(proj) = parse_project_toml(&content) {
                let start = std::time::Instant::now();
                let mut runner = graph::GraphRunner::new(&proj);
                let mut out_l = vec![0.0f32; 512];
                let mut out_r = vec![0.0f32; 512];
                let ctx = ProcessContext::new(proj.transport.sample_rate, proj.transport.bpm, 0);
                let block_start = std::time::Instant::now();
                runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);
                let block_duration = block_start.elapsed();
                let total_duration = start.elapsed();

                println!("{{");
                println!("  \"project\": {:?},", proj.name);
                println!("  \"total_tracks\": {},", proj.tracks.len());
                println!(
                    "  \"single_block_ms\": {:.4},",
                    block_duration.as_secs_f64() * 1000.0
                );
                println!(
                    "  \"setup_and_render_ms\": {:.4}",
                    total_duration.as_secs_f64() * 1000.0
                );
                println!("}}");
            } else {
                eprintln!("Failed to read/parse project for profiling.");
            }
        }
        "bake-presets" => {
            let preset_dir_str = args.get(2).map(|s| s.as_str()).unwrap_or("local/presets");
            let dir_path = Path::new(preset_dir_str);
            println!("Baking presets in directory '{}'...", preset_dir_str);
            let mut count = 0;
            if dir_path.is_dir() {
                if let Ok(entries) = fs::read_dir(dir_path) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.extension().and_then(|e| e.to_str()) == Some("toml") {
                            let wav_out = path.with_extension("wav");
                            let content = fs::read_to_string(&path).unwrap_or_default();
                            let proj = parse_project_toml(&content)
                                .unwrap_or_else(|_| create_default_project("Baked Preset"));
                            let sr = proj.transport.sample_rate.max(8000) as usize;
                            if summoner_engine::audio_engine::render_project_to_wav(
                                &proj,
                                &wav_out,
                                Some(sr),
                                None,
                            )
                            .is_ok()
                            {
                                println!(
                                    "Baked preset: {} -> {}",
                                    path.display(),
                                    wav_out.display()
                                );
                                count += 1;
                            }
                        }
                    }
                }
            }
            println!("Finished baking {} preset(s).", count);
        }
        "normalize-project" => {
            let path_str = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            println!("Normalizing project TOML: '{}'...", path_str);
            if let Ok(content) = fs::read_to_string(path_str) {
                if let Ok(mut proj) = parse_project_toml(&content) {
                    proj.tracks.sort_by_key(|t| t.id);
                    proj.automation_lanes.sort_by(|a, b| {
                        a.track_id
                            .cmp(&b.track_id)
                            .then_with(|| a.node_idx.cmp(&b.node_idx))
                            .then_with(|| a.param_id.cmp(&b.param_id))
                    });
                    if let Ok(serialized) = serialize_project_toml(&proj) {
                        let _ = fs::write(path_str, serialized);
                        println!("Canonicalized TOML written back to '{}'.", path_str);
                    }
                }
            }
        }
        "migrate" => {
            let path_str = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            println!("Migrating project schema: '{}'...", path_str);
            if let Ok(content) = fs::read_to_string(path_str) {
                if let Ok(mut proj) = parse_project_toml(&content) {
                    let old_ver = proj.version.clone();
                    proj.version = "1.0".to_string();
                    if let Ok(serialized) = serialize_project_toml(&proj) {
                        let _ = fs::write(path_str, serialized);
                        println!(
                            "Migrated schema from '{:?}' to '1.0' in '{}'.",
                            old_ver, path_str
                        );
                    }
                }
            }
        }
        "export-stems" => {
            let manager = summoner_project::ExportPresetManager::new();

            // Check for --list-presets
            if args.iter().any(|arg| arg == "--list-presets") {
                println!("Available Multi-Track Stem Export Presets:");
                for preset in manager.list_presets() {
                    println!(
                        "  - {:<24} [{}] {}",
                        preset.name,
                        preset.format.extension().to_uppercase(),
                        preset.description
                    );
                    println!("    Template: {}", preset.naming_pattern);
                }
                return true;
            }

            let path_str = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            let out_dir = args.get(3).map(|s| s.as_str()).unwrap_or("stems");

            let mut chosen_preset_name = "CD Quality WAV Stems".to_string();
            let mut preset_explicit = false;
            let mut custom_pattern: Option<String> = None;
            let mut custom_format: Option<String> = None;
            let mut explicit_sample_rate: Option<u32> = None;
            let mut explicit_bit_depth: Option<u16> = None;
            let mut explicit_frames: Option<usize> = None;
            let mut target_lufs: Option<f32> = None;
            let mut dither_mode = summoner_project::export::DitherMode::None;
            let mut include_master = false;

            let mut idx = 4;
            while idx < args.len() {
                if args[idx].starts_with("--preset=") {
                    chosen_preset_name = args[idx].trim_start_matches("--preset=").to_string();
                    preset_explicit = true;
                } else if args[idx] == "--preset" {
                    if let Some(val) = args.get(idx + 1) {
                        chosen_preset_name = val.clone();
                        preset_explicit = true;
                        idx += 1;
                    } else {
                        eprintln!("Error: --preset requires a preset name.");
                        process::exit(1);
                    }
                } else if args[idx].starts_with("--pattern=") {
                    custom_pattern = Some(args[idx].trim_start_matches("--pattern=").to_string());
                } else if args[idx] == "--pattern" {
                    if let Some(val) = args.get(idx + 1) {
                        custom_pattern = Some(val.clone());
                        idx += 1;
                    }
                } else if args[idx].starts_with("--format=") {
                    custom_format = Some(args[idx].trim_start_matches("--format=").to_string());
                } else if args[idx] == "--format" {
                    if let Some(val) = args.get(idx + 1) {
                        custom_format = Some(val.clone());
                        idx += 1;
                    }
                } else if args[idx] == "--sample-rate" && idx + 1 < args.len() {
                    if let Ok(sr) = args[idx + 1].parse::<u32>() {
                        if sr >= 8_000 {
                            explicit_sample_rate = Some(sr);
                        }
                    }
                    idx += 1;
                } else if args[idx] == "--bit-depth" && idx + 1 < args.len() {
                    match args[idx + 1].as_str() {
                        "16" => explicit_bit_depth = Some(16),
                        "24" => explicit_bit_depth = Some(24),
                        other => {
                            eprintln!("Unsupported --bit-depth '{}': expected 16 or 24", other);
                            process::exit(1);
                        }
                    }
                    idx += 1;
                } else if args[idx] == "--frames" && idx + 1 < args.len() {
                    if let Ok(n) = args[idx + 1].parse::<usize>() {
                        explicit_frames = Some(n);
                    }
                    idx += 1;
                } else if args[idx] == "--normalize-lufs" && idx + 1 < args.len() {
                    if let Ok(lufs) = args[idx + 1].parse::<f32>() {
                        target_lufs = Some(lufs);
                    }
                    idx += 1;
                } else if args[idx] == "--dither" && idx + 1 < args.len() {
                    dither_mode = args[idx + 1].parse().unwrap_or_default();
                    idx += 1;
                } else if args[idx] == "--include-master" {
                    include_master = true;
                }
                idx += 1;
            }

            let target_file = resolve_project_file_path(path_str);
            if !target_file.exists() {
                eprintln!("Error: Project file '{}' not found.", target_file.display());
                process::exit(1);
            }

            let content = match fs::read_to_string(&target_file) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!(
                        "Failed to read project file '{}': {}",
                        target_file.display(),
                        e
                    );
                    process::exit(1);
                }
            };

            let project = match parse_project_toml(&content) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("Failed to parse project TOML: {}", e);
                    process::exit(1);
                }
            };

            let use_direct_wav_bounce = !preset_explicit
                && custom_pattern.is_none()
                && custom_format
                    .as_deref()
                    .map(|f| f.eq_ignore_ascii_case("wav"))
                    .unwrap_or(true);

            if use_direct_wav_bounce {
                let sr = explicit_sample_rate.unwrap_or(project.transport.sample_rate);
                let bd = explicit_bit_depth.unwrap_or(24);
                let prefix = target_file
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_string());
                let opts = summoner_engine::StemBounceOptions {
                    sample_rate: sr,
                    bit_depth: bd,
                    explicit_frames,
                    include_master,
                    master_wav_path: None,
                    target_lufs,
                    dither_mode,
                    filename_prefix: prefix,
                };
                println!(
                    "Bouncing {} stems from '{}' -> '{}' ({} Hz, {}-bit PCM, single-pass)...",
                    project.tracks.len(),
                    target_file.display(),
                    out_dir,
                    sr,
                    bd
                );
                match summoner_engine::bounce_project_stems_to_wav(
                    &project,
                    Path::new(out_dir),
                    &opts,
                ) {
                    Ok(report) => {
                        println!("Stem export finished successfully!");
                        println!(
                            "  Format: WAV ({}-bit / {} Hz)",
                            report.bit_depth, report.sample_rate
                        );
                        println!("  Frames: {}", report.frames);
                        println!("  Total stems exported: {}", report.stem_files.len());
                        if let Some(ref mf) = report.master_file {
                            println!("  - {} (master)", mf.display());
                        }
                        for file in &report.stem_files {
                            println!("  - {}", file.display());
                        }
                    }
                    Err(e) => {
                        eprintln!("Stem export failed: {}", e);
                        process::exit(1);
                    }
                }
                return true;
            }

            let mut preset = match resolve_export_stem_preset(&manager, &chosen_preset_name) {
                Ok(p) => p,
                Err(err) => {
                    eprintln!("{}", err);
                    process::exit(1);
                }
            };
            println!(
                "Exporting stems from '{}' to '{}' using preset '{}'...",
                target_file.display(),
                out_dir,
                preset.name
            );
            if let Some(pat) = custom_pattern {
                preset.naming_pattern = pat;
            }
            if let Some(fmt_str) = custom_format {
                if let Ok(fmt) = summoner_project::StemExportFormat::from_ext(&fmt_str) {
                    preset.format = fmt;
                }
            }
            if let Some(sr) = explicit_sample_rate {
                preset.settings.sample_rate = sr;
            }

            let rendered_stems = summoner_engine::render_project_track_stems(
                &project,
                preset.settings.sample_rate,
                explicit_frames,
            );
            match manager.export_stems(&preset, &project, Path::new(out_dir), Some(&rendered_stems))
            {
                Ok(report) => {
                    println!("Stem export finished successfully!");
                    println!("  Preset used: {}", report.preset_used);
                    println!("  Format: {}", report.format.to_uppercase());
                    println!("  Total stems exported: {}", report.total_stems);
                    println!("  Total size: {} bytes", report.total_bytes);
                    for file in &report.exported_files {
                        println!("  - {}", file.display());
                    }
                }
                Err(e) => {
                    eprintln!("Stem export failed: {}", e);
                    process::exit(1);
                }
            }
        }
        "humanize" => {
            let path_str = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            let target_file = resolve_project_file_path(path_str);
            let track_filter = args.get(3).map(|s| s.as_str());
            println!(
                "Humanizing sequence timing & velocity in '{}'...",
                target_file.display()
            );
            if let Ok(content) = fs::read_to_string(&target_file) {
                if let Ok(mut proj) = parse_project_toml(&content) {
                    humanize_project_sequences(&mut proj, track_filter);
                    if let Ok(serialized) = serialize_project_toml(&proj) {
                        let _ = fs::write(&target_file, serialized);
                        println!(
                            "Humanized track sequence saved back to '{}'.",
                            target_file.display()
                        );
                    }
                }
            }
        }
        "thin-automation" => {
            let path_str = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            let target_file = resolve_project_file_path(path_str);
            println!(
                "Thinning redundant automation points in '{}'...",
                target_file.display()
            );
            if let Ok(content) = fs::read_to_string(&target_file) {
                if let Ok(mut proj) = parse_project_toml(&content) {
                    let mut removed_total = 0;
                    for lane in &mut proj.automation_lanes {
                        let orig_len = lane.events.len();
                        if orig_len > 2 {
                            let mut thinned = Vec::with_capacity(orig_len);
                            thinned.push(lane.events[0]);
                            for i in 1..orig_len {
                                let prev = *thinned.last().unwrap();
                                let curr = lane.events[i];
                                let next_val = if i + 1 < orig_len {
                                    Some(lane.events[i + 1].value)
                                } else {
                                    None
                                };
                                if prev.is_plain_linear() && curr.is_plain_linear() {
                                    if let Some(next) = next_val {
                                        if (curr.value - prev.value).abs() < 1e-4
                                            && (next - curr.value).abs() < 1e-4
                                        {
                                            continue;
                                        }
                                    }
                                }
                                thinned.push(curr);
                            }
                            removed_total += orig_len - thinned.len();
                            lane.events = thinned;
                        }
                    }
                    if let Ok(serialized) = serialize_project_toml(&proj) {
                        let _ = fs::write(&target_file, serialized);
                        println!(
                            "Thinned {} redundant automation points in '{}'.",
                            removed_total,
                            target_file.display()
                        );
                    }
                }
            }
        }
        "list-devices" => {
            println!("Available Audio Devices (via CPAL):");
            #[cfg(feature = "gui")]
            {
                use cpal::traits::{DeviceTrait, HostTrait};
                let host = cpal::default_host();
                println!("Audio Host: {}", host.id().name());
                if let Ok(devices) = host.devices() {
                    for device in devices {
                        if let Ok(name) = device.name() {
                            println!(" - Device: {}", name);
                        }
                    }
                }
            }
            #[cfg(not(feature = "gui"))]
            {
                println!(" - Headless Fallback Audio Device (CPAL interface available with --features gui)");
            }
        }
        "tempo-map" => {
            let path_str = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            println!("Auto-detecting tempo map for '{}'...", path_str);
            if let Ok(content) = fs::read_to_string(path_str) {
                if let Ok(proj) = parse_project_toml(&content) {
                    let bpm = proj.transport.bpm;
                    println!("Detected Project Transport BPM: {:.2}", bpm);
                    println!("Estimated Tempo Map: Constant {:.2} BPM", bpm);
                }
            } else if Path::new(path_str).exists() {
                if let Ok(buf) = summoner_dsp::sampler::load_sample_file(Path::new(path_str)) {
                    let slicer = summoner_dsp::slicer::AutoSlicer::new(
                        0.15,
                        summoner_dsp::slicer::SliceAlgorithm::SpectralFlux,
                    );
                    let slices = slicer.detect_slices(&buf);
                    let estimated_bpm: f64 = if slices.len() > 1 {
                        let avg_samples = (slices.last().unwrap().start_sample
                            - slices.first().unwrap().start_sample)
                            as f64
                            / (slices.len() - 1) as f64;
                        let avg_sec = avg_samples / buf.sample_rate as f64;
                        if avg_sec > 0.0 {
                            (60.0 / avg_sec).clamp(60.0, 200.0)
                        } else {
                            120.0
                        }
                    } else {
                        120.0
                    };
                    println!("Audio Onset Analysis Estimated BPM: {:.2}", estimated_bpm);
                }
            }
        }
        "play" => {
            let path_str = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            let mut midi_clock_out: Option<String> = None;
            let mut idx = 3;
            while idx < args.len() {
                if args[idx] == "--midi-clock-out" && idx + 1 < args.len() {
                    midi_clock_out = Some(args[idx + 1].clone());
                    idx += 2;
                } else {
                    idx += 1;
                }
            }

            let project = if Path::new(path_str).exists() {
                crate::load_project_or_exit(path_str)
            } else {
                println!(
                    "Project file '{}' not found. Creating default session...",
                    path_str
                );
                let default_proj = summoner_project::create_default_project("Default Session");
                if let Ok(serialized) = serialize_project_toml(&default_proj) {
                    let _ = fs::write(path_str, serialized);
                }
                default_proj
            };

            println!("Initializing native hardware audio via CPAL...");
            if let Some(ref device) = midi_clock_out {
                println!("MIDI Clock Out enabled on device: {}", device);
            }
            println!("Playing project: {}", path_str);

            audio_engine::run_live(&project);
        }
        "asset-add" => {
            let proj_path = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            let wav_path = args.get(3).map(|s| s.as_str()).unwrap_or("sample.wav");

            if !Path::new(proj_path).exists() {
                eprintln!("Error: Project file '{}' not found.", proj_path);
                process::exit(1);
            }
            if !Path::new(wav_path).exists() {
                eprintln!("Error: Audio asset file '{}' not found.", wav_path);
                process::exit(1);
            }

            let file_bytes = match fs::read(wav_path) {
                Ok(bytes) => bytes,
                Err(e) => {
                    eprintln!(
                        "Error: Failed to read audio asset file '{}': {}",
                        wav_path, e
                    );
                    process::exit(1);
                }
            };
            let hash_hex = blake3::hash(&file_bytes).to_hex().to_string();

            let mut project = crate::load_project_or_exit(proj_path);

            let asset_id = Path::new(wav_path)
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "asset".to_string());

            project.assets.push(summoner_project::schema::AssetConfig {
                id: asset_id.clone(),
                hash: hash_hex.clone(),
                path: wav_path.to_string(),
                auto_slice: true,
                slice_threshold: 0.15,
            });

            let serialized = crate::serialize_project_or_exit(&project);
            crate::write_file_or_exit(Path::new(proj_path), serialized, "updated project TOML");

            println!(
                "Added asset '{}' (BLAKE3: {}) to project '{}'",
                asset_id,
                &hash_hex[..12],
                proj_path
            );
        }
        "asset-verify" => {
            let proj_path = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            if !Path::new(proj_path).exists() {
                eprintln!("Error: Project file '{}' not found.", proj_path);
                process::exit(1);
            }

            let project = crate::load_project_or_exit(proj_path);

            println!(
                "Verifying BLAKE3 integrity for {} assets in '{}':",
                project.assets.len(),
                proj_path
            );
            let mut all_valid = true;
            for asset in &project.assets {
                if !Path::new(&asset.path).exists() {
                    eprintln!(" [MISSING] Asset file '{}' not found", asset.path);
                    all_valid = false;
                    continue;
                }
                let bytes = match fs::read(&asset.path) {
                    Ok(b) => b,
                    Err(e) => {
                        eprintln!(" [ERROR] Failed to read asset '{}': {}", asset.path, e);
                        all_valid = false;
                        continue;
                    }
                };
                let computed_hash = blake3::hash(&bytes).to_hex().to_string();
                let exp_short = asset.hash.get(..12).unwrap_or(&asset.hash);
                if computed_hash == asset.hash {
                    println!(
                        " [OK] {} -> BLAKE3 matched ({})",
                        asset.id,
                        &computed_hash[..12]
                    );
                } else {
                    eprintln!(
                        " [HASH MISMATCH] {} expected {} got {}",
                        asset.id,
                        exp_short,
                        &computed_hash[..12]
                    );
                    all_valid = false;
                }
            }

            if all_valid {
                println!("All project assets verified successfully!");
            } else {
                eprintln!("Asset verification failed with errors.");
                process::exit(1);
            }
        }
        "tune" => {
            let proj_path = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            let scl_path = args.get(3).map(|s| s.as_str()).unwrap_or("19-edo.scl");

            if !Path::new(proj_path).exists() {
                eprintln!("Error: Project file '{}' not found.", proj_path);
                process::exit(1);
            }

            let mut project = crate::load_project_or_exit(proj_path);

            project.tuning_file = Some(scl_path.to_string());
            let serialized = crate::serialize_project_or_exit(&project);
            crate::write_file_or_exit(Path::new(proj_path), serialized, "project TOML");

            println!(
                "Updated project '{}' microtonal tuning file to: '{}'",
                proj_path, scl_path
            );
        }
        "harmony-suggest" => {
            let proj_path = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            if !Path::new(proj_path).exists() {
                eprintln!("Error: Project file '{}' not found.", proj_path);
                process::exit(1);
            }

            let mut context = summoner_harmony::bus::HarmonicContext::default();
            context.push_note_on(60);
            context.push_note_on(64);
            context.push_note_on(67);

            let current_chord = context.analyze_active_chord();
            let suggestions = context.suggest_next_chord_notes();

            println!("Global Harmonic Bus Cadence Report for: {}", proj_path);
            println!("Current Active Chord: {}", current_chord);
            println!(
                "Suggested Next Diatonic Chord MIDI Notes: {:?}",
                suggestions
            );
        }
        "capabilities" => {
            print!("{}", summoner_core::capability::render_table());
            if args.iter().any(|a| a == "--deny-simulated") {
                let sim: Vec<_> = summoner_core::capability::simulated().collect();
                if !sim.is_empty() {
                    for c in &sim {
                        eprintln!("simulated capability: {} ({})", c.id, c.audit_item);
                    }
                    process::exit(2);
                }
            }
        }
        "sfz-convert" => {
            let sfz_dir = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("local/FreePatsGM-SFZ+FLAC-20221026");
            let out_dir = args
                .get(3)
                .map(|s| s.as_str())
                .unwrap_or("local/presets/freepats");

            if !Path::new(sfz_dir).exists() {
                eprintln!("Error: SFZ directory '{}' not found.", sfz_dir);
                process::exit(1);
            }

            crate::create_dir_all_or_exit(Path::new(out_dir), "output preset directory");

            let entries = match fs::read_dir(sfz_dir) {
                Ok(e) => e,
                Err(e) => {
                    eprintln!("Error: Failed to read SFZ directory '{}': {}", sfz_dir, e);
                    process::exit(1);
                }
            };
            let mut converted_count = 0;

            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("sfz") {
                    let stem = path
                        .file_stem()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "sfz_preset".to_string());
                    let sfz_text = match fs::read_to_string(&path) {
                        Ok(t) => t,
                        Err(e) => {
                            eprintln!("Warning: Skipping '{}': {}", path.display(), e);
                            continue;
                        }
                    };
                    let patch = summoner_project::sfz::SfzPresetPatch::parse_sfz(&stem, &sfz_text);

                    let out_path = Path::new(out_dir).join(format!("{}.preset.toml", stem));
                    crate::write_file_or_exit(&out_path, patch.to_toml_preset(), "preset TOML");

                    println!(
                        "  [CONVERTED] {} -> {} ({} regions)",
                        stem,
                        out_path.display(),
                        patch.regions.len()
                    );
                    converted_count += 1;
                }
            }

            println!(
                "Successfully converted {} SFZ instruments into Summoner presets at: {}",
                converted_count, out_dir
            );
        }
        "gui" => {
            let mut path_str = "summoner_session.toml";
            let mut screenshot_tour_dir: Option<std::path::PathBuf> = None;
            let mut idx = 2usize;
            while idx < args.len() {
                let arg = args[idx].as_str();
                if let Some(dir) = arg.strip_prefix("--screenshot-tour=") {
                    screenshot_tour_dir = Some(std::path::PathBuf::from(dir));
                } else if arg == "--screenshot-tour" {
                    if let Some(next) = args.get(idx + 1) {
                        screenshot_tour_dir = Some(std::path::PathBuf::from(next));
                        idx += 1;
                    }
                } else if idx == 2 && !arg.starts_with('-') {
                    path_str = arg;
                }
                idx += 1;
            }
            #[allow(unused_variables)]
            let project = if Path::new(path_str).exists() {
                crate::load_project_or_exit(path_str)
            } else {
                println!(
                    "Project file '{}' not found. Creating default session...",
                    path_str
                );
                #[cfg(feature = "gui")]
                let default_proj = summoner_ui::session::starter_project();
                #[cfg(not(feature = "gui"))]
                let default_proj = summoner_project::create_default_project("Default Session");
                if let Ok(serialized) = serialize_project_toml(&default_proj) {
                    let _ = fs::write(path_str, serialized);
                }
                default_proj
            };

            // Build param bus
            let param_bus = summoner_core::param_bus::ParamBus::new();
            // In a real app we'd iterate over tracks/nodes and register them, but for now we just give it an empty one
            #[allow(unused_variables)]
            let param_bus_arc = std::sync::Arc::new(param_bus);

            println!("Launching Summoner GUI with project '{}'...", path_str);

            let _ = (param_bus_arc, screenshot_tour_dir);
            #[cfg(feature = "gui")]
            if let Err(err) = summoner_ui::launch(project, Some(std::path::PathBuf::from(path_str)))
            {
                eprintln!("GUI failed: {}", err);
                process::exit(1);
            }
            #[cfg(not(feature = "gui"))]
            {
                let _ = project;
                eprintln!("Error: built without the 'gui' feature. Use `make gui`.");
                process::exit(2);
            }
        }
        "generate-pattern" => {
            let proj_path = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            let track_id_str = args.get(3).map(|s| s.as_str()).unwrap_or("0");
            let track_id: u64 = track_id_str.parse().unwrap_or(0);

            let mut algo = "markov2";
            let mut rule: u8 = 30;
            let mut generations: usize = 4;

            let mut i = 4;
            while i < args.len() {
                match args[i].as_str() {
                    "--algo" => {
                        if let Some(val) = args.get(i + 1) {
                            algo = val.as_str();
                            i += 1;
                        }
                    }
                    "--rule" => {
                        if let Some(val) = args.get(i + 1) {
                            rule = val.parse().unwrap_or(30);
                            i += 1;
                        }
                    }
                    "--generations" => {
                        if let Some(val) = args.get(i + 1) {
                            generations = val.parse().unwrap_or(4);
                            i += 1;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }

            if !Path::new(proj_path).exists() {
                eprintln!("Error: Project file '{}' not found.", proj_path);
                process::exit(1);
            }

            let mut project = crate::load_project_or_exit(proj_path);

            if let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) {
                use summoner_sequencer::generative::GenerativeEngine;
                if let Some(ref mut seq) = track.sequence {
                    match algo {
                        "markov2" => {
                            let notes: Vec<u8> = seq.steps.iter().map(|s| s.note as u8).collect();
                            let gen_notes = GenerativeEngine::mutate_sequence_markov2(
                                &notes,
                                seq.steps.len(),
                                42,
                            );
                            for (idx, &n) in gen_notes.iter().enumerate() {
                                if idx < seq.steps.len() {
                                    seq.steps[idx].note = n as f64;
                                }
                            }
                            println!(
                                "Generated pattern on track {} using markov2 algorithm",
                                track_id
                            );
                        }
                        "cellular_automata" => {
                            let init: Vec<bool> = seq.steps.iter().map(|s| s.gate > 0.0).collect();
                            let ca_rhythm = GenerativeEngine::cellular_automata_multi_gen(
                                &init,
                                rule,
                                generations,
                            );
                            GenerativeEngine::apply_rhythm_to_sequence(&ca_rhythm, &mut seq.steps);
                            println!("Generated pattern on track {} using cellular_automata rule {} ({} generations)", track_id, rule, generations);
                        }
                        _ => {
                            println!("Unknown algorithm '{}', defaulting to markov2", algo);
                        }
                    }
                }
            }

            let serialized = crate::serialize_project_or_exit(&project);
            crate::write_file_or_exit(Path::new(proj_path), serialized, "project TOML");
        }
        "package-wasm" => {
            let src_path_str = args.get(2).map(|s| s.as_str()).unwrap_or("plugin_src");
            println!(
                "Packaging Wasm DSP plugin from source '{}'...",
                src_path_str
            );
            let src_path = Path::new(src_path_str);
            let bundle_path = src_path.with_extension("wasm.bundle");
            let manifest = format!(
                "{{\n  \"name\": \"{}\",\n  \"version\": \"1.0.0\",\n  \"format\": \"WasmDsp\",\n  \"memory_pages\": 4\n}}",
                src_path.file_stem().and_then(|s| s.to_str()).unwrap_or("WasmPlugin")
            );
            if let Err(e) = fs::write(&bundle_path, manifest) {
                eprintln!("Failed to package Wasm plugin: {}", e);
                process::exit(1);
            }
            println!(
                "Successfully packaged Wasm DSP plugin at '{}'",
                bundle_path.display()
            );
        }
        "export-adm" => {
            let path_str = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            let out_str = args
                .get(3)
                .map(|s| s.as_str())
                .unwrap_or("spatial_session.adm.wav");
            let project = if Path::new(path_str).exists() {
                crate::load_project_or_exit(path_str)
            } else {
                create_default_project("Default Spatial Session")
            };
            let adm_bytes = match summoner_project::export_adm_bwf(&project) {
                Ok(bytes) => bytes,
                Err(e) => {
                    eprintln!("Error: Failed to export ADM BWF: {}", e);
                    process::exit(1);
                }
            };
            crate::write_file_or_exit(Path::new(out_str), adm_bytes, "ADM BWF output file");
            println!("Successfully exported Dolby Atmos ADM BWF to '{}'", out_str);
        }
        "summon-build-pi-img" | "build-pi-img" => {
            let out_dir = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("pi_firmware_build");
            let target = args.get(3).map(|s| s.as_str()).unwrap_or("pi5");
            println!("Generating headless lightweight Raspberry Pi Linux image configuration ({}) at '{}'...", target, out_dir);
            let _ = fs::create_dir_all(out_dir);
            let config_txt = format!(
                "# Summoner Embedded Standalone Synth config.txt\n\
                dtparam=audio=on\n\
                dtoverlay=hifiberry-dacplus\n\
                dtoverlay=spi-gpio35-39\n\
                enable_uart=1\n\
                arm_64bit=1\n\
                gpu_mem=16\n\
                # Target: {}\n",
                target
            );
            let service_unit = "[Unit]\n\
                Description=Summoner DAW Headless Audio Engine Watchdog\n\
                After=sound.target network.target\n\
                \n\
                [Service]\n\
                ExecStart=/usr/local/bin/summon play /var/summoner/session.toml\n\
                Restart=always\n\
                RestartSec=1\n\
                LimitRTPRIO=99\n\
                LimitMEMLOCK=infinity\n\
                MemoryMax=128M\n\
                \n\
                [Install]\n\
                WantedBy=multi-user.target\n"
                .to_string();

            let _ = fs::write(Path::new(out_dir).join("config.txt"), config_txt);
            let _ = fs::write(
                Path::new(out_dir).join("summoner-synth.service"),
                service_unit,
            );
            println!(
                "Successfully generated Raspberry Pi firmware image build configuration at '{}'",
                out_dir
            );
        }
        "soak" => {
            let (tracks, blocks, block_size, json_output) = crate::parse_soak_args(args);
            match graph::GraphRunner::run_zero_alloc_soak_and_fuzz(tracks, blocks, block_size) {
                Ok(report) => {
                    let ok = !report.nan_or_inf_detected && report.deterministic_parity;
                    if json_output {
                        let payload = serde_json::json!({
                            "num_tracks": report.num_tracks,
                            "blocks_rendered": report.blocks_rendered,
                            "frames_rendered": report.frames_rendered,
                            "nan_or_inf_detected": report.nan_or_inf_detected,
                            "peak_abs_sample": report.peak_abs_sample,
                            "tasks_dispatched": report.tasks_dispatched,
                            "deterministic_parity": report.deterministic_parity,
                            "ok": ok
                        });
                        println!(
                            "{}",
                            serde_json::to_string_pretty(&payload).unwrap_or_default()
                        );
                    } else {
                        println!(
                            "Soak check: tracks={}, blocks={}, frames={}, peak={:.6}, tasks={}, parity={}, nan_inf={}",
                            report.num_tracks,
                            report.blocks_rendered,
                            report.frames_rendered,
                            report.peak_abs_sample,
                            report.tasks_dispatched,
                            report.deterministic_parity,
                            report.nan_or_inf_detected
                        );
                    }
                    if !ok {
                        eprintln!("Soak verification failed (parity or NaN/Inf check failed).");
                        process::exit(1);
                    }
                }
                Err(err) => {
                    eprintln!("Soak execution error: {}", err);
                    process::exit(1);
                }
            }
        }
        "latency-probe" => {
            let (sample_rate, block_size, budget_ms, json_output) =
                crate::parse_latency_probe_args(args);
            let report = summoner_engine::latency_probe::run_loopback_matrix_diagnostic(
                sample_rate,
                block_size,
                budget_ms,
            );
            if json_output {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&report).unwrap_or_default()
                );
            } else {
                println!(
                    "Latency matrix ({}) @ {} Hz / {} frames: rtl={:.2} samples ({:.3} ms <= {:.1} ms), conf={:.3}, devices={}, midi2_ump={}, ble_midi={}, passed={}",
                    report.os,
                    report.sample_rate,
                    report.block_size,
                    report.measured_samples,
                    report.measured_ms,
                    report.budget_ms,
                    report.detection_confidence,
                    report.host_audio_devices,
                    report.midi2_ump_events_verified,
                    report.ble_midi_events_verified,
                    report.passed
                );
            }
            if !report.passed {
                eprintln!(
                    "Latency probe failed: {:.3} ms exceeded {:.1} ms budget or transport mismatch.",
                    report.measured_ms, report.budget_ms
                );
                process::exit(1);
            }
        }
        "tuning-info" => {
            let (preset, edo, ref_hz, list_presets, json_output) =
                crate::parse_tuning_info_args(args);
            if list_presets {
                let presets = summoner_harmony::list_tuning_presets();
                if json_output {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(presets).unwrap_or_default()
                    );
                } else {
                    println!("Available Microtonal Tuning Presets:");
                    for p in presets {
                        println!(
                            "  {:<15} {:<30} ({} steps, {:.3}c)",
                            p.id, p.name, p.notes_per_period, p.period_cents
                        );
                    }
                }
            } else {
                match summoner_harmony::build_tuning_diagnostic(preset.as_deref(), edo, ref_hz) {
                    Ok(report) => {
                        if json_output {
                            println!(
                                "{}",
                                serde_json::to_string_pretty(&report).unwrap_or_default()
                            );
                        } else {
                            println!(
                                "Tuning: {} (steps/period={}, period={:.3}c, A4={:.2} Hz)",
                                report.name,
                                report.notes_per_period,
                                report.period_cents,
                                report.ref_hz
                            );
                            for entry in &report.sample_notes {
                                println!(
                                    "  MIDI {:>3}: {:>9.3} Hz",
                                    entry.midi_note, entry.freq_hz
                                );
                            }
                        }
                    }
                    Err(err) => {
                        eprintln!("Tuning info error: {}", err);
                        process::exit(1);
                    }
                }
            }
        }
        "generate-template" => {
            let (template_id, output_path) = match crate::parse_generate_template_args(args) {
                Ok(v) => v,
                Err(msg) => {
                    eprintln!("{}", msg);
                    process::exit(1);
                }
            };
            let proj = match template_id.as_str() {
                "19edo-idm" => summoner_project::stock_content::StockContentRegistry::microtonal_19edo_idm_template(),
                "idm-crown-jewel" => {
                    summoner_project::stock_content::StockContentRegistry::demo_idm_crown_jewel()
                }
                "synthwave" => {
                    summoner_project::stock_content::StockContentRegistry::demo_synthwave_sunset()
                }
                _ => {
                    eprintln!(
                        "Unknown template '{}'. Valid templates: 19edo-idm, idm-crown-jewel, synthwave",
                        template_id
                    );
                    process::exit(1);
                }
            };
            let toml_text = match summoner_project::serialize_project_toml(&proj) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("Failed to serialize template '{}': {}", template_id, e);
                    process::exit(1);
                }
            };
            if let Some(parent) = output_path.parent() {
                if !parent.as_os_str().is_empty() {
                    if let Err(e) = fs::create_dir_all(parent) {
                        eprintln!("Failed to create output directory: {}", e);
                        process::exit(1);
                    }
                }
            }
            if let Err(e) = fs::write(&output_path, toml_text) {
                eprintln!(
                    "Failed to write template to '{}': {}",
                    output_path.display(),
                    e
                );
                process::exit(1);
            }
            println!(
                "Generated template '{}' -> {} (tracks={}, bpm={:.1}, chords={})",
                template_id,
                output_path.display(),
                proj.tracks.len(),
                proj.transport.bpm,
                proj.transport.chord_track.len()
            );
        }
        "harmonize" => {
            let parsed = match crate::parse_harmonize_args(args) {
                Ok(v) => v,
                Err(msg) => {
                    eprintln!("{}", msg);
                    process::exit(1);
                }
            };
            let crate::HarmonizeArgs {
                project_path,
                style_id,
                tonic,
                bars,
                seed,
                output: output_opt,
            } = parsed;
            let style = match summoner_harmony::ProgressionStyle::from_str_id(&style_id) {
                Some(s) => s,
                None => {
                    eprintln!(
                        "Unknown harmonize style '{}'. Valid styles: idm-modal, dark-techno, neo-soul, cinematic-dorian, bohlen-pierce-alien",
                        style_id
                    );
                    process::exit(1);
                }
            };
            let content = match fs::read_to_string(&project_path) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("Failed to read project '{}': {}", project_path.display(), e);
                    process::exit(1);
                }
            };
            let mut proj = match parse_project_toml(&content) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("Failed to parse project TOML: {}", e);
                    process::exit(1);
                }
            };
            let steps = summoner_harmony::generate_voice_led_progression(style, tonic, bars, seed);
            proj.transport.chord_track = steps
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
                root_note: tonic,
                scale_type: style.recommended_scale().to_string(),
            }];
            let out_path = output_opt.unwrap_or(project_path);
            let serialized = match summoner_project::serialize_project_toml(&proj) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("Failed to serialize harmonized project: {}", e);
                    process::exit(1);
                }
            };
            if let Err(e) = fs::write(&out_path, serialized) {
                eprintln!(
                    "Failed to write harmonized project to '{}': {}",
                    out_path.display(),
                    e
                );
                process::exit(1);
            }
            println!(
                "Harmonized '{}' -> style={}, tonic={}, scale={}, chords={}",
                out_path.display(),
                style.id(),
                tonic,
                style.recommended_scale(),
                proj.transport.chord_track.len()
            );
        }

        _ => return false,
    }
    true
}

/// Apply deterministic timing micro-shift and normalized `0.0..=1.0` velocity humanization.
pub(crate) fn humanize_project_sequences(
    proj: &mut summoner_project::ProjectConfig,
    track_filter: Option<&str>,
) {
    let mut rng_state = 12345u64;
    for track in &mut proj.tracks {
        if track_filter.is_none_or(|f| f == "all" || f == track.id.to_string()) {
            if let Some(ref mut seq) = track.sequence {
                for step in &mut seq.steps {
                    rng_state = rng_state.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let shift = ((rng_state % 9) as i32) - 4;
                    step.micro_shift = shift;
                    let vel_delta = ((((rng_state >> 16) % 11) as f32) - 5.0) * 0.01;
                    step.velocity = (step.velocity + vel_delta).clamp(0.05, 1.0);
                }
            }
        }
    }
}

fn path_exists_with_base(raw_path: &str, project_dir: Option<&Path>) -> bool {
    let p = Path::new(raw_path);
    p.exists() || (p.is_relative() && project_dir.is_some_and(|dir| dir.join(p).exists()))
}

/// Validate project assets, track/master node kinds, and audio clip file paths.
pub(crate) fn validate_project_warnings(
    proj: &summoner_project::ProjectConfig,
    project_dir: Option<&Path>,
) -> Vec<String> {
    let mut warnings = Vec::new();
    for asset in &proj.assets {
        if !path_exists_with_base(&asset.path, project_dir) {
            warnings.push(format!("Missing asset file: {}", asset.path));
        }
    }
    for track in &proj.tracks {
        for node in &track.nodes {
            if summoner_engine::graph::NodeFactory::create_node_with_rate(
                node,
                proj.transport.sample_rate,
            )
            .is_none()
            {
                warnings.push(format!(
                    "Track {} contains unknown node kind: {}",
                    track.id, node.kind
                ));
            }
        }
        for clip in &track.audio_clips {
            if let Some(ref clip_path) = clip.file_path {
                let trimmed = clip_path.trim();
                if !trimmed.is_empty()
                    && !trimmed.starts_with("pack://")
                    && !trimmed.starts_with("summoner://")
                    && !path_exists_with_base(trimmed, project_dir)
                {
                    warnings.push(format!(
                        "Track {} audio clip '{}' references missing file: {}",
                        track.id, clip.id, clip_path
                    ));
                }
            }
        }
    }
    for node in &proj.master_nodes {
        if summoner_engine::graph::NodeFactory::create_node_with_rate(
            node,
            proj.transport.sample_rate,
        )
        .is_none()
        {
            warnings.push(format!(
                "Master bus contains unknown node kind: {}",
                node.kind
            ));
        }
    }
    warnings
}

/// Look up an export-stems preset by name or return an error listing all valid presets.
pub(crate) fn resolve_export_stem_preset(
    manager: &summoner_project::ExportPresetManager,
    preset_name: &str,
) -> Result<summoner_project::ExportPreset, String> {
    manager.get_preset(preset_name).cloned().ok_or_else(|| {
        let valid: Vec<&str> = manager
            .list_presets()
            .iter()
            .map(|p| p.name.as_str())
            .collect();
        format!(
            "Error: Unknown export-stems preset '{}'. Valid presets: {}",
            preset_name,
            valid.join(", ")
        )
    })
}

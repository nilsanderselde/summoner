use crate::{graph, resolve_project_file_path};
use std::fs;
use std::path::Path;
use std::process;
use summoner_core::node::ProcessContext;
use summoner_project::{create_default_project, parse_project_toml};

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
            let proj = crate::load_project_or_exit(path_str);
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
            let mut proj = crate::load_project_or_exit(path_str);
            normalize_project_order(&mut proj);
            let serialized = crate::serialize_project_or_exit(&proj);
            crate::write_file_or_exit(Path::new(path_str), serialized, "project TOML");
            println!("Canonicalized TOML written back to '{}'.", path_str);
        }
        "migrate" => {
            let path_str = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");
            println!("Migrating project schema: '{}'...", path_str);
            let raw_toml = match fs::read_to_string(path_str) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("Error: Failed to read project file '{}': {}", path_str, e);
                    process::exit(1);
                }
            };
            let old_ver = parse_project_toml(&raw_toml)
                .map(|p| p.version)
                .unwrap_or_else(|_| "legacy".to_string());
            let proj = match migrate_project_toml(&raw_toml) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!(
                        "Error: Failed to migrate project TOML '{}': {}",
                        path_str, e
                    );
                    process::exit(1);
                }
            };
            let new_ver = proj.version.clone();
            let serialized = crate::serialize_project_or_exit(&proj);
            crate::write_file_or_exit(Path::new(path_str), serialized, "project TOML");
            println!(
                "Migrated schema from '{:?}' to '{}' in '{}'.",
                old_ver, new_ver, path_str
            );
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
            let mut proj = crate::load_project_or_exit(&target_file.to_string_lossy());
            humanize_project_sequences(&mut proj, track_filter);
            let serialized = crate::serialize_project_or_exit(&proj);
            crate::write_file_or_exit(&target_file, serialized, "project TOML");
            println!(
                "Humanized track sequence saved back to '{}'.",
                target_file.display()
            );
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
            let mut proj = crate::load_project_or_exit(&target_file.to_string_lossy());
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
            let serialized = crate::serialize_project_or_exit(&proj);
            crate::write_file_or_exit(&target_file, serialized, "project TOML");
            println!(
                "Thinned {} redundant automation points in '{}'.",
                removed_total,
                target_file.display()
            );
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
            match fs::read_to_string(path_str) {
                Ok(content) => match parse_project_toml(&content) {
                    Ok(proj) => {
                        let bpm = proj.transport.bpm;
                        println!("Detected Project Transport BPM: {:.2}", bpm);
                        println!("Estimated Tempo Map: Constant {:.2} BPM", bpm);
                    }
                    Err(e) => {
                        eprintln!("Error: Invalid project TOML '{}': {}", path_str, e);
                        process::exit(1);
                    }
                },
                Err(read_err) => {
                    if Path::new(path_str).exists() {
                        match summoner_dsp::sampler::load_sample_file(Path::new(path_str)) {
                            Ok(buf) => {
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
                                println!(
                                    "Audio Onset Analysis Estimated BPM: {:.2}",
                                    estimated_bpm
                                );
                            }
                            Err(e) => {
                                eprintln!(
                                    "Error: Failed to parse '{}' as project TOML or audio sample: {}",
                                    path_str, e
                                );
                                process::exit(1);
                            }
                        }
                    } else {
                        eprintln!("Error: Failed to read '{}': {}", path_str, read_err);
                        process::exit(1);
                    }
                }
            }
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
            for seq in track.all_sequences_mut() {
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

fn cmp_opt_f64(a: Option<f64>, b: Option<f64>) -> std::cmp::Ordering {
    match (a, b) {
        (None, None) => std::cmp::Ordering::Equal,
        (None, Some(_)) => std::cmp::Ordering::Less,
        (Some(_), None) => std::cmp::Ordering::Greater,
        (Some(x), Some(y)) => x.total_cmp(&y),
    }
}

/// Deterministically sort tracks, clips, automation lanes, timeline points, and routing tables
/// without altering semantic ordering.
pub(crate) fn normalize_project_order(proj: &mut summoner_project::ProjectConfig) {
    proj.tracks.sort_by_key(|t| t.id);
    for track in &mut proj.tracks {
        track.clips.sort_by(|a, b| {
            a.start_beat
                .total_cmp(&b.start_beat)
                .then_with(|| a.clip_name.cmp(&b.clip_name))
                .then_with(|| a.name.cmp(&b.name))
                .then_with(|| a.step_division.total_cmp(&b.step_division))
                .then_with(|| a.steps.len().cmp(&b.steps.len()))
        });
    }
    proj.automation_lanes.sort_by(|a, b| {
        a.track_id
            .cmp(&b.track_id)
            .then_with(|| a.node_idx.cmp(&b.node_idx))
            .then_with(|| a.param_id.cmp(&b.param_id))
    });
    proj.markers.sort_by(|a, b| {
        a.beat
            .total_cmp(&b.beat)
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| cmp_opt_f64(a.end_beat, b.end_beat))
    });
    proj.transport.tempo_points.sort_by(|a, b| {
        a.beat
            .total_cmp(&b.beat)
            .then_with(|| a.bpm.total_cmp(&b.bpm))
            .then_with(|| a.curve.cmp(&b.curve))
            .then_with(|| cmp_opt_f64(a.target_bpm, b.target_bpm))
            .then_with(|| a.ramp_length_beats.total_cmp(&b.ramp_length_beats))
    });
    proj.transport.meter_points.sort_by(|a, b| {
        a.beat
            .total_cmp(&b.beat)
            .then_with(|| a.numerator.cmp(&b.numerator))
            .then_with(|| a.denominator.cmp(&b.denominator))
    });
    proj.transport.key_points.sort_by(|a, b| {
        a.beat
            .total_cmp(&b.beat)
            .then_with(|| a.root_note.cmp(&b.root_note))
            .then_with(|| a.scale_type.cmp(&b.scale_type))
    });
    proj.sidechain_routes.sort_by(|a, b| {
        a.source_track_id
            .cmp(&b.source_track_id)
            .then_with(|| a.dest_track_id.cmp(&b.dest_track_id))
            .then_with(|| a.dest_node_idx.cmp(&b.dest_node_idx))
            .then_with(|| a.route_to_aux_input.cmp(&b.route_to_aux_input))
    });
    proj.modulation_links.sort_by(|a, b| {
        a.source_track_id
            .cmp(&b.source_track_id)
            .then_with(|| a.dest_track_id.cmp(&b.dest_track_id))
            .then_with(|| a.dest_node_idx.cmp(&b.dest_node_idx))
            .then_with(|| a.param_id.cmp(&b.param_id))
    });
    proj.midi_mappings.sort_by(|a, b| {
        a.channel
            .cmp(&b.channel)
            .then_with(|| a.cc.cmp(&b.cc))
            .then_with(|| a.track_id.cmp(&b.track_id))
            .then_with(|| a.param_id.cmp(&b.param_id))
            .then_with(|| a.device_name.cmp(&b.device_name))
    });
}

/// Migrate a raw project TOML string via `ProjectConfig::migrate_schema`,
/// upgrading `"1.0"` projects to `"1.1.0"` without downgrading newer versions.
pub(crate) fn migrate_project_toml(raw: &str) -> Result<summoner_project::ProjectConfig, String> {
    summoner_project::ProjectConfig::migrate_schema(raw)
}

#[cfg(test)]
mod tests {
    use super::*;
    use summoner_project::schema::{
        ControllerMappingMode, KeyPointConfig, MarkerConfig, MeterPointConfig, MidiMappingConfig,
        ModulationLinkConfig, ModulationLinkMode, SequenceConfig, SidechainRouteConfig,
        TempoPointConfig,
    };
    use summoner_project::serialize_project_toml;

    #[test]
    fn migrate_upgrades_v1_0_and_preserves_v1_1_0() {
        let mut v10 = create_default_project("Legacy");
        v10.version = "1.0".to_string();
        let raw_v10 = serialize_project_toml(&v10).expect("serialize v1.0");
        let migrated_v10 = migrate_project_toml(&raw_v10).expect("migrate v1.0");
        assert_eq!(migrated_v10.version, "1.1.0");

        let raw_v11 = serialize_project_toml(&migrated_v10).expect("serialize v1.1.0");
        let migrated_v11 = migrate_project_toml(&raw_v11).expect("migrate v1.1.0");
        assert_eq!(migrated_v11.version, "1.1.0");

        let mut v12 = create_default_project("Newer");
        v12.version = "1.2.0".to_string();
        let raw_v12 = serialize_project_toml(&v12).expect("serialize v1.2.0");
        let migrated_v12 = migrate_project_toml(&raw_v12).expect("migrate v1.2.0");
        assert_eq!(migrated_v12.version, "1.2.0");
    }

    #[test]
    fn normalize_project_order_is_deterministic_across_input_permutations() {
        let midi_a = MidiMappingConfig {
            channel: 1,
            cc: 10,
            param_id: "gain".to_string(),
            track_id: Some(1),
            mode: ControllerMappingMode::Absolute,
            min_val: 0.0,
            max_val: 1.0,
            soft_takeover: false,
            device_name: Some("DevA".to_string()),
        };
        let midi_b = MidiMappingConfig {
            channel: 1,
            cc: 74,
            param_id: "cutoff".to_string(),
            track_id: Some(2),
            mode: ControllerMappingMode::Absolute,
            min_val: 0.0,
            max_val: 1.0,
            soft_takeover: false,
            device_name: Some("DevB".to_string()),
        };

        let marker_a = MarkerConfig {
            name: "Intro".to_string(),
            beat: 0.0,
            end_beat: Some(8.0),
            ..Default::default()
        };
        let marker_b = MarkerConfig {
            name: "Drop".to_string(),
            beat: 16.0,
            end_beat: Some(32.0),
            ..Default::default()
        };

        let tempo_a = TempoPointConfig {
            beat: 0.0,
            bpm: 120.0,
            curve: "Jump".to_string(),
            target_bpm: None,
            ramp_length_beats: 0.0,
        };
        let tempo_b = TempoPointConfig {
            beat: 8.0,
            bpm: 140.0,
            curve: "Ramp".to_string(),
            target_bpm: Some(160.0),
            ramp_length_beats: 4.0,
        };

        let meter_a = MeterPointConfig {
            beat: 0.0,
            numerator: 4,
            denominator: 4,
        };
        let meter_b = MeterPointConfig {
            beat: 8.0,
            numerator: 7,
            denominator: 8,
        };

        let key_a = KeyPointConfig {
            beat: 0.0,
            root_note: 0,
            scale_type: "Major".to_string(),
        };
        let key_b = KeyPointConfig {
            beat: 16.0,
            root_note: 9,
            scale_type: "Minor".to_string(),
        };

        let sc_a = SidechainRouteConfig {
            source_track_id: 1,
            dest_track_id: 2,
            dest_node_idx: Some(0),
            ..Default::default()
        };
        let sc_b = SidechainRouteConfig {
            source_track_id: 2,
            dest_track_id: 1,
            dest_node_idx: Some(1),
            ..Default::default()
        };

        let mod_a = ModulationLinkConfig {
            source_track_id: 1,
            dest_track_id: 2,
            dest_node_idx: Some(0),
            param_id: "cutoff".to_string(),
            min: 200.0,
            max: 4000.0,
            attack_ms: 5.0,
            release_ms: 80.0,
            depth: 1.0,
            inverted: false,
            mode: ModulationLinkMode::EnvelopeFollower,
            enabled: true,
        };
        let mod_b = ModulationLinkConfig {
            source_track_id: 1,
            dest_track_id: 2,
            dest_node_idx: Some(0),
            param_id: "resonance".to_string(),
            min: 0.1,
            max: 0.9,
            attack_ms: 5.0,
            release_ms: 80.0,
            depth: 1.0,
            inverted: false,
            mode: ModulationLinkMode::EnvelopeFollower,
            enabled: true,
        };

        let clip_a = SequenceConfig {
            start_beat: 0.0,
            clip_name: Some("Alpha".to_string()),
            name: "SeqA".to_string(),
            ..Default::default()
        };
        let clip_b = SequenceConfig {
            start_beat: 4.0,
            clip_name: Some("Beta".to_string()),
            name: "SeqB".to_string(),
            ..Default::default()
        };

        let mut p1 = create_default_project("NormTest");
        p1.midi_mappings = vec![midi_a.clone(), midi_b.clone()];
        p1.markers = vec![marker_a.clone(), marker_b.clone()];
        p1.transport.tempo_points = vec![tempo_a.clone(), tempo_b.clone()];
        p1.transport.meter_points = vec![meter_a.clone(), meter_b.clone()];
        p1.transport.key_points = vec![key_a.clone(), key_b.clone()];
        p1.sidechain_routes = vec![sc_a.clone(), sc_b.clone()];
        p1.modulation_links = vec![mod_a.clone(), mod_b.clone()];
        p1.tracks[0].clips = vec![clip_a.clone(), clip_b.clone()];

        let mut p2 = create_default_project("NormTest");
        p2.midi_mappings = vec![midi_b, midi_a];
        p2.markers = vec![marker_b, marker_a];
        p2.transport.tempo_points = vec![tempo_b, tempo_a];
        p2.transport.meter_points = vec![meter_b, meter_a];
        p2.transport.key_points = vec![key_b, key_a];
        p2.sidechain_routes = vec![sc_b, sc_a];
        p2.modulation_links = vec![mod_b, mod_a];
        p2.tracks[0].clips = vec![clip_b, clip_a];

        normalize_project_order(&mut p1);
        normalize_project_order(&mut p2);

        let toml1 = serialize_project_toml(&p1).expect("serialize p1");
        let toml2 = serialize_project_toml(&p2).expect("serialize p2");
        assert_eq!(toml1, toml2);
    }
}

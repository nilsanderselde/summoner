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
            proj.tracks.sort_by_key(|t| t.id);
            proj.automation_lanes.sort_by(|a, b| {
                a.track_id
                    .cmp(&b.track_id)
                    .then_with(|| a.node_idx.cmp(&b.node_idx))
                    .then_with(|| a.param_id.cmp(&b.param_id))
            });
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
            let mut proj = crate::load_project_or_exit(path_str);
            let old_ver = proj.version.clone();
            proj.version = "1.0".to_string();
            let serialized = crate::serialize_project_or_exit(&proj);
            crate::write_file_or_exit(Path::new(path_str), serialized, "project TOML");
            println!(
                "Migrated schema from '{:?}' to '1.0' in '{}'.",
                old_ver, path_str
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

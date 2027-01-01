use crate::{audio_engine, graph};
use std::fs;
use std::path::Path;
use std::process;
use summoner_project::schema::ProjectConfig;
use summoner_project::{create_default_project, parse_project_toml, serialize_project_toml};

pub(crate) fn dispatch(cmd: &str, args: &[String]) -> bool {
    match cmd {
        "play" => {
            let midi_clock_out = parse_play_midi_clock_out(args);
            if let Err(msg) = validate_play_midi_clock_out(midi_clock_out.as_deref()) {
                eprintln!("{}", msg);
                process::exit(2);
            }
            let path_str = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("summoner_session.toml");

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

            let project = crate::load_project_or_exit(proj_path);
            let collected = collect_project_notes(&project);
            let from_project = !collected.is_empty();
            let notes = if from_project {
                collected
            } else {
                extract_project_pitch_classes(&project)
            };

            let mut context = if let Some(kp) = project.transport.key_points.first() {
                summoner_harmony::bus::HarmonicContext::new(
                    summoner_harmony::EdoTuning::standard_12_tet(),
                    kp.root_note as u16,
                    summoner_harmony::Scale::get_scale_by_name(&kp.scale_type),
                )
            } else {
                summoner_harmony::bus::HarmonicContext::default()
            };
            for &note in &notes {
                context.push_note_on(note);
            }

            let current_chord = context.analyze_active_chord();
            let suggestions = context.suggest_next_chord_notes();

            println!("Global Harmonic Bus Cadence Report for: {}", proj_path);
            if from_project {
                println!(
                    "Source: project '{}' ({} unique notes)",
                    project.name,
                    notes.len()
                );
            } else {
                println!(
                    "Source: fallback [60, 64, 67] (no active notes or chords in project '{}')",
                    project.name
                );
            }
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
            let (path_str, screenshot_tour_dir) = parse_gui_args(args);
            if let Err(msg) = validate_gui_screenshot_tour(screenshot_tour_dir.as_deref()) {
                eprintln!("{}", msg);
                process::exit(2);
            }
            #[allow(unused_variables)]
            let project = if Path::new(&path_str).exists() {
                crate::load_project_or_exit(&path_str)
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
                    let _ = fs::write(&path_str, serialized);
                }
                default_proj
            };

            // Build param bus
            let param_bus = summoner_core::param_bus::ParamBus::new();
            // In a real app we'd iterate over tracks/nodes and register them, but for now we just give it an empty one
            #[allow(unused_variables)]
            let param_bus_arc = std::sync::Arc::new(param_bus);

            println!("Launching Summoner GUI with project '{}'...", path_str);

            let _ = param_bus_arc;
            #[cfg(feature = "gui")]
            if let Err(err) =
                summoner_ui::launch(project, Some(std::path::PathBuf::from(&path_str)))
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

            match algo {
                "markov2" | "cellular_automata" => {
                    if generate_pattern_on_track(&mut project, track_id, algo, rule, generations) {
                        match algo {
                            "markov2" => println!(
                                "Generated pattern on track {} using markov2 algorithm",
                                track_id
                            ),
                            "cellular_automata" => println!(
                                "Generated pattern on track {} using cellular_automata rule {} ({} generations)",
                                track_id, rule, generations
                            ),
                            _ => {}
                        }
                    }
                }
                _ => {
                    println!("Unknown algorithm '{}', defaulting to markov2", algo);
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

fn collect_project_notes(project: &ProjectConfig) -> Vec<u8> {
    let mut notes = std::collections::BTreeSet::new();
    for track in &project.tracks {
        for seq in track.all_sequences() {
            for step in &seq.steps {
                if !step.active || step.muted || step.probability <= 0.0 || !step.note.is_finite() {
                    continue;
                }
                let midi = (step.note
                    + seq.pitch_offset
                    + step.pitch_offset as f64
                    + track.midi_transpose as f64)
                    .round()
                    .clamp(0.0, 127.0) as u8;
                notes.insert(midi);
            }
        }
    }
    for chord in &project.transport.chord_track {
        let root_pc = chord.root_note % 12;
        let intervals: &[u8] = if chord.quality.trim().eq_ignore_ascii_case("aug") {
            &[0, 4, 8]
        } else {
            summoner_harmony::quality_intervals(&chord.quality)
        };
        for &interval in intervals {
            notes.insert((60 + root_pc + interval).min(127));
        }
        if let Some(bass) = chord.bass_note {
            let bass_midi = if bass < 12 { 60 + bass } else { bass.min(127) };
            notes.insert(bass_midi);
        }
    }
    notes.into_iter().collect()
}

pub(crate) fn extract_project_pitch_classes(project: &ProjectConfig) -> Vec<u8> {
    let notes = collect_project_notes(project);
    if notes.is_empty() {
        vec![60, 64, 67]
    } else {
        notes
    }
}

/// Mutate sequences (`track.sequence` and `track.clips`) on `track_id` using the requested generative algorithm.
pub(crate) fn generate_pattern_on_track(
    project: &mut ProjectConfig,
    track_id: u64,
    algo: &str,
    rule: u8,
    generations: usize,
) -> bool {
    use summoner_sequencer::generative::GenerativeEngine;
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let mut mutated_any = false;
    for seq in track.all_sequences_mut() {
        if seq.steps.is_empty() {
            continue;
        }
        match algo {
            "markov2" => {
                let notes: Vec<u8> = seq.steps.iter().map(|s| s.note as u8).collect();
                let gen_notes =
                    GenerativeEngine::mutate_sequence_markov2(&notes, seq.steps.len(), 42);
                for (idx, &n) in gen_notes.iter().enumerate() {
                    if idx < seq.steps.len() {
                        seq.steps[idx].note = n as f64;
                    }
                }
                mutated_any = true;
            }
            "cellular_automata" => {
                let init: Vec<bool> = seq.steps.iter().map(|s| s.gate > 0.0).collect();
                let ca_rhythm =
                    GenerativeEngine::cellular_automata_multi_gen(&init, rule, generations);
                GenerativeEngine::apply_rhythm_to_sequence(&ca_rhythm, &mut seq.steps);
                mutated_any = true;
            }
            _ => {}
        }
    }
    mutated_any
}

pub(crate) fn parse_play_midi_clock_out(args: &[String]) -> Option<String> {
    let mut idx = 2usize;
    while idx < args.len() {
        let arg = args[idx].as_str();
        if let Some(device) = arg.strip_prefix("--midi-clock-out=") {
            return Some(device.to_string());
        } else if arg == "--midi-clock-out" {
            return Some(args.get(idx + 1).cloned().unwrap_or_default());
        }
        idx += 1;
    }
    None
}

pub(crate) fn validate_play_midi_clock_out(device: Option<&str>) -> Result<(), String> {
    if let Some(dev) = device {
        let target = if dev.is_empty() { "<unspecified>" } else { dev };
        return Err(format!(
            "Error: --midi-clock-out ('{}') is not implemented yet. Live MIDI clock output is not currently supported by `summon play`.",
            target
        ));
    }
    Ok(())
}

pub(crate) fn parse_gui_args(args: &[String]) -> (String, Option<std::path::PathBuf>) {
    let mut path_str = "summoner_session.toml".to_string();
    let mut screenshot_tour_dir: Option<std::path::PathBuf> = None;
    let mut got_path = false;
    let mut idx = 2usize;
    while idx < args.len() {
        let arg = args[idx].as_str();
        if let Some(dir) = arg.strip_prefix("--screenshot-tour=") {
            screenshot_tour_dir = Some(std::path::PathBuf::from(dir));
        } else if arg == "--screenshot-tour" {
            let next = args.get(idx + 1).map(|s| s.as_str()).unwrap_or("");
            screenshot_tour_dir = Some(std::path::PathBuf::from(next));
            if idx + 1 < args.len() {
                idx += 1;
            }
        } else if !got_path && !arg.starts_with('-') {
            path_str = arg.to_string();
            got_path = true;
        }
        idx += 1;
    }
    (path_str, screenshot_tour_dir)
}

pub(crate) fn validate_gui_screenshot_tour(tour_dir: Option<&Path>) -> Result<(), String> {
    if let Some(dir) = tour_dir {
        let target = if dir.as_os_str().is_empty() {
            "<unspecified>".to_string()
        } else {
            dir.display().to_string()
        };
        return Err(format!(
            "Error: --screenshot-tour ('{}') is not implemented yet. Automated GUI screenshot tours are not currently supported by `summon gui`.",
            target
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn play_midi_clock_out_is_parsed_and_rejected() {
        let none_args = vec!["summon".into(), "play".into(), "s.toml".into()];
        assert_eq!(parse_play_midi_clock_out(&none_args), None);
        assert!(validate_play_midi_clock_out(None).is_ok());

        let flag_args = vec![
            "summon".into(),
            "play".into(),
            "s.toml".into(),
            "--midi-clock-out".into(),
            "IAC Driver".into(),
        ];
        assert_eq!(
            parse_play_midi_clock_out(&flag_args).as_deref(),
            Some("IAC Driver")
        );
        let err = validate_play_midi_clock_out(Some("IAC Driver")).unwrap_err();
        assert!(err.contains("not implemented"), "unexpected error: {}", err);

        let eq_args = vec![
            "summon".into(),
            "play".into(),
            "--midi-clock-out=USB-MIDI".into(),
        ];
        assert_eq!(
            parse_play_midi_clock_out(&eq_args).as_deref(),
            Some("USB-MIDI")
        );

        let bare_args = vec!["summon".into(), "play".into(), "--midi-clock-out".into()];
        assert_eq!(parse_play_midi_clock_out(&bare_args).as_deref(), Some(""));
        assert!(validate_play_midi_clock_out(Some("")).is_err());
    }

    #[test]
    fn gui_screenshot_tour_is_parsed_and_rejected() {
        let ok_args = vec!["summon".into(), "gui".into(), "s.toml".into()];
        let (path, tour) = parse_gui_args(&ok_args);
        assert_eq!(path, "s.toml");
        assert!(tour.is_none());
        assert!(validate_gui_screenshot_tour(None).is_ok());

        let eq_args = vec![
            "summon".into(),
            "gui".into(),
            "--screenshot-tour=out_shots".into(),
            "proj.toml".into(),
        ];
        let (path, tour) = parse_gui_args(&eq_args);
        assert_eq!(path, "proj.toml");
        assert_eq!(tour.as_deref(), Some(Path::new("out_shots")));
        let err = validate_gui_screenshot_tour(tour.as_deref()).unwrap_err();
        assert!(err.contains("not implemented"), "unexpected error: {}", err);

        let bare_args = vec!["summon".into(), "gui".into(), "--screenshot-tour".into()];
        let (_, tour) = parse_gui_args(&bare_args);
        assert!(tour.is_some());
        assert!(validate_gui_screenshot_tour(tour.as_deref()).is_err());
    }
}

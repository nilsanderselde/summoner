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

//! CLI entry point for Summoner DAW (`summon`).

pub use summoner_engine::audio_engine;
pub mod export_clap;
pub mod github;
pub use summoner_engine::graph;
pub mod osc;

mod commands_a;
mod commands_b;
mod commands_c;
mod pack_commands;

use std::env;
use std::path::{Path, PathBuf};
use std::process;

pub(crate) fn print_usage() {
    println!("Summoner DAW CLI (`summon`)");
    println!("Usage:");
    println!("  summon init [PATH]");
    println!("  summon render-stub [PROJECT_PATH] [--frames N]");
    println!("  summon render-wav [PROJECT_PATH] [OUTPUT_WAV_PATH] [--frames N] [--sample-rate HZ] [--bit-depth 16|24] [--normalize-lufs LUFS] [--dither none|tpdf|shaped] [--stems DIR]");
    println!("  summon render-batch [MANIFEST_PATH]");
    println!("  summon patch-export [PROJECT_PATH]");
    println!("  summon patch-export-clap [PROJECT_PATH] [OUTPUT_DIR]");
    println!("  summon commit-history [PROJECT_PATH]");
    println!("  summon undo [PROJECT_DIR]");
    println!("  summon redo [PROJECT_DIR]");
    println!("  summon patch-to-pr [PROJECT_DIR] [--repo owner/repo] [--title \"TITLE\"]");
    println!("  summon gui [PROJECT_PATH] [--screenshot-tour OUT_DIR (not yet implemented)]");
    println!("  summon play [PROJECT_PATH] [--midi-clock-out DEVICE (not yet implemented)]");
    println!("  summon asset-add [PROJECT_PATH] [WAV_PATH]");
    println!("  summon asset-verify [PROJECT_PATH]");
    println!("  summon tune [PROJECT_PATH] [SCL_PATH]");
    println!("  summon harmony-suggest [PROJECT_PATH]");
    println!("  summon capabilities [--deny-simulated]");
    println!("  summon sfz-convert [SFZ_DIR] [OUTPUT_DIR]");
    println!("  summon auto-slice [ASSET_PATH] [OUTPUT_TOML] [--threshold 0.15] [--algorithm spectral_flux]");
    println!("  summon load-preset <preset.sfz> <SAMPLES_BASE_DIR>");
    println!("  summon generate-pattern [PROJECT_PATH] [TRACK_ID] [--algo markov2|cellular_automata] [--rule 30] [--generations 4]");
    println!("  summon generate-melody [SEED_NOTES] [LENGTH]");
    println!("  summon stem-split [INPUT_WAV] [OUTPUT_DIR]");
    println!("  summon watch [PROJECT_PATH] [--once]");
    println!("  summon diff [PROJECT_A] [PROJECT_B]");
    println!("  summon validate [PROJECT_PATH]");
    println!("  summon profile [PROJECT_PATH]");
    println!(
        "  summon bake-presets [PRESET_DIR] [--tag TAG] [--favorites-only] [--favorites-file PATH]"
    );
    println!("  summon normalize-project [PROJECT_PATH]");
    println!("  summon migrate [PROJECT_PATH]");
    println!("  summon export-stems [PROJECT_PATH] [OUTPUT_DIR] [--bit-depth 16|24] [--sample-rate HZ] [--frames N] [--normalize-lufs LUFS] [--dither none|tpdf|shaped] [--include-master]");
    println!("  summon humanize [PROJECT_PATH] [TRACK_ID]");
    println!("  summon punch <PROJECT_PATH> <IN_BEAT|none> <OUT_BEAT|none> [--comp|--overdub]");
    println!("  summon take-pass <PROJECT_PATH> <TRACK_ID> [--start B] [--dur B] [--name LABEL] [--wav PATH] [--activate]");
    println!("  summon thin-automation [PROJECT_PATH]");
    println!("  summon list-devices");
    println!("  summon tempo-map [PROJECT_PATH]");
    println!("  summon eval-script [PROJECT_PATH] [SCRIPT_PATH]");
    println!("  summon list-scripts [PROJECT_PATH]");
    println!("  summon package-wasm [SRC]");
    println!("  summon export-adm [PROJECT_PATH] [OUTPUT_ADM_PATH]");
    println!("  summon convert [INPUT_PATH] [OUTPUT_PATH] [--format=flac]");
    println!("  summon scan-plugin [PLUGIN_PATH]");
    println!("  summon analyze-crash-dump [FILE_OR_DIR]");
    println!("  summon benchmark [PROJECT_PATH] [--frames N] [--runs R] [--block-size B] [--json]");
    println!("  summon soak [--tracks N] [--blocks B] [--block-size S] [--json]");
    println!("  summon latency-probe [--sample-rate N] [--block-size S] [--budget-ms M] [--json]");
    println!("  summon tuning-info [--preset NAME | --edo N] [--ref-hz 440.0] [--list] [--json]");
    println!("  summon generate-template <19edo-idm|idm-crown-jewel|synthwave> [OUTPUT_TOML]");
    println!("  summon harmonize <PROJECT_PATH> [--style=idm-modal] [--tonic=0] [--bars=4] [--seed=42] [--output=OUT_TOML]");
    println!("  summon pack <list|inspect|verify|install|mount|mounts> [ARGS]");
    println!("  summon-build-pi-img [OUTPUT_DIR] [--target pi5|pizero2w]");
}

pub(crate) fn resolve_project_file_path<P: AsRef<Path>>(input: P) -> PathBuf {
    let p = input.as_ref();
    if p.is_dir() {
        for name in &["summoner_session.toml", "session.toml", "project.toml"] {
            let candidate = p.join(name);
            if candidate.exists() {
                return candidate;
            }
        }
        p.join("summoner_session.toml")
    } else {
        p.to_path_buf()
    }
}

pub(crate) fn load_project_or_exit(path_str: &str) -> summoner_project::schema::ProjectConfig {
    let content = match std::fs::read_to_string(path_str) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error: Failed to read project file '{}': {}", path_str, e);
            process::exit(1);
        }
    };
    match summoner_project::parse_project_toml(&content) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error: Invalid project TOML '{}': {}", path_str, e);
            process::exit(1);
        }
    }
}

pub(crate) fn serialize_project_or_exit(
    project: &summoner_project::schema::ProjectConfig,
) -> String {
    match summoner_project::serialize_project_toml(project) {
        Ok(serialized) => serialized,
        Err(e) => {
            eprintln!("Error: Failed to serialize project TOML: {}", e);
            process::exit(1);
        }
    }
}

pub(crate) fn write_file_or_exit(path: &Path, contents: impl AsRef<[u8]>, label: &str) {
    if let Err(e) = std::fs::write(path, contents) {
        eprintln!(
            "Error: Failed to write {} '{}': {}",
            label,
            path.display(),
            e
        );
        process::exit(1);
    }
}

pub(crate) fn create_dir_all_or_exit(path: &Path, label: &str) {
    if let Err(e) = std::fs::create_dir_all(path) {
        eprintln!(
            "Error: Failed to create {} '{}': {}",
            label,
            path.display(),
            e
        );
        process::exit(1);
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage();
        process::exit(0);
    }

    match args[1].as_str() {
        "--help" | "-h" | "help" | "--version" | "-v" => {
            print_usage();
            process::exit(0);
        }
        cmd => {
            if !pack_commands::dispatch(cmd, &args)
                && !commands_a::dispatch(cmd, &args)
                && !commands_b::dispatch(cmd, &args)
                && !commands_c::dispatch(cmd, &args)
            {
                print_usage();
                process::exit(1);
            }
        }
    }
}

/// Helper to parse CLI arguments for `summon convert`.
pub fn parse_convert_args(args: &[String]) -> Result<(PathBuf, PathBuf, String), String> {
    let input_path_str = match args.get(2) {
        Some(p) => p.as_str(),
        None => {
            return Err("Usage: summon convert <INPUT_PATH> <OUTPUT_PATH> [--format=<flac|wav|ogg|mp3|aiff>]".to_string());
        }
    };
    let output_path_str = match args.get(3) {
        Some(p) => p.as_str(),
        None => {
            return Err("Usage: summon convert <INPUT_PATH> <OUTPUT_PATH> [--format=<flac|wav|ogg|mp3|aiff>]".to_string());
        }
    };
    let mut format = "flac".to_string();
    let mut idx = 4;
    while idx < args.len() {
        if args[idx].starts_with("--format=") {
            format = args[idx].trim_start_matches("--format=").to_string();
        } else if args[idx] == "--format" {
            if let Some(val) = args.get(idx + 1) {
                format = val.clone();
                idx += 1;
            }
        }
        idx += 1;
    }

    Ok((
        PathBuf::from(input_path_str),
        PathBuf::from(output_path_str),
        format,
    ))
}

/// Helper to parse CLI arguments for `summon soak`.
pub fn parse_soak_args(args: &[String]) -> (usize, usize, usize, bool) {
    let mut tracks = 64usize;
    let mut blocks = 16usize;
    let mut block_size = 256usize;
    let mut json_output = false;

    let mut idx = 2usize;
    while idx < args.len() {
        let arg = args[idx].as_str();
        if let Some(val) = arg.strip_prefix("--tracks=") {
            if let Ok(parsed) = val.parse::<usize>() {
                tracks = parsed;
            }
        } else if arg == "--tracks" {
            if let Some(next) = args.get(idx + 1) {
                if let Ok(parsed) = next.parse::<usize>() {
                    tracks = parsed;
                }
                idx += 1;
            }
        } else if let Some(val) = arg.strip_prefix("--blocks=") {
            if let Ok(parsed) = val.parse::<usize>() {
                blocks = parsed;
            }
        } else if arg == "--blocks" {
            if let Some(next) = args.get(idx + 1) {
                if let Ok(parsed) = next.parse::<usize>() {
                    blocks = parsed;
                }
                idx += 1;
            }
        } else if let Some(val) = arg.strip_prefix("--block-size=") {
            if let Ok(parsed) = val.parse::<usize>() {
                block_size = parsed;
            }
        } else if arg == "--block-size" {
            if let Some(next) = args.get(idx + 1) {
                if let Ok(parsed) = next.parse::<usize>() {
                    block_size = parsed;
                }
                idx += 1;
            }
        } else if arg == "--json" {
            json_output = true;
        }
        idx += 1;
    }

    (
        tracks.max(1),
        blocks.max(1),
        block_size.clamp(16, 8192),
        json_output,
    )
}

/// Helper to parse CLI arguments for `summon latency-probe`.
pub fn parse_latency_probe_args(args: &[String]) -> (u32, usize, f64, bool) {
    let mut sample_rate = 48_000u32;
    let mut block_size = 128usize;
    let mut budget_ms = 12.0f64;
    let mut json_output = false;

    let mut idx = 2usize;
    while idx < args.len() {
        let arg = args[idx].as_str();
        if let Some(val) = arg.strip_prefix("--sample-rate=") {
            if let Ok(parsed) = val.parse::<u32>() {
                sample_rate = parsed;
            }
        } else if arg == "--sample-rate" {
            if let Some(next) = args.get(idx + 1) {
                if let Ok(parsed) = next.parse::<u32>() {
                    sample_rate = parsed;
                }
                idx += 1;
            }
        } else if let Some(val) = arg.strip_prefix("--block-size=") {
            if let Ok(parsed) = val.parse::<usize>() {
                block_size = parsed;
            }
        } else if arg == "--block-size" {
            if let Some(next) = args.get(idx + 1) {
                if let Ok(parsed) = next.parse::<usize>() {
                    block_size = parsed;
                }
                idx += 1;
            }
        } else if let Some(val) = arg.strip_prefix("--budget-ms=") {
            if let Ok(parsed) = val.parse::<f64>() {
                budget_ms = parsed;
            }
        } else if arg == "--budget-ms" {
            if let Some(next) = args.get(idx + 1) {
                if let Ok(parsed) = next.parse::<f64>() {
                    budget_ms = parsed;
                }
                idx += 1;
            }
        } else if arg == "--json" {
            json_output = true;
        }
        idx += 1;
    }

    (
        sample_rate.clamp(8_000, 384_000),
        block_size.clamp(16, 8192),
        budget_ms.clamp(1.0, 500.0),
        json_output,
    )
}

/// Helper to parse CLI arguments for `summon tuning-info`.
pub fn parse_tuning_info_args(args: &[String]) -> (Option<String>, Option<u16>, f64, bool, bool) {
    let mut preset: Option<String> = None;
    let mut edo: Option<u16> = None;
    let mut ref_hz = 440.0_f64;
    let mut list_presets = false;
    let mut json_output = false;

    let mut idx = 2usize;
    while idx < args.len() {
        let arg = args[idx].as_str();
        if let Some(val) = arg.strip_prefix("--preset=") {
            if !val.is_empty() {
                preset = Some(val.to_string());
            }
        } else if arg == "--preset" {
            if let Some(next) = args.get(idx + 1) {
                if !next.is_empty() {
                    preset = Some(next.clone());
                }
                idx += 1;
            }
        } else if let Some(val) = arg.strip_prefix("--edo=") {
            if let Ok(parsed) = val.parse::<u16>() {
                edo = Some(parsed.max(1));
            }
        } else if arg == "--edo" {
            if let Some(next) = args.get(idx + 1) {
                if let Ok(parsed) = next.parse::<u16>() {
                    edo = Some(parsed.max(1));
                }
                idx += 1;
            }
        } else if let Some(val) = arg.strip_prefix("--ref-hz=") {
            if let Ok(parsed) = val.parse::<f64>() {
                ref_hz = parsed;
            }
        } else if arg == "--ref-hz" {
            if let Some(next) = args.get(idx + 1) {
                if let Ok(parsed) = next.parse::<f64>() {
                    ref_hz = parsed;
                }
                idx += 1;
            }
        } else if arg == "--list" {
            list_presets = true;
        } else if arg == "--json" {
            json_output = true;
        }
        idx += 1;
    }

    (preset, edo, ref_hz, list_presets, json_output)
}

/// Helper to parse CLI arguments for `summon generate-template`.
pub fn parse_generate_template_args(args: &[String]) -> Result<(String, PathBuf), String> {
    let template_id = args
        .get(2)
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            "Usage: summon generate-template <19edo-idm|idm-crown-jewel|synthwave> [OUTPUT_TOML]"
                .to_string()
        })?;
    let output_path = args
        .get(3)
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(format!("{}.toml", template_id)));
    Ok((template_id, output_path))
}

/// Parsed CLI arguments for `summon harmonize`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HarmonizeArgs {
    pub project_path: PathBuf,
    pub style_id: String,
    pub tonic: u8,
    pub bars: usize,
    pub seed: u64,
    pub output: Option<PathBuf>,
}

/// Helper to parse CLI arguments for `summon harmonize`.
pub fn parse_harmonize_args(args: &[String]) -> Result<HarmonizeArgs, String> {
    let project_path_str = args
        .get(2)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| {
            "Usage: summon harmonize <PROJECT_PATH> [--style=idm-modal] [--tonic=0] [--bars=4] [--seed=42] [--output=OUT_TOML]"
                .to_string()
        })?;
    let mut style = "idm-modal".to_string();
    let mut tonic = 0u8;
    let mut bars = 4usize;
    let mut seed = 42u64;
    let mut output: Option<PathBuf> = None;

    let mut idx = 3usize;
    while idx < args.len() {
        let arg = args[idx].as_str();
        if let Some(val) = arg.strip_prefix("--style=") {
            if !val.is_empty() {
                style = val.to_string();
            }
        } else if arg == "--style" {
            if let Some(next) = args.get(idx + 1) {
                if !next.is_empty() {
                    style = next.clone();
                }
                idx += 1;
            }
        } else if let Some(val) = arg.strip_prefix("--tonic=") {
            if let Ok(parsed) = val.parse::<u8>() {
                tonic = parsed % 12;
            }
        } else if arg == "--tonic" {
            if let Some(next) = args.get(idx + 1) {
                if let Ok(parsed) = next.parse::<u8>() {
                    tonic = parsed % 12;
                }
                idx += 1;
            }
        } else if let Some(val) = arg.strip_prefix("--bars=") {
            if let Ok(parsed) = val.parse::<usize>() {
                bars = parsed;
            }
        } else if arg == "--bars" {
            if let Some(next) = args.get(idx + 1) {
                if let Ok(parsed) = next.parse::<usize>() {
                    bars = parsed;
                }
                idx += 1;
            }
        } else if let Some(val) = arg.strip_prefix("--seed=") {
            if let Ok(parsed) = val.parse::<u64>() {
                seed = parsed;
            }
        } else if arg == "--seed" {
            if let Some(next) = args.get(idx + 1) {
                if let Ok(parsed) = next.parse::<u64>() {
                    seed = parsed;
                }
                idx += 1;
            }
        } else if let Some(val) = arg.strip_prefix("--output=") {
            if !val.is_empty() {
                output = Some(PathBuf::from(val));
            }
        } else if arg == "--output" {
            if let Some(next) = args.get(idx + 1) {
                if !next.is_empty() {
                    output = Some(PathBuf::from(next));
                }
                idx += 1;
            }
        }
        idx += 1;
    }

    Ok(HarmonizeArgs {
        project_path: resolve_project_file_path(project_path_str),
        style_id: style,
        tonic: tonic % 12,
        bars: bars.clamp(1, 64),
        seed,
        output,
    })
}

#[cfg(test)]
mod tests;

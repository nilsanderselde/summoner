// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Shared CLAP plugin crate generator used by both `summon export-clap` and the GUI.

use crate::schema::ProjectConfig;
use crate::{parse_project_toml, serialize_project_toml};
use std::fs;
use std::path::{Path, PathBuf};

fn find_crate_path(crate_name: &str) -> String {
    let cwd = std::env::current_dir().unwrap_or_default();
    let candidates = [
        cwd.join("crates").join(crate_name),
        cwd.join("..").join(crate_name),
        cwd.join("..").join("crates").join(crate_name),
    ];
    for cand in &candidates {
        if cand.join("Cargo.toml").exists() {
            if let Ok(abs) = cand.canonicalize() {
                let path_str = abs.to_string_lossy().replace('\\', "/");
                let clean_str = path_str
                    .strip_prefix("//?/")
                    .or_else(|| path_str.strip_prefix("\\\\?\\"))
                    .unwrap_or(&path_str);
                return clean_str.to_string();
            }
        }
    }
    format!("../{crate_name}")
}

/// Sanitize a display name or filename stem into a valid lowercase Cargo package identifier.
pub fn sanitize_clap_plugin_name(raw: &str) -> String {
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
        "summon_plugin".to_string()
    } else if trimmed.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        format!("summon_{trimmed}")
    } else {
        trimmed.to_string()
    }
}

/// Generate a standalone Rust CLAP plugin crate from raw TOML project source.
pub fn generate_clap_plugin_from_toml_str(
    raw_toml: &str,
    plugin_name: &str,
    source_path_label: &str,
    output_dir: &Path,
) -> Result<PathBuf, String> {
    let cargo_template = include_str!("clap_plugin_template/Cargo.toml.template");
    let lib_template = include_str!("clap_plugin_template/lib.rs.template");

    let safe_name = if plugin_name.trim().is_empty() {
        "summon_plugin".to_string()
    } else {
        plugin_name.trim().to_string()
    };

    let parsed_project = parse_project_toml(raw_toml).ok();
    let instrument_name = parsed_project
        .as_ref()
        .and_then(|p| p.tracks.first())
        .map(|t| t.name.as_str())
        .unwrap_or(&safe_name);

    let plugin_id = format!("com.summoner.{}", safe_name.to_lowercase());
    let plugin_version = "0.1.0";

    let core_path = find_crate_path("summoner_core");
    let dsp_path = find_crate_path("summoner_dsp");
    let project_path_crate = find_crate_path("summoner_project");

    let cargo_toml = cargo_template
        .replace("{{plugin_name}}", &safe_name)
        .replace("{{plugin_version}}", plugin_version)
        .replace("{{core_path}}", &core_path)
        .replace("{{dsp_path}}", &dsp_path)
        .replace("{{project_path}}", &project_path_crate);

    let escaped_toml = raw_toml
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\r', "")
        .replace('\n', "\\n");

    let lib_rs = lib_template
        .replace("{{plugin_id}}", &plugin_id)
        .replace("{{plugin_name}}", &safe_name)
        .replace("{{instrument_name}}", instrument_name)
        .replace("{{preset_toml}}", &escaped_toml)
        .replace("{{plugin_version}}", plugin_version)
        .replace(
            "{{project_path_str}}",
            &source_path_label.replace('\\', "/"),
        );

    let plugin_dir = output_dir.join(&safe_name);
    let src_dir = plugin_dir.join("src");

    fs::create_dir_all(&src_dir).map_err(|e| format!("Failed to create CLAP dir: {e}"))?;
    fs::write(plugin_dir.join("Cargo.toml"), cargo_toml)
        .map_err(|e| format!("Failed to write Cargo.toml: {e}"))?;
    fs::write(src_dir.join("lib.rs"), lib_rs)
        .map_err(|e| format!("Failed to write src/lib.rs: {e}"))?;
    fs::write(
        plugin_dir.join("build.sh"),
        "#!/bin/sh\ncargo build --release\n",
    )
    .map_err(|e| format!("Failed to write build.sh: {e}"))?;
    fs::write(
        plugin_dir.join("build.bat"),
        "@echo off\r\ncargo build --release\r\n",
    )
    .map_err(|e| format!("Failed to write build.bat: {e}"))?;

    Ok(plugin_dir)
}

/// Generate a standalone Rust CLAP plugin crate from a project `.toml` file on disk.
pub fn generate_clap_plugin(
    project_toml_path: &Path,
    output_dir: &Path,
) -> Result<PathBuf, String> {
    let raw_toml = fs::read_to_string(project_toml_path)
        .map_err(|e| format!("Failed to read '{}': {e}", project_toml_path.display()))?;
    let plugin_name = project_toml_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("summon_plugin");
    let source_label = project_toml_path.to_string_lossy();
    generate_clap_plugin_from_toml_str(&raw_toml, plugin_name, &source_label, output_dir)
}

/// Export an in-memory `ProjectConfig` as a standalone Rust CLAP plugin crate.
pub fn export_project_as_clap_plugin(
    project: &ProjectConfig,
    project_path: Option<&Path>,
    output_dir: &Path,
) -> Result<PathBuf, String> {
    let raw_toml =
        serialize_project_toml(project).map_err(|e| format!("Failed to serialize project: {e}"))?;
    let raw_name = project_path
        .and_then(|p| p.file_stem())
        .and_then(|s| s.to_str())
        .unwrap_or(project.name.as_str());
    let plugin_name = sanitize_clap_plugin_name(raw_name);
    let source_label = project_path
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| project.name.clone());
    generate_clap_plugin_from_toml_str(&raw_toml, &plugin_name, &source_label, output_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_plugin_name_produces_valid_cargo_ident() {
        assert_eq!(
            sanitize_clap_plugin_name("My Synth Patch!"),
            "my_synth_patch"
        );
        assert_eq!(sanitize_clap_plugin_name("303 Acid"), "summon_303_acid");
        assert_eq!(sanitize_clap_plugin_name("   "), "summon_plugin");
    }

    #[test]
    fn export_project_writes_complete_clap_crate() {
        let project = crate::create_default_project("Sprint 21 Test!");
        let out_dir =
            std::env::temp_dir().join(format!("summoner_clap_export_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&out_dir);

        let plugin_dir = export_project_as_clap_plugin(&project, None, &out_dir)
            .expect("CLAP export should succeed");

        assert!(plugin_dir.join("Cargo.toml").is_file());
        assert!(plugin_dir.join("src").join("lib.rs").is_file());
        assert!(plugin_dir.join("build.sh").is_file());
        assert!(plugin_dir.join("build.bat").is_file());

        let cargo = fs::read_to_string(plugin_dir.join("Cargo.toml")).unwrap();
        assert!(cargo.contains("name = \"sprint_21_test\""));
        let lib = fs::read_to_string(plugin_dir.join("src").join("lib.rs")).unwrap();
        assert!(lib.contains("com.summoner.sprint_21_test"));
        assert!(lib.contains("Master Track"));
        assert!(lib.contains("Sprint 21 Test!"));

        let _ = fs::remove_dir_all(&out_dir);
    }
}

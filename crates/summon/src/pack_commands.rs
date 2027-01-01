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

//! `summon pack` CLI subcommands for `.spack` sample packs and external library mounts.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process;
use summoner_project::library::{
    default_user_mounts_file, default_user_packs_dir, verify_spack_file, LibraryMountConfig,
    LibraryResolver, PackRegistry, PackSource, UserMountsConfig,
};

fn default_registry_path() -> PathBuf {
    let local = PathBuf::from("packs").join("registry.toml");
    if local.is_file() {
        return local;
    }
    PathBuf::from("packs/registry.toml")
}

fn print_pack_usage() {
    println!("Usage: summon pack <subcommand>");
    println!("  summon pack list [--registry PATH] [--tag TAG] [--search QUERY]");
    println!("  summon pack inspect <PACK_ID_OR_PATH>");
    println!("  summon pack verify <SPACK_PATH> [--blake3 HEX]");
    println!("  summon pack install <PACK_ID|--all> [--registry PATH] [--dir DIR]");
    println!("  summon pack mount <NAME> <DIR_OR_ARCHIVE>");
    println!("  summon pack mounts");
}

/// Dispatch `summon pack ...`. Returns `true` if handled.
pub(crate) fn dispatch(cmd: &str, args: &[String]) -> bool {
    if cmd != "pack" {
        return false;
    }
    let Some(sub) = args.get(2).map(|s| s.as_str()) else {
        print_pack_usage();
        return true;
    };

    match sub {
        "list" => cmd_list(args),
        "inspect" => cmd_inspect(args),
        "verify" => cmd_verify(args),
        "install" => cmd_install(args),
        "mount" => cmd_mount(args),
        "mounts" => cmd_mounts(),
        _ => {
            print_pack_usage();
            process::exit(1);
        }
    }
    true
}

fn flag_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let mut i = 0;
    while i < args.len() {
        if args[i] == flag {
            return args.get(i + 1).map(|s| s.as_str());
        }
        if let Some(val) = args[i].strip_prefix(&format!("{}=", flag)) {
            return Some(val);
        }
        i += 1;
    }
    None
}

fn pack_matches_filters(
    id: &str,
    name: &str,
    extra_terms: &[String],
    tag: Option<&str>,
    search: Option<&str>,
) -> bool {
    let hay = format!("{} {} {}", id, name, extra_terms.join(" ")).to_lowercase();
    if let Some(t) = tag.map(str::trim).filter(|s| !s.is_empty()) {
        if !hay.contains(&t.to_lowercase()) {
            return false;
        }
    }
    if let Some(q) = search.map(str::trim).filter(|s| !s.is_empty()) {
        if !hay.contains(&q.to_lowercase()) {
            return false;
        }
    }
    true
}

fn cmd_list(args: &[String]) {
    let tag_filter = flag_value(args, "--tag");
    let search_filter = flag_value(args, "--search");
    let resolver = LibraryResolver::with_default_search_paths();
    let mounted = resolver.mounted_packs();
    let filtered_mounted: Vec<_> = mounted
        .iter()
        .filter(|pack| {
            let mut terms = pack.preset_uris();
            terms.extend(pack.sfz_uris());
            terms.push(pack.manifest.description.clone());
            pack_matches_filters(
                &pack.manifest.id,
                &pack.manifest.name,
                &terms,
                tag_filter,
                search_filter,
            )
        })
        .collect();
    println!("Installed / Mounted Packs ({}):", filtered_mounted.len());
    if filtered_mounted.is_empty() {
        println!("  (none matching in SUMMONER_PACKS_DIR, local/packs, or OS user packs dir)");
    } else {
        for pack in &filtered_mounted {
            let loc = match &pack.source {
                PackSource::Archive(p) | PackSource::Directory(p) => p.display().to_string(),
            };
            println!(
                "  {:<26} v{:<7} [{:<10}] {:>4} samples, {:>2} presets, {:>2} sfz  ({})",
                pack.manifest.id,
                pack.manifest.version,
                pack.manifest.license_spdx,
                pack.sample_uris().len(),
                pack.preset_uris().len(),
                pack.sfz_uris().len(),
                loc
            );
        }
    }

    let reg_path = flag_value(args, "--registry")
        .map(PathBuf::from)
        .unwrap_or_else(default_registry_path);
    if reg_path.is_file() {
        match PackRegistry::load_from_path(&reg_path) {
            Ok(reg) => {
                let filtered_reg: Vec<_> = reg
                    .packs
                    .iter()
                    .filter(|entry| {
                        let terms = vec![entry.description.clone(), entry.license_spdx.clone()];
                        pack_matches_filters(
                            &entry.id,
                            &entry.name,
                            &terms,
                            tag_filter,
                            search_filter,
                        )
                    })
                    .collect();
                println!(
                    "\nRegistry Catalog ({}, {} packs):",
                    reg_path.display(),
                    filtered_reg.len()
                );
                for entry in &filtered_reg {
                    let status = if resolver.get_pack(&entry.id).is_some() {
                        "installed"
                    } else {
                        "available"
                    };
                    let mb = entry.size_bytes as f64 / (1024.0 * 1024.0);
                    println!(
                        "  [{:<9}] {:<26} v{:<7} [{:<10}] {:>6.1} MB  {}",
                        status, entry.id, entry.version, entry.license_spdx, mb, entry.name
                    );
                }
            }
            Err(e) => eprintln!("Warning: {}", e),
        }
    }
}

fn cmd_inspect(args: &[String]) {
    let Some(target) = args.get(3).map(|s| s.as_str()) else {
        eprintln!("Usage: summon pack inspect <PACK_ID_OR_PATH>");
        process::exit(1);
    };
    let path = Path::new(target);
    let mut resolver = LibraryResolver::with_default_search_paths();
    let pack_id = if path.is_file() {
        match resolver.mount_spack(path) {
            Ok(m) => m.id,
            Err(e) => {
                eprintln!("Error: {}", e);
                process::exit(1);
            }
        }
    } else if path.is_dir() {
        match resolver.mount_pack_dir(path) {
            Ok(m) => m.id,
            Err(e) => {
                eprintln!("Error: {}", e);
                process::exit(1);
            }
        }
    } else {
        target.to_string()
    };

    let Some(pack) = resolver.get_pack(&pack_id) else {
        eprintln!("Pack '{}' not found.", target);
        process::exit(1);
    };

    println!("Pack:        {} ({})", pack.manifest.name, pack.manifest.id);
    println!("Version:     {}", pack.manifest.version);
    println!("License:     {}", pack.manifest.license_spdx);
    println!("Authors:     {}", pack.manifest.authors.join(", "));
    if let Some(ref url) = pack.manifest.upstream_url {
        println!("Upstream:    {}", url);
    }
    println!("Attribution: {}", pack.manifest.attribution);
    println!("Samples:     {}", pack.sample_uris().len());
    println!("Presets:     {}", pack.preset_uris().len());
    for uri in pack.preset_uris() {
        println!("  - {}", uri);
    }
    println!("SFZ Maps:    {}", pack.sfz_uris().len());
    for uri in pack.sfz_uris().iter().take(20) {
        println!("  - {}", uri);
    }
}

fn cmd_verify(args: &[String]) {
    let Some(target) = args.get(3).map(|s| s.as_str()) else {
        eprintln!("Usage: summon pack verify <SPACK_PATH> [--blake3 HEX]");
        process::exit(1);
    };
    let expected = flag_value(args, "--blake3");
    match verify_spack_file(Path::new(target), expected) {
        Ok(report) => {
            println!("OK: {}", report.path.display());
            println!("  id:          {}", report.manifest.id);
            println!("  version:     {}", report.manifest.version);
            println!("  license:     {}", report.manifest.license_spdx);
            println!("  blake3:      {}", report.blake3);
            println!("  size_bytes:  {}", report.size_bytes);
            println!(
                "  samples:     {} (stored={}, compressed={})",
                report.sample_entries, report.stored_audio_entries, report.compressed_audio_entries
            );
            println!("  presets:     {}", report.preset_entries);
            println!("  sfz:         {}", report.sfz_entries);
        }
        Err(e) => {
            eprintln!("VERIFY FAILED: {}", e);
            process::exit(1);
        }
    }
}

fn cmd_install(args: &[String]) {
    let Some(target) = args.get(3).map(|s| s.as_str()) else {
        eprintln!("Usage: summon pack install <PACK_ID|--all> [--registry PATH] [--dir DIR]");
        process::exit(1);
    };
    let reg_path = flag_value(args, "--registry")
        .map(PathBuf::from)
        .unwrap_or_else(default_registry_path);
    let registry = match PackRegistry::load_from_path(&reg_path) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    };
    let dest_dir = flag_value(args, "--dir")
        .map(PathBuf::from)
        .unwrap_or_else(default_user_packs_dir);
    if let Err(e) = fs::create_dir_all(&dest_dir) {
        eprintln!("Failed to create '{}': {}", dest_dir.display(), e);
        process::exit(1);
    }

    let entries: Vec<_> = if target == "--all" {
        registry.packs.iter().collect()
    } else if let Some(entry) = registry.find(target) {
        vec![entry]
    } else {
        eprintln!("Pack '{}' not found in '{}'.", target, reg_path.display());
        process::exit(1);
    };

    for entry in entries {
        let dest_path = dest_dir.join(&entry.filename);
        let tmp_path = dest_dir.join(format!("{}.part", entry.filename));
        println!("Downloading {} from {}...", entry.id, entry.download_url);
        let resp = match ureq::get(&entry.download_url).call() {
            Ok(r) => r,
            Err(e) => {
                eprintln!("Download failed for '{}': {}", entry.id, e);
                process::exit(1);
            }
        };
        let mut reader = resp.into_reader();
        let mut out = match File::create(&tmp_path) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("Failed to create '{}': {}", tmp_path.display(), e);
                process::exit(1);
            }
        };
        let mut buf = [0u8; 64 * 1024];
        loop {
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    if let Err(e) = out.write_all(&buf[..n]) {
                        eprintln!("Write error: {}", e);
                        let _ = fs::remove_file(&tmp_path);
                        process::exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("Read error: {}", e);
                    let _ = fs::remove_file(&tmp_path);
                    process::exit(1);
                }
            }
        }
        drop(out);

        let expected = if entry.blake3.is_empty() {
            None
        } else {
            Some(entry.blake3.as_str())
        };
        match verify_spack_file(&tmp_path, expected) {
            Ok(report) => {
                if let Err(e) = fs::rename(&tmp_path, &dest_path) {
                    eprintln!("Failed to finalize '{}': {}", dest_path.display(), e);
                    let _ = fs::remove_file(&tmp_path);
                    process::exit(1);
                }
                println!(
                    "Installed {} ({} samples, {} presets) -> {}",
                    report.manifest.id,
                    report.sample_entries,
                    report.preset_entries,
                    dest_path.display()
                );
            }
            Err(e) => {
                let _ = fs::remove_file(&tmp_path);
                eprintln!("Verification failed for '{}': {}", entry.id, e);
                process::exit(1);
            }
        }
    }
}

fn cmd_mount(args: &[String]) {
    let (Some(name), Some(path)) = (args.get(3), args.get(4)) else {
        eprintln!("Usage: summon pack mount <NAME> <DIR_OR_ARCHIVE>");
        process::exit(1);
    };
    let target_path = Path::new(path);
    if !target_path.exists() {
        eprintln!("Mount target does not exist: '{}'", path);
        process::exit(1);
    }
    let mounts_file = default_user_mounts_file();
    let mut cfg = UserMountsConfig::load(&mounts_file);
    cfg.mounts.retain(|m| !m.name.eq_ignore_ascii_case(name));
    cfg.mounts.push(LibraryMountConfig {
        name: name.clone(),
        path: path.clone(),
        read_only: true,
    });
    if let Err(e) = cfg.save(&mounts_file) {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
    println!(
        "Mounted lib://{}/ -> {} (saved to {})",
        name,
        path,
        mounts_file.display()
    );
}

fn cmd_mounts() {
    let resolver = LibraryResolver::with_default_search_paths();
    let mounts = resolver.external_mounts();
    println!("External Library Mounts ({}):", mounts.len());
    for (name, path) in mounts {
        println!("  lib://{}/  ->  {}", name, path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::pack_matches_filters;

    #[test]
    fn sprint51_pack_list_filter_helpers() {
        let terms = vec!["acoustic grand piano sfz".to_string()];
        assert!(pack_matches_filters(
            "virtuosity-piano",
            "Virtuosity Piano",
            &terms,
            Some("acoustic"),
            Some("piano")
        ));
        assert!(!pack_matches_filters(
            "virtuosity-piano",
            "Virtuosity Piano",
            &terms,
            Some("synth"),
            None
        ));
        assert!(pack_matches_filters(
            "virtuosity-piano",
            "Virtuosity Piano",
            &terms,
            None,
            None
        ));
    }
}

// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Sample Packs & Project Asset Manager modal (`assets`, `library_mounts`, `.spack`, `instrument_preset`).

use crate::command::Command;
use crate::session::Session;
use crate::session_assets::{
    list_project_pack_summaries, verify_project_assets, AssetCheckStatus, PackSummary,
};
use crate::theme;
use egui::{Context, RichText};

/// Ephemeral UI state for the Sample Packs & Assets manager window.
#[derive(Debug, Default)]
pub struct AssetsModalState {
    pub verify_report: Vec<(String, String, AssetCheckStatus)>,
    pub cached_packs: Option<Vec<PackSummary>>,
    pub status_line: String,
    pub last_mounts_len: usize,
    pub pack_search: String,
    pub pack_tag_filter: String,
    pub pack_favorites_only: bool,
    pub favorites: Option<crate::preset_catalog::PresetFavoritesStore>,
}

/// Render the Sample Packs & Assets manager modal when `open` is true.
pub fn show(
    ctx: &Context,
    open: &mut bool,
    session: &mut Session,
    state: &mut AssetsModalState,
    selected_track_id: Option<u64>,
) {
    if !*open {
        return;
    }
    if state.cached_packs.is_none() || state.last_mounts_len != session.project.library_mounts.len()
    {
        state.cached_packs = Some(list_project_pack_summaries(&session.project));
        state.last_mounts_len = session.project.library_mounts.len();
    }

    let pal = theme::palette(ctx);
    egui::Window::new("Sample Packs & Assets")
        .open(open)
        .resizable(true)
        .collapsible(false)
        .default_width(560.0)
        .default_height(440.0)
        .show(ctx, |ui| {
            // Section 1: Track Instrument Preset
            if let Some(tid) = selected_track_id {
                let (track_name, cur_preset) = session
                    .project
                    .tracks
                    .iter()
                    .find(|t| t.id == tid)
                    .map(|t| (t.name.clone(), t.instrument_preset.clone()))
                    .unwrap_or_default();
                ui.label(
                    RichText::new(format!("Track Instrument Preset — {track_name}"))
                        .strong()
                        .color(pal.text),
                );
                ui.horizontal_wrapped(|ui| {
                    let lbl = cur_preset.as_deref().unwrap_or("None (using Devices rack)");
                    ui.label(RichText::new(lbl).small().color(pal.solo_cyan));
                    if ui.small_button("Browse .preset.toml / .sfz...").clicked() {
                        if let Some(path) = crate::file_dialog::open_instrument_preset_file() {
                            session.apply(Command::SetTrackInstrumentPreset {
                                track_id: tid,
                                preset_uri: Some(path.to_string_lossy().into_owned()),
                            });
                        }
                    }
                    if cur_preset.is_some() && ui.small_button("Clear").clicked() {
                        session.apply(Command::SetTrackInstrumentPreset {
                            track_id: tid,
                            preset_uri: None,
                        });
                    }
                });
                ui.separator();
            }

            // Section 2: Project Assets (BLAKE3 integrity)
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!("Project Assets ({})", session.project.assets.len()))
                        .strong()
                        .color(pal.text),
                );
                if ui
                    .small_button("+ Add Asset...")
                    .on_hover_text(
                        "Register audio file with BLAKE3 hash (matches summon asset-add)",
                    )
                    .clicked()
                {
                    if let Some(path) = crate::file_dialog::open_audio_file() {
                        let p_str = path.to_string_lossy().into_owned();
                        if session.apply(Command::AddProjectAsset {
                            path: p_str,
                            auto_slice: false,
                            slice_threshold: 0.15,
                        }) {
                            state.status_line = format!("Added asset {}", path.display());
                            state.verify_report.clear();
                        }
                    }
                }
                if ui
                    .small_button("Verify All (BLAKE3)")
                    .on_hover_text(
                        "Verify file presence and BLAKE3 checksums (matches summon asset-verify)",
                    )
                    .clicked()
                {
                    let report = verify_project_assets(&session.project);
                    let ok_count = report
                        .iter()
                        .filter(|(_, _, s)| matches!(s, AssetCheckStatus::Ok { .. }))
                        .count();
                    let total = report.len();
                    state.status_line = format!("Verified {ok_count}/{total} asset(s) OK");
                    state.verify_report = report;
                }
            });

            if session.project.assets.is_empty() {
                ui.label(
                    RichText::new("No registered project assets yet.")
                        .small()
                        .color(pal.text_muted),
                );
            } else {
                let mut relink_req: Option<(usize, String)> = None;
                let mut remove_asset: Option<usize> = None;
                let mut import_clip: Option<(String, String)> = None;
                egui::ScrollArea::vertical()
                    .id_source("assets_list_scroll")
                    .max_height(130.0)
                    .show(ui, |ui| {
                        for (idx, asset) in session.project.assets.iter().enumerate() {
                            let status = state
                                .verify_report
                                .get(idx)
                                .filter(|(id, _, _)| id == &asset.id)
                                .map(|(_, _, st)| st);
                            ui.horizontal_wrapped(|ui| {
                                let short_hash: String = asset.hash.chars().take(10).collect();
                                ui.label(RichText::new(&asset.id).small().strong().color(pal.text));
                                ui.label(
                                    RichText::new(format!("[{short_hash}]"))
                                        .monospace()
                                        .small()
                                        .color(pal.text_muted),
                                );
                                match status {
                                    Some(AssetCheckStatus::Ok { .. }) => {
                                        ui.label(
                                            RichText::new("OK")
                                                .small()
                                                .strong()
                                                .color(pal.play_green),
                                        );
                                    }
                                    Some(AssetCheckStatus::Missing) => {
                                        ui.label(
                                            RichText::new("MISSING")
                                                .small()
                                                .strong()
                                                .color(egui::Color32::from_rgb(0xef, 0x44, 0x44)),
                                        );
                                    }
                                    Some(AssetCheckStatus::HashMismatch { .. }) => {
                                        ui.label(
                                            RichText::new("MISMATCH")
                                                .small()
                                                .strong()
                                                .color(pal.mute_amber),
                                        );
                                    }
                                    Some(AssetCheckStatus::ReadError(err)) => {
                                        ui.label(
                                            RichText::new("ERR")
                                                .small()
                                                .strong()
                                                .color(pal.mute_amber),
                                        )
                                        .on_hover_text(err);
                                    }
                                    None => {}
                                }
                                if ui.small_button("Relink...").clicked() {
                                    if let Some(p) = crate::file_dialog::open_audio_file() {
                                        relink_req = Some((idx, p.to_string_lossy().into_owned()));
                                    }
                                }
                                if selected_track_id.is_some()
                                    && ui.small_button("+ Clip").clicked()
                                {
                                    import_clip = Some((asset.path.clone(), asset.id.clone()));
                                }
                                if ui.small_button("×").clicked() {
                                    remove_asset = Some(idx);
                                }
                            });
                        }
                    });
                if let Some((idx, new_path)) = relink_req {
                    if session.apply(Command::RelinkProjectAsset {
                        index: idx,
                        new_path,
                    }) {
                        state.status_line = "Relinked asset & updated BLAKE3 hash.".to_string();
                        state.verify_report.clear();
                    }
                }
                if let Some((fp, name)) = import_clip {
                    if let Some(tid) = selected_track_id {
                        let dur = crate::file_dialog::estimate_audio_duration_beats(
                            std::path::Path::new(&fp),
                            session.project.transport.bpm,
                        );
                        session.apply(Command::ImportAudioClip {
                            track_id: tid,
                            file_path: fp,
                            name,
                            start_beat: 0.0,
                            duration_beats: dur,
                        });
                    }
                }
                if let Some(idx) = remove_asset {
                    session.apply(Command::RemoveProjectAsset { index: idx });
                    state.verify_report.clear();
                }
            }

            ui.separator();

            // Section 3: Library Mounts & .spack Packs
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!(
                        "Library Mounts ({})",
                        session.project.library_mounts.len()
                    ))
                    .strong()
                    .color(pal.text),
                );
                if ui.small_button("+ Mount .spack...").clicked() {
                    if let Some(path) = crate::file_dialog::open_spack_file() {
                        let name = path
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("pack")
                            .to_string();
                        session.apply(Command::AddLibraryMount {
                            name,
                            path: path.to_string_lossy().into_owned(),
                            read_only: true,
                        });
                        state.cached_packs = None;
                    }
                }
                if ui.small_button("+ Mount Folder...").clicked() {
                    if let Some(dir) = crate::file_dialog::pick_library_mount_dir() {
                        let name = dir
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("library")
                            .to_string();
                        session.apply(Command::AddLibraryMount {
                            name,
                            path: dir.to_string_lossy().into_owned(),
                            read_only: true,
                        });
                        state.cached_packs = None;
                    }
                }
                if ui.small_button("Refresh Packs").clicked() {
                    state.cached_packs = Some(list_project_pack_summaries(&session.project));
                    state.last_mounts_len = session.project.library_mounts.len();
                }
            });

            if !session.project.library_mounts.is_empty() {
                let mut rm_mount: Option<usize> = None;
                for (mi, mount) in session.project.library_mounts.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&mount.name).small().strong().color(pal.text));
                        ui.label(RichText::new(&mount.path).small().color(pal.text_muted));
                        if ui.small_button("×").clicked() {
                            rm_mount = Some(mi);
                        }
                    });
                }
                if let Some(mi) = rm_mount {
                    session.apply(Command::RemoveLibraryMount { index: mi });
                    state.cached_packs = None;
                }
            }

            if state.favorites.is_none() {
                state.favorites =
                    Some(crate::preset_catalog::PresetFavoritesStore::load_from_path(
                        &crate::preset_catalog::PresetFavoritesStore::default_path(),
                    ));
            }
            let mut favs_dirty = false;
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.pack_search)
                        .hint_text("Search packs / presets...")
                        .desired_width(170.0),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut state.pack_tag_filter)
                        .hint_text("Tag...")
                        .desired_width(90.0),
                );
                let fav_btn = egui::Button::new(RichText::new("★ Favs").small().color(
                    if state.pack_favorites_only {
                        pal.on_accent
                    } else {
                        pal.mute_amber
                    },
                ))
                .fill(if state.pack_favorites_only {
                    pal.mute_amber
                } else {
                    pal.surface
                });
                if ui.add(fav_btn).clicked() {
                    state.pack_favorites_only = !state.pack_favorites_only;
                }
            });
            let search_lc = state.pack_search.trim().to_lowercase();
            let tag_lc = state.pack_tag_filter.trim().to_lowercase();

            let packs = state.cached_packs.clone().unwrap_or_default();
            egui::ScrollArea::vertical()
                .id_source("spack_browser_scroll")
                .max_height(180.0)
                .show(ui, |ui| {
                    if packs.is_empty() {
                        ui.label(
                            RichText::new("No .spack packs mounted — click + Mount .spack...")
                                .small()
                                .color(pal.text_muted),
                        );
                    } else {
                        for pack in &packs {
                            let hdr = format!(
                                "{} v{} [{}] ({} presets, {} sfz, {} samples)",
                                pack.name,
                                pack.version,
                                pack.license_spdx,
                                pack.preset_uris.len(),
                                pack.sfz_uris.len(),
                                pack.sample_uris.len()
                            );
                            egui::CollapsingHeader::new(hdr)
                                .id_source(("spack_hdr", &pack.id))
                                .show(ui, |ui| {
                                    for uri in pack.preset_uris.iter().chain(pack.sfz_uris.iter()) {
                                        let leaf = uri.rsplit('/').next().unwrap_or(uri.as_str());
                                        let hay = format!("{} {} {}", pack.id, pack.name, uri)
                                            .to_lowercase();
                                        if !search_lc.is_empty() && !hay.contains(&search_lc) {
                                            continue;
                                        }
                                        if !tag_lc.is_empty() && !hay.contains(&tag_lc) {
                                            continue;
                                        }
                                        let is_fav = state
                                            .favorites
                                            .as_ref()
                                            .is_some_and(|f| f.is_favorite(uri));
                                        if state.pack_favorites_only && !is_fav {
                                            continue;
                                        }
                                        ui.horizontal(|ui| {
                                            let star = if is_fav { "★" } else { "☆" };
                                            let star_col = if is_fav {
                                                pal.mute_amber
                                            } else {
                                                pal.text_muted
                                            };
                                            if ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new(star).color(star_col),
                                                    )
                                                    .frame(false),
                                                )
                                                .on_hover_text("Toggle favorite preset")
                                                .clicked()
                                            {
                                                if let Some(ref mut f) = state.favorites {
                                                    f.toggle(uri);
                                                    favs_dirty = true;
                                                }
                                            }
                                            ui.label(RichText::new(leaf).small().color(pal.text));
                                            if let Some(tid) = selected_track_id {
                                                if ui.small_button("Load on Track").clicked() {
                                                    session.apply(
                                                        Command::SetTrackInstrumentPreset {
                                                            track_id: tid,
                                                            preset_uri: Some(uri.clone()),
                                                        },
                                                    );
                                                }
                                            }
                                        });
                                    }
                                    for uri in pack.sample_uris.iter().take(32) {
                                        let leaf = uri.rsplit('/').next().unwrap_or(uri.as_str());
                                        if !search_lc.is_empty()
                                            && !leaf.to_lowercase().contains(&search_lc)
                                        {
                                            continue;
                                        }
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(leaf).small().color(pal.text_muted),
                                            );
                                            if let Some(tid) = selected_track_id {
                                                if ui.small_button("+ Clip").clicked() {
                                                    session.apply(Command::ImportAudioClip {
                                                        track_id: tid,
                                                        file_path: uri.clone(),
                                                        name: leaf.to_string(),
                                                        start_beat: 0.0,
                                                        duration_beats: 4.0,
                                                    });
                                                }
                                            }
                                        });
                                    }
                                });
                        }
                    }
                });
            if favs_dirty {
                if let Some(ref f) = state.favorites {
                    let _ = f
                        .save_to_path(&crate::preset_catalog::PresetFavoritesStore::default_path());
                }
            }

            if !state.status_line.is_empty() {
                ui.separator();
                ui.label(
                    RichText::new(&state.status_line)
                        .small()
                        .color(pal.text_muted),
                );
            }
        });
}

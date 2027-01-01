// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! History & Project Doctor modal (`F4`): schema validation/migration, canonical normalization,
//! `GitSessionDag` milestones/patches, and disk-backed `git2` commits/branches/undo/redo.

use crate::command::Command;
use crate::session::Session;
use crate::session_doctor;
use crate::theme;
use egui::{Context, RichText, ScrollArea};
use summoner_project::git_dag::{self, GitRepoStatus, GitSessionDag};

/// Persistent UI state for the History & Project Doctor modal.
pub struct HistoryModalState {
    pub dag: Option<GitSessionDag>,
    pub milestone_msg: String,
    pub branch_name: String,
    pub git_commit_msg: String,
    pub warnings: Option<Vec<String>>,
    pub repo_status: Option<Result<GitRepoStatus, String>>,
    pub patch_preview: Option<String>,
    pub status: Option<String>,
}

impl Default for HistoryModalState {
    fn default() -> Self {
        Self {
            dag: None,
            milestone_msg: "Session milestone".to_string(),
            branch_name: "patch/idea-1".to_string(),
            git_commit_msg: "Session checkpoint".to_string(),
            warnings: None,
            repo_status: None,
            patch_preview: None,
            status: None,
        }
    }
}

fn clean_clone(session: &Session) -> summoner_project::schema::ProjectConfig {
    let mut clean = session.project.clone();
    crate::session_routing::strip_frozen_buffers(&mut clean);
    clean
}

/// Render the History & Project Doctor modal when `open` is true.
pub fn show(ctx: &Context, open: &mut bool, session: &mut Session, state: &mut HistoryModalState) {
    if !*open {
        return;
    }
    let pal = theme::palette(ctx);
    let project_dir = session_doctor::project_repo_dir(session.path.as_deref());

    if state.dag.is_none() {
        state.dag = Some(GitSessionDag::new(clean_clone(session), "producer"));
    }
    if state.warnings.is_none() {
        state.warnings = Some(session_doctor::validate_project_warnings(
            &session.project,
            project_dir.as_deref(),
        ));
    }
    if state.repo_status.is_none() {
        if let Some(ref dir) = project_dir {
            state.repo_status = Some(git_dag::inspect_git_repo(dir));
        }
    }

    egui::Window::new("History & Project Doctor")
        .open(open)
        .resizable(true)
        .collapsible(false)
        .default_width(580.0)
        .default_height(520.0)
        .show(ctx, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                show_doctor_section(ui, session, state, project_dir.as_deref(), &pal);
                ui.add_space(6.0);
                show_milestones_section(ctx, ui, session, state, &pal);
                ui.add_space(6.0);
                show_git_repo_section(ui, session, state, project_dir.as_deref(), &pal);
            });

            if let Some(ref msg) = state.status {
                ui.separator();
                ui.label(RichText::new(msg).small().color(pal.text_muted));
            }
        });
}

fn rescan_warnings(
    session: &Session,
    state: &mut HistoryModalState,
    project_dir: Option<&std::path::Path>,
) {
    state.warnings = Some(session_doctor::validate_project_warnings(
        &session.project,
        project_dir,
    ));
}

fn show_doctor_section(
    ui: &mut egui::Ui,
    session: &mut Session,
    state: &mut HistoryModalState,
    project_dir: Option<&std::path::Path>,
    pal: &theme::Palette,
) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        let warning_count = state.warnings.as_ref().map_or(0, Vec::len);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Project Doctor").strong().color(pal.text));
            ui.separator();
            ui.label(
                RichText::new(format!(
                    "Schema v{}  |  {} tracks",
                    session.project.version,
                    session.project.tracks.len()
                ))
                .small()
                .color(pal.text_muted),
            );
            if warning_count == 0 {
                ui.label(
                    RichText::new("Healthy (0 warnings)")
                        .small()
                        .strong()
                        .color(pal.play_green),
                );
            } else {
                ui.label(
                    RichText::new(format!("{warning_count} warning(s)"))
                        .small()
                        .strong()
                        .color(pal.accent),
                );
            }
        });

        ui.horizontal_wrapped(|ui| {
            if ui.small_button("Re-scan").clicked() {
                rescan_warnings(session, state, project_dir);
                let count = state.warnings.as_ref().map_or(0, Vec::len);
                state.status = Some(format!("Project scan complete: {count} warning(s)."));
            }
            if ui.small_button("Migrate Schema").clicked() {
                if session.apply(Command::MigrateProjectSchema) {
                    state.status =
                        Some(format!("Migrated schema to v{}.", session.project.version));
                } else {
                    state.status = Some("Schema is already up to date.".to_string());
                }
                rescan_warnings(session, state, project_dir);
            }
            if ui.small_button("Normalize Order").clicked() {
                if session.apply(Command::NormalizeProjectOrder) {
                    state.status = Some("Normalized canonical project ordering.".to_string());
                } else {
                    state.status = Some("Project order is already canonical.".to_string());
                }
                rescan_warnings(session, state, project_dir);
            }
            if let Some(dir) = project_dir {
                if ui.small_button("Clean Unused Assets").clicked() {
                    let mut next = clean_clone(session);
                    match summoner_project::clean_project(&mut next, dir) {
                        Ok(removed) => {
                            let n = removed.len();
                            if n > 0 {
                                session.apply(Command::RestoreProjectSnapshot(Box::new(next)));
                            }
                            state.status = Some(format!("Removed {n} unused asset file(s)."));
                        }
                        Err(e) => state.status = Some(format!("Clean failed: {e}")),
                    }
                    rescan_warnings(session, state, project_dir);
                }
                if ui.small_button("Collect & Save Assets").clicked() {
                    let mut next = clean_clone(session);
                    match summoner_project::collect_and_save(&mut next, dir) {
                        Ok(copied) => {
                            if copied > 0 {
                                session.apply(Command::RestoreProjectSnapshot(Box::new(next)));
                            }
                            state.status =
                                Some(format!("Collected {copied} asset(s) into project folder."));
                        }
                        Err(e) => state.status = Some(format!("Collect failed: {e}")),
                    }
                    rescan_warnings(session, state, project_dir);
                }
            }
        });

        if let Some(ref warnings) = state.warnings {
            if !warnings.is_empty() {
                ui.add_space(3.0);
                ScrollArea::vertical()
                    .id_source("doctor_warnings_scroll")
                    .max_height(96.0)
                    .show(ui, |ui| {
                        for w in warnings {
                            ui.label(RichText::new(format!("• {w}")).small().color(pal.accent));
                        }
                    });
            }
        }
    });
}

fn show_milestones_section(
    ctx: &Context,
    ui: &mut egui::Ui,
    session: &mut Session,
    state: &mut HistoryModalState,
    pal: &theme::Palette,
) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.label(
            RichText::new("Session Milestones (GitSessionDag)")
                .strong()
                .color(pal.text),
        );

        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut state.milestone_msg)
                    .desired_width(190.0)
                    .hint_text("Milestone label"),
            );
            if ui.small_button("Save Milestone").clicked() {
                let title = {
                    let t = state.milestone_msg.trim();
                    if t.is_empty() {
                        "Session milestone".to_string()
                    } else {
                        t.to_string()
                    }
                };
                if let Some(ref mut dag) = state.dag {
                    let snap = dag.create_friendly_milestone(title, clean_clone(session));
                    state.status = Some(snap.summary);
                }
            }
            if ui.small_button("DAG Undo").clicked() {
                if let Some(ref mut dag) = state.dag {
                    if let Some(prev) = dag.undo().cloned() {
                        session.apply(Command::RestoreProjectSnapshot(Box::new(prev)));
                        state.status = Some(format!("DAG rolled back to {}.", dag.head().id));
                    } else {
                        state.status = Some("Already at initial DAG milestone.".to_string());
                    }
                }
            }
            if ui.small_button("DAG Redo").clicked() {
                if let Some(ref mut dag) = state.dag {
                    if let Some(next) = dag.redo().cloned() {
                        session.apply(Command::RestoreProjectSnapshot(Box::new(next)));
                        state.status = Some(format!("DAG moved forward to {}.", dag.head().id));
                    } else {
                        state.status = Some("Already at latest DAG milestone.".to_string());
                    }
                }
            }
            if ui.small_button("Export Patch").clicked() {
                if let Some(ref dag) = state.dag {
                    state.patch_preview = Some(dag.export_patch());
                    state.status = Some("Generated unified Git patch preview.".to_string());
                }
            }
            if ui.small_button("Reset DAG").clicked() {
                state.dag = Some(GitSessionDag::new(clean_clone(session), "producer"));
                state.patch_preview = None;
                state.status = Some("Reset session milestone DAG to current state.".to_string());
            }
        });

        let mut restore_id: Option<String> = None;
        if let Some(ref dag) = state.dag {
            let head_id = dag.head().id.clone();
            let items = dag.list_friendly_milestones();
            ScrollArea::vertical()
                .id_source("dag_milestones_scroll")
                .max_height(130.0)
                .show(ui, |ui| {
                    for snap in items.iter().rev() {
                        ui.horizontal(|ui| {
                            let short = &snap.snapshot_id[..snap.snapshot_id.len().min(8)];
                            ui.label(RichText::new(short).monospace().small().color(pal.accent));
                            ui.label(RichText::new(&snap.title).small().color(pal.text));
                            ui.label(
                                RichText::new(format!("({} trk)", snap.track_count))
                                    .small()
                                    .color(pal.text_muted),
                            );
                            if snap.snapshot_id == head_id {
                                ui.label(
                                    RichText::new("HEAD").small().strong().color(pal.play_green),
                                );
                            } else if ui.small_button("Restore").clicked() {
                                restore_id = Some(snap.snapshot_id.clone());
                            }
                        });
                    }
                });
        }
        if let Some(id) = restore_id {
            if let Some(ref mut dag) = state.dag {
                if let Some(proj) = dag.restore_friendly_milestone(&id).cloned() {
                    session.apply(Command::RestoreProjectSnapshot(Box::new(proj)));
                    state.status = Some(format!("Restored milestone {id}."));
                }
            }
        }

        if let Some(patch) = state.patch_preview.clone() {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Patch Preview")
                        .small()
                        .strong()
                        .color(pal.text_muted),
                );
                if ui.small_button("Copy").clicked() {
                    ctx.copy_text(patch.clone());
                    state.status = Some("Copied patch to clipboard.".to_string());
                }
                if ui.small_button("Hide").clicked() {
                    state.patch_preview = None;
                }
            });
            ScrollArea::vertical()
                .id_source("dag_patch_scroll")
                .max_height(110.0)
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(patch)
                            .monospace()
                            .small()
                            .color(pal.text_muted),
                    );
                });
        }
    });
}

fn show_git_repo_section(
    ui: &mut egui::Ui,
    session: &mut Session,
    state: &mut HistoryModalState,
    project_dir: Option<&std::path::Path>,
    pal: &theme::Palette,
) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.label(
            RichText::new("Git Repository & Branches (git2)")
                .strong()
                .color(pal.text),
        );

        let Some(dir) = project_dir else {
            ui.label(
                RichText::new(
                    "Save the project (.toml) first to enable disk Git commits, branches, and git undo/redo.",
                )
                .small()
                .color(pal.text_muted),
            );
            return;
        };

        let mut refresh_repo = false;
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut state.git_commit_msg)
                    .desired_width(190.0)
                    .hint_text("Commit message"),
            );
            if ui.small_button("Commit").clicked() {
                match git_dag::git_commit_session(dir, &clean_clone(session), &state.git_commit_msg)
                {
                    Ok(short) => {
                        state.status = Some(format!("Committed session snapshot {short}."));
                        refresh_repo = true;
                    }
                    Err(e) => state.status = Some(format!("Git commit failed: {e}")),
                }
            }
            if ui.small_button("Git Undo").clicked() {
                match git_dag::git_undo_session(dir) {
                    Ok(proj) => {
                        session.apply(Command::RestoreProjectSnapshot(Box::new(proj)));
                        state.status = Some("Git undo restored previous commit.".to_string());
                        refresh_repo = true;
                    }
                    Err(e) => state.status = Some(format!("Git undo failed: {e}")),
                }
            }
            if ui.small_button("Git Redo").clicked() {
                match git_dag::git_redo_session(dir) {
                    Ok(proj) => {
                        session.apply(Command::RestoreProjectSnapshot(Box::new(proj)));
                        state.status = Some("Git redo restored commit.".to_string());
                        refresh_repo = true;
                    }
                    Err(e) => state.status = Some(format!("Git redo failed: {e}")),
                }
            }
            if ui.small_button("Refresh").clicked() {
                refresh_repo = true;
            }
        });

        let mut checkout_branch: Option<String> = None;
        let mut restore_commit: Option<String> = None;
        match &state.repo_status {
            Some(Ok(repo)) => {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Branches:").small().color(pal.text_muted));
                    for br in &repo.branches {
                        let active = br == &repo.branch;
                        if ui.selectable_label(active, br).clicked() && !active {
                            checkout_branch = Some(br.clone());
                        }
                    }
                    ui.add(
                        egui::TextEdit::singleline(&mut state.branch_name)
                            .desired_width(120.0)
                            .hint_text("new branch"),
                    );
                    if ui.small_button("+ Branch").clicked() {
                        match git_dag::git_create_branch(dir, &state.branch_name) {
                            Ok(name) => {
                                state.status = Some(format!("Created & checked out '{name}'."));
                                refresh_repo = true;
                            }
                            Err(e) => state.status = Some(format!("Branch failed: {e}")),
                        }
                    }
                });

                if !repo.commits.is_empty() {
                    ScrollArea::vertical()
                        .id_source("git_commits_scroll")
                        .max_height(130.0)
                        .show(ui, |ui| {
                            for c in &repo.commits {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(&c.short_id)
                                            .monospace()
                                            .small()
                                            .color(pal.accent),
                                    );
                                    ui.label(RichText::new(&c.message).small().color(pal.text));
                                    ui.label(
                                        RichText::new(format!("— {}", c.author))
                                            .small()
                                            .color(pal.text_muted),
                                    );
                                    if ui.small_button("Restore").clicked() {
                                        restore_commit = Some(c.id.clone());
                                    }
                                });
                            }
                        });
                }
            }
            Some(Err(err)) => {
                ui.label(
                    RichText::new(format!("No Git repository active yet ({err}). Click Commit to initialize."))
                        .small()
                        .color(pal.text_muted),
                );
            }
            None => {}
        }

        if let Some(br) = checkout_branch {
            match git_dag::git_checkout_branch(dir, &br) {
                Ok(Some(proj)) => {
                    session.apply(Command::RestoreProjectSnapshot(Box::new(proj)));
                    state.status = Some(format!("Checked out branch '{br}'."));
                }
                Ok(None) => {
                    state.status = Some(format!("Checked out branch '{br}' (no session file)."));
                }
                Err(e) => state.status = Some(format!("Checkout failed: {e}")),
            }
            refresh_repo = true;
        }
        if let Some(cid) = restore_commit {
            match git_dag::git_checkout_commit_project(dir, &cid) {
                Ok(proj) => {
                    session.apply(Command::RestoreProjectSnapshot(Box::new(proj)));
                    let short = &cid[..cid.len().min(12)];
                    state.status = Some(format!("Loaded snapshot from commit {short}."));
                }
                Err(e) => state.status = Some(format!("Restore failed: {e}")),
            }
        }
        if refresh_repo {
            state.repo_status = Some(git_dag::inspect_git_repo(dir));
        }
    });
}

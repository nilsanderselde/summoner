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

//! Embedded Git DAG micro-commit history engine and Patch-to-PR exporter.

use crate::schema::ProjectConfig;
use crate::serialize_project_toml;
use blake3::Hasher;
use std::time::{SystemTime, UNIX_EPOCH};

/// Single atomic micro-commit on session history DAG.
#[derive(Debug, Clone, PartialEq)]
pub struct MicroCommit {
    pub id: String,
    pub parent_id: Option<String>,
    pub author: String,
    pub timestamp: u64,
    pub message: String,
    pub state: ProjectConfig,
}

impl MicroCommit {
    pub fn new(
        parent_id: Option<String>,
        author: impl Into<String>,
        message: impl Into<String>,
        state: ProjectConfig,
    ) -> Self {
        let author_str = author.into();
        let msg_str = message.into();
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let mut hasher = Hasher::new();
        if let Some(ref p) = parent_id {
            hasher.update(p.as_bytes());
        }
        hasher.update(author_str.as_bytes());
        hasher.update(&timestamp.to_le_bytes());
        hasher.update(msg_str.as_bytes());

        if let Ok(toml_str) = serialize_project_toml(&state) {
            hasher.update(toml_str.as_bytes());
        }

        let hash_hex = hasher.finalize().to_hex().to_string();
        let id = hash_hex[..12].to_string();

        Self {
            id,
            parent_id,
            author: author_str,
            timestamp,
            message: msg_str,
            state,
        }
    }
}

/// Git DAG session history engine managing micro-commits, non-destructive undo/redo, and patch exports.
#[derive(Debug, Clone, PartialEq)]
pub struct GitSessionDag {
    author: String,
    history: Vec<MicroCommit>,
    current_index: usize,
}

impl GitSessionDag {
    pub fn new(initial_state: ProjectConfig, author: impl Into<String>) -> Self {
        let author_str = author.into();
        let root_commit = MicroCommit::new(
            None,
            author_str.clone(),
            "Initial session state",
            initial_state,
        );

        Self {
            author: author_str,
            history: vec![root_commit],
            current_index: 0,
        }
    }

    /// Commit a new state mutation to the DAG.
    pub fn commit(&mut self, message: impl Into<String>, new_state: ProjectConfig) -> String {
        // Truncate any redo branch when committing from a historical state
        self.history.truncate(self.current_index + 1);

        let parent_id = Some(self.history[self.current_index].id.clone());
        let commit = MicroCommit::new(parent_id, &self.author, message, new_state);
        let commit_id = commit.id.clone();

        self.history.push(commit);
        self.current_index = self.history.len() - 1;

        commit_id
    }

    /// Traverse backward in history DAG (Undo).
    pub fn undo(&mut self) -> Option<&ProjectConfig> {
        if self.current_index > 0 {
            self.current_index -= 1;
            Some(&self.history[self.current_index].state)
        } else {
            None
        }
    }

    /// Traverse forward in history DAG (Redo).
    pub fn redo(&mut self) -> Option<&ProjectConfig> {
        if self.current_index + 1 < self.history.len() {
            self.current_index += 1;
            Some(&self.history[self.current_index].state)
        } else {
            None
        }
    }

    /// Retrieve current active head commit.
    pub fn head(&self) -> &MicroCommit {
        &self.history[self.current_index]
    }

    /// Retrieve full commit history timeline.
    pub fn history(&self) -> &[MicroCommit] {
        &self.history
    }

    /// Rollback active project state to a specific historical commit ID.
    pub fn rollback_to_commit(&mut self, commit_id: &str) -> Option<&ProjectConfig> {
        if let Some(pos) = self.history.iter().position(|c| c.id == commit_id) {
            self.current_index = pos;
            Some(&self.history[pos].state)
        } else {
            None
        }
    }

    /// Export a unified Git patch string representation comparing initial state against current head.
    pub fn export_patch(&self) -> String {
        let root_toml = serialize_project_toml(&self.history[0].state).unwrap_or_default();
        let head_toml = serialize_project_toml(&self.head().state).unwrap_or_default();

        format!(
            "From {} Mon Sep 17 00:00:00 2001\n\
             From: {}\n\
             Subject: [PATCH] {}\n\n\
             --- a/summoner_session.toml\n\
             +++ b/summoner_session.toml\n\
             @@ root: {} -> head: {} @@\n\
             - {}\n\
             + {}\n",
            self.head().id,
            self.author,
            self.head().message,
            self.history[0].id,
            self.head().id,
            root_toml.replace('\n', "\n- "),
            head_toml.replace('\n', "\n+ ")
        )
    }

    /// Create JSON PR payload representation for GitHub automated submission.
    pub fn create_github_pr_payload(&self, title: &str, body: &str) -> String {
        let patch = self.export_patch();
        format!(
            "{{\n  \"title\": \"{}\",\n  \"body\": \"{}\",\n  \"head_commit\": \"{}\",\n  \"author\": \"{}\",\n  \"patch\": \"{}\"\n}}",
            title,
            body,
            self.head().id,
            self.author,
            patch.replace('\n', "\\n").replace('"', "\\\"")
        )
    }

    /// Save a musical milestone snapshot without exposing raw Git internals (`M3.2` / `HUM-8`).
    pub fn create_friendly_milestone(
        &mut self,
        title: impl Into<String>,
        state: ProjectConfig,
    ) -> FriendlyProjectSnapshot {
        let title_str = title.into();
        let snap_id = self.commit(title_str.clone(), state.clone());
        FriendlyProjectSnapshot {
            snapshot_id: snap_id,
            title: title_str,
            author: self.author.clone(),
            track_count: state.tracks.len(),
            summary: format!(
                "Saved version '{}' ({} tracks)",
                self.head().message,
                state.tracks.len()
            ),
        }
    }

    /// List all session milestones in musician-friendly language (`M3.2` / `HUM-8`).
    pub fn list_friendly_milestones(&self) -> Vec<FriendlyProjectSnapshot> {
        self.history
            .iter()
            .map(|c| FriendlyProjectSnapshot {
                snapshot_id: c.id.clone(),
                title: c.message.clone(),
                author: c.author.clone(),
                track_count: c.state.tracks.len(),
                summary: format!(
                    "Saved version '{}' ({} tracks)",
                    c.message,
                    c.state.tracks.len()
                ),
            })
            .collect()
    }

    /// Restore a saved milestone by its friendly snapshot identifier (`M3.2` / `HUM-8`).
    pub fn restore_friendly_milestone(&mut self, snapshot_id: &str) -> Option<&ProjectConfig> {
        self.rollback_to_commit(snapshot_id)
    }
}

/// Musician-friendly project history snapshot hiding raw Git concepts (`M3.2` / `HUM-8`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendlyProjectSnapshot {
    pub snapshot_id: String,
    pub title: String,
    pub author: String,
    pub track_count: usize,
    pub summary: String,
}

/// Open an existing Git repository at project_dir or initialize a new one.
pub fn open_or_init_repo(project_dir: &std::path::Path) -> Result<git2::Repository, git2::Error> {
    git2::Repository::open(project_dir).or_else(|_| git2::Repository::init(project_dir))
}

/// Commit current ProjectConfig state into the Git repository.
pub fn commit_project_state(
    repo: &git2::Repository,
    project: &ProjectConfig,
    message: &str,
) -> Result<git2::Oid, git2::Error> {
    let toml_str =
        serialize_project_toml(project).map_err(|e| git2::Error::from_str(&e.to_string()))?;

    let session_filename = "summoner_session.toml";
    let workdir = repo.workdir().unwrap_or_else(|| repo.path());
    let file_path = workdir.join(session_filename);
    std::fs::write(&file_path, toml_str).map_err(|e| git2::Error::from_str(&e.to_string()))?;

    let mut index = repo.index()?;
    index.add_path(std::path::Path::new(session_filename))?;
    index.write()?;

    let tree_id = index.write_tree()?;
    let tree = repo.find_tree(tree_id)?;

    let sig = git2::Signature::now("Summoner DAW", "summoner@local")?;
    let parent_commit = repo.head().ok().and_then(|h| h.peel_to_commit().ok());
    let parents: Vec<&git2::Commit> = parent_commit.as_ref().map(|p| vec![p]).unwrap_or_default();

    repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &parents[..])
}

/// Undo: Checkout `summoner_session.toml` from HEAD~1 and move HEAD to HEAD~1 softly,
/// refusing to operate if `summoner_session.toml` is not present in the parent commit tree.
pub fn undo(repo: &git2::Repository) -> Result<(), git2::Error> {
    let head = repo.head()?.peel_to_commit()?;
    if head.parent_count() > 0 {
        let parent = head.parent(0)?;
        let parent_tree = parent.tree()?;
        if parent_tree.get_name("summoner_session.toml").is_none() {
            return Err(git2::Error::from_str(
                "Refusing to undo: parent commit is not a Summoner session commit",
            ));
        }
        let mut checkout_opts = git2::build::CheckoutBuilder::new();
        checkout_opts.force().path("summoner_session.toml");
        repo.checkout_tree(parent.as_object(), Some(&mut checkout_opts))?;
        repo.reset(parent.as_object(), git2::ResetType::Mixed, None)?;
        Ok(())
    } else {
        Err(git2::Error::from_str("No parent commit to undo to"))
    }
}

/// Redo: Checkout `summoner_session.toml` from the previous HEAD in reflog.
pub fn redo(repo: &git2::Repository) -> Result<(), git2::Error> {
    let head_oid = repo.head()?.peel_to_commit()?.id();
    let reflog = repo.reflog("HEAD")?;

    let target_oid_opt = reflog
        .iter()
        .find(|e| e.id_old() == head_oid)
        .map(|e| e.id_new())
        .or_else(|| reflog.get(1).map(|e| e.id_old()));

    if let Some(target_oid) = target_oid_opt {
        let target_commit = repo.find_commit(target_oid)?;
        let target_tree = target_commit.tree()?;
        if target_tree.get_name("summoner_session.toml").is_none() {
            return Err(git2::Error::from_str(
                "Refusing to redo: target commit is not a Summoner session commit",
            ));
        }
        let mut checkout_opts = git2::build::CheckoutBuilder::new();
        checkout_opts.force().path("summoner_session.toml");
        repo.checkout_tree(target_commit.as_object(), Some(&mut checkout_opts))?;
        repo.reset(target_commit.as_object(), git2::ResetType::Mixed, None)?;
        Ok(())
    } else {
        Err(git2::Error::from_str("No redo state found in reflog"))
    }
}

/// Summary metadata for a single commit in a disk-backed project Git repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitCommitSummary {
    pub id: String,
    pub short_id: String,
    pub author: String,
    pub timestamp: i64,
    pub message: String,
}

/// Snapshot of local branch and commit history for a disk-backed project Git repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitRepoStatus {
    pub branch: String,
    pub branches: Vec<String>,
    pub commits: Vec<GitCommitSummary>,
}

/// Inspect an existing Git repository at `project_dir` without creating one.
pub fn inspect_git_repo(project_dir: &std::path::Path) -> Result<GitRepoStatus, String> {
    let repo = git2::Repository::open(project_dir).map_err(|e| e.to_string())?;

    let mut branches = Vec::new();
    let iter = repo
        .branches(Some(git2::BranchType::Local))
        .map_err(|e| e.to_string())?;
    for entry in iter.flatten() {
        if let Ok(Some(name)) = entry.0.name() {
            branches.push(name.to_string());
        }
    }
    branches.sort();

    let branch = match repo.head() {
        Ok(head) if head.is_branch() => head.shorthand().unwrap_or("HEAD").to_string(),
        Ok(_) => "HEAD (detached)".to_string(),
        Err(_) => "unborn".to_string(),
    };

    let mut commits = Vec::new();
    if let Ok(mut revwalk) = repo.revwalk() {
        let _ = revwalk.set_sorting(git2::Sort::TIME);
        if revwalk.push_head().is_ok() {
            for oid in revwalk.take(50).flatten() {
                if let Ok(commit) = repo.find_commit(oid) {
                    let id = oid.to_string();
                    let short_id = id.chars().take(12).collect();
                    let author = commit.author().name().unwrap_or("unknown").to_string();
                    let message = commit
                        .summary()
                        .ok()
                        .flatten()
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    commits.push(GitCommitSummary {
                        id,
                        short_id,
                        author,
                        timestamp: commit.time().seconds(),
                        message,
                    });
                }
            }
        }
    }

    Ok(GitRepoStatus {
        branch,
        branches,
        commits,
    })
}

/// Initialize (if needed) and commit `project` to `summoner_session.toml` in `project_dir`.
pub fn git_commit_session(
    project_dir: &std::path::Path,
    project: &ProjectConfig,
    message: &str,
) -> Result<String, String> {
    let repo = open_or_init_repo(project_dir).map_err(|e| e.to_string())?;
    let trimmed = message.trim();
    let msg = if trimmed.is_empty() {
        "Session snapshot"
    } else {
        trimmed
    };
    let oid = commit_project_state(&repo, project, msg).map_err(|e| e.to_string())?;
    Ok(oid.to_string().chars().take(12).collect())
}

/// Create and checkout a local branch at the current HEAD commit.
pub fn git_create_branch(
    project_dir: &std::path::Path,
    branch_name: &str,
) -> Result<String, String> {
    let name = branch_name.trim();
    if name.is_empty() {
        return Err("Branch name cannot be empty.".to_string());
    }
    let repo = git2::Repository::open(project_dir).map_err(|e| e.to_string())?;
    let head_commit = repo
        .head()
        .map_err(|e| e.to_string())?
        .peel_to_commit()
        .map_err(|e| e.to_string())?;
    repo.branch(name, &head_commit, true)
        .map_err(|e| e.to_string())?;
    let refname = format!("refs/heads/{name}");
    repo.set_head(&refname).map_err(|e| e.to_string())?;
    repo.checkout_head(Some(git2::build::CheckoutBuilder::default().force()))
        .map_err(|e| e.to_string())?;
    Ok(name.to_string())
}

/// Checkout an existing local branch and load `summoner_session.toml` if present.
pub fn git_checkout_branch(
    project_dir: &std::path::Path,
    branch_name: &str,
) -> Result<Option<ProjectConfig>, String> {
    let name = branch_name.trim();
    if name.is_empty() {
        return Err("Branch name cannot be empty.".to_string());
    }
    let repo = git2::Repository::open(project_dir).map_err(|e| e.to_string())?;
    let branch = repo
        .find_branch(name, git2::BranchType::Local)
        .map_err(|e| e.to_string())?;
    let commit = branch.get().peel_to_commit().map_err(|e| e.to_string())?;
    let has_session = commit
        .tree()
        .map_err(|e| e.to_string())?
        .get_name("summoner_session.toml")
        .is_some();

    let refname = format!("refs/heads/{name}");
    repo.set_head(&refname).map_err(|e| e.to_string())?;
    let mut checkout_opts = git2::build::CheckoutBuilder::default();
    checkout_opts.force();
    if has_session {
        checkout_opts.path("summoner_session.toml");
    }
    repo.checkout_tree(commit.as_object(), Some(&mut checkout_opts))
        .map_err(|e| e.to_string())?;

    let workdir = repo.workdir().unwrap_or_else(|| repo.path());
    let session_file = workdir.join("summoner_session.toml");
    if session_file.exists() {
        let raw = std::fs::read_to_string(&session_file).map_err(|e| e.to_string())?;
        let proj = ProjectConfig::migrate_schema(&raw)?;
        Ok(Some(proj))
    } else {
        Ok(None)
    }
}

/// Undo the latest Git session commit and parse the resulting `summoner_session.toml`.
pub fn git_undo_session(project_dir: &std::path::Path) -> Result<ProjectConfig, String> {
    let repo = git2::Repository::open(project_dir).map_err(|e| e.to_string())?;
    undo(&repo).map_err(|e| e.to_string())?;
    let workdir = repo.workdir().unwrap_or_else(|| repo.path());
    let raw = std::fs::read_to_string(workdir.join("summoner_session.toml"))
        .map_err(|e| e.to_string())?;
    ProjectConfig::migrate_schema(&raw)
}

/// Redo the previously undone Git session commit and parse the resulting `summoner_session.toml`.
pub fn git_redo_session(project_dir: &std::path::Path) -> Result<ProjectConfig, String> {
    let repo = git2::Repository::open(project_dir).map_err(|e| e.to_string())?;
    redo(&repo).map_err(|e| e.to_string())?;
    let workdir = repo.workdir().unwrap_or_else(|| repo.path());
    let raw = std::fs::read_to_string(workdir.join("summoner_session.toml"))
        .map_err(|e| e.to_string())?;
    ProjectConfig::migrate_schema(&raw)
}

/// Non-destructively read and parse `summoner_session.toml` from a commit matching `commit_id_prefix`.
pub fn git_checkout_commit_project(
    project_dir: &std::path::Path,
    commit_id_prefix: &str,
) -> Result<ProjectConfig, String> {
    let prefix = commit_id_prefix.trim();
    if prefix.is_empty() {
        return Err("Commit ID prefix cannot be empty.".to_string());
    }
    let repo = git2::Repository::open(project_dir).map_err(|e| e.to_string())?;
    let mut revwalk = repo.revwalk().map_err(|e| e.to_string())?;
    let _ = revwalk.set_sorting(git2::Sort::TIME);
    revwalk.push_head().map_err(|e| e.to_string())?;

    let mut target_oid = None;
    for oid_res in revwalk {
        let oid = oid_res.map_err(|e| e.to_string())?;
        if oid.to_string().starts_with(prefix) {
            target_oid = Some(oid);
            break;
        }
    }
    let oid = target_oid.ok_or_else(|| format!("Commit '{prefix}' not found."))?;
    let commit = repo.find_commit(oid).map_err(|e| e.to_string())?;
    let tree = commit.tree().map_err(|e| e.to_string())?;
    let entry = tree
        .get_name("summoner_session.toml")
        .ok_or_else(|| format!("Commit '{prefix}' has no summoner_session.toml."))?;
    let blob = repo.find_blob(entry.id()).map_err(|e| e.to_string())?;
    let raw = std::str::from_utf8(blob.content()).map_err(|e| e.to_string())?;
    ProjectConfig::migrate_schema(raw)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::create_default_project;

    #[test]
    fn test_micro_commit_dag_undo_redo() {
        let proj1 = create_default_project("Session 1");
        let mut dag = GitSessionDag::new(proj1.clone(), "nils");

        assert_eq!(dag.history().len(), 1);
        assert_eq!(dag.head().message, "Initial session state");

        let mut proj2 = proj1.clone();
        proj2.name = "Session 2 - Modified".to_string();
        let c2_id = dag.commit("Updated session name", proj2.clone());

        assert_eq!(dag.history().len(), 2);
        assert_eq!(dag.head().id, c2_id);
        assert_eq!(dag.head().state.name, "Session 2 - Modified");

        // Test Undo
        let undone = dag.undo().expect("Undo failed");
        assert_eq!(undone.name, "Session 1");

        // Test Redo
        let redone = dag.redo().expect("Redo failed");
        assert_eq!(redone.name, "Session 2 - Modified");
    }

    #[test]
    fn test_patch_and_pr_export() {
        let proj1 = create_default_project("Patch Test");
        let mut dag = GitSessionDag::new(proj1.clone(), "developer");

        let mut proj2 = proj1;
        proj2.transport.bpm = 140.0;
        dag.commit("Increase BPM to 140", proj2);

        let patch = dag.export_patch();
        assert!(patch.contains("[PATCH] Increase BPM to 140"));

        let pr_json = dag.create_github_pr_payload("BPM Update PR", "Automated patch update");
        assert!(pr_json.contains("\"title\": \"BPM Update PR\""));
        assert!(pr_json.contains("\"author\": \"developer\""));
    }

    #[test]
    fn test_git_commit_and_undo() {
        let temp_dir = std::env::temp_dir().join(format!(
            "summoner_git_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let repo = open_or_init_repo(&temp_dir).expect("Failed to init repo");

        let mut proj1 = create_default_project("Git Commit Proj 1");
        commit_project_state(&repo, &proj1, "Initial commit").expect("Commit 1 failed");

        proj1.name = "Git Commit Proj 2".to_string();
        commit_project_state(&repo, &proj1, "Second commit").expect("Commit 2 failed");

        let session_file = temp_dir.join("summoner_session.toml");
        let content2 = std::fs::read_to_string(&session_file).unwrap();
        assert!(content2.contains("Git Commit Proj 2"));

        undo(&repo).expect("Undo failed");
        let content_undone = std::fs::read_to_string(&session_file).unwrap();
        assert!(content_undone.contains("Git Commit Proj 1"));

        let _ = std::fs::remove_dir_all(temp_dir);
    }

    #[test]
    fn test_git_undo_redo_cycle() {
        let temp_dir = std::env::temp_dir().join(format!(
            "summoner_git_cycle_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let repo = open_or_init_repo(&temp_dir).expect("Failed to init repo");

        let mut proj = create_default_project("State 1");
        commit_project_state(&repo, &proj, "Commit 1").expect("Commit 1 failed");

        proj.name = "State 2".to_string();
        commit_project_state(&repo, &proj, "Commit 2").expect("Commit 2 failed");

        proj.name = "State 3".to_string();
        commit_project_state(&repo, &proj, "Commit 3").expect("Commit 3 failed");

        let session_file = temp_dir.join("summoner_session.toml");

        // Undo to State 2
        undo(&repo).expect("Undo 1 failed");
        let text1 = std::fs::read_to_string(&session_file).unwrap();
        assert!(text1.contains("State 2"));

        // Redo back to State 3
        redo(&repo).expect("Redo 1 failed");
        let text2 = std::fs::read_to_string(&session_file).unwrap();
        assert!(text2.contains("State 3"));

        let _ = std::fs::remove_dir_all(temp_dir);
    }

    #[test]
    fn test_m3_friendly_non_technical_version_snapshots() {
        let mut proj = create_default_project("Harmonic Etude");
        let mut dag = GitSessionDag::new(proj.clone(), "producer");

        proj.transport.bpm = 142.0;
        let snap1 = dag.create_friendly_milestone("chorus synth layer", proj.clone());
        assert!(snap1.summary.contains("Saved version 'chorus synth layer'"));
        assert!(!snap1.summary.to_lowercase().contains("commit"));
        assert!(!snap1.summary.to_lowercase().contains("branch"));

        proj.transport.bpm = 150.0;
        let _snap2 = dag.create_friendly_milestone("glitch breakdown edit", proj.clone());
        let list = dag.list_friendly_milestones();
        assert_eq!(list.len(), 3);

        let restored = dag
            .restore_friendly_milestone(&snap1.snapshot_id)
            .expect("should restore friendly snapshot");
        assert_eq!(restored.transport.bpm, 142.0);
    }
}

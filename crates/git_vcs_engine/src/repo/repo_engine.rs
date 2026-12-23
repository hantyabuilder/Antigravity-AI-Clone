//! Pure-Rust `gix` repository discovery, HEAD metadata inspection, and working-copy status model.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{GitVcsEngineError, Result};

/// Working-copy state flags for a single repository-relative path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoStatusEntry {
    pub path: String,
    pub staged: bool,
    pub unstaged: bool,
    pub untracked: bool,
}

impl RepoStatusEntry {
    /// Returns `true` when this path carries any pending local modification.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.staged || self.unstaged || self.untracked
    }
}

/// Summary snapshot describing a discovered Git repository's root and HEAD reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoSnapshot {
    pub workdir: PathBuf,
    pub branch: Option<String>,
    pub head_oid: Option<String>,
    pub status_entries: Vec<RepoStatusEntry>,
}

impl RepoSnapshot {
    /// Returns `true` if any tracked or untracked status entry is dirty.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.status_entries.iter().any(RepoStatusEntry::is_dirty)
    }

    /// Returns all staged file paths in deterministic order.
    #[must_use]
    pub fn staged_paths(&self) -> Vec<&str> {
        self.status_entries
            .iter()
            .filter(|e| e.staged)
            .map(|e| e.path.as_str())
            .collect()
    }
}

/// Pure-Rust repository inspector backed by `gix`.
#[derive(Debug, Clone)]
pub struct RepoEngine {
    root_path: PathBuf,
}

impl RepoEngine {
    /// Constructs a [`RepoEngine`] rooted at `root_path` after verifying non-empty path.
    pub fn new(root_path: impl Into<PathBuf>) -> Result<Self> {
        let path = root_path.into();
        if path.as_os_str().is_empty() {
            return Err(GitVcsEngineError::InvalidState(
                "repository root path cannot be empty".to_owned(),
            ));
        }
        Ok(Self { root_path: path })
    }

    /// Opens the repository via `gix::open` and inspects HEAD branch and commit OID.
    pub fn inspect_head(&self) -> Result<RepoSnapshot> {
        let repo = gix::open(&self.root_path).map_err(|err| {
            GitVcsEngineError::InvalidState(format!(
                "failed to open repository at '{}': {err}",
                self.root_path.display()
            ))
        })?;

        let workdir = repo
            .workdir()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| self.root_path.clone());

        let branch = repo
            .head_name()
            .ok()
            .flatten()
            .map(|name| name.shorten().to_string());

        let head_oid = repo.head_id().ok().map(|id| id.to_string());

        debug!(
            target: "git_vcs_engine",
            workdir = %workdir.display(),
            branch = ?branch,
            head = ?head_oid,
            "inspected git repository HEAD"
        );
        Ok(RepoSnapshot {
            workdir,
            branch,
            head_oid,
            status_entries: Vec::new(),
        })
    }

    /// Normalizes a repository-relative path separator and rejects parent-traversal escapes.
    pub fn sanitize_rel_path(rel_path: &str) -> Result<String> {
        let normalized = rel_path.replace('\\', "/");
        if normalized.trim().is_empty() || normalized.starts_with('/') {
            return Err(GitVcsEngineError::InvalidState(format!(
                "repository path must be non-empty and relative: '{rel_path}'"
            )));
        }
        if normalized.split('/').any(|seg| seg == "..") {
            return Err(GitVcsEngineError::InvalidState(format!(
                "repository path cannot contain parent traversal: '{rel_path}'"
            )));
        }
        Ok(normalized)
    }

    /// Returns the configured root path.
    #[must_use]
    pub fn root_path(&self) -> &Path {
        &self.root_path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_relative_paths_and_computes_dirty_flags() -> Result<()> {
        assert_eq!(RepoEngine::sanitize_rel_path("src\\lib.rs")?, "src/lib.rs");
        assert!(RepoEngine::sanitize_rel_path("../secret").is_err());
        assert!(RepoEngine::sanitize_rel_path("/etc/passwd").is_err());

        let snap = RepoSnapshot {
            workdir: PathBuf::from("/repo"),
            branch: Some("main".to_owned()),
            head_oid: Some("abc123".to_owned()),
            status_entries: vec![RepoStatusEntry {
                path: "src/lib.rs".to_owned(),
                staged: true,
                unstaged: false,
                untracked: false,
            }],
        };
        assert!(snap.is_dirty());
        assert_eq!(snap.staged_paths(), vec!["src/lib.rs"]);
        Ok(())
    }
}

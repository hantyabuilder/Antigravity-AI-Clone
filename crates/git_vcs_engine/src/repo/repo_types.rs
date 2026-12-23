//! Module `git_vcs_engine::repo::repo_types`.
//!
//! Domain responsibility: repository health states, detached-HEAD/rebase/merge
//! operation detection flags, branch reference summaries, and discovery options for `gix`.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{GitVcsEngineError, Result};

/// In-progress multi-step Git repository operation state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RepoOperationState {
    #[default]
    Clean,
    MergeInProgress,
    RebaseInProgress,
    CherryPickInProgress,
    RevertInProgress,
    BisectInProgress,
}

impl RepoOperationState {
    /// Returns `true` when an interrupted git workflow blocks automated branch switches.
    #[must_use]
    pub const fn blocks_checkout(self) -> bool {
        !matches!(self, Self::Clean)
    }
}

/// Discovery options governing pure-Rust `gix` repository traversal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoDiscoveryOptions {
    pub search_start: PathBuf,
    pub ceiling_dirs: Vec<PathBuf>,
    pub allow_bare_repo: bool,
    pub include_untracked: bool,
}

impl Default for RepoDiscoveryOptions {
    fn default() -> Self {
        Self {
            search_start: PathBuf::from("."),
            ceiling_dirs: Vec::new(),
            allow_bare_repo: false,
            include_untracked: true,
        }
    }
}

impl RepoDiscoveryOptions {
    /// Validates discovery start path.
    pub fn validate(&self) -> Result<()> {
        if self.search_start.as_os_str().is_empty() {
            return Err(GitVcsEngineError::InvalidState(
                "repo discovery search_start cannot be empty".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Lightweight local/remote branch descriptor emitted by `git_vcs_engine::repo`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BranchSummary {
    pub short_name: String,
    pub full_ref: String,
    pub target_oid: String,
    pub is_head: bool,
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
}

impl BranchSummary {
    /// Returns `true` when the local branch has diverged (both ahead and behind upstream).
    #[must_use]
    pub const fn has_diverged(&self) -> bool {
        self.ahead > 0 && self.behind > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_blocking_repo_states_and_divergence() -> Result<()> {
        RepoDiscoveryOptions::default().validate()?;
        assert!(!RepoOperationState::Clean.blocks_checkout());
        assert!(RepoOperationState::RebaseInProgress.blocks_checkout());

        let branch = BranchSummary {
            short_name: "feat/slice44".to_owned(),
            full_ref: "refs/heads/feat/slice44".to_owned(),
            target_oid: "0123456789abcdef".to_owned(),
            is_head: true,
            upstream: Some("origin/feat/slice44".to_owned()),
            ahead: 2,
            behind: 1,
        };
        assert!(branch.has_diverged());
        Ok(())
    }
}

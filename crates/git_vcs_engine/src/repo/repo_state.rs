//! Module `git_vcs_engine::repo::repo_state`.
//!
//! Domain responsibility: cached Git repository working-tree cleanliness, active
//! branch & ahead/behind counts, and in-progress merge/rebase/cherry-pick flags.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::repo::repo_config::RepoConfig;
use crate::repo::repo_types::{BranchSummary, RepoOperationState};

/// Mutable repository runtime snapshot maintained by `RepoEngine`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoState {
    pub workdir: PathBuf,
    pub head_branch: Option<BranchSummary>,
    pub operation_state: RepoOperationState,
    pub staged_count: usize,
    pub unstaged_count: usize,
    pub untracked_count: usize,
    pub conflict_count: usize,
    pub status_epoch: u64,
}

impl RepoState {
    /// Initializes clean repository state rooted at `workdir`.
    pub fn new(workdir: PathBuf, config: &RepoConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            workdir,
            head_branch: None,
            operation_state: RepoOperationState::Clean,
            staged_count: 0,
            unstaged_count: 0,
            untracked_count: 0,
            conflict_count: 0,
            status_epoch: 0,
        })
    }

    /// Updates status counters from a repository scan and advances `status_epoch`.
    pub fn apply_scan(
        &mut self,
        head_branch: Option<BranchSummary>,
        operation_state: RepoOperationState,
        staged: usize,
        unstaged: usize,
        untracked: usize,
        conflicts: usize,
    ) {
        self.head_branch = head_branch;
        self.operation_state = operation_state;
        self.staged_count = staged;
        self.unstaged_count = unstaged;
        self.untracked_count = untracked;
        self.conflict_count = conflicts;
        self.status_epoch = self.status_epoch.saturating_add(1);
    }

    /// Returns `true` when working tree and index have zero dirty entries or conflicts.
    #[must_use]
    pub const fn is_working_tree_clean(&self) -> bool {
        self.staged_count == 0
            && self.unstaged_count == 0
            && self.untracked_count == 0
            && self.conflict_count == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_dirty_counts_and_cleanliness() {
        let mut st = RepoState::new(PathBuf::from("/workspace"), &RepoConfig::default()).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            assert!(state.is_working_tree_clean());
            state.apply_scan(None, RepoOperationState::Clean, 1, 2, 0, 0);
            assert!(!state.is_working_tree_clean());
            assert_eq!(state.status_epoch, 1);
        }
    }
}

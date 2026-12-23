//! Module `git_vcs_engine::worktrees::worktrees_config`.
//!
//! Domain responsibility: sub-agent isolated Git worktree root directories,
//! pool quotas, branch naming prefixes, and post-task cleanup policies.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{GitVcsEngineError, Result};
use crate::worktrees::worktrees_types::WorktreePoolQuota;

/// Runtime configuration managing ephemeral Git worktrees for parallel sub-agents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreesConfig {
    pub base_dir: PathBuf,
    pub branch_prefix: String,
    pub quota: WorktreePoolQuota,
    pub run_pre_merge_hooks: bool,
    pub prune_stale_on_startup: bool,
}

impl Default for WorktreesConfig {
    fn default() -> Self {
        Self {
            base_dir: PathBuf::from(".agents/worktrees"),
            branch_prefix: "ag-agent/".to_owned(),
            quota: WorktreePoolQuota::default(),
            run_pre_merge_hooks: true,
            prune_stale_on_startup: true,
        }
    }
}

impl WorktreesConfig {
    /// Validates base directory, branch prefix, and nested [`WorktreePoolQuota`].
    pub fn validate(&self) -> Result<()> {
        if self.base_dir.as_os_str().is_empty() || self.branch_prefix.trim().is_empty() {
            return Err(GitVcsEngineError::InvalidState(
                "worktrees base_dir and branch_prefix cannot be empty".to_owned(),
            ));
        }
        self.quota.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_worktrees_config_and_quota() -> Result<()> {
        WorktreesConfig::default().validate()?;
        let empty = WorktreesConfig {
            branch_prefix: "  ".to_owned(),
            ..WorktreesConfig::default()
        };
        assert!(empty.validate().is_err());
        Ok(())
    }
}

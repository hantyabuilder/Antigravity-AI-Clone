//! Module `git_vcs_engine::checkpoints::checkpoints_types`.
//!
//! Domain responsibility: checkpoint retention policies, rollback safety reports,
//! checkpoint diff summaries, and workspace preflight states before restoring shadow snapshots.

use serde::{Deserialize, Serialize};

use crate::error::{GitVcsEngineError, Result};

/// Trigger cause recorded when creating an automatic shadow checkpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckpointTrigger {
    BeforeAgentTurn,
    BeforeToolWriteBatch,
    ManualUserSnapshot,
    BeforeSubAgentMerge,
}

/// Strategy used when rolling back to an earlier shadow checkpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RollbackMode {
    /// Restores only files touched in the checkpointed batch, leaving unrelated dirty edits intact.
    #[default]
    RestoreTouchedOnly,
    /// Hard-resets all tracked workspace paths back to the checkpoint tree.
    FullTreeRestore,
}

/// Retention window policy governing automatic pruning of old shadow refs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointRetentionPolicy {
    pub max_per_session: usize,
    pub max_total_repo_checkpoints: usize,
    pub max_age_hours: u32,
    pub prune_empty_checkpoints: bool,
}

impl Default for CheckpointRetentionPolicy {
    fn default() -> Self {
        Self {
            max_per_session: 64,
            max_total_repo_checkpoints: 512,
            max_age_hours: 168,
            prune_empty_checkpoints: true,
        }
    }
}

impl CheckpointRetentionPolicy {
    /// Validates retention policy bounds.
    pub fn validate(&self) -> Result<()> {
        if self.max_per_session == 0 {
            return Err(GitVcsEngineError::InvalidState(
                "checkpoint max_per_session must be greater than zero".to_owned(),
            ));
        }
        if self.max_total_repo_checkpoints < self.max_per_session {
            return Err(GitVcsEngineError::InvalidState(
                "max_total_repo_checkpoints cannot be less than max_per_session".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Outcome preview produced before committing a checkpoint rollback to disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RollbackPreview {
    pub target_checkpoint_id: String,
    pub mode: RollbackMode,
    pub files_to_restore: Vec<String>,
    pub uncommitted_conflicts: Vec<String>,
    pub safe_to_apply: bool,
}

impl RollbackPreview {
    /// Creates a preview and marks `safe_to_apply` false when conflicting dirty files exist under safe mode.
    #[must_use]
    pub fn evaluate(
        target_checkpoint_id: impl Into<String>,
        mode: RollbackMode,
        files_to_restore: Vec<String>,
        uncommitted_conflicts: Vec<String>,
    ) -> Self {
        let safe_to_apply = match mode {
            RollbackMode::RestoreTouchedOnly => uncommitted_conflicts.is_empty(),
            RollbackMode::FullTreeRestore => true,
        };
        Self {
            target_checkpoint_id: target_checkpoint_id.into(),
            mode,
            files_to_restore,
            uncommitted_conflicts,
            safe_to_apply,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_retention_and_rollback_safety() -> Result<()> {
        CheckpointRetentionPolicy::default().validate()?;
        let blocked = RollbackPreview::evaluate(
            "chk-12",
            RollbackMode::RestoreTouchedOnly,
            vec!["src/lib.rs".to_owned()],
            vec!["src/lib.rs".to_owned()],
        );
        assert!(!blocked.safe_to_apply);

        let forced = RollbackPreview::evaluate(
            "chk-12",
            RollbackMode::FullTreeRestore,
            vec!["src/lib.rs".to_owned()],
            vec!["src/lib.rs".to_owned()],
        );
        assert!(forced.safe_to_apply);
        Ok(())
    }
}

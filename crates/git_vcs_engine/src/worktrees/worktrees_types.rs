//! Module `git_vcs_engine::worktrees::worktrees_types`.
//!
//! Domain responsibility: sub-agent Git worktree cleanup policies, merge
//! outcomes, active lock reasons, disk quota rules, and safety checks before
//! pruning isolated directories.

use serde::{Deserialize, Serialize};

use crate::error::{GitVcsEngineError, Result};

use super::worktrees_engine::{WorktreeLease, WorktreeStatus};

/// Lifecycle policy controlling when a sub-agent worktree directory is removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorktreeCleanupPolicy {
    #[default]
    ImmediateAfterMerge,
    RetainOnFailure,
    ManualOnly,
}

/// Outcome emitted when integrating changes from a sub-agent worktree branch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorktreeMergeOutcome {
    FastForward,
    RebasedClean,
    ConflictDetected { conflicting_files: Vec<String> },
    Abandoned,
}

/// Reason preventing automatic garbage collection of an existing worktree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorktreeLockReason {
    ActiveSubagent { task_id: String },
    PendingUserReview,
    ManualPin { note: String },
}

/// Quota constraints protecting local disk space and concurrent agent limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreePoolQuota {
    pub max_active: usize,
    pub max_total_disk_mb: u64,
    pub cleanup_policy: WorktreeCleanupPolicy,
    pub stale_ttl_secs: u64,
}

impl Default for WorktreePoolQuota {
    fn default() -> Self {
        Self {
            max_active: 8,
            max_total_disk_mb: 8_192,
            cleanup_policy: WorktreeCleanupPolicy::ImmediateAfterMerge,
            stale_ttl_secs: 86_400,
        }
    }
}

impl WorktreePoolQuota {
    /// Validates positive concurrency, disk budget, and TTL values.
    pub fn validate(&self) -> Result<()> {
        if self.max_active == 0 || self.max_total_disk_mb == 0 || self.stale_ttl_secs == 0 {
            return Err(GitVcsEngineError::InvalidState(
                "worktree pool quota max_active, disk_mb, and stale_ttl_secs must be > 0"
                    .to_owned(),
            ));
        }
        Ok(())
    }
}

/// Detailed status snapshot of one provisioned worktree used before merge or pruning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeHealthReport {
    pub lease: WorktreeLease,
    pub dirty_files: usize,
    pub untracked_files: usize,
    pub ahead_commits: usize,
    pub behind_commits: usize,
    pub lock: Option<WorktreeLockReason>,
    pub disk_bytes: u64,
}

impl WorktreeHealthReport {
    /// Returns `true` only when the worktree is unlocked, clean, and released or merged.
    #[must_use]
    pub fn can_safely_prune(&self) -> bool {
        if self.lock.is_some() {
            return false;
        }
        if self.dirty_files > 0 || self.untracked_files > 0 {
            return false;
        }
        matches!(self.lease.status, WorktreeStatus::Released)
    }
}

/// Aggregate pool utilization telemetry displayed in workspace diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct WorktreePoolMetrics {
    pub active_leases: usize,
    pub ready_to_merge: usize,
    pub released_total: u64,
    pub conflict_merges: u64,
    pub total_disk_bytes: u64,
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn validates_quota_and_safe_prune_conditions() -> Result<()> {
        WorktreePoolQuota::default().validate()?;
        let bad = WorktreePoolQuota {
            max_total_disk_mb: 0,
            ..WorktreePoolQuota::default()
        };
        assert!(bad.validate().is_err());

        let base_lease = WorktreeLease {
            task_id: "task-1".to_owned(),
            branch_name: "antigravity/agent/task-1".to_owned(),
            worktree_path: PathBuf::from(".antigravity/worktrees/task-1"),
            base_ref: "main".to_owned(),
            status: WorktreeStatus::Released,
        };

        let clean_released = WorktreeHealthReport {
            lease: base_lease.clone(),
            dirty_files: 0,
            untracked_files: 0,
            ahead_commits: 0,
            behind_commits: 0,
            lock: None,
            disk_bytes: 1024,
        };
        assert!(clean_released.can_safely_prune());

        let locked = WorktreeHealthReport {
            lock: Some(WorktreeLockReason::PendingUserReview),
            ..clean_released.clone()
        };
        assert!(!locked.can_safely_prune());

        let dirty = WorktreeHealthReport {
            dirty_files: 2,
            ..clean_released
        };
        assert!(!dirty.can_safely_prune());
        Ok(())
    }
}

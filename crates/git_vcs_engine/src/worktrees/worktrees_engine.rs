//! Isolated parallel Git worktree allocator for concurrent specialist sub-agents.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tracing::info;

use crate::error::{GitVcsEngineError, Result};

/// Allocation state of a dedicated sub-agent Git worktree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorktreeStatus {
    Active,
    ReadyToMerge,
    Released,
}

/// Descriptor representing an isolated worktree bound to one sub-agent task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeLease {
    pub task_id: String,
    pub branch_name: String,
    pub worktree_path: PathBuf,
    pub base_ref: String,
    pub status: WorktreeStatus,
}

/// Configuration specifying where isolated agent worktrees are provisioned.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreePoolConfig {
    pub worktrees_root: PathBuf,
    pub branch_prefix: String,
    pub max_active_worktrees: usize,
}

impl Default for WorktreePoolConfig {
    fn default() -> Self {
        Self {
            worktrees_root: PathBuf::from(".antigravity/worktrees"),
            branch_prefix: "antigravity/agent".to_owned(),
            max_active_worktrees: 8,
        }
    }
}

/// Coordinates non-overlapping worktree directories and branch names for parallel sub-agents.
#[derive(Debug)]
pub struct WorktreesEngine {
    config: WorktreePoolConfig,
    leases: HashMap<String, WorktreeLease>,
}

impl WorktreesEngine {
    /// Creates a new worktree pool manager with bounded concurrency.
    pub fn new(config: WorktreePoolConfig) -> Result<Self> {
        if config.max_active_worktrees == 0 {
            return Err(GitVcsEngineError::InvalidState(
                "max_active_worktrees must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            config,
            leases: HashMap::new(),
        })
    }

    /// Reserves a dedicated worktree path and branch name for `task_id`.
    pub fn allocate(&mut self, task_id: &str, base_ref: &str) -> Result<WorktreeLease> {
        let slug = normalize_task_slug(task_id)?;
        if self.leases.contains_key(&slug) {
            return Err(GitVcsEngineError::InvalidState(format!(
                "worktree already allocated for task '{slug}'"
            )));
        }

        let active_count = self
            .leases
            .values()
            .filter(|l| l.status == WorktreeStatus::Active)
            .count();
        if active_count >= self.config.max_active_worktrees {
            return Err(GitVcsEngineError::InvalidState(format!(
                "active worktree limit ({}) reached",
                self.config.max_active_worktrees
            )));
        }

        let branch_name = format!("{}/{slug}", self.config.branch_prefix);
        let worktree_path = self.config.worktrees_root.join(&slug);
        let lease = WorktreeLease {
            task_id: slug.clone(),
            branch_name,
            worktree_path,
            base_ref: base_ref.trim().to_owned(),
            status: WorktreeStatus::Active,
        };
        info!(
            target: "git_vcs_engine",
            task_id = %lease.task_id,
            branch = %lease.branch_name,
            path = %lease.worktree_path.display(),
            "allocated isolated agent worktree"
        );
        self.leases.insert(slug, lease.clone());
        Ok(lease)
    }

    /// Marks an agent worktree ready for merge/diff review.
    pub fn mark_ready_to_merge(&mut self, task_id: &str) -> Result<()> {
        let slug = normalize_task_slug(task_id)?;
        let lease = self
            .leases
            .get_mut(&slug)
            .ok_or_else(|| GitVcsEngineError::NotFound(format!("worktree '{slug}' not found")))?;
        lease.status = WorktreeStatus::ReadyToMerge;
        Ok(())
    }

    /// Releases a worktree lease and returns the path eligible for cleanup.
    pub fn release(&mut self, task_id: &str) -> Result<PathBuf> {
        let slug = normalize_task_slug(task_id)?;
        let mut lease = self
            .leases
            .remove(&slug)
            .ok_or_else(|| GitVcsEngineError::NotFound(format!("worktree '{slug}' not found")))?;
        lease.status = WorktreeStatus::Released;
        Ok(lease.worktree_path)
    }

    /// Computes git CLI arguments to materialize the worktree on disk cleanly.
    #[must_use]
    pub fn build_add_args(lease: &WorktreeLease) -> Vec<String> {
        vec![
            "worktree".to_owned(),
            "add".to_owned(),
            "-b".to_owned(),
            lease.branch_name.clone(),
            lease.worktree_path.to_string_lossy().into_owned(),
            lease.base_ref.clone(),
        ]
    }

    /// Returns true if the supplied filesystem path resides under the configured root.
    #[must_use]
    pub fn is_managed_path(&self, path: &Path) -> bool {
        path.starts_with(&self.config.worktrees_root)
    }

    /// Lists all active and pending-merge worktree leases sorted by `task_id`.
    #[must_use]
    pub fn list_leases(&self) -> Vec<&WorktreeLease> {
        let mut items: Vec<&WorktreeLease> = self.leases.values().collect();
        items.sort_by(|a, b| a.task_id.cmp(&b.task_id));
        items
    }
}

fn normalize_task_slug(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(GitVcsEngineError::InvalidState(
            "worktree task_id cannot be empty".to_owned(),
        ));
    }
    let slug: String = trimmed
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c.to_ascii_lowercase() } else { '-' })
        .collect();
    if slug.contains("..") {
        return Err(GitVcsEngineError::InvalidState(
            "worktree task_id cannot contain '..'".to_owned(),
        ));
    }
    Ok(slug)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocates_merges_and_releases_isolated_worktrees() -> Result<()> {
        let mut pool = WorktreesEngine::new(WorktreePoolConfig {
            max_active_worktrees: 2,
            ..WorktreePoolConfig::default()
        })?;
        let lease = pool.allocate("Coder-Task-1", "HEAD")?;
        assert_eq!(lease.branch_name, "antigravity/agent/coder-task-1");
        assert!(pool.is_managed_path(&lease.worktree_path));
        pool.mark_ready_to_merge("Coder-Task-1")?;
        let released = pool.release("Coder-Task-1")?;
        assert_eq!(released, lease.worktree_path);
        assert!(pool.list_leases().is_empty());
        Ok(())
    }
}

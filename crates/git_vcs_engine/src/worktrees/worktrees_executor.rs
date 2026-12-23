//! Module git_vcs_engine::worktrees::worktrees_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreesExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WorktreesExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WorktreesExecutorUnit {
    config: WorktreesExecutorConfig,
    active: bool,
}

impl WorktreesExecutorUnit {
    #[must_use]
    pub const fn new(config: WorktreesExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

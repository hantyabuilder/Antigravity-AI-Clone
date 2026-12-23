//! Module git_vcs_engine::worktrees::worktrees_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreesStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WorktreesStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WorktreesStateUnit {
    config: WorktreesStateConfig,
    active: bool,
}

impl WorktreesStateUnit {
    #[must_use]
    pub const fn new(config: WorktreesStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

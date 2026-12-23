//! Module git_vcs_engine::worktrees::worktrees_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreesPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WorktreesPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WorktreesPlannerUnit {
    config: WorktreesPlannerConfig,
    active: bool,
}

impl WorktreesPlannerUnit {
    #[must_use]
    pub const fn new(config: WorktreesPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

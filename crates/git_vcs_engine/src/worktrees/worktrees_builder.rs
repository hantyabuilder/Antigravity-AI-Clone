//! Module git_vcs_engine::worktrees::worktrees_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreesBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WorktreesBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WorktreesBuilderUnit {
    config: WorktreesBuilderConfig,
    active: bool,
}

impl WorktreesBuilderUnit {
    #[must_use]
    pub const fn new(config: WorktreesBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

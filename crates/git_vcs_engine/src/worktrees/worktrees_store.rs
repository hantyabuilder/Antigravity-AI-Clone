//! Module git_vcs_engine::worktrees::worktrees_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreesStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WorktreesStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WorktreesStoreUnit {
    config: WorktreesStoreConfig,
    active: bool,
}

impl WorktreesStoreUnit {
    #[must_use]
    pub const fn new(config: WorktreesStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

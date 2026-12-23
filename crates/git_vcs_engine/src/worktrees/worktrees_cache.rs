//! Module git_vcs_engine::worktrees::worktrees_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreesCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WorktreesCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WorktreesCacheUnit {
    config: WorktreesCacheConfig,
    active: bool,
}

impl WorktreesCacheUnit {
    #[must_use]
    pub const fn new(config: WorktreesCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

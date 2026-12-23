//! Module git_vcs_engine::worktrees::worktrees_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreesRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WorktreesRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WorktreesRegistryUnit {
    config: WorktreesRegistryConfig,
    active: bool,
}

impl WorktreesRegistryUnit {
    #[must_use]
    pub const fn new(config: WorktreesRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

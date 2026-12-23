//! Module git_vcs_engine::worktrees::worktrees_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreesValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WorktreesValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WorktreesValidatorUnit {
    config: WorktreesValidatorConfig,
    active: bool,
}

impl WorktreesValidatorUnit {
    #[must_use]
    pub const fn new(config: WorktreesValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module git_vcs_engine::worktrees::worktrees_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreesCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WorktreesCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WorktreesCodecUnit {
    config: WorktreesCodecConfig,
    active: bool,
}

impl WorktreesCodecUnit {
    #[must_use]
    pub const fn new(config: WorktreesCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

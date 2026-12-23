//! Module git_vcs_engine::checkpoints::checkpoints_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointsCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CheckpointsCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CheckpointsCacheUnit {
    config: CheckpointsCacheConfig,
    active: bool,
}

impl CheckpointsCacheUnit {
    #[must_use]
    pub const fn new(config: CheckpointsCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

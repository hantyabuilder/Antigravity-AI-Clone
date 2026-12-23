//! Module git_vcs_engine::checkpoints::checkpoints_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointsStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CheckpointsStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CheckpointsStoreUnit {
    config: CheckpointsStoreConfig,
    active: bool,
}

impl CheckpointsStoreUnit {
    #[must_use]
    pub const fn new(config: CheckpointsStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

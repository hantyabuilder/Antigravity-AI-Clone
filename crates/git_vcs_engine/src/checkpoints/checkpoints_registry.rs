//! Module git_vcs_engine::checkpoints::checkpoints_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointsRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CheckpointsRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CheckpointsRegistryUnit {
    config: CheckpointsRegistryConfig,
    active: bool,
}

impl CheckpointsRegistryUnit {
    #[must_use]
    pub const fn new(config: CheckpointsRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

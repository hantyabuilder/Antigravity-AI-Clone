//! Module editor_core::rope::checkpoint.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CheckpointConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CheckpointUnit {
    config: CheckpointConfig,
    active: bool,
}

impl CheckpointUnit {
    #[must_use]
    pub const fn new(config: CheckpointConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

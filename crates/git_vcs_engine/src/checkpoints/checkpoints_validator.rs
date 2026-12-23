//! Module git_vcs_engine::checkpoints::checkpoints_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointsValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CheckpointsValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CheckpointsValidatorUnit {
    config: CheckpointsValidatorConfig,
    active: bool,
}

impl CheckpointsValidatorUnit {
    #[must_use]
    pub const fn new(config: CheckpointsValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module git_vcs_engine::checkpoints::checkpoints_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointsPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CheckpointsPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CheckpointsPlannerUnit {
    config: CheckpointsPlannerConfig,
    active: bool,
}

impl CheckpointsPlannerUnit {
    #[must_use]
    pub const fn new(config: CheckpointsPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

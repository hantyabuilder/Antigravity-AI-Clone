//! Module git_vcs_engine::checkpoints::checkpoints_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointsSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CheckpointsSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CheckpointsSchedulerUnit {
    config: CheckpointsSchedulerConfig,
    active: bool,
}

impl CheckpointsSchedulerUnit {
    #[must_use]
    pub const fn new(config: CheckpointsSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

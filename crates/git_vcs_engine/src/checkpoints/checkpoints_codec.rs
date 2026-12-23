//! Module git_vcs_engine::checkpoints::checkpoints_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointsCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CheckpointsCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CheckpointsCodecUnit {
    config: CheckpointsCodecConfig,
    active: bool,
}

impl CheckpointsCodecUnit {
    #[must_use]
    pub const fn new(config: CheckpointsCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

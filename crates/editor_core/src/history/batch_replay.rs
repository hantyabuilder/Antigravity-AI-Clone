//! Module editor_core::history::batch_replay.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchReplayConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for BatchReplayConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct BatchReplayUnit {
    config: BatchReplayConfig,
    active: bool,
}

impl BatchReplayUnit {
    #[must_use]
    pub const fn new(config: BatchReplayConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

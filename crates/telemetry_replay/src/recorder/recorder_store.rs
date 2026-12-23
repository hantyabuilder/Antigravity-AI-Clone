//! Module telemetry_replay::recorder::recorder_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecorderStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RecorderStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RecorderStoreUnit {
    config: RecorderStoreConfig,
    active: bool,
}

impl RecorderStoreUnit {
    #[must_use]
    pub const fn new(config: RecorderStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

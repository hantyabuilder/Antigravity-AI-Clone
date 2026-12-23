//! Module telemetry_replay::recorder::recorder_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecorderBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RecorderBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RecorderBuilderUnit {
    config: RecorderBuilderConfig,
    active: bool,
}

impl RecorderBuilderUnit {
    #[must_use]
    pub const fn new(config: RecorderBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

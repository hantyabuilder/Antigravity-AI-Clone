//! Module telemetry_replay::recorder::recorder_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecorderRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RecorderRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RecorderRegistryUnit {
    config: RecorderRegistryConfig,
    active: bool,
}

impl RecorderRegistryUnit {
    #[must_use]
    pub const fn new(config: RecorderRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module telemetry_replay::replay::replay_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ReplayRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ReplayRegistryUnit {
    config: ReplayRegistryConfig,
    active: bool,
}

impl ReplayRegistryUnit {
    #[must_use]
    pub const fn new(config: ReplayRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

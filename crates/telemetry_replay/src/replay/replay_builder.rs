//! Module telemetry_replay::replay::replay_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ReplayBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ReplayBuilderUnit {
    config: ReplayBuilderConfig,
    active: bool,
}

impl ReplayBuilderUnit {
    #[must_use]
    pub const fn new(config: ReplayBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

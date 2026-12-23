//! Module browser_subagent::screencast::screencast_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreencastRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ScreencastRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ScreencastRegistryUnit {
    config: ScreencastRegistryConfig,
    active: bool,
}

impl ScreencastRegistryUnit {
    #[must_use]
    pub const fn new(config: ScreencastRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

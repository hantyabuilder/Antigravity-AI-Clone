//! Module browser_subagent::chromium::chromium_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChromiumRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ChromiumRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ChromiumRegistryUnit {
    config: ChromiumRegistryConfig,
    active: bool,
}

impl ChromiumRegistryUnit {
    #[must_use]
    pub const fn new(config: ChromiumRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

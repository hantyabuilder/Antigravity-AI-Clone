//! Module browser_subagent::network::network_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NetworkRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NetworkRegistryUnit {
    config: NetworkRegistryConfig,
    active: bool,
}

impl NetworkRegistryUnit {
    #[must_use]
    pub const fn new(config: NetworkRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

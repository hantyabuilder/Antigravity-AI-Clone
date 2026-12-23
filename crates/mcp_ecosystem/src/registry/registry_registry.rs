//! Module mcp_ecosystem::registry::registry_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistryRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RegistryRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RegistryRegistryUnit {
    config: RegistryRegistryConfig,
    active: bool,
}

impl RegistryRegistryUnit {
    #[must_use]
    pub const fn new(config: RegistryRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module mcp_ecosystem::host::host_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HostRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HostRegistryUnit {
    config: HostRegistryConfig,
    active: bool,
}

impl HostRegistryUnit {
    #[must_use]
    pub const fn new(config: HostRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

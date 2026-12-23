//! Module mcp_ecosystem::registry::registry_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistryStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RegistryStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RegistryStateUnit {
    config: RegistryStateConfig,
    active: bool,
}

impl RegistryStateUnit {
    #[must_use]
    pub const fn new(config: RegistryStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

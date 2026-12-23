//! Module mcp_ecosystem::vault::vault_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VaultRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VaultRegistryUnit {
    config: VaultRegistryConfig,
    active: bool,
}

impl VaultRegistryUnit {
    #[must_use]
    pub const fn new(config: VaultRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

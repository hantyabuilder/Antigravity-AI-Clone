//! Module mcp_ecosystem::vault::vault_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VaultStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VaultStoreUnit {
    config: VaultStoreConfig,
    active: bool,
}

impl VaultStoreUnit {
    #[must_use]
    pub const fn new(config: VaultStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

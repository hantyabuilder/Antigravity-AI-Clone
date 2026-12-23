//! Module mcp_ecosystem::vault::vault_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VaultCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VaultCacheUnit {
    config: VaultCacheConfig,
    active: bool,
}

impl VaultCacheUnit {
    #[must_use]
    pub const fn new(config: VaultCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

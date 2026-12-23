//! Module mcp_ecosystem::registry::registry_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistryCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RegistryCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RegistryCacheUnit {
    config: RegistryCacheConfig,
    active: bool,
}

impl RegistryCacheUnit {
    #[must_use]
    pub const fn new(config: RegistryCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

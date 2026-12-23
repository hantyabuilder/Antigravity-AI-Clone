//! Module codebase_intelligence::cache::cache_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CacheRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CacheRegistryUnit {
    config: CacheRegistryConfig,
    active: bool,
}

impl CacheRegistryUnit {
    #[must_use]
    pub const fn new(config: CacheRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

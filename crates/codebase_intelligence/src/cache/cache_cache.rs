//! Module codebase_intelligence::cache::cache_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CacheCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CacheCacheUnit {
    config: CacheCacheConfig,
    active: bool,
}

impl CacheCacheUnit {
    #[must_use]
    pub const fn new(config: CacheCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

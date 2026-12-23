//! Module codebase_intelligence::repomap::repomap_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepomapCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepomapCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepomapCacheUnit {
    config: RepomapCacheConfig,
    active: bool,
}

impl RepomapCacheUnit {
    #[must_use]
    pub const fn new(config: RepomapCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

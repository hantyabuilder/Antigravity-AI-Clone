//! Module codebase_intelligence::cache::cache_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CacheConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CacheConfigUnit {
    config: CacheConfigConfig,
    active: bool,
}

impl CacheConfigUnit {
    #[must_use]
    pub const fn new(config: CacheConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

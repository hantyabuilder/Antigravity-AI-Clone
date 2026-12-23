//! Module codebase_intelligence::pagerank::pagerank_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PagerankCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PagerankCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PagerankCacheUnit {
    config: PagerankCacheConfig,
    active: bool,
}

impl PagerankCacheUnit {
    #[must_use]
    pub const fn new(config: PagerankCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

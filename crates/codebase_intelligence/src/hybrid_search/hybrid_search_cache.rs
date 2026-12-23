//! Module codebase_intelligence::hybrid_search::hybrid_search_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HybridSearchCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HybridSearchCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HybridSearchCacheUnit {
    config: HybridSearchCacheConfig,
    active: bool,
}

impl HybridSearchCacheUnit {
    #[must_use]
    pub const fn new(config: HybridSearchCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

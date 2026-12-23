//! Module codebase_intelligence::indexing::indexing_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexingCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IndexingCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IndexingCacheUnit {
    config: IndexingCacheConfig,
    active: bool,
}

impl IndexingCacheUnit {
    #[must_use]
    pub const fn new(config: IndexingCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

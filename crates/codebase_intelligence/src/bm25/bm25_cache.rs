//! Module codebase_intelligence::bm25::bm25_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bm25CacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Bm25CacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Bm25CacheUnit {
    config: Bm25CacheConfig,
    active: bool,
}

impl Bm25CacheUnit {
    #[must_use]
    pub const fn new(config: Bm25CacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

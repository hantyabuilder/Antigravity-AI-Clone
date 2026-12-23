//! Module codebase_intelligence::vector_index::vector_index_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorIndexCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VectorIndexCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VectorIndexCacheUnit {
    config: VectorIndexCacheConfig,
    active: bool,
}

impl VectorIndexCacheUnit {
    #[must_use]
    pub const fn new(config: VectorIndexCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

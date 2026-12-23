//! Module codebase_intelligence::hybrid_search::hybrid_search_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HybridSearchStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HybridSearchStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HybridSearchStoreUnit {
    config: HybridSearchStoreConfig,
    active: bool,
}

impl HybridSearchStoreUnit {
    #[must_use]
    pub const fn new(config: HybridSearchStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

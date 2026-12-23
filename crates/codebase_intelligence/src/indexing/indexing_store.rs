//! Module codebase_intelligence::indexing::indexing_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexingStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IndexingStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IndexingStoreUnit {
    config: IndexingStoreConfig,
    active: bool,
}

impl IndexingStoreUnit {
    #[must_use]
    pub const fn new(config: IndexingStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

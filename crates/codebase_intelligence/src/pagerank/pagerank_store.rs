//! Module codebase_intelligence::pagerank::pagerank_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PagerankStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PagerankStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PagerankStoreUnit {
    config: PagerankStoreConfig,
    active: bool,
}

impl PagerankStoreUnit {
    #[must_use]
    pub const fn new(config: PagerankStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module codebase_intelligence::bm25::bm25_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bm25StoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Bm25StoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Bm25StoreUnit {
    config: Bm25StoreConfig,
    active: bool,
}

impl Bm25StoreUnit {
    #[must_use]
    pub const fn new(config: Bm25StoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

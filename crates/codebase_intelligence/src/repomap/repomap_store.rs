//! Module codebase_intelligence::repomap::repomap_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepomapStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepomapStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepomapStoreUnit {
    config: RepomapStoreConfig,
    active: bool,
}

impl RepomapStoreUnit {
    #[must_use]
    pub const fn new(config: RepomapStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

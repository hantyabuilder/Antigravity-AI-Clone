//! Module codebase_intelligence::indexing::indexing_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexingRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IndexingRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IndexingRegistryUnit {
    config: IndexingRegistryConfig,
    active: bool,
}

impl IndexingRegistryUnit {
    #[must_use]
    pub const fn new(config: IndexingRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

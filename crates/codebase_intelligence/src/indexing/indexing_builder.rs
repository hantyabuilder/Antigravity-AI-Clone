//! Module codebase_intelligence::indexing::indexing_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexingBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IndexingBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IndexingBuilderUnit {
    config: IndexingBuilderConfig,
    active: bool,
}

impl IndexingBuilderUnit {
    #[must_use]
    pub const fn new(config: IndexingBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

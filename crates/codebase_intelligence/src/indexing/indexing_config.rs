//! Module codebase_intelligence::indexing::indexing_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexingConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IndexingConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IndexingConfigUnit {
    config: IndexingConfigConfig,
    active: bool,
}

impl IndexingConfigUnit {
    #[must_use]
    pub const fn new(config: IndexingConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module codebase_intelligence::indexing::indexing_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexingDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IndexingDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IndexingDispatcherUnit {
    config: IndexingDispatcherConfig,
    active: bool,
}

impl IndexingDispatcherUnit {
    #[must_use]
    pub const fn new(config: IndexingDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

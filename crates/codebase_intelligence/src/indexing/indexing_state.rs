//! Module codebase_intelligence::indexing::indexing_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexingStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IndexingStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IndexingStateUnit {
    config: IndexingStateConfig,
    active: bool,
}

impl IndexingStateUnit {
    #[must_use]
    pub const fn new(config: IndexingStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

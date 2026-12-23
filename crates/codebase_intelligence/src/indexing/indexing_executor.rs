//! Module codebase_intelligence::indexing::indexing_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexingExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IndexingExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IndexingExecutorUnit {
    config: IndexingExecutorConfig,
    active: bool,
}

impl IndexingExecutorUnit {
    #[must_use]
    pub const fn new(config: IndexingExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

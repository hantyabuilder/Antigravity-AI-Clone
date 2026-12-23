//! Module codebase_intelligence::indexing::indexing_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexingSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IndexingSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IndexingSchedulerUnit {
    config: IndexingSchedulerConfig,
    active: bool,
}

impl IndexingSchedulerUnit {
    #[must_use]
    pub const fn new(config: IndexingSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module codebase_intelligence::indexing::indexing_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexingPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IndexingPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IndexingPlannerUnit {
    config: IndexingPlannerConfig,
    active: bool,
}

impl IndexingPlannerUnit {
    #[must_use]
    pub const fn new(config: IndexingPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

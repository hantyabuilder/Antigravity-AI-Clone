//! Module agent_orchestrator::planner::planner_indexer.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerIndexerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PlannerIndexerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PlannerIndexerUnit {
    config: PlannerIndexerConfig,
    active: bool,
}

impl PlannerIndexerUnit {
    #[must_use]
    pub const fn new(config: PlannerIndexerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

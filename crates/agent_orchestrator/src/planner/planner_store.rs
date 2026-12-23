//! Module agent_orchestrator::planner::planner_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PlannerStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PlannerStoreUnit {
    config: PlannerStoreConfig,
    active: bool,
}

impl PlannerStoreUnit {
    #[must_use]
    pub const fn new(config: PlannerStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

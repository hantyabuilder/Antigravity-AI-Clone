//! Module agent_orchestrator::planner::planner_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PlannerExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PlannerExecutorUnit {
    config: PlannerExecutorConfig,
    active: bool,
}

impl PlannerExecutorUnit {
    #[must_use]
    pub const fn new(config: PlannerExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

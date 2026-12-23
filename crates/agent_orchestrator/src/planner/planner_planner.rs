//! Module agent_orchestrator::planner::planner_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PlannerPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PlannerPlannerUnit {
    config: PlannerPlannerConfig,
    active: bool,
}

impl PlannerPlannerUnit {
    #[must_use]
    pub const fn new(config: PlannerPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module agent_orchestrator::planner::planner_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PlannerRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PlannerRouterUnit {
    config: PlannerRouterConfig,
    active: bool,
}

impl PlannerRouterUnit {
    #[must_use]
    pub const fn new(config: PlannerRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

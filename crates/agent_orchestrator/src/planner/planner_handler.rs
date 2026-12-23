//! Module agent_orchestrator::planner::planner_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PlannerHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PlannerHandlerUnit {
    config: PlannerHandlerConfig,
    active: bool,
}

impl PlannerHandlerUnit {
    #[must_use]
    pub const fn new(config: PlannerHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

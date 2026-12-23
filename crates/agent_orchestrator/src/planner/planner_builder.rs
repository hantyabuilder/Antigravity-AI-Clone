//! Module agent_orchestrator::planner::planner_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PlannerBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PlannerBuilderUnit {
    config: PlannerBuilderConfig,
    active: bool,
}

impl PlannerBuilderUnit {
    #[must_use]
    pub const fn new(config: PlannerBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

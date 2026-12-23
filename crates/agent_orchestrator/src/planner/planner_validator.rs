//! Module agent_orchestrator::planner::planner_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PlannerValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PlannerValidatorUnit {
    config: PlannerValidatorConfig,
    active: bool,
}

impl PlannerValidatorUnit {
    #[must_use]
    pub const fn new(config: PlannerValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

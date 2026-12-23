//! Module agent_orchestrator::planner::planner_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PlannerSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PlannerSchedulerUnit {
    config: PlannerSchedulerConfig,
    active: bool,
}

impl PlannerSchedulerUnit {
    #[must_use]
    pub const fn new(config: PlannerSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

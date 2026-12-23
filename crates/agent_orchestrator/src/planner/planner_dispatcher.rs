//! Module agent_orchestrator::planner::planner_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PlannerDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PlannerDispatcherUnit {
    config: PlannerDispatcherConfig,
    active: bool,
}

impl PlannerDispatcherUnit {
    #[must_use]
    pub const fn new(config: PlannerDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

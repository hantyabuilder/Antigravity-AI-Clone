//! Module agent_orchestrator::dag::dag_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DagPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DagPlannerUnit {
    config: DagPlannerConfig,
    active: bool,
}

impl DagPlannerUnit {
    #[must_use]
    pub const fn new(config: DagPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

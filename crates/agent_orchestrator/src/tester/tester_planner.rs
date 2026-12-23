//! Module agent_orchestrator::tester::tester_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TesterPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TesterPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TesterPlannerUnit {
    config: TesterPlannerConfig,
    active: bool,
}

impl TesterPlannerUnit {
    #[must_use]
    pub const fn new(config: TesterPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

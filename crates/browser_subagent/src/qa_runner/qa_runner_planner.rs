//! Module browser_subagent::qa_runner::qa_runner_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QaRunnerPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QaRunnerPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QaRunnerPlannerUnit {
    config: QaRunnerPlannerConfig,
    active: bool,
}

impl QaRunnerPlannerUnit {
    #[must_use]
    pub const fn new(config: QaRunnerPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

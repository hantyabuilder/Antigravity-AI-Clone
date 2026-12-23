//! Module agent_orchestrator::coder::coder_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CoderPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CoderPlannerUnit {
    config: CoderPlannerConfig,
    active: bool,
}

impl CoderPlannerUnit {
    #[must_use]
    pub const fn new(config: CoderPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

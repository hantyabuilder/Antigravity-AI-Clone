//! Module agent_orchestrator::reviewer::reviewer_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewerPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ReviewerPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ReviewerPlannerUnit {
    config: ReviewerPlannerConfig,
    active: bool,
}

impl ReviewerPlannerUnit {
    #[must_use]
    pub const fn new(config: ReviewerPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

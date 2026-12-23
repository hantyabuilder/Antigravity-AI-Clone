//! Module agent_orchestrator::planner::planner_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PlannerCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PlannerCodecUnit {
    config: PlannerCodecConfig,
    active: bool,
}

impl PlannerCodecUnit {
    #[must_use]
    pub const fn new(config: PlannerCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

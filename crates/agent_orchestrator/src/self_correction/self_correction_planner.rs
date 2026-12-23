//! Module agent_orchestrator::self_correction::self_correction_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfCorrectionPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SelfCorrectionPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SelfCorrectionPlannerUnit {
    config: SelfCorrectionPlannerConfig,
    active: bool,
}

impl SelfCorrectionPlannerUnit {
    #[must_use]
    pub const fn new(config: SelfCorrectionPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module agent_orchestrator::self_correction::self_correction_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfCorrectionSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SelfCorrectionSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SelfCorrectionSchedulerUnit {
    config: SelfCorrectionSchedulerConfig,
    active: bool,
}

impl SelfCorrectionSchedulerUnit {
    #[must_use]
    pub const fn new(config: SelfCorrectionSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

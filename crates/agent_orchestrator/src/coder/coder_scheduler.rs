//! Module agent_orchestrator::coder::coder_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CoderSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CoderSchedulerUnit {
    config: CoderSchedulerConfig,
    active: bool,
}

impl CoderSchedulerUnit {
    #[must_use]
    pub const fn new(config: CoderSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

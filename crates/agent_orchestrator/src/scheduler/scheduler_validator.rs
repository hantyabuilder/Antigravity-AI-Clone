//! Module agent_orchestrator::scheduler::scheduler_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchedulerValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchedulerValidatorUnit {
    config: SchedulerValidatorConfig,
    active: bool,
}

impl SchedulerValidatorUnit {
    #[must_use]
    pub const fn new(config: SchedulerValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

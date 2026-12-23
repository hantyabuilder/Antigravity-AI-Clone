//! Module agent_orchestrator::scheduler::scheduler_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchedulerHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchedulerHandlerUnit {
    config: SchedulerHandlerConfig,
    active: bool,
}

impl SchedulerHandlerUnit {
    #[must_use]
    pub const fn new(config: SchedulerHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

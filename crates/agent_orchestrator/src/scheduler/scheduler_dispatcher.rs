//! Module agent_orchestrator::scheduler::scheduler_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchedulerDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchedulerDispatcherUnit {
    config: SchedulerDispatcherConfig,
    active: bool,
}

impl SchedulerDispatcherUnit {
    #[must_use]
    pub const fn new(config: SchedulerDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

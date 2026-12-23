//! Module agent_orchestrator::scheduler::scheduler_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchedulerWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchedulerWatcherUnit {
    config: SchedulerWatcherConfig,
    active: bool,
}

impl SchedulerWatcherUnit {
    #[must_use]
    pub const fn new(config: SchedulerWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

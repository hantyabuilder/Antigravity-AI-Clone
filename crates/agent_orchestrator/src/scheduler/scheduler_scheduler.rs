//! Module agent_orchestrator::scheduler::scheduler_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchedulerSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchedulerSchedulerUnit {
    config: SchedulerSchedulerConfig,
    active: bool,
}

impl SchedulerSchedulerUnit {
    #[must_use]
    pub const fn new(config: SchedulerSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

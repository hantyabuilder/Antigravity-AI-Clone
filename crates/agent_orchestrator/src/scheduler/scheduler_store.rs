//! Module agent_orchestrator::scheduler::scheduler_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchedulerStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchedulerStoreUnit {
    config: SchedulerStoreConfig,
    active: bool,
}

impl SchedulerStoreUnit {
    #[must_use]
    pub const fn new(config: SchedulerStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

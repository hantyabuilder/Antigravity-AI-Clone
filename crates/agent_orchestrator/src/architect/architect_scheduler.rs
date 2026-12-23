//! Module agent_orchestrator::architect::architect_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArchitectSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArchitectSchedulerUnit {
    config: ArchitectSchedulerConfig,
    active: bool,
}

impl ArchitectSchedulerUnit {
    #[must_use]
    pub const fn new(config: ArchitectSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

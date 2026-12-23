//! Module agent_orchestrator::memory::memory_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemorySchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MemorySchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MemorySchedulerUnit {
    config: MemorySchedulerConfig,
    active: bool,
}

impl MemorySchedulerUnit {
    #[must_use]
    pub const fn new(config: MemorySchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module agent_orchestrator::memory::memory_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MemoryDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MemoryDispatcherUnit {
    config: MemoryDispatcherConfig,
    active: bool,
}

impl MemoryDispatcherUnit {
    #[must_use]
    pub const fn new(config: MemoryDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module agent_orchestrator::memory::memory_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MemoryExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MemoryExecutorUnit {
    config: MemoryExecutorConfig,
    active: bool,
}

impl MemoryExecutorUnit {
    #[must_use]
    pub const fn new(config: MemoryExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

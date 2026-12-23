//! Module agent_orchestrator::memory::memory_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MemoryRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MemoryRegistryUnit {
    config: MemoryRegistryConfig,
    active: bool,
}

impl MemoryRegistryUnit {
    #[must_use]
    pub const fn new(config: MemoryRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

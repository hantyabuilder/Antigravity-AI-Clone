//! Module agent_orchestrator::memory::memory_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MemoryCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MemoryCacheUnit {
    config: MemoryCacheConfig,
    active: bool,
}

impl MemoryCacheUnit {
    #[must_use]
    pub const fn new(config: MemoryCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

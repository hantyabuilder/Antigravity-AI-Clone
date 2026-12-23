//! Module agent_orchestrator::memory::memory_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MemoryCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MemoryCodecUnit {
    config: MemoryCodecConfig,
    active: bool,
}

impl MemoryCodecUnit {
    #[must_use]
    pub const fn new(config: MemoryCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module agent_orchestrator::memory::memory_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MemoryValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MemoryValidatorUnit {
    config: MemoryValidatorConfig,
    active: bool,
}

impl MemoryValidatorUnit {
    #[must_use]
    pub const fn new(config: MemoryValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module editor_core::history::memory_cap.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryCapConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MemoryCapConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MemoryCapUnit {
    config: MemoryCapConfig,
    active: bool,
}

impl MemoryCapUnit {
    #[must_use]
    pub const fn new(config: MemoryCapConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

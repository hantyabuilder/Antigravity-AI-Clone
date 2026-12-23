//! Module agent_orchestrator::architect::architect_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArchitectStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArchitectStoreUnit {
    config: ArchitectStoreConfig,
    active: bool,
}

impl ArchitectStoreUnit {
    #[must_use]
    pub const fn new(config: ArchitectStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module agent_orchestrator::architect::architect_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArchitectRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArchitectRegistryUnit {
    config: ArchitectRegistryConfig,
    active: bool,
}

impl ArchitectRegistryUnit {
    #[must_use]
    pub const fn new(config: ArchitectRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module agent_orchestrator::subagents::subagents_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentsRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SubagentsRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SubagentsRegistryUnit {
    config: SubagentsRegistryConfig,
    active: bool,
}

impl SubagentsRegistryUnit {
    #[must_use]
    pub const fn new(config: SubagentsRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

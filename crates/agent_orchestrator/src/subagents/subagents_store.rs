//! Module agent_orchestrator::subagents::subagents_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentsStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SubagentsStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SubagentsStoreUnit {
    config: SubagentsStoreConfig,
    active: bool,
}

impl SubagentsStoreUnit {
    #[must_use]
    pub const fn new(config: SubagentsStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module agent_orchestrator::subagents::subagents_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentsCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SubagentsCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SubagentsCacheUnit {
    config: SubagentsCacheConfig,
    active: bool,
}

impl SubagentsCacheUnit {
    #[must_use]
    pub const fn new(config: SubagentsCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

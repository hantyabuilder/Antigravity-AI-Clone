//! Module agent_orchestrator::subagents::subagents_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentsHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SubagentsHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SubagentsHandlerUnit {
    config: SubagentsHandlerConfig,
    active: bool,
}

impl SubagentsHandlerUnit {
    #[must_use]
    pub const fn new(config: SubagentsHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

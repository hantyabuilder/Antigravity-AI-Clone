//! Module agent_orchestrator::subagents::subagents_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentsExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SubagentsExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SubagentsExecutorUnit {
    config: SubagentsExecutorConfig,
    active: bool,
}

impl SubagentsExecutorUnit {
    #[must_use]
    pub const fn new(config: SubagentsExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

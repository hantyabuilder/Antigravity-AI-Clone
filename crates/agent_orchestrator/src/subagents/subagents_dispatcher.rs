//! Module agent_orchestrator::subagents::subagents_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentsDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SubagentsDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SubagentsDispatcherUnit {
    config: SubagentsDispatcherConfig,
    active: bool,
}

impl SubagentsDispatcherUnit {
    #[must_use]
    pub const fn new(config: SubagentsDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

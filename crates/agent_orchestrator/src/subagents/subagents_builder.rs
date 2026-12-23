//! Module agent_orchestrator::subagents::subagents_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentsBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SubagentsBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SubagentsBuilderUnit {
    config: SubagentsBuilderConfig,
    active: bool,
}

impl SubagentsBuilderUnit {
    #[must_use]
    pub const fn new(config: SubagentsBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

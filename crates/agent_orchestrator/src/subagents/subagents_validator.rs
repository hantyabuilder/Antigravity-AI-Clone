//! Module agent_orchestrator::subagents::subagents_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentsValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SubagentsValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SubagentsValidatorUnit {
    config: SubagentsValidatorConfig,
    active: bool,
}

impl SubagentsValidatorUnit {
    #[must_use]
    pub const fn new(config: SubagentsValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

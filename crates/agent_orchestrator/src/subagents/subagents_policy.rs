//! Module agent_orchestrator::subagents::subagents_policy.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentsPolicyConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SubagentsPolicyConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SubagentsPolicyUnit {
    config: SubagentsPolicyConfig,
    active: bool,
}

impl SubagentsPolicyUnit {
    #[must_use]
    pub const fn new(config: SubagentsPolicyConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

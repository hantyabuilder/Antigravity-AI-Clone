//! Module agent_orchestrator::subagents::subagents_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentsRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SubagentsRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SubagentsRouterUnit {
    config: SubagentsRouterConfig,
    active: bool,
}

impl SubagentsRouterUnit {
    #[must_use]
    pub const fn new(config: SubagentsRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

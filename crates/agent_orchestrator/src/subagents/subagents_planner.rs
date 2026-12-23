//! Module agent_orchestrator::subagents::subagents_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentsPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SubagentsPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SubagentsPlannerUnit {
    config: SubagentsPlannerConfig,
    active: bool,
}

impl SubagentsPlannerUnit {
    #[must_use]
    pub const fn new(config: SubagentsPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

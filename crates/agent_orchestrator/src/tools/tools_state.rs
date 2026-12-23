//! Module agent_orchestrator::tools::tools_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolsStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ToolsStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ToolsStateUnit {
    config: ToolsStateConfig,
    active: bool,
}

impl ToolsStateUnit {
    #[must_use]
    pub const fn new(config: ToolsStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

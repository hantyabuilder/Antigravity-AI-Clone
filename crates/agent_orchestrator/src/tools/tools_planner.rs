//! Module agent_orchestrator::tools::tools_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolsPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ToolsPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ToolsPlannerUnit {
    config: ToolsPlannerConfig,
    active: bool,
}

impl ToolsPlannerUnit {
    #[must_use]
    pub const fn new(config: ToolsPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

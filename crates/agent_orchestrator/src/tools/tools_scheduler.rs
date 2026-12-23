//! Module agent_orchestrator::tools::tools_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolsSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ToolsSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ToolsSchedulerUnit {
    config: ToolsSchedulerConfig,
    active: bool,
}

impl ToolsSchedulerUnit {
    #[must_use]
    pub const fn new(config: ToolsSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

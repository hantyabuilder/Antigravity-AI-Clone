//! Module agent_orchestrator::tools::tools_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolsExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ToolsExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ToolsExecutorUnit {
    config: ToolsExecutorConfig,
    active: bool,
}

impl ToolsExecutorUnit {
    #[must_use]
    pub const fn new(config: ToolsExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

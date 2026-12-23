//! Module agent_orchestrator::tools::tools_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolsBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ToolsBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ToolsBuilderUnit {
    config: ToolsBuilderConfig,
    active: bool,
}

impl ToolsBuilderUnit {
    #[must_use]
    pub const fn new(config: ToolsBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module agent_orchestrator::tools::tools_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolsRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ToolsRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ToolsRegistryUnit {
    config: ToolsRegistryConfig,
    active: bool,
}

impl ToolsRegistryUnit {
    #[must_use]
    pub const fn new(config: ToolsRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

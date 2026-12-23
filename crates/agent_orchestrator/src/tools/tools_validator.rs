//! Module agent_orchestrator::tools::tools_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolsValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ToolsValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ToolsValidatorUnit {
    config: ToolsValidatorConfig,
    active: bool,
}

impl ToolsValidatorUnit {
    #[must_use]
    pub const fn new(config: ToolsValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

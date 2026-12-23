//! Module agent_orchestrator::tools::tools_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolsCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ToolsCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ToolsCodecUnit {
    config: ToolsCodecConfig,
    active: bool,
}

impl ToolsCodecUnit {
    #[must_use]
    pub const fn new(config: ToolsCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

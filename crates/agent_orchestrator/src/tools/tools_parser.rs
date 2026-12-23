//! Module agent_orchestrator::tools::tools_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolsParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ToolsParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ToolsParserUnit {
    config: ToolsParserConfig,
    active: bool,
}

impl ToolsParserUnit {
    #[must_use]
    pub const fn new(config: ToolsParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module agent_orchestrator::subagents::subagents_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentsParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SubagentsParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SubagentsParserUnit {
    config: SubagentsParserConfig,
    active: bool,
}

impl SubagentsParserUnit {
    #[must_use]
    pub const fn new(config: SubagentsParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module agent_orchestrator::architect::architect_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArchitectParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArchitectParserUnit {
    config: ArchitectParserConfig,
    active: bool,
}

impl ArchitectParserUnit {
    #[must_use]
    pub const fn new(config: ArchitectParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module agent_orchestrator::tester::tester_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TesterParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TesterParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TesterParserUnit {
    config: TesterParserConfig,
    active: bool,
}

impl TesterParserUnit {
    #[must_use]
    pub const fn new(config: TesterParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

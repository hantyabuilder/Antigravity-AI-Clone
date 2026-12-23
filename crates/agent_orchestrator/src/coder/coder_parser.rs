//! Module agent_orchestrator::coder::coder_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CoderParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CoderParserUnit {
    config: CoderParserConfig,
    active: bool,
}

impl CoderParserUnit {
    #[must_use]
    pub const fn new(config: CoderParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module llm_router::openai::usage_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for UsageParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct UsageParserUnit {
    config: UsageParserConfig,
    active: bool,
}

impl UsageParserUnit {
    #[must_use]
    pub const fn new(config: UsageParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

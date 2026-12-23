//! Module llm_router::anthropic::sse_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SseParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SseParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SseParserUnit {
    config: SseParserConfig,
    active: bool,
}

impl SseParserUnit {
    #[must_use]
    pub const fn new(config: SseParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module llm_router::anthropic::thinking_blocks.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThinkingBlocksConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThinkingBlocksConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThinkingBlocksUnit {
    config: ThinkingBlocksConfig,
    active: bool,
}

impl ThinkingBlocksUnit {
    #[must_use]
    pub const fn new(config: ThinkingBlocksConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

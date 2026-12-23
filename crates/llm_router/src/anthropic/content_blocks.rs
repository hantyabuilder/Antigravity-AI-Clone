//! Module llm_router::anthropic::content_blocks.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentBlocksConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ContentBlocksConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ContentBlocksUnit {
    config: ContentBlocksConfig,
    active: bool,
}

impl ContentBlocksUnit {
    #[must_use]
    pub const fn new(config: ContentBlocksConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

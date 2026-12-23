//! Module llm_router::openai::chat_compat.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatCompatConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ChatCompatConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ChatCompatUnit {
    config: ChatCompatConfig,
    active: bool,
}

impl ChatCompatUnit {
    #[must_use]
    pub const fn new(config: ChatCompatConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

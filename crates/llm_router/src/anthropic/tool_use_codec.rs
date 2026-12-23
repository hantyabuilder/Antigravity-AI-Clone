//! Module llm_router::anthropic::tool_use_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolUseCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ToolUseCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ToolUseCodecUnit {
    config: ToolUseCodecConfig,
    active: bool,
}

impl ToolUseCodecUnit {
    #[must_use]
    pub const fn new(config: ToolUseCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

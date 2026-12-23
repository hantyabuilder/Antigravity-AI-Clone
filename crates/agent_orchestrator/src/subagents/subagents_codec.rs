//! Module agent_orchestrator::subagents::subagents_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentsCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SubagentsCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SubagentsCodecUnit {
    config: SubagentsCodecConfig,
    active: bool,
}

impl SubagentsCodecUnit {
    #[must_use]
    pub const fn new(config: SubagentsCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module llm_router::gemini::thought_parts.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThoughtPartsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThoughtPartsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThoughtPartsUnit {
    config: ThoughtPartsConfig,
    active: bool,
}

impl ThoughtPartsUnit {
    #[must_use]
    pub const fn new(config: ThoughtPartsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

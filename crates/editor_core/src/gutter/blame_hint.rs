//! Module editor_core::gutter::blame_hint.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlameHintConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for BlameHintConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct BlameHintUnit {
    config: BlameHintConfig,
    active: bool,
}

impl BlameHintUnit {
    #[must_use]
    pub const fn new(config: BlameHintConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

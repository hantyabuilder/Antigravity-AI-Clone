//! Module editor_core::selection::expand_word.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpandWordConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ExpandWordConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ExpandWordUnit {
    config: ExpandWordConfig,
    active: bool,
}

impl ExpandWordUnit {
    #[must_use]
    pub const fn new(config: ExpandWordConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

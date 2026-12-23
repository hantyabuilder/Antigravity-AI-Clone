//! Module editor_core::folding::placeholder_text.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceholderTextConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PlaceholderTextConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PlaceholderTextUnit {
    config: PlaceholderTextConfig,
    active: bool,
}

impl PlaceholderTextUnit {
    #[must_use]
    pub const fn new(config: PlaceholderTextConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module editor_core::ghost_text::debounce.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DebounceConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DebounceConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DebounceUnit {
    config: DebounceConfig,
    active: bool,
}

impl DebounceUnit {
    #[must_use]
    pub const fn new(config: DebounceConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

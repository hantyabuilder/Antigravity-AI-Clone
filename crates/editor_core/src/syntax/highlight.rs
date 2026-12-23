//! Module editor_core::syntax::highlight.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HighlightConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HighlightConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HighlightUnit {
    config: HighlightConfig,
    active: bool,
}

impl HighlightUnit {
    #[must_use]
    pub const fn new(config: HighlightConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

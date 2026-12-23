//! Module editor_core::ghost_text::indent_align.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndentAlignConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IndentAlignConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IndentAlignUnit {
    config: IndentAlignConfig,
    active: bool,
}

impl IndentAlignUnit {
    #[must_use]
    pub const fn new(config: IndentAlignConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

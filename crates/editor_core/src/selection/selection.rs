//! Module editor_core::selection::selection.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SelectionConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SelectionUnit {
    config: SelectionConfig,
    active: bool,
}

impl SelectionUnit {
    #[must_use]
    pub const fn new(config: SelectionConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

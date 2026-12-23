//! Module editor_core::selection::selection_map.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionMapConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SelectionMapConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SelectionMapUnit {
    config: SelectionMapConfig,
    active: bool,
}

impl SelectionMapUnit {
    #[must_use]
    pub const fn new(config: SelectionMapConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

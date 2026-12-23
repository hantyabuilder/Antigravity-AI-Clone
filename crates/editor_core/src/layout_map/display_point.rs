//! Module editor_core::layout_map::display_point.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisplayPointConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DisplayPointConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DisplayPointUnit {
    config: DisplayPointConfig,
    active: bool,
}

impl DisplayPointUnit {
    #[must_use]
    pub const fn new(config: DisplayPointConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

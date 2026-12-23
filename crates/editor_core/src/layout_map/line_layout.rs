//! Module editor_core::layout_map::line_layout.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineLayoutConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LineLayoutConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LineLayoutUnit {
    config: LineLayoutConfig,
    active: bool,
}

impl LineLayoutUnit {
    #[must_use]
    pub const fn new(config: LineLayoutConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

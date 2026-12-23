//! Module editor_core::layout_map::vertical_scroll.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerticalScrollConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VerticalScrollConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VerticalScrollUnit {
    config: VerticalScrollConfig,
    active: bool,
}

impl VerticalScrollUnit {
    #[must_use]
    pub const fn new(config: VerticalScrollConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

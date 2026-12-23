//! Module editor_core::layout_map::horizontal_scroll.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HorizontalScrollConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HorizontalScrollConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HorizontalScrollUnit {
    config: HorizontalScrollConfig,
    active: bool,
}

impl HorizontalScrollUnit {
    #[must_use]
    pub const fn new(config: HorizontalScrollConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

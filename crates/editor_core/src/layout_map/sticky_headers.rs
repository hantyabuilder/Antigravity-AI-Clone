//! Module editor_core::layout_map::sticky_headers.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StickyHeadersConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for StickyHeadersConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct StickyHeadersUnit {
    config: StickyHeadersConfig,
    active: bool,
}

impl StickyHeadersUnit {
    #[must_use]
    pub const fn new(config: StickyHeadersConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

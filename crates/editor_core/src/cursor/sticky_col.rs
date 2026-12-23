//! Module editor_core::cursor::sticky_col.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StickyColConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for StickyColConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct StickyColUnit {
    config: StickyColConfig,
    active: bool,
}

impl StickyColUnit {
    #[must_use]
    pub const fn new(config: StickyColConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

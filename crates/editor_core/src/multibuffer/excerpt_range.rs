//! Module editor_core::multibuffer::excerpt_range.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExcerptRangeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ExcerptRangeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ExcerptRangeUnit {
    config: ExcerptRangeConfig,
    active: bool,
}

impl ExcerptRangeUnit {
    #[must_use]
    pub const fn new(config: ExcerptRangeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

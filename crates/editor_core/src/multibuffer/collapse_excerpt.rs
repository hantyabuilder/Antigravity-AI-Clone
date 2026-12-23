//! Module editor_core::multibuffer::collapse_excerpt.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollapseExcerptConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CollapseExcerptConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CollapseExcerptUnit {
    config: CollapseExcerptConfig,
    active: bool,
}

impl CollapseExcerptUnit {
    #[must_use]
    pub const fn new(config: CollapseExcerptConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

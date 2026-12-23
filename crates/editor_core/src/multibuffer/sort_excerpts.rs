//! Module editor_core::multibuffer::sort_excerpts.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortExcerptsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SortExcerptsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SortExcerptsUnit {
    config: SortExcerptsConfig,
    active: bool,
}

impl SortExcerptsUnit {
    #[must_use]
    pub const fn new(config: SortExcerptsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

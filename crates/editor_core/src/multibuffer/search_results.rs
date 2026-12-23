//! Module editor_core::multibuffer::search_results.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchResultsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SearchResultsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SearchResultsUnit {
    config: SearchResultsConfig,
    active: bool,
}

impl SearchResultsUnit {
    #[must_use]
    pub const fn new(config: SearchResultsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module editor_core::syntax::highlight_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HighlightCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HighlightCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HighlightCacheUnit {
    config: HighlightCacheConfig,
    active: bool,
}

impl HighlightCacheUnit {
    #[must_use]
    pub const fn new(config: HighlightCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

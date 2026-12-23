//! Module editor_core::multibuffer::excerpt_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExcerptCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ExcerptCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ExcerptCacheUnit {
    config: ExcerptCacheConfig,
    active: bool,
}

impl ExcerptCacheUnit {
    #[must_use]
    pub const fn new(config: ExcerptCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

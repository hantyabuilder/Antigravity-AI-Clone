//! Module editor_core::ghost_text::ghost_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GhostCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for GhostCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct GhostCacheUnit {
    config: GhostCacheConfig,
    active: bool,
}

impl GhostCacheUnit {
    #[must_use]
    pub const fn new(config: GhostCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

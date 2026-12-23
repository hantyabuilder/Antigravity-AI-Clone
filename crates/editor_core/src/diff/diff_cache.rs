//! Module editor_core::diff::diff_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiffCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiffCacheUnit {
    config: DiffCacheConfig,
    active: bool,
}

impl DiffCacheUnit {
    #[must_use]
    pub const fn new(config: DiffCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

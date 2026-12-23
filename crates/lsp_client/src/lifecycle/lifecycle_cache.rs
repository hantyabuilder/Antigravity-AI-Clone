//! Module lsp_client::lifecycle::lifecycle_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifecycleCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LifecycleCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LifecycleCacheUnit {
    config: LifecycleCacheConfig,
    active: bool,
}

impl LifecycleCacheUnit {
    #[must_use]
    pub const fn new(config: LifecycleCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

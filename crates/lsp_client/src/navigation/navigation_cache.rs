//! Module lsp_client::navigation::navigation_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NavigationCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NavigationCacheUnit {
    config: NavigationCacheConfig,
    active: bool,
}

impl NavigationCacheUnit {
    #[must_use]
    pub const fn new(config: NavigationCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

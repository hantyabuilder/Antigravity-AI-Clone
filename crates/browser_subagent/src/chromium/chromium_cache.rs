//! Module browser_subagent::chromium::chromium_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChromiumCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ChromiumCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ChromiumCacheUnit {
    config: ChromiumCacheConfig,
    active: bool,
}

impl ChromiumCacheUnit {
    #[must_use]
    pub const fn new(config: ChromiumCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

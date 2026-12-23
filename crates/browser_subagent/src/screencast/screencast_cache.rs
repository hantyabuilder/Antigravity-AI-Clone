//! Module browser_subagent::screencast::screencast_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreencastCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ScreencastCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ScreencastCacheUnit {
    config: ScreencastCacheConfig,
    active: bool,
}

impl ScreencastCacheUnit {
    #[must_use]
    pub const fn new(config: ScreencastCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

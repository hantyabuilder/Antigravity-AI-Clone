//! Module terminal_pty::rendering::rendering_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderingCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RenderingCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RenderingCacheUnit {
    config: RenderingCacheConfig,
    active: bool,
}

impl RenderingCacheUnit {
    #[must_use]
    pub const fn new(config: RenderingCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

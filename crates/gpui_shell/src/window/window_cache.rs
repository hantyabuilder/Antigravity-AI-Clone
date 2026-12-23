//! Module gpui_shell::window::window_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WindowCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WindowCacheUnit {
    config: WindowCacheConfig,
    active: bool,
}

impl WindowCacheUnit {
    #[must_use]
    pub const fn new(config: WindowCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

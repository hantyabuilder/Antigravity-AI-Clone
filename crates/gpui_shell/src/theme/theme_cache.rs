//! Module gpui_shell::theme::theme_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThemeCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThemeCacheUnit {
    config: ThemeCacheConfig,
    active: bool,
}

impl ThemeCacheUnit {
    #[must_use]
    pub const fn new(config: ThemeCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module gpui_shell::taffy_layout::taffy_layout_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutCacheUnit {
    config: TaffyLayoutCacheConfig,
    active: bool,
}

impl TaffyLayoutCacheUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

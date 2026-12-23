//! Module gpui_shell::renderer::renderer_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererCacheUnit {
    config: RendererCacheConfig,
    active: bool,
}

impl RendererCacheUnit {
    #[must_use]
    pub const fn new(config: RendererCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

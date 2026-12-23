//! Module gpui_shell::renderer::renderer_filter.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererFilterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererFilterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererFilterUnit {
    config: RendererFilterConfig,
    active: bool,
}

impl RendererFilterUnit {
    #[must_use]
    pub const fn new(config: RendererFilterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

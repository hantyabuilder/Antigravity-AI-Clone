//! Module gpui_shell::renderer::renderer_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererHandlerUnit {
    config: RendererHandlerConfig,
    active: bool,
}

impl RendererHandlerUnit {
    #[must_use]
    pub const fn new(config: RendererHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

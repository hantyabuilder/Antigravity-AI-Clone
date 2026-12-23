//! Module gpui_shell::renderer::renderer_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererRouterUnit {
    config: RendererRouterConfig,
    active: bool,
}

impl RendererRouterUnit {
    #[must_use]
    pub const fn new(config: RendererRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

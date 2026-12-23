//! Module gpui_shell::renderer::renderer_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererRegistryUnit {
    config: RendererRegistryConfig,
    active: bool,
}

impl RendererRegistryUnit {
    #[must_use]
    pub const fn new(config: RendererRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

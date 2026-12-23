//! Module gpui_shell::renderer::renderer_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererBuilderUnit {
    config: RendererBuilderConfig,
    active: bool,
}

impl RendererBuilderUnit {
    #[must_use]
    pub const fn new(config: RendererBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

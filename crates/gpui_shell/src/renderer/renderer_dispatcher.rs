//! Module gpui_shell::renderer::renderer_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererDispatcherUnit {
    config: RendererDispatcherConfig,
    active: bool,
}

impl RendererDispatcherUnit {
    #[must_use]
    pub const fn new(config: RendererDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

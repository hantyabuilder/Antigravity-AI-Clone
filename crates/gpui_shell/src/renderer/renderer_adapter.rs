//! Module gpui_shell::renderer::renderer_adapter.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererAdapterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererAdapterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererAdapterUnit {
    config: RendererAdapterConfig,
    active: bool,
}

impl RendererAdapterUnit {
    #[must_use]
    pub const fn new(config: RendererAdapterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

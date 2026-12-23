//! Module gpui_shell::renderer::renderer_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererExecutorUnit {
    config: RendererExecutorConfig,
    active: bool,
}

impl RendererExecutorUnit {
    #[must_use]
    pub const fn new(config: RendererExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module gpui_shell::renderer::renderer_session.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererSessionConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererSessionConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererSessionUnit {
    config: RendererSessionConfig,
    active: bool,
}

impl RendererSessionUnit {
    #[must_use]
    pub const fn new(config: RendererSessionConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

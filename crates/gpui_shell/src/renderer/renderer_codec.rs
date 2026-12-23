//! Module gpui_shell::renderer::renderer_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererCodecUnit {
    config: RendererCodecConfig,
    active: bool,
}

impl RendererCodecUnit {
    #[must_use]
    pub const fn new(config: RendererCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

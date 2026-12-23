//! Module gpui_shell::renderer::renderer_bridge.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererBridgeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererBridgeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererBridgeUnit {
    config: RendererBridgeConfig,
    active: bool,
}

impl RendererBridgeUnit {
    #[must_use]
    pub const fn new(config: RendererBridgeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

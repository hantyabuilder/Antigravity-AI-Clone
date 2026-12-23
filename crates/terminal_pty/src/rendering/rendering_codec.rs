//! Module terminal_pty::rendering::rendering_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderingCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RenderingCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RenderingCodecUnit {
    config: RenderingCodecConfig,
    active: bool,
}

impl RenderingCodecUnit {
    #[must_use]
    pub const fn new(config: RenderingCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

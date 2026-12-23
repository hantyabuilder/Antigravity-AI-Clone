//! Module gpui_shell::shaders::shaders_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadersCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShadersCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShadersCodecUnit {
    config: ShadersCodecConfig,
    active: bool,
}

impl ShadersCodecUnit {
    #[must_use]
    pub const fn new(config: ShadersCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

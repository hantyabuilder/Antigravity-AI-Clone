//! Module gpui_shell::shaders::shaders_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadersHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShadersHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShadersHandlerUnit {
    config: ShadersHandlerConfig,
    active: bool,
}

impl ShadersHandlerUnit {
    #[must_use]
    pub const fn new(config: ShadersHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

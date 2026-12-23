//! Module gpui_shell::window::window_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WindowCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WindowCodecUnit {
    config: WindowCodecConfig,
    active: bool,
}

impl WindowCodecUnit {
    #[must_use]
    pub const fn new(config: WindowCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

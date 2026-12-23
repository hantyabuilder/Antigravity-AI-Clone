//! Module gpui_shell::window::window_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WindowHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WindowHandlerUnit {
    config: WindowHandlerConfig,
    active: bool,
}

impl WindowHandlerUnit {
    #[must_use]
    pub const fn new(config: WindowHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

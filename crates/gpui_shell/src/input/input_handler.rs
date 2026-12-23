//! Module gpui_shell::input::input_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InputHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InputHandlerUnit {
    config: InputHandlerConfig,
    active: bool,
}

impl InputHandlerUnit {
    #[must_use]
    pub const fn new(config: InputHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

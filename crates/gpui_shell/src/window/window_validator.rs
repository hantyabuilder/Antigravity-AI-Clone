//! Module gpui_shell::window::window_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WindowValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WindowValidatorUnit {
    config: WindowValidatorConfig,
    active: bool,
}

impl WindowValidatorUnit {
    #[must_use]
    pub const fn new(config: WindowValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

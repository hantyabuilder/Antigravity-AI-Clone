//! Module gpui_shell::input::input_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InputValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InputValidatorUnit {
    config: InputValidatorConfig,
    active: bool,
}

impl InputValidatorUnit {
    #[must_use]
    pub const fn new(config: InputValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

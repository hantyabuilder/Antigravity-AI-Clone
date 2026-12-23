//! Module gpui_shell::theme::theme_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThemeValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThemeValidatorUnit {
    config: ThemeValidatorConfig,
    active: bool,
}

impl ThemeValidatorUnit {
    #[must_use]
    pub const fn new(config: ThemeValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

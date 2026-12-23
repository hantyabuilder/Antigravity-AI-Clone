//! Module gpui_shell::focus::focus_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FocusValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FocusValidatorUnit {
    config: FocusValidatorConfig,
    active: bool,
}

impl FocusValidatorUnit {
    #[must_use]
    pub const fn new(config: FocusValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

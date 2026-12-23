//! Module gpui_shell::keybindings::keybindings_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindingsValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for KeybindingsValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct KeybindingsValidatorUnit {
    config: KeybindingsValidatorConfig,
    active: bool,
}

impl KeybindingsValidatorUnit {
    #[must_use]
    pub const fn new(config: KeybindingsValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

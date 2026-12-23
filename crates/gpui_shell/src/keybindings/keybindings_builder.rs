//! Module gpui_shell::keybindings::keybindings_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindingsBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for KeybindingsBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct KeybindingsBuilderUnit {
    config: KeybindingsBuilderConfig,
    active: bool,
}

impl KeybindingsBuilderUnit {
    #[must_use]
    pub const fn new(config: KeybindingsBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

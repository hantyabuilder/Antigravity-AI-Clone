//! Module gpui_shell::keybindings::keybindings_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindingsConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for KeybindingsConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct KeybindingsConfigUnit {
    config: KeybindingsConfigConfig,
    active: bool,
}

impl KeybindingsConfigUnit {
    #[must_use]
    pub const fn new(config: KeybindingsConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

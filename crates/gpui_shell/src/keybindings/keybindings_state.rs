//! Module gpui_shell::keybindings::keybindings_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindingsStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for KeybindingsStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct KeybindingsStateUnit {
    config: KeybindingsStateConfig,
    active: bool,
}

impl KeybindingsStateUnit {
    #[must_use]
    pub const fn new(config: KeybindingsStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

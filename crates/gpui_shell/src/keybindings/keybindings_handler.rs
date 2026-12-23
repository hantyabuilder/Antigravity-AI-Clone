//! Module gpui_shell::keybindings::keybindings_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindingsHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for KeybindingsHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct KeybindingsHandlerUnit {
    config: KeybindingsHandlerConfig,
    active: bool,
}

impl KeybindingsHandlerUnit {
    #[must_use]
    pub const fn new(config: KeybindingsHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module gpui_shell::keybindings::keybindings_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindingsDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for KeybindingsDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct KeybindingsDispatcherUnit {
    config: KeybindingsDispatcherConfig,
    active: bool,
}

impl KeybindingsDispatcherUnit {
    #[must_use]
    pub const fn new(config: KeybindingsDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

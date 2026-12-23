//! Module gpui_shell::keybindings::keybindings_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindingsWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for KeybindingsWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct KeybindingsWatcherUnit {
    config: KeybindingsWatcherConfig,
    active: bool,
}

impl KeybindingsWatcherUnit {
    #[must_use]
    pub const fn new(config: KeybindingsWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

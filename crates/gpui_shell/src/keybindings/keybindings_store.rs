//! Module gpui_shell::keybindings::keybindings_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindingsStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for KeybindingsStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct KeybindingsStoreUnit {
    config: KeybindingsStoreConfig,
    active: bool,
}

impl KeybindingsStoreUnit {
    #[must_use]
    pub const fn new(config: KeybindingsStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

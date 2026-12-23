//! Module gpui_shell::keybindings::keybindings_indexer.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindingsIndexerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for KeybindingsIndexerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct KeybindingsIndexerUnit {
    config: KeybindingsIndexerConfig,
    active: bool,
}

impl KeybindingsIndexerUnit {
    #[must_use]
    pub const fn new(config: KeybindingsIndexerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

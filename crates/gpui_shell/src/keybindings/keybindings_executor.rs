//! Module gpui_shell::keybindings::keybindings_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindingsExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for KeybindingsExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct KeybindingsExecutorUnit {
    config: KeybindingsExecutorConfig,
    active: bool,
}

impl KeybindingsExecutorUnit {
    #[must_use]
    pub const fn new(config: KeybindingsExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

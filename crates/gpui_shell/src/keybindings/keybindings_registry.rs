//! Module gpui_shell::keybindings::keybindings_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindingsRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for KeybindingsRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct KeybindingsRegistryUnit {
    config: KeybindingsRegistryConfig,
    active: bool,
}

impl KeybindingsRegistryUnit {
    #[must_use]
    pub const fn new(config: KeybindingsRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

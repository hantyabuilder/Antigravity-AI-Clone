//! Module gpui_shell::keybindings::keybindings_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindingsCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for KeybindingsCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct KeybindingsCacheUnit {
    config: KeybindingsCacheConfig,
    active: bool,
}

impl KeybindingsCacheUnit {
    #[must_use]
    pub const fn new(config: KeybindingsCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

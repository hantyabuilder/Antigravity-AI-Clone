//! Module gpui_shell::keybindings::keybindings_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindingsRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for KeybindingsRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct KeybindingsRouterUnit {
    config: KeybindingsRouterConfig,
    active: bool,
}

impl KeybindingsRouterUnit {
    #[must_use]
    pub const fn new(config: KeybindingsRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

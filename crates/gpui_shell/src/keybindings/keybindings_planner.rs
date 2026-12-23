//! Module gpui_shell::keybindings::keybindings_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindingsPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for KeybindingsPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct KeybindingsPlannerUnit {
    config: KeybindingsPlannerConfig,
    active: bool,
}

impl KeybindingsPlannerUnit {
    #[must_use]
    pub const fn new(config: KeybindingsPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

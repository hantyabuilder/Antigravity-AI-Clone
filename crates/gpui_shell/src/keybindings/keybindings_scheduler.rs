//! Module gpui_shell::keybindings::keybindings_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindingsSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for KeybindingsSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct KeybindingsSchedulerUnit {
    config: KeybindingsSchedulerConfig,
    active: bool,
}

impl KeybindingsSchedulerUnit {
    #[must_use]
    pub const fn new(config: KeybindingsSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

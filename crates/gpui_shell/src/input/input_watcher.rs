//! Module gpui_shell::input::input_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InputWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InputWatcherUnit {
    config: InputWatcherConfig,
    active: bool,
}

impl InputWatcherUnit {
    #[must_use]
    pub const fn new(config: InputWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

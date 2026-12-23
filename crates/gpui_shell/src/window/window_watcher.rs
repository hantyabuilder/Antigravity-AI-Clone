//! Module gpui_shell::window::window_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WindowWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WindowWatcherUnit {
    config: WindowWatcherConfig,
    active: bool,
}

impl WindowWatcherUnit {
    #[must_use]
    pub const fn new(config: WindowWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module gpui_shell::theme::theme_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThemeWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThemeWatcherUnit {
    config: ThemeWatcherConfig,
    active: bool,
}

impl ThemeWatcherUnit {
    #[must_use]
    pub const fn new(config: ThemeWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

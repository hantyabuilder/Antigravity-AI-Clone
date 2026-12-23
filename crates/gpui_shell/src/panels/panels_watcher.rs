//! Module gpui_shell::panels::panels_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelsWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PanelsWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PanelsWatcherUnit {
    config: PanelsWatcherConfig,
    active: bool,
}

impl PanelsWatcherUnit {
    #[must_use]
    pub const fn new(config: PanelsWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

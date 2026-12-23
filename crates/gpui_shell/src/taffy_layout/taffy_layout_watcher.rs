//! Module gpui_shell::taffy_layout::taffy_layout_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutWatcherUnit {
    config: TaffyLayoutWatcherConfig,
    active: bool,
}

impl TaffyLayoutWatcherUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module gpui_shell::mission_control::mission_control_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlWatcherUnit {
    config: MissionControlWatcherConfig,
    active: bool,
}

impl MissionControlWatcherUnit {
    #[must_use]
    pub const fn new(config: MissionControlWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module gpui_shell::shaders::shaders_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadersWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShadersWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShadersWatcherUnit {
    config: ShadersWatcherConfig,
    active: bool,
}

impl ShadersWatcherUnit {
    #[must_use]
    pub const fn new(config: ShadersWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

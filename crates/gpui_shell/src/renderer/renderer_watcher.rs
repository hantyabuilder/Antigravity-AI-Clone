//! Module gpui_shell::renderer::renderer_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererWatcherUnit {
    config: RendererWatcherConfig,
    active: bool,
}

impl RendererWatcherUnit {
    #[must_use]
    pub const fn new(config: RendererWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module gpui_shell::markdown::markdown_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MarkdownWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MarkdownWatcherUnit {
    config: MarkdownWatcherConfig,
    active: bool,
}

impl MarkdownWatcherUnit {
    #[must_use]
    pub const fn new(config: MarkdownWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

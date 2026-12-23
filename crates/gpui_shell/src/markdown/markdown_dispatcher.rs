//! Module gpui_shell::markdown::markdown_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MarkdownDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MarkdownDispatcherUnit {
    config: MarkdownDispatcherConfig,
    active: bool,
}

impl MarkdownDispatcherUnit {
    #[must_use]
    pub const fn new(config: MarkdownDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

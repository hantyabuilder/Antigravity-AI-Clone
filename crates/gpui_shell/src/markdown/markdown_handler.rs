//! Module gpui_shell::markdown::markdown_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MarkdownHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MarkdownHandlerUnit {
    config: MarkdownHandlerConfig,
    active: bool,
}

impl MarkdownHandlerUnit {
    #[must_use]
    pub const fn new(config: MarkdownHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

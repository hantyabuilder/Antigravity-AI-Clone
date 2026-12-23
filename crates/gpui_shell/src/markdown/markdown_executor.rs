//! Module gpui_shell::markdown::markdown_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MarkdownExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MarkdownExecutorUnit {
    config: MarkdownExecutorConfig,
    active: bool,
}

impl MarkdownExecutorUnit {
    #[must_use]
    pub const fn new(config: MarkdownExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

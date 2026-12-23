//! Module gpui_shell::markdown::markdown_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MarkdownBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MarkdownBuilderUnit {
    config: MarkdownBuilderConfig,
    active: bool,
}

impl MarkdownBuilderUnit {
    #[must_use]
    pub const fn new(config: MarkdownBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

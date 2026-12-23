//! Module gpui_shell::markdown::markdown_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MarkdownConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MarkdownConfigUnit {
    config: MarkdownConfigConfig,
    active: bool,
}

impl MarkdownConfigUnit {
    #[must_use]
    pub const fn new(config: MarkdownConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

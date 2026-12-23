//! Module gpui_shell::markdown::markdown_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MarkdownRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MarkdownRouterUnit {
    config: MarkdownRouterConfig,
    active: bool,
}

impl MarkdownRouterUnit {
    #[must_use]
    pub const fn new(config: MarkdownRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

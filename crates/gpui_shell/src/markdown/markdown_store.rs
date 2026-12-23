//! Module gpui_shell::markdown::markdown_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MarkdownStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MarkdownStoreUnit {
    config: MarkdownStoreConfig,
    active: bool,
}

impl MarkdownStoreUnit {
    #[must_use]
    pub const fn new(config: MarkdownStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

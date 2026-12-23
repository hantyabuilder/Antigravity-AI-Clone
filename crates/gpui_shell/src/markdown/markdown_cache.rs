//! Module gpui_shell::markdown::markdown_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MarkdownCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MarkdownCacheUnit {
    config: MarkdownCacheConfig,
    active: bool,
}

impl MarkdownCacheUnit {
    #[must_use]
    pub const fn new(config: MarkdownCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

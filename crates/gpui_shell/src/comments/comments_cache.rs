//! Module gpui_shell::comments::comments_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentsCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CommentsCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CommentsCacheUnit {
    config: CommentsCacheConfig,
    active: bool,
}

impl CommentsCacheUnit {
    #[must_use]
    pub const fn new(config: CommentsCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

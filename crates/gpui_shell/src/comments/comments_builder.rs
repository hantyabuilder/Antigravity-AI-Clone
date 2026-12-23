//! Module gpui_shell::comments::comments_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentsBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CommentsBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CommentsBuilderUnit {
    config: CommentsBuilderConfig,
    active: bool,
}

impl CommentsBuilderUnit {
    #[must_use]
    pub const fn new(config: CommentsBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

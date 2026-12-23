//! Module gpui_shell::comments::comments_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentsConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CommentsConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CommentsConfigUnit {
    config: CommentsConfigConfig,
    active: bool,
}

impl CommentsConfigUnit {
    #[must_use]
    pub const fn new(config: CommentsConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

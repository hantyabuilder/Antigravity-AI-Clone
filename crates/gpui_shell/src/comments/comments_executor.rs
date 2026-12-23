//! Module gpui_shell::comments::comments_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentsExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CommentsExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CommentsExecutorUnit {
    config: CommentsExecutorConfig,
    active: bool,
}

impl CommentsExecutorUnit {
    #[must_use]
    pub const fn new(config: CommentsExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

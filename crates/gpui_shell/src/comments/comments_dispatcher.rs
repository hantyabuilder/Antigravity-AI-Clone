//! Module gpui_shell::comments::comments_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentsDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CommentsDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CommentsDispatcherUnit {
    config: CommentsDispatcherConfig,
    active: bool,
}

impl CommentsDispatcherUnit {
    #[must_use]
    pub const fn new(config: CommentsDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

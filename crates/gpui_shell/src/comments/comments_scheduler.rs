//! Module gpui_shell::comments::comments_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentsSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CommentsSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CommentsSchedulerUnit {
    config: CommentsSchedulerConfig,
    active: bool,
}

impl CommentsSchedulerUnit {
    #[must_use]
    pub const fn new(config: CommentsSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

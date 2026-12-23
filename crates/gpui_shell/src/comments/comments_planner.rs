//! Module gpui_shell::comments::comments_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentsPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CommentsPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CommentsPlannerUnit {
    config: CommentsPlannerConfig,
    active: bool,
}

impl CommentsPlannerUnit {
    #[must_use]
    pub const fn new(config: CommentsPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module gpui_shell::comments::comments_types.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentsTypesConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CommentsTypesConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CommentsTypesUnit {
    config: CommentsTypesConfig,
    active: bool,
}

impl CommentsTypesUnit {
    #[must_use]
    pub const fn new(config: CommentsTypesConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

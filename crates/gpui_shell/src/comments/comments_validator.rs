//! Module gpui_shell::comments::comments_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentsValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CommentsValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CommentsValidatorUnit {
    config: CommentsValidatorConfig,
    active: bool,
}

impl CommentsValidatorUnit {
    #[must_use]
    pub const fn new(config: CommentsValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

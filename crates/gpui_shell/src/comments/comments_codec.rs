//! Module gpui_shell::comments::comments_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentsCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CommentsCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CommentsCodecUnit {
    config: CommentsCodecConfig,
    active: bool,
}

impl CommentsCodecUnit {
    #[must_use]
    pub const fn new(config: CommentsCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

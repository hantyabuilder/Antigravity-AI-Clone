//! Module gpui_shell::comments::comments_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentsParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CommentsParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CommentsParserUnit {
    config: CommentsParserConfig,
    active: bool,
}

impl CommentsParserUnit {
    #[must_use]
    pub const fn new(config: CommentsParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

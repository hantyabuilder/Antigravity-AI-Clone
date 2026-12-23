//! Module gpui_shell::comments::comments_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentsStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CommentsStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CommentsStoreUnit {
    config: CommentsStoreConfig,
    active: bool,
}

impl CommentsStoreUnit {
    #[must_use]
    pub const fn new(config: CommentsStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

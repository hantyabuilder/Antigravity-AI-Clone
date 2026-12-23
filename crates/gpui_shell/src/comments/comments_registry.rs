//! Module gpui_shell::comments::comments_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentsRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CommentsRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CommentsRegistryUnit {
    config: CommentsRegistryConfig,
    active: bool,
}

impl CommentsRegistryUnit {
    #[must_use]
    pub const fn new(config: CommentsRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

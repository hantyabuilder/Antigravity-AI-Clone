//! Module editor_core::search::replace_all.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplaceAllConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ReplaceAllConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ReplaceAllUnit {
    config: ReplaceAllConfig,
    active: bool,
}

impl ReplaceAllUnit {
    #[must_use]
    pub const fn new(config: ReplaceAllConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

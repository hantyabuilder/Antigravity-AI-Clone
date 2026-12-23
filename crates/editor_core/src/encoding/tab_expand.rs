//! Module editor_core::encoding::tab_expand.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabExpandConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TabExpandConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TabExpandUnit {
    config: TabExpandConfig,
    active: bool,
}

impl TabExpandUnit {
    #[must_use]
    pub const fn new(config: TabExpandConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

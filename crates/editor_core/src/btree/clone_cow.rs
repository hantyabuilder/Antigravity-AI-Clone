//! Module editor_core::btree::clone_cow.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloneCowConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CloneCowConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CloneCowUnit {
    config: CloneCowConfig,
    active: bool,
}

impl CloneCowUnit {
    #[must_use]
    pub const fn new(config: CloneCowConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

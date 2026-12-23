//! Module editor_core::btree::drain.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrainConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DrainConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DrainUnit {
    config: DrainConfig,
    active: bool,
}

impl DrainUnit {
    #[must_use]
    pub const fn new(config: DrainConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

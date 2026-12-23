//! Module editor_core::btree::height.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeightConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HeightConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HeightUnit {
    config: HeightConfig,
    active: bool,
}

impl HeightUnit {
    #[must_use]
    pub const fn new(config: HeightConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module editor_core::rope::slice.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SliceConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SliceConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SliceUnit {
    config: SliceConfig,
    active: bool,
}

impl SliceUnit {
    #[must_use]
    pub const fn new(config: SliceConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

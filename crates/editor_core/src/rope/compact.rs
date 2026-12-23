//! Module editor_core::rope::compact.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompactConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CompactConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CompactUnit {
    config: CompactConfig,
    active: bool,
}

impl CompactUnit {
    #[must_use]
    pub const fn new(config: CompactConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module editor_core::rope::rope_reader.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RopeReaderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RopeReaderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RopeReaderUnit {
    config: RopeReaderConfig,
    active: bool,
}

impl RopeReaderUnit {
    #[must_use]
    pub const fn new(config: RopeReaderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

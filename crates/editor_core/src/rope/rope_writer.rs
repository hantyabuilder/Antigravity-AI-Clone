//! Module editor_core::rope::rope_writer.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RopeWriterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RopeWriterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RopeWriterUnit {
    config: RopeWriterConfig,
    active: bool,
}

impl RopeWriterUnit {
    #[must_use]
    pub const fn new(config: RopeWriterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

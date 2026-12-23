//! Module editor_core::rope::splice.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpliceConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SpliceConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SpliceUnit {
    config: SpliceConfig,
    active: bool,
}

impl SpliceUnit {
    #[must_use]
    pub const fn new(config: SpliceConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

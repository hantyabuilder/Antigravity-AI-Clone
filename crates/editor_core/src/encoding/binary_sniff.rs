//! Module editor_core::encoding::binary_sniff.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BinarySniffConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for BinarySniffConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct BinarySniffUnit {
    config: BinarySniffConfig,
    active: bool,
}

impl BinarySniffUnit {
    #[must_use]
    pub const fn new(config: BinarySniffConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

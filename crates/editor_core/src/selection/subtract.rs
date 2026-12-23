//! Module editor_core::selection::subtract.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubtractConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SubtractConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SubtractUnit {
    config: SubtractConfig,
    active: bool,
}

impl SubtractUnit {
    #[must_use]
    pub const fn new(config: SubtractConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

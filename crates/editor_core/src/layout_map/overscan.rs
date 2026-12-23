//! Module editor_core::layout_map::overscan.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverscanConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for OverscanConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct OverscanUnit {
    config: OverscanConfig,
    active: bool,
}

impl OverscanUnit {
    #[must_use]
    pub const fn new(config: OverscanConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

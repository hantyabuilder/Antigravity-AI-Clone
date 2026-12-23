//! Module editor_core::rope::rope_iter.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RopeIterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RopeIterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RopeIterUnit {
    config: RopeIterConfig,
    active: bool,
}

impl RopeIterUnit {
    #[must_use]
    pub const fn new(config: RopeIterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

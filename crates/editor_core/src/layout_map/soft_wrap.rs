//! Module editor_core::layout_map::soft_wrap.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoftWrapConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SoftWrapConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SoftWrapUnit {
    config: SoftWrapConfig,
    active: bool,
}

impl SoftWrapUnit {
    #[must_use]
    pub const fn new(config: SoftWrapConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

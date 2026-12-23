//! Module editor_core::rope::rope_view.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RopeViewConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RopeViewConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RopeViewUnit {
    config: RopeViewConfig,
    active: bool,
}

impl RopeViewUnit {
    #[must_use]
    pub const fn new(config: RopeViewConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

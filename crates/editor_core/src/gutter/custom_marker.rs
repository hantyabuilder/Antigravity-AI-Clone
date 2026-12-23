//! Module editor_core::gutter::custom_marker.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomMarkerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CustomMarkerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CustomMarkerUnit {
    config: CustomMarkerConfig,
    active: bool,
}

impl CustomMarkerUnit {
    #[must_use]
    pub const fn new(config: CustomMarkerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module editor_core::diff::gutter_marker.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GutterMarkerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for GutterMarkerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct GutterMarkerUnit {
    config: GutterMarkerConfig,
    active: bool,
}

impl GutterMarkerUnit {
    #[must_use]
    pub const fn new(config: GutterMarkerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

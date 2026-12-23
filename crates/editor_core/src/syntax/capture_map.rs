//! Module editor_core::syntax::capture_map.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureMapConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CaptureMapConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CaptureMapUnit {
    config: CaptureMapConfig,
    active: bool,
}

impl CaptureMapUnit {
    #[must_use]
    pub const fn new(config: CaptureMapConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

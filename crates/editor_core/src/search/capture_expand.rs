//! Module editor_core::search::capture_expand.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureExpandConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CaptureExpandConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CaptureExpandUnit {
    config: CaptureExpandConfig,
    active: bool,
}

impl CaptureExpandUnit {
    #[must_use]
    pub const fn new(config: CaptureExpandConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

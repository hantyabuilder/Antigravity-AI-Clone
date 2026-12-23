//! Module editor_core::diff::move_detect.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveDetectConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MoveDetectConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MoveDetectUnit {
    config: MoveDetectConfig,
    active: bool,
}

impl MoveDetectUnit {
    #[must_use]
    pub const fn new(config: MoveDetectConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

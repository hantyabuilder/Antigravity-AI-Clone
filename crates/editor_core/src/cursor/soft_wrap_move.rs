//! Module editor_core::cursor::soft_wrap_move.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoftWrapMoveConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SoftWrapMoveConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SoftWrapMoveUnit {
    config: SoftWrapMoveConfig,
    active: bool,
}

impl SoftWrapMoveUnit {
    #[must_use]
    pub const fn new(config: SoftWrapMoveConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

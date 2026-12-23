//! Module editor_core::cursor::vertical_move.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerticalMoveConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VerticalMoveConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VerticalMoveUnit {
    config: VerticalMoveConfig,
    active: bool,
}

impl VerticalMoveUnit {
    #[must_use]
    pub const fn new(config: VerticalMoveConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

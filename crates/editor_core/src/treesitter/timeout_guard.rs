//! Module editor_core::treesitter::timeout_guard.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeoutGuardConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TimeoutGuardConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TimeoutGuardUnit {
    config: TimeoutGuardConfig,
    active: bool,
}

impl TimeoutGuardUnit {
    #[must_use]
    pub const fn new(config: TimeoutGuardConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

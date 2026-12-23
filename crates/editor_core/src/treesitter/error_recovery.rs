//! Module editor_core::treesitter::error_recovery.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorRecoveryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ErrorRecoveryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ErrorRecoveryUnit {
    config: ErrorRecoveryConfig,
    active: bool,
}

impl ErrorRecoveryUnit {
    #[must_use]
    pub const fn new(config: ErrorRecoveryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

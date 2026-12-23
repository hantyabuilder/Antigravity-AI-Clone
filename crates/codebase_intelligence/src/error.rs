//! Module codebase_intelligence::core::error.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ErrorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ErrorUnit {
    config: ErrorConfig,
    active: bool,
}

impl ErrorUnit {
    #[must_use]
    pub const fn new(config: ErrorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

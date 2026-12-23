//! Module editor_core::diagnostics::prev_error.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrevErrorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PrevErrorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PrevErrorUnit {
    config: PrevErrorConfig,
    active: bool,
}

impl PrevErrorUnit {
    #[must_use]
    pub const fn new(config: PrevErrorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

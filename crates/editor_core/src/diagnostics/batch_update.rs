//! Module editor_core::diagnostics::batch_update.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchUpdateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for BatchUpdateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct BatchUpdateUnit {
    config: BatchUpdateConfig,
    active: bool,
}

impl BatchUpdateUnit {
    #[must_use]
    pub const fn new(config: BatchUpdateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

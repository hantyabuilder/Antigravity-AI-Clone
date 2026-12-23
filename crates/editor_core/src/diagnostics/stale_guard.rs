//! Module editor_core::diagnostics::stale_guard.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StaleGuardConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for StaleGuardConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct StaleGuardUnit {
    config: StaleGuardConfig,
    active: bool,
}

impl StaleGuardUnit {
    #[must_use]
    pub const fn new(config: StaleGuardConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module editor_core::diagnostics::quick_fix.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuickFixConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QuickFixConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QuickFixUnit {
    config: QuickFixConfig,
    active: bool,
}

impl QuickFixUnit {
    #[must_use]
    pub const fn new(config: QuickFixConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

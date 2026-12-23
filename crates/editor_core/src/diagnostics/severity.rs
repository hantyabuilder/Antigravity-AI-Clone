//! Module editor_core::diagnostics::severity.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeverityConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SeverityConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SeverityUnit {
    config: SeverityConfig,
    active: bool,
}

impl SeverityUnit {
    #[must_use]
    pub const fn new(config: SeverityConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

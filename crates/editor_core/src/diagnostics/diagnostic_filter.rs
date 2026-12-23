//! Module editor_core::diagnostics::diagnostic_filter.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticFilterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiagnosticFilterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiagnosticFilterUnit {
    config: DiagnosticFilterConfig,
    active: bool,
}

impl DiagnosticFilterUnit {
    #[must_use]
    pub const fn new(config: DiagnosticFilterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

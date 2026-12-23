//! Module editor_core::gutter::diagnostic_icon.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticIconConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiagnosticIconConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiagnosticIconUnit {
    config: DiagnosticIconConfig,
    active: bool,
}

impl DiagnosticIconUnit {
    #[must_use]
    pub const fn new(config: DiagnosticIconConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

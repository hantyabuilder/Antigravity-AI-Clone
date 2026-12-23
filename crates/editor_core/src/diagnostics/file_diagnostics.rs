//! Module editor_core::diagnostics::file_diagnostics.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileDiagnosticsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FileDiagnosticsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FileDiagnosticsUnit {
    config: FileDiagnosticsConfig,
    active: bool,
}

impl FileDiagnosticsUnit {
    #[must_use]
    pub const fn new(config: FileDiagnosticsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

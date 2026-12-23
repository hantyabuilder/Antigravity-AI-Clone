//! Module lsp_client::diagnostics::diagnostics_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticsValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiagnosticsValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiagnosticsValidatorUnit {
    config: DiagnosticsValidatorConfig,
    active: bool,
}

impl DiagnosticsValidatorUnit {
    #[must_use]
    pub const fn new(config: DiagnosticsValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

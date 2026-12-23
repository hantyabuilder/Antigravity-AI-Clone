//! Module lsp_client::diagnostics::diagnostics_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticsBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiagnosticsBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiagnosticsBuilderUnit {
    config: DiagnosticsBuilderConfig,
    active: bool,
}

impl DiagnosticsBuilderUnit {
    #[must_use]
    pub const fn new(config: DiagnosticsBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

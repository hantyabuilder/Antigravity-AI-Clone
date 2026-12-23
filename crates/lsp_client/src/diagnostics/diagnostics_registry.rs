//! Module lsp_client::diagnostics::diagnostics_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticsRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiagnosticsRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiagnosticsRegistryUnit {
    config: DiagnosticsRegistryConfig,
    active: bool,
}

impl DiagnosticsRegistryUnit {
    #[must_use]
    pub const fn new(config: DiagnosticsRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

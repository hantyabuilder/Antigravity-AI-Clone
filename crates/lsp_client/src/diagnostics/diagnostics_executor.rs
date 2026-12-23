//! Module lsp_client::diagnostics::diagnostics_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticsExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiagnosticsExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiagnosticsExecutorUnit {
    config: DiagnosticsExecutorConfig,
    active: bool,
}

impl DiagnosticsExecutorUnit {
    #[must_use]
    pub const fn new(config: DiagnosticsExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

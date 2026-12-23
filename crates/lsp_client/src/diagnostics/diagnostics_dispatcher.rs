//! Module lsp_client::diagnostics::diagnostics_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticsDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiagnosticsDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiagnosticsDispatcherUnit {
    config: DiagnosticsDispatcherConfig,
    active: bool,
}

impl DiagnosticsDispatcherUnit {
    #[must_use]
    pub const fn new(config: DiagnosticsDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module lsp_client::diagnostics::diagnostics_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticsSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiagnosticsSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiagnosticsSchedulerUnit {
    config: DiagnosticsSchedulerConfig,
    active: bool,
}

impl DiagnosticsSchedulerUnit {
    #[must_use]
    pub const fn new(config: DiagnosticsSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

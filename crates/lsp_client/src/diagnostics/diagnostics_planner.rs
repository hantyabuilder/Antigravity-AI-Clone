//! Module lsp_client::diagnostics::diagnostics_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticsPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiagnosticsPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiagnosticsPlannerUnit {
    config: DiagnosticsPlannerConfig,
    active: bool,
}

impl DiagnosticsPlannerUnit {
    #[must_use]
    pub const fn new(config: DiagnosticsPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

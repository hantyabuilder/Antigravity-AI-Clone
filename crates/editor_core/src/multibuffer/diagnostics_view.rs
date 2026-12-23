//! Module editor_core::multibuffer::diagnostics_view.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticsViewConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiagnosticsViewConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiagnosticsViewUnit {
    config: DiagnosticsViewConfig,
    active: bool,
}

impl DiagnosticsViewUnit {
    #[must_use]
    pub const fn new(config: DiagnosticsViewConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

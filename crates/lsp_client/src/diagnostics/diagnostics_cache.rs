//! Module lsp_client::diagnostics::diagnostics_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticsCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiagnosticsCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiagnosticsCacheUnit {
    config: DiagnosticsCacheConfig,
    active: bool,
}

impl DiagnosticsCacheUnit {
    #[must_use]
    pub const fn new(config: DiagnosticsCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

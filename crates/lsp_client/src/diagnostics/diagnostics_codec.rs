//! Module lsp_client::diagnostics::diagnostics_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticsCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiagnosticsCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiagnosticsCodecUnit {
    config: DiagnosticsCodecConfig,
    active: bool,
}

impl DiagnosticsCodecUnit {
    #[must_use]
    pub const fn new(config: DiagnosticsCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

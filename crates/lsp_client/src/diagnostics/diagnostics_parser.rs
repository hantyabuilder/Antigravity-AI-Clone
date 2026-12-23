//! Module lsp_client::diagnostics::diagnostics_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticsParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiagnosticsParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiagnosticsParserUnit {
    config: DiagnosticsParserConfig,
    active: bool,
}

impl DiagnosticsParserUnit {
    #[must_use]
    pub const fn new(config: DiagnosticsParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

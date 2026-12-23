//! Module lsp_client::completion::completion_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CompletionParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CompletionParserUnit {
    config: CompletionParserConfig,
    active: bool,
}

impl CompletionParserUnit {
    #[must_use]
    pub const fn new(config: CompletionParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

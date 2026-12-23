//! Module lsp_client::completion::completion_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CompletionBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CompletionBuilderUnit {
    config: CompletionBuilderConfig,
    active: bool,
}

impl CompletionBuilderUnit {
    #[must_use]
    pub const fn new(config: CompletionBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

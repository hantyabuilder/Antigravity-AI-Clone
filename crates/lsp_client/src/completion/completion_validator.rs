//! Module lsp_client::completion::completion_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CompletionValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CompletionValidatorUnit {
    config: CompletionValidatorConfig,
    active: bool,
}

impl CompletionValidatorUnit {
    #[must_use]
    pub const fn new(config: CompletionValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

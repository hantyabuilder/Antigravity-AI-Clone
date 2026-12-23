//! Module lsp_client::completion::completion_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CompletionExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CompletionExecutorUnit {
    config: CompletionExecutorConfig,
    active: bool,
}

impl CompletionExecutorUnit {
    #[must_use]
    pub const fn new(config: CompletionExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

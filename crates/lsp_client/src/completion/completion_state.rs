//! Module lsp_client::completion::completion_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CompletionStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CompletionStateUnit {
    config: CompletionStateConfig,
    active: bool,
}

impl CompletionStateUnit {
    #[must_use]
    pub const fn new(config: CompletionStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

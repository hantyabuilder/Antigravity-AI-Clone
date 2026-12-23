//! Module lsp_client::completion::completion_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CompletionStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CompletionStoreUnit {
    config: CompletionStoreConfig,
    active: bool,
}

impl CompletionStoreUnit {
    #[must_use]
    pub const fn new(config: CompletionStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

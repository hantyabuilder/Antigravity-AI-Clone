//! Module lsp_client::completion::completion_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CompletionRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CompletionRegistryUnit {
    config: CompletionRegistryConfig,
    active: bool,
}

impl CompletionRegistryUnit {
    #[must_use]
    pub const fn new(config: CompletionRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

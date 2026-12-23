//! Module lsp_client::completion::completion_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CompletionCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CompletionCacheUnit {
    config: CompletionCacheConfig,
    active: bool,
}

impl CompletionCacheUnit {
    #[must_use]
    pub const fn new(config: CompletionCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

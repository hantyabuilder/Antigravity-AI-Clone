//! Module codebase_intelligence::ast_chunker::ast_chunker_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstChunkerStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AstChunkerStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AstChunkerStoreUnit {
    config: AstChunkerStoreConfig,
    active: bool,
}

impl AstChunkerStoreUnit {
    #[must_use]
    pub const fn new(config: AstChunkerStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

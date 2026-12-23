//! Module codebase_intelligence::ast_chunker::ast_chunker_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstChunkerRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AstChunkerRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AstChunkerRegistryUnit {
    config: AstChunkerRegistryConfig,
    active: bool,
}

impl AstChunkerRegistryUnit {
    #[must_use]
    pub const fn new(config: AstChunkerRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module codebase_intelligence::ast_chunker::ast_chunker_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstChunkerCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AstChunkerCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AstChunkerCacheUnit {
    config: AstChunkerCacheConfig,
    active: bool,
}

impl AstChunkerCacheUnit {
    #[must_use]
    pub const fn new(config: AstChunkerCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

//! Module codebase_intelligence::ast_chunker::ast_chunker_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstChunkerRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AstChunkerRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AstChunkerRouterUnit {
    config: AstChunkerRouterConfig,
    active: bool,
}

impl AstChunkerRouterUnit {
    #[must_use]
    pub const fn new(config: AstChunkerRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

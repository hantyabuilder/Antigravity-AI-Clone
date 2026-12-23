//! Module codebase_intelligence::ast_chunker::ast_chunker_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstChunkerHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AstChunkerHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AstChunkerHandlerUnit {
    config: AstChunkerHandlerConfig,
    active: bool,
}

impl AstChunkerHandlerUnit {
    #[must_use]
    pub const fn new(config: AstChunkerHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

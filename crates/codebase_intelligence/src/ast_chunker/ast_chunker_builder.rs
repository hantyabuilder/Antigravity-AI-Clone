//! Module codebase_intelligence::ast_chunker::ast_chunker_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstChunkerBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AstChunkerBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AstChunkerBuilderUnit {
    config: AstChunkerBuilderConfig,
    active: bool,
}

impl AstChunkerBuilderUnit {
    #[must_use]
    pub const fn new(config: AstChunkerBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

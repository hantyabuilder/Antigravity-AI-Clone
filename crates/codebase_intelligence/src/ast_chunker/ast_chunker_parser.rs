//! Module codebase_intelligence::ast_chunker::ast_chunker_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstChunkerParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AstChunkerParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AstChunkerParserUnit {
    config: AstChunkerParserConfig,
    active: bool,
}

impl AstChunkerParserUnit {
    #[must_use]
    pub const fn new(config: AstChunkerParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

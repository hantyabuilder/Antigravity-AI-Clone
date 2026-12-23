//! Module codebase_intelligence::ast_chunker::ast_chunker_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstChunkerCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AstChunkerCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AstChunkerCodecUnit {
    config: AstChunkerCodecConfig,
    active: bool,
}

impl AstChunkerCodecUnit {
    #[must_use]
    pub const fn new(config: AstChunkerCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

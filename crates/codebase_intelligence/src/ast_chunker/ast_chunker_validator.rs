//! Module codebase_intelligence::ast_chunker::ast_chunker_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstChunkerValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AstChunkerValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AstChunkerValidatorUnit {
    config: AstChunkerValidatorConfig,
    active: bool,
}

impl AstChunkerValidatorUnit {
    #[must_use]
    pub const fn new(config: AstChunkerValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

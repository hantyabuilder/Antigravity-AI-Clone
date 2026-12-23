//! Module codebase_intelligence::ast_chunker::ast_chunker_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstChunkerExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AstChunkerExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AstChunkerExecutorUnit {
    config: AstChunkerExecutorConfig,
    active: bool,
}

impl AstChunkerExecutorUnit {
    #[must_use]
    pub const fn new(config: AstChunkerExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

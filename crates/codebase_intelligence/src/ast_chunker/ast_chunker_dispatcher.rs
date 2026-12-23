//! Module codebase_intelligence::ast_chunker::ast_chunker_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstChunkerDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AstChunkerDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AstChunkerDispatcherUnit {
    config: AstChunkerDispatcherConfig,
    active: bool,
}

impl AstChunkerDispatcherUnit {
    #[must_use]
    pub const fn new(config: AstChunkerDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

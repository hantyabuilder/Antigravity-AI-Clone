//! Module codebase_intelligence::ast_chunker::ast_chunker_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstChunkerWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AstChunkerWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AstChunkerWatcherUnit {
    config: AstChunkerWatcherConfig,
    active: bool,
}

impl AstChunkerWatcherUnit {
    #[must_use]
    pub const fn new(config: AstChunkerWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

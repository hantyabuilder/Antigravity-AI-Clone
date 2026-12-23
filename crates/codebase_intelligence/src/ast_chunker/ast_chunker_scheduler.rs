//! Module codebase_intelligence::ast_chunker::ast_chunker_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstChunkerSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AstChunkerSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AstChunkerSchedulerUnit {
    config: AstChunkerSchedulerConfig,
    active: bool,
}

impl AstChunkerSchedulerUnit {
    #[must_use]
    pub const fn new(config: AstChunkerSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

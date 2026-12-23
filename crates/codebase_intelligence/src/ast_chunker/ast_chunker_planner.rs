//! Module codebase_intelligence::ast_chunker::ast_chunker_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstChunkerPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AstChunkerPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AstChunkerPlannerUnit {
    config: AstChunkerPlannerConfig,
    active: bool,
}

impl AstChunkerPlannerUnit {
    #[must_use]
    pub const fn new(config: AstChunkerPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

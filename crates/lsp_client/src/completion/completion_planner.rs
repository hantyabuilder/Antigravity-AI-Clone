//! Module lsp_client::completion::completion_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CompletionPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CompletionPlannerUnit {
    config: CompletionPlannerConfig,
    active: bool,
}

impl CompletionPlannerUnit {
    #[must_use]
    pub const fn new(config: CompletionPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

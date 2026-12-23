//! Module lsp_client::refactoring::refactoring_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefactoringPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RefactoringPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RefactoringPlannerUnit {
    config: RefactoringPlannerConfig,
    active: bool,
}

impl RefactoringPlannerUnit {
    #[must_use]
    pub const fn new(config: RefactoringPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

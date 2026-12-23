//! Module lsp_client::refactoring::refactoring_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefactoringExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RefactoringExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RefactoringExecutorUnit {
    config: RefactoringExecutorConfig,
    active: bool,
}

impl RefactoringExecutorUnit {
    #[must_use]
    pub const fn new(config: RefactoringExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

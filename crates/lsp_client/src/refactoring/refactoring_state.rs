//! Module lsp_client::refactoring::refactoring_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefactoringStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RefactoringStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RefactoringStateUnit {
    config: RefactoringStateConfig,
    active: bool,
}

impl RefactoringStateUnit {
    #[must_use]
    pub const fn new(config: RefactoringStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

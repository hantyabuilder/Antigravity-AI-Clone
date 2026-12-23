//! Module lsp_client::refactoring::refactoring_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefactoringConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RefactoringConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RefactoringConfigUnit {
    config: RefactoringConfigConfig,
    active: bool,
}

impl RefactoringConfigUnit {
    #[must_use]
    pub const fn new(config: RefactoringConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

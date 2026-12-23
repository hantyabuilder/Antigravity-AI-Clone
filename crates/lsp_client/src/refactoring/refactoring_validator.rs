//! Module lsp_client::refactoring::refactoring_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefactoringValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RefactoringValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RefactoringValidatorUnit {
    config: RefactoringValidatorConfig,
    active: bool,
}

impl RefactoringValidatorUnit {
    #[must_use]
    pub const fn new(config: RefactoringValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

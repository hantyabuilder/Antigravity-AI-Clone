//! Module lsp_client::refactoring::refactoring_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefactoringBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RefactoringBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RefactoringBuilderUnit {
    config: RefactoringBuilderConfig,
    active: bool,
}

impl RefactoringBuilderUnit {
    #[must_use]
    pub const fn new(config: RefactoringBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

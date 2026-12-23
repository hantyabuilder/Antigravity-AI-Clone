//! Module lsp_client::refactoring::refactoring_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefactoringStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RefactoringStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RefactoringStoreUnit {
    config: RefactoringStoreConfig,
    active: bool,
}

impl RefactoringStoreUnit {
    #[must_use]
    pub const fn new(config: RefactoringStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

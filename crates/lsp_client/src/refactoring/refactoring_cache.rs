//! Module lsp_client::refactoring::refactoring_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefactoringCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RefactoringCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RefactoringCacheUnit {
    config: RefactoringCacheConfig,
    active: bool,
}

impl RefactoringCacheUnit {
    #[must_use]
    pub const fn new(config: RefactoringCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

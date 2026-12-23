//! Module lsp_client::refactoring::refactoring_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefactoringCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RefactoringCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RefactoringCodecUnit {
    config: RefactoringCodecConfig,
    active: bool,
}

impl RefactoringCodecUnit {
    #[must_use]
    pub const fn new(config: RefactoringCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

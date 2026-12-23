//! Module editor_core::folding::syntax_folds.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyntaxFoldsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SyntaxFoldsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SyntaxFoldsUnit {
    config: SyntaxFoldsConfig,
    active: bool,
}

impl SyntaxFoldsUnit {
    #[must_use]
    pub const fn new(config: SyntaxFoldsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

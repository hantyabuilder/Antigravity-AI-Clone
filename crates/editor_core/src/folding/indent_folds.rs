//! Module editor_core::folding::indent_folds.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndentFoldsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IndentFoldsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IndentFoldsUnit {
    config: IndentFoldsConfig,
    active: bool,
}

impl IndentFoldsUnit {
    #[must_use]
    pub const fn new(config: IndentFoldsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

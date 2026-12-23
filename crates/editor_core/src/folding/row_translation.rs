//! Module editor_core::folding::row_translation.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowTranslationConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RowTranslationConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RowTranslationUnit {
    config: RowTranslationConfig,
    active: bool,
}

impl RowTranslationUnit {
    #[must_use]
    pub const fn new(config: RowTranslationConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

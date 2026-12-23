//! Module editor_core::folding::nested_folds.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NestedFoldsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NestedFoldsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NestedFoldsUnit {
    config: NestedFoldsConfig,
    active: bool,
}

impl NestedFoldsUnit {
    #[must_use]
    pub const fn new(config: NestedFoldsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

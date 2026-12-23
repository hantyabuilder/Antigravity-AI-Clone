//! Module editor_core::folding::fold_level.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoldLevelConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FoldLevelConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FoldLevelUnit {
    config: FoldLevelConfig,
    active: bool,
}

impl FoldLevelUnit {
    #[must_use]
    pub const fn new(config: FoldLevelConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

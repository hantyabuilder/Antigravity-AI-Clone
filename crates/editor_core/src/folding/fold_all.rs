//! Module editor_core::folding::fold_all.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoldAllConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FoldAllConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FoldAllUnit {
    config: FoldAllConfig,
    active: bool,
}

impl FoldAllUnit {
    #[must_use]
    pub const fn new(config: FoldAllConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

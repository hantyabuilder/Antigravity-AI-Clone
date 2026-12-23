//! Module editor_core::gutter::fold_chevron.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoldChevronConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FoldChevronConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FoldChevronUnit {
    config: FoldChevronConfig,
    active: bool,
}

impl FoldChevronUnit {
    #[must_use]
    pub const fn new(config: FoldChevronConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

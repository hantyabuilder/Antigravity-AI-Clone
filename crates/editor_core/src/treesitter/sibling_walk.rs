//! Module editor_core::treesitter::sibling_walk.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiblingWalkConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SiblingWalkConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SiblingWalkUnit {
    config: SiblingWalkConfig,
    active: bool,
}

impl SiblingWalkUnit {
    #[must_use]
    pub const fn new(config: SiblingWalkConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

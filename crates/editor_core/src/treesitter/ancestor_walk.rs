//! Module editor_core::treesitter::ancestor_walk.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AncestorWalkConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AncestorWalkConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AncestorWalkUnit {
    config: AncestorWalkConfig,
    active: bool,
}

impl AncestorWalkUnit {
    #[must_use]
    pub const fn new(config: AncestorWalkConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

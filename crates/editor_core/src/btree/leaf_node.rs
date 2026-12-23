//! Module editor_core::btree::leaf_node.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeafNodeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LeafNodeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LeafNodeUnit {
    config: LeafNodeConfig,
    active: bool,
}

impl LeafNodeUnit {
    #[must_use]
    pub const fn new(config: LeafNodeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

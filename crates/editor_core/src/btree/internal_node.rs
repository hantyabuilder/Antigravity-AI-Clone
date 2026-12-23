//! Module editor_core::btree::internal_node.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InternalNodeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InternalNodeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InternalNodeUnit {
    config: InternalNodeConfig,
    active: bool,
}

impl InternalNodeUnit {
    #[must_use]
    pub const fn new(config: InternalNodeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

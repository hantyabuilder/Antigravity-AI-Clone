//! Module editor_core::btree::node_pool.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodePoolConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NodePoolConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NodePoolUnit {
    config: NodePoolConfig,
    active: bool,
}

impl NodePoolUnit {
    #[must_use]
    pub const fn new(config: NodePoolConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

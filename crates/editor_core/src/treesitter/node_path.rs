//! Module editor_core::treesitter::node_path.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodePathConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NodePathConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NodePathUnit {
    config: NodePathConfig,
    active: bool,
}

impl NodePathUnit {
    #[must_use]
    pub const fn new(config: NodePathConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

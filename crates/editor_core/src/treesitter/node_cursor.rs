//! Module editor_core::treesitter::node_cursor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeCursorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NodeCursorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NodeCursorUnit {
    config: NodeCursorConfig,
    active: bool,
}

impl NodeCursorUnit {
    #[must_use]
    pub const fn new(config: NodeCursorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

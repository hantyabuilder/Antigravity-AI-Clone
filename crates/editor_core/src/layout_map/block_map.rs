//! Module editor_core::layout_map::block_map.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockMapConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for BlockMapConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct BlockMapUnit {
    config: BlockMapConfig,
    active: bool,
}

impl BlockMapUnit {
    #[must_use]
    pub const fn new(config: BlockMapConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

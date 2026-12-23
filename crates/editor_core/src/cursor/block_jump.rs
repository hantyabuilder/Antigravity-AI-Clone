//! Module editor_core::cursor::block_jump.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockJumpConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for BlockJumpConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct BlockJumpUnit {
    config: BlockJumpConfig,
    active: bool,
}

impl BlockJumpUnit {
    #[must_use]
    pub const fn new(config: BlockJumpConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

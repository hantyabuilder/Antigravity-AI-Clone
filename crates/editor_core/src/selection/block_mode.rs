//! Module editor_core::selection::block_mode.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockModeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for BlockModeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct BlockModeUnit {
    config: BlockModeConfig,
    active: bool,
}

impl BlockModeUnit {
    #[must_use]
    pub const fn new(config: BlockModeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

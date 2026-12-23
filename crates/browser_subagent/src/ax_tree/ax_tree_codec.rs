//! Module browser_subagent::ax_tree::ax_tree_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxTreeCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AxTreeCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AxTreeCodecUnit {
    config: AxTreeCodecConfig,
    active: bool,
}

impl AxTreeCodecUnit {
    #[must_use]
    pub const fn new(config: AxTreeCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}

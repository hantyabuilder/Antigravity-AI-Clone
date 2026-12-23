//! Module editor_core::multibuffer::anchor_bridge.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnchorBridgeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AnchorBridgeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AnchorBridgeUnit {
    config: AnchorBridgeConfig,
    active: bool,
}

impl AnchorBridgeUnit {
    #[must_use]
    pub const fn new(config: AnchorBridgeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
